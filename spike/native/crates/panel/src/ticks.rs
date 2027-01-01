//! Which mods are ticked, all at once: the box over them, its menu, and the two keys.
use super::tooltip::Marked as _;
use super::tooltip_bar::part;
use super::{Panel, PanelEvent};
use gpui::{AnyElement, Context, div, prelude::*, px};
use woke_choices::Pick;
use woke_core::parser::item::ItemRarity;
use woke_price::RowId;
use woke_price::actions::AllState;
use woke_price::filters::{FilterOrGroup, create_presets};
use woke_price::filters::wanted::{Start, list_of};
use woke_ui::theme::*;

/// It asks for a fractured mod, or a fractured item.
fn asks_fractured(p: &woke_price::FilterPreset) -> bool { p.filters.fractured == Some(true) || p.stats.iter().any(|s| matches!(s, FilterOrGroup::Row(r) if r.frac_lead && !r.disabled)) }

impl Panel {
    /// "Mods ticked on rares" is about this search.
    pub(crate) fn starts_ticked(&self) -> bool {
        self.item.rarity == Some(ItemRarity::Rare) && !self.item.is_unidentified && self.presets.active == "filters.preset_pseudo" && self.map_counted().is_none() && self.tablet_counted().is_none()
    }
    /// This search as a new check of this item has it.
    fn fresh(&self, start: Start) -> Option<woke_price::FilterPreset> {
        let options = woke_price::Options { start, ..self.kit.choices.count_in(self.kit.player().options(&self.title, None)) };
        let mut made = create_presets(&self.data, &self.kit.tables, &self.item, &options).ok()?;
        let at = made.presets.iter().position(|p| p.id == self.presets.active)?;
        let mut fresh = made.presets.swap_remove(at);
        self.kit.choices.apply(&mut fresh.stats);
        Some(fresh)
    }
    /// The rows a new check of this item ticks.
    fn ticks_of(&mut self, start: Start) -> Option<Vec<RowId>> {
        let fresh = self.fresh(start)?;
        Some(self.act(|p| p.ticks_like(&fresh)))
    }
    fn none_ticked(&mut self) -> bool { self.act(|p| p.all_state()) == AllState::None }

    /// The box: every tick off, and those back. With none from the start, the best ones.
    pub(crate) fn tick_box(&mut self, cx: &mut Context<Self>) {
        if self.tablet_tip().is_some() { return self.toggle_tablet(cx) }
        if self.map_counted().is_some() { return self.toggle_plain(cx) }
        if self.starts_ticked() && self.none_ticked() && !self.act(|p| p.has_cleared()) && self.ticks_of(Start::Best).is_some_and(|on| !on.is_empty()) { return self.start_as(Start::Best, cx) }
        self.beside_strips(|p| p.act(|p| p.toggle_all()));
        self.changed(cx)
    }
    /// The ticks a check starts with, on this one. Numbers typed since stay.
    pub(crate) fn start_as(&mut self, start: Start, cx: &mut Context<Self>) {
        let Some(fresh) = self.fresh(start) else { return };
        let on = self.act(|p| p.ticks_like(&fresh));
        // Nothing is best: what was ticked by hand stays.
        if start == Start::Best && on.is_empty() { return }
        self.before_changes();
        // Before the ticks: it goes by what was asked for.
        if start != Start::Nothing { self.fracture_like(&fresh) }
        self.beside_strips(|p| p.act(|p| if start == Start::Nothing { p.clear_all(); } else { p.tick_only(&on) }));
        self.links_like(&fresh);
        self.changed(cx)
    }
    fn links_like(&mut self, fresh: &woke_price::FilterPreset) {
        if !self.starts_ticked() { return }
        if let (Some(l), Some(to)) = (&mut self.preset_mut().filters.linked_sockets, &fresh.filters.linked_sockets) { l.disabled = to.disabled }
    }
    /// A fractured mod is bought on its base: asked for or not any more, the base and the whole item's word go along.
    /// Otherwise they stay as they were set.
    fn fracture_like(&mut self, fresh: &woke_price::FilterPreset) {
        if !self.item.is_fractured || self.presets.active != "filters.preset_pseudo" || asks_fractured(self.preset()) == asks_fractured(fresh) { return }
        let (f, to) = (&mut self.preset_mut().filters, &fresh.filters);
        f.fractured = to.fractured;
        f.rarity = to.rarity.clone();
        if let (Some(r), Some(to)) = (&mut f.search_relaxed, &to.search_relaxed) { r.disabled = to.disabled }
    }
    /// Alt + N and Alt + B, in the overlay and in the game under the check. Neither searches.
    pub fn tick_key(&mut self, best: bool, cx: &mut Context<Self>) {
        if self.asks_which() { return }
        // A map's and a tablet's mods are ticked by their own rules: those as they were.
        if let Some((on, _)) = self.map_counted().or_else(|| self.tablet_counted()) { if (on == 0) == best { self.before_changes(); self.tick_box(cx) } return }
        self.start_as(if best { Start::Best } else { Start::Nothing }, cx)
    }
    /// Settings of the window: kept for the next checks, and this one goes by them at once.
    pub(crate) fn set_picks(&mut self, picks: Vec<Pick>, cx: &mut Context<Self>) {
        // What the search doesn't have is no step to undo, and the listings stay good.
        if picks.iter().all(|p| matches!(p, Pick::TiersAlways(_) | Pick::Ranges(_) | Pick::Tight(_) | Pick::Outline(_) | Pick::RollPercent(_) | Pick::RunesAdded(_) | Pick::RaresAtOnce(_) | Pick::TravelShuts(_))) {
            let mut player = self.kit.player();
            for p in &picks { player.pick(p) }
            self.kit.set_player(player);
            cx.emit(PanelEvent::Picks(picks));
            return cx.notify();
        }
        self.before_changes();
        let mut player = self.kit.player();
        // Only what is new changes this check: the rest may have been set by hand on it.
        let news: Vec<&Pick> = picks.iter().filter(|p| { let mut to = player.clone(); to.pick(p); to != player }).collect();
        let any = |test: fn(&Pick) -> bool| news.iter().any(|p| test(p));
        let (ticks, state, range) = (any(|p| matches!(p, Pick::Start(_) | Pick::Tier(_) | Pick::Kind(..))), any(|p| matches!(p, Pick::LikeMine(_))), any(|p| matches!(p, Pick::Range(_))));
        let (merchant, currency) = (any(|p| matches!(p, Pick::MerchantOnly(_))), any(|p| matches!(p, Pick::Currency(_))));
        // It's nothing to an item without one.
        let fractured = self.item.is_fractured && any(|p| matches!(p, Pick::Fractured(_)));
        let ticks = ticks || fractured;
        // Both sides of that are about the item as it is.
        let runes = if range || fractured { self.runes_added() } else { 0 };
        if runes > 0 { self.put_runes(0) }
        let was = if range { self.fresh(player.start) } else { None };
        for p in &picks { player.pick(p) }
        self.seller = player.seller;
        let start = player.start;
        self.kit.set_player(player);
        if let Some(fresh) = self.fresh(start) {
            // A finished item's fractured mod stands among its others with "Only good ones": other rows, so a new list of them.
            let leads = |p: &woke_price::FilterPreset| p.stats.iter().any(|s| s.head().frac_lead);
            if fractured && leads(&fresh) != leads(self.preset()) {
                self.preset_mut().stats = fresh.stats.clone();
                (self.edits, self.by_value, self.tooltip.raw) = Default::default();
                self.tooltip.gone.clear();
            }
            if let Some(was) = was { self.at_full(cx, |this, _| this.beside_strips(|p| p.act(|p| p.numbers_like(&was, &fresh)))) }
            let f = &mut self.preset_mut().filters;
            if state { (f.corrupted, f.sanctified) = (fresh.filters.corrupted, fresh.filters.sanctified) }
            if merchant { f.trade.merchant_only = fresh.filters.trade.merchant_only }
            if currency { f.trade.currency = fresh.filters.trade.currency.clone() }
            if ticks { self.fracture_like(&fresh) }
            if fractured && !self.starts_ticked() {
                // A magic item's other ticks are no matter of this.
                let on = self.act(|p| p.ticks_like(&fresh));
                for s in &mut self.preset_mut().stats { if let FilterOrGroup::Row(r) = s && r.frac_lead { r.disabled = !on.contains(&r.id) } }
            }
            if ticks && self.starts_ticked() {
                self.links_like(&fresh);
                let on = self.act(|p| p.ticks_like(&fresh));
                self.beside_strips(|p| p.act(|p| if on.is_empty() { p.clear_all(); } else { p.tick_only(&on) }));
            }
        }
        if runes > 0 { self.put_runes(runes) }
        cx.emit(PanelEvent::Picks(picks));
        self.changed(cx);
        self.recount(cx);
    }

    pub(crate) fn ticks_pop(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let state = self.act(|p| p.all_state());
        let now = self.act(|p| p.ticks_now());
        let is = |this: &mut Self, start| state != AllState::None && this.ticks_of(start).is_some_and(|on| on == now);
        let has_list = list_of(&self.kit.tables, &self.item).is_some();
        let obvious = has_list && is(self, Start::Obvious);
        let best = !obvious && is(self, Start::Best);
        let row = |id: &'static str, on: bool, sign: gpui::AnyElement, word: &'static str, key: Option<String>| div().marked(id).flex().items_center().gap(px(8.)).h(px(26.)).px(px(8.)).cursor_pointer().when(on, |d| d.bg(ca(0xd4a64a, 0.17))).hover(|s| s.bg(CHIP_ON))
            .child(div().w(px(14.)).flex().justify_center().text_color(if on { GOLD_HI } else { GOLD }).child(sign)).child(div().flex_1().text_color(if on { GOLD_HI } else { FG }).child(word)).children(key.map(|k| div().text_color(DIM).child(k)));
        let [none_key, best_key] = self.kit.player().tick_keys;
        let start = self.kit.player().start;
        div().flex().flex_col().py(px(4.))
            .child(row("ticks-none", state == AllState::None, tick_box(false, px(11.)).into_any_element(), "None", none_key).on_click(cx.listener(|this, _, _, cx| this.start_as(Start::Nothing, cx))))
            .children(has_list.then(|| row("ticks-obvious", obvious, icon('\u{f06a}', px(11.)).into_any_element(), "Obvious mods", None).on_click(cx.listener(|this, _, _, cx| this.start_as(Start::Obvious, cx)))))
            .child(row("ticks-best", best, icon('\u{f005}', px(11.)).into_any_element(), "Best mods, up to 4", best_key).on_click(cx.listener(|this, _, _, cx| this.start_as(Start::Best, cx))))
            .child(row("ticks-all", state == AllState::All && !obvious && !best, tick_box(true, px(11.)).into_any_element(), "Every mod", None).on_click(cx.listener(|this, _, _, cx| { this.before_changes(); this.beside_strips(|p| p.act(|p| p.tick_every())); this.changed(cx) })))
            .child(div().mt(px(4.)).pt(px(6.)).pb(px(4.)).px(px(8.)).border_t_1().border_color(CHIP_LINE).flex().items_center().child(div().flex_1().text_color(DIM).child("Start with")).child(div().flex().h(px(22.)).border_1().border_color(CHIP_LINE)
                .children([("start-none", "None", Start::Nothing), ("start-obvious", "Obvious", Start::Obvious), ("start-best", "Best 4", Start::Best)].into_iter().map(|(id, word, to)| part(id, to == start).when(to == Start::Nothing, |d| d.border_l_0()).child(word)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_picks(vec![Pick::Start(to)], cx)))))))
            .into_any_element()
    }
}
