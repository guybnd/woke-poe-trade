//! The right-click menu of a row or an added mod, over everything else in the window.
use woke_ui::beside::Beside as _;
use woke_ui::places::Placed as _;
use super::Panel;
use gpui::{AnyElement, Context, KeyDownEvent, Pixels, Point, anchored, deferred, div, prelude::*, px};
use woke_price::RowId;
use woke_price::actions::rolls::RollPreset;
use woke_price::actions::{Action, Entry, Keys, MenuItem};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::tip;

/// What it is of: a row, or the added mod at this place.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Of { Row(RowId), Added(usize) }

pub(crate) struct Menu {
    pub of: Of,
    pub at: Point<Pixels>,
    items: Vec<MenuItem>,
    /// The line the arrow keys or the mouse are on.
    lit: Option<usize>,
}
impl Menu {
    pub fn new(of: Of, at: Point<Pixels>, items: Vec<MenuItem>) -> Menu {
        Menu { of, at, items, lit: None }
    }
    #[cfg(test)]
    pub fn items(&self) -> &[MenuItem] { &self.items }
    fn step(&mut self, by: isize) {
        let n = self.items.len() as isize;
        let from = self.lit.map_or(if by > 0 { -1 } else { n }, |l| l as isize);
        self.lit = (1..=n).map(|k| (from + by * k).rem_euclid(n) as usize).find(|i| matches!(self.items[*i], MenuItem::Entry(_)));
    }
}

/// A line's picture.
fn glyph(a: Action) -> char {
    match a { Action::SearchOnly => '\u{f002}', Action::Exclude => '\u{f05e}', Action::MoveTo(_) => '\u{f061}', Action::NewGroup => '\u{2b}', Action::Remove => '\u{f00d}' }
}

impl Panel {
    pub(crate) fn menu_layer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let m = self.menu.as_ref()?;
        let lines: Vec<AnyElement> = m.items.iter().enumerate().map(|(i, item)| match item {
            MenuItem::Heading(words) => div().flex().items_center().gap(px(7.)).px(px(8.)).pt(px(7.)).pb(px(3.)).label(MD).text_color(GOLD)
                .when(i > 0, |d| d.mt(px(3.)).border_t_1().border_color(LINE))
                .child(icon('\u{f2f9}', px(10.)).text_color(FRAME_HI)).child(*words).into_any_element(),
            MenuItem::TickPref => match m.of { Of::Row(id) => self.tick_switch(id, cx), Of::Added(_) => div().into_any_element() },
            MenuItem::Entry(e) => self.menu_line(m, i, e, cx),
        }).collect();
        let item = self.item_menu.as_ref().and_then(|i| i.item.as_ref()).map(|e| super::item_menu::strip(e, self.data.is_poe2(), cx).flex_none().border_b_1().border_color(LINE));
        Some(deferred(anchored().position(m.at).snap_to_window_with_margin(px(8.)).child(self.frame.reaches(woke_ui::parts::moves::menu("menu comes", 
            woke_ui::widgets::on_sheet(div().placed("menu").occlude().track_focus(&self.menu_focus).min_w(look::wide(200.)).max_w(look::wide(if item.is_some() { 420. } else { 320. })).max_h(px(620.)).overflow_y_scroll().p(px(4.)).flex().flex_col()
                .body(MD).text_color(FG)
                .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| this.menu_key(e, cx)))
                .children(item).children(lines)).shuts_beside(cx, |this, _| { let open = this.menu.is_some(); this.shut_menu(); open }))))).with_priority(10).into_any_element())
    }

    fn menu_line(&self, m: &Menu, i: usize, e: &Entry, cx: &mut Context<Self>) -> AnyElement {
        let (of, action, lit) = (m.of, e.action, m.lit == Some(i));
        let after_line = i > 0 && matches!(m.items[i - 1], MenuItem::Entry(_));
        let square = div().flex_none().size(px(22.)).flex().items_center().justify_center().rounded(px(2.)).border_1()
            .bg(if e.checked { ACCENT_SOFT } else { c(0x120e09) })
            .border_color(if e.checked || lit { FRAME_HI } else { ca(0x6b5636, 0.55) })
            .text_color(if e.checked || lit { GOLD_HI } else { GOLD });
        let mark = icon(if e.checked { '\u{f00c}' } else { glyph(action) }, px(11.));
        div().placed(("line", i)).flex().flex_none().items_center().gap(px(9.)).h(look::row_height()).pl(px(6.)).pr(px(8.)).rounded(px(2.)).border_1().cursor_pointer()
            .border_color(gpui::transparent_black())
            .when(after_line && !lit, |d| d.border_t_1().border_color(LINE_SOFT))
            .when(lit, |d| d.bg(ACCENT_SOFT).border_color(ca(0xd9c08a, 0.6)))
            .on_hover(cx.listener(move |this, over, _, cx| if let (true, Some(m)) = (*over, &mut this.menu) { m.lit = Some(i); cx.notify() }))
            .on_click(cx.listener(move |this, _, _, cx| this.pick(of, action, cx)))
            .child(square.child(mark))
            .child(div().flex_1().min_w_0().whitespace_nowrap().truncate().child(e.label.clone()))
            .when(!e.keys.is_empty(), |d| d.child(woke_ui::parts::bits::keys(e.keys).ml(px(12.))))
            .into_any_element()
    }

    /// Auto, Always, Never: stays open, so the lit one follows the choice.
    fn tick_switch(&self, id: RowId, cx: &mut Context<Self>) -> AnyElement {
        let now = self.row(id).and_then(|r| self.kit.choices.get(r));
        let line = ca(0x6b5636, 0.8);
        let options = [
            ("Auto", None, None, "Ticked or not as the price check decides"),
            ("Always", Some(true), Some('\u{f00c}'), "Always tick this mod on new price checks"),
            ("Never", Some(false), Some('\u{f05e}'), "Never tick this mod on new price checks"),
        ];
        div().flex().flex_none().mx(px(6.)).mt(px(2.)).mb(px(6.)).border_1().border_color(line).rounded(px(2.)).overflow_hidden()
            .children(options.into_iter().enumerate().map(|(i, (word, choice, mark, help))| {
                div().placed(word).flex_1().flex().items_center().justify_center().gap(px(5.)).py(px(3.)).px(px(4.)).cursor_pointer().text_color(DIM)
                    .when(i > 0, |d| d.border_l_1().border_color(line))
                    .hover(|s| s.text_color(FG).bg(ACCENT_SOFT))
                    .when(now == choice, |d| d.bg(ACCENT_SOFT).text_color(GOLD_HI).shadow(vec![shadow(0., -2., 0., 0., GOLD, true)]))
                    .tooltip(tip(help)).children(mark.map(|m| icon(m, px(10.)))).child(word)
                    .on_click(cx.listener(move |this, _, _, cx| this.choose_tick(id, choice, cx)))
            })).into_any_element()
    }

    fn menu_key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) {
        let Some(m) = &mut self.menu else { return };
        match e.keystroke.key.as_str() {
            "down" => m.step(1),
            "up" => m.step(-1),
            "escape" => { self.shut_menu(); return self.menu_done(cx) },
            "enter" | "space" => {
                let picked = m.lit.and_then(|i| match &m.items[i] { MenuItem::Entry(e) => Some(e.action), _ => None });
                let of = m.of;
                if let Some(a) = picked { self.pick(of, a, cx) }
            }
            _ => return,
        }
        self.menu_done(cx);
    }
    fn menu_done(&self, cx: &mut Context<Self>) { cx.stop_propagation(); cx.notify() }
}

impl Panel {
    /// Does one thing a mouse would, for drawing it off screen: `click=text`,
    /// `only=text`, `not=text`, `menu=text`, `area=II`,
    /// `hidden`, `base`, `value`, `any`, `near`, `top`, `search`, `exchange`, `chart`, `unit`, `online`.
    pub fn show(&mut self, step: &str, window: &mut gpui::Window, cx: &mut Context<Self>) {
        let (what, text) = step.split_once('=').unwrap_or((step, ""));
        if what != "tooltip" { self.before_changes() }
        let id = woke_price::actions::rows(self.stats()).find(|r| r.text.contains(text)).map(|r| r.id);
        let keys = Keys { ctrl: what == "only", alt: what == "not" };
        match (what, id) {
            // The tooltip look: on, with Alt held, with the mouse on a line, with a number's box open.
            ("tooltip", _) => { self.tooltip.style = Some(text != "off"); self.pick_gem(); self.changed(cx) }
            // "T3 maximum Mana": that tier of it is pressed.
            ("ask-tier", _) => if let Some((tier, words)) = text.split_once(' ') {
                let line = woke_price::actions::rows(self.stats()).find(|r| r.text.contains(words)).map(|r| super::tooltip::LineId::Row(r.id));
                if let Some((line, t)) = line.and_then(|l| Some((l, self.reach_of(l)?.tiers.into_iter().find(|t| format!("T{}", t.tier) == tier)?))) { self.ask_tier(line, t.min, t.max, cx) }
            }
            // A least past what this item can roll.
            ("least", Some(id)) => { use super::numbers::{End2, NumberBox}; let v = self.number(NumberBox::Row(id, End2::Min)).unwrap_or(10.); self.set_number(NumberBox::Row(id, End2::Min), Some((v * 1.3).ceil()), cx) }
            ("tier-card", Some(id)) => { let at = self.tooltip.item_at.get(); self.over_tier(id, at, true, window, cx) }
            ("vaal", _) => self.vaal_step(text, cx),
            ("runes-in", _) => match text { "" => self.turn_runes(false, cx), n => self.add_runes(n.parse().unwrap(), true, cx) },
            ("socket", _) => self.open_socket(text.parse().unwrap(), window, cx),
            ("put-rune", _) => if let Some((ring, rune)) = text.split_once(' ') { self.pick_rune(ring.parse().unwrap(), Some(rune.into()), cx) },
            ("stop-box", _) => self.open_pop(super::tooltip::Pop::Stop(if text == "percent" { super::runes_in::Shown::Percent } else { super::runes_in::Shown::Runes }, "es"), window, cx),
            ("catalyst", _) => self.turn_catalyst(cx),
            ("fracture", Some(id)) => self.edit(cx, |p| p.turn_fracture(id)),
            ("alt", _) => { self.tooltip.alt = Some(text != "off"); cx.notify() }
            ("hover-added", _) => { self.tooltip.at = Some(super::tooltip::LineId::Added(0)); cx.notify() }
            ("hover", Some(id)) => { self.tooltip.hover = Some(id); cx.notify() }
            // A least and a most, the most a tenth more.
            ("both", Some(id)) => {
                use super::numbers::{End2, NumberBox};
                let least = self.number(NumberBox::Row(id, End2::Min)).unwrap_or(10.);
                for (end, v) in [(End2::Max, (least * 1.1).ceil()), (End2::Min, least)] { self.set_number(NumberBox::Row(id, end), Some(v), cx) }
            }
            ("box", Some(id)) => self.open_pop(super::tooltip::Pop::Number(super::tooltip::LineId::Row(id)), window, cx),
            ("find" | "find-cat" | "find-group" | "find-pick" | "find-own", _) => self.finder_step(what, text, window, cx),
            ("shut-box", _) => { self.shut_pop(window, cx); }
            ("ticks-box", _) => self.open_pop(super::tooltip::Pop::Ticks, window, cx),
            ("untick", _) => self.tick_box(cx),
            ("base-box", _) => self.open_pop(super::tooltip::Pop::Bases, window, cx),
            ("base-pick", _) => if let Some(b) = self.unique_bases().and_then(|l| l.into_iter().find(|b| b.name == text)) { self.pick_unique_base(&b, cx) },
            ("rarity-box", _) => self.open_pop(super::tooltip::Pop::Rarity, window, cx),
            ("click" | "only" | "not", Some(id)) => self.click(id, keys, cx),
            ("fold", Some(id)) => self.edit(cx, |p| p.fold_group(id)),
            ("unfold", Some(id)) => self.toggle_unfold(id, cx),
            ("menu", Some(id)) => self.open_menu(id, gpui::point(px(150.), px(230.)), cx),
            ("added-menu", _) => self.open_added_menu(text.parse().unwrap_or(0), gpui::point(px(150.), px(230.)), cx),
            ("empty", _) => self.edit(cx, |p| p.toggle_empty(if text == "prefix" { woke_price::look::order::AffixSide::Prefix } else { woke_price::look::order::AffixSide::Suffix })),
            ("area", _) => if let Some(id) = self.searches().into_iter().find(|id| *id == text) { self.switch_preset(id, cx) },
            ("type", _) => self.type_added(text, false, window, cx),
            ("add", _) => self.type_added(text, true, window, cx),
            ("group", _) => self.group_step(text, cx),
            ("chart" | "my-checks" | "exchange" | "unit" | "online", _) => self.price_step(what, cx),
            ("map", _) => self.map_step(text, window, cx),
            ("search", _) => self.search(false, false, cx),
            ("bulk", _) => self.search(true, false, cx),
            ("item-menu", _) => self.open_item_menu(text.parse().unwrap_or(0), gpui::point(px(150.), px(300.)), cx),
            ("keep", _) => self.toggle_keep(cx),
            ("colours", _) => self.toggle_colour_tiles(cx),
            // The mouse on this row of the listings.
            ("over", _) => if let Some(l) = self.listings.as_mut() { l.over = text.parse().ok() },
            ("look" | "gear" | "folds" | "tips" | "craft" | "outside" | "league" | "allowance" | "wide" | "moved" | "low" | "loading" | "failed" | "stale" | "offer" | "update", _) => { self.frame.step(what); self.width_changed(cx) }
            ("pick" | "pick-tick" | "pick-type" | "pick-key" | "pick-class" | "legacies" | "legacy" | "duplicates", _) => self.pick_step(what, text, window, cx),
            ("save" | "save-folder" | "save-new" | "save-replace" | "save-list" | "save-now", _) => self.save_step(what, text, window, cx),
            ("listed-pick" | "listed-type" | "listed-save" | "listed-under" | "listed-match" | "listed-clear" | "listed-more", _) => self.listed_step(what, text, window, cx),
            ("list" | "take", _) => self.unid_step(what, cx),
            ("scope", _) => self.step_scope(cx),
            ("unid-chip", _) => { if let Some(u) = &mut self.preset_mut().filters.unidentified { u.disabled = !u.disabled } self.changed(cx); self.unid_clicked(cx) }
            ("cluster" | "cluster-key" | "cluster-take", _) => self.cluster_step(what, text, window, cx),
            ("magic-menu", _) => self.open_magic_menu(gpui::point(px(60.), px(60.)), cx),
            ("tour", _) => { self.start_tour(); cx.notify() }
            ("next", _) => self.tour_next(cx),
            ("flash", _) => if let Some(s) = super::flash::SPOTS.iter().find(|s| **s == text) { self.flash(s, cx) },
            // Held on one row of the list, over another: "sweep=1 4".
            ("sweep", _) => { let at: Vec<usize> = text.split(' ').filter_map(|n| n.parse().ok()).collect(); if let [from, to] = at[..] { self.hold_sweep(from, to); cx.notify() } }
            ("sweep-drop", _) => { self.finish_sweep(cx); cx.notify() }
            ("mods-fold", _) => { self.list_open = !self.list_open; cx.notify() }
            ("hidden", _) => { self.hidden_too = !self.hidden_too; self.changed(cx) }
            ("base", _) => self.price_as_base(cx),
            ("value", _) => self.roll_by_value(cx),
            ("any", _) => self.roll_all(RollPreset::Any, cx),
            ("near", _) => self.roll_all(RollPreset::Near, cx),
            ("wider" | "narrower", _) => self.widen(what == "wider", cx),
            ("top", _) => self.roll_all(RollPreset::Top, cx),
            _ if self.chip_step(what, text, cx) => {}
            // A picture of these words would pass for one of the panel.
            _ if cfg!(test) => panic!("no such step: {step}"),
            _ => self.say(format!("no such step: {step}"), cx),
        }
    }
}
