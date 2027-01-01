//! The bar under the item of the tooltip look: every mod's tick, and how close the rolls have to be.
use super::Panel;
use super::list::{ANY, MINE, SMART, TOP};
use super::magic_menu::{BASE_ITEM, Scope};
use super::motion::{Spot, spotted};
use super::numbers::Num;
use gpui::{AnyElement, Context, Window, div, prelude::*, px};
use woke_price::actions::{AllState, rolls::RollPreset};
use super::tooltip::Marked as _;
use woke_ui::theme::*;
use woke_ui::widgets::tip;

pub(crate) const BAR: f32 = 26.;

pub(crate) fn part(id: impl Into<gpui::ElementId>, on: bool) -> gpui::Stateful<gpui::Div> {
    div().marked(id).flex().flex_none().items_center().h_full().px(px(8.)).cursor_pointer().border_l_1().border_color(CHIP_LINE)
        .map(|d| if on { d.bg(ACCENT).text_color(c(0x1a1209)) } else { d.hover(|s| s.text_color(GOLD_HI).bg(CHIP_ON)) })
}

/// One of a few of which one is picked: the light under that is the bar's own, and glides.
fn pick(id: impl Into<gpui::ElementId>, on: bool, at: &Spot) -> gpui::Stateful<gpui::Div> {
    div().marked(id).relative().flex().flex_none().items_center().h_full().px(px(8.)).cursor_pointer().border_l_1().border_color(CHIP_LINE)
        .map(|d| if on { d.child(spotted(at)).text_color(c(0x1a1209)) } else { d.hover(|s| s.text_color(GOLD_HI).bg(CHIP_ON)) })
}

impl Panel {
    pub(crate) fn tooltip_bar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let map = self.map_counted().or_else(|| self.tablet_counted());
        let all = match map { Some((0, _)) => AllState::None, Some((n, of)) if n == of => AllState::All, Some(_) => AllState::Mixed, None => self.facts.all.unwrap_or(AllState::None) };
        let none = all == AllState::None;
        let glyph = match all { AllState::Mixed => icon('\u{f146}', px(10.)), _ => tick_box(!none, px(10.)) };
        // The buttons beside it need the room.
        let said = map.map_or_else(|| self.counted().replace(" of ", "/").replace(" mods", "").replace(" mod", ""), |(n, of)| format!("{n}/{of}"));
        let room = self.tip_wide() - super::frame::text_width(&said, px(13.), window) - super::frame::text_width("+ Add a mod", px(13.), window) - super::frame::text_width("Reset", px(13.), window) - 66.;
        let gem = self.gem_parts(cx);
        let is_gem = gem.is_some();
        let mut lights = vec![];
        let right = match self.farm_parts(room, window, cx).or(gem) {
            Some(parts) => parts,
            None => {
                let ([base, rolls], motion): ([Spot; 2], _) = (Default::default(), self.tooltip.motion.clone());
                let parts = self.base_parts(&base, cx).into_iter().chain(self.roll_parts(&rolls, cx)).collect();
                for (id, at) in [("base-light", base), ("rolls-light", rolls)] { lights.push(motion.light(id, Some(at), false, |b, w| w.paint_quad(gpui::fill(b, ACCENT)))) }
                parts
            }
        };
        let count = woke_ui::parts::roll::roll("tip-count", said.clone(), 14., |t: &String| div().child(t.clone()).into_any_element(), window, cx);
        div().marked("tip-bar").relative().w(px(self.tip_wide())).h(px(BAR)).flex().items_center().bg(CHIP_GROUND).border_y_1().border_color(CHIP_LINE).label(px(13.)).text_color(DIM).whitespace_nowrap().children(lights)
            .children((said != "No" && !is_gem).then(|| div().flex().h_full()
                .child(div().marked("all").flex().items_center().gap(px(5.)).h_full().px(px(10.)).cursor_pointer().hover(|s| s.text_color(GOLD_HI)).text_color(if none { DIM } else { FG })
                    .child(glyph).child(count).tooltip(tip(if none { "Select the mods again" } else { "Deselect every mod" }))
                    .on_click(cx.listener(|this, _, _, cx| this.tick_box(cx))))
                .children(self.starts_ticked().then(|| {
                    let arrow = div().marked("ticks").flex().items_center().h_full().px(px(7.)).border_x_1().border_color(CHIP_LINE).cursor_pointer().text_color(GOLD).hover(|s| s.text_color(GOLD_HI).bg(CHIP_ON)).child(icon('\u{f0d7}', px(10.))).tooltip(tip("Which mods to select"));
                    self.opens(super::tooltip::Pop::Ticks, arrow, cx)
                }))))
            // Shorter beside the arrow: with Reset there is no room for more.
            .children(self.can_add().then(|| self.opens(super::tooltip::Pop::Add, div().marked("tip-add-button").flex().items_center().h_full().px(px(6.)).cursor_pointer().text_color(GOLD).hover(|s| s.text_color(GOLD_HI)).map(|d| if self.starts_ticked() { d.child("+ Add").tooltip(tip("Add a mod")) } else { d.child("+ Add a mod") }), cx)))
            .children(self.is_changed().then(|| self.tooltip.motion.came("reset comes", woke_ui::parts::moves::popover_comes, div().marked("tip-reset").flex().items_center().h_full().px(px(6.)).cursor_pointer().hover(|s| s.text_color(GOLD_HI)).child("Reset")
                .tooltip(tip("As it opened")).on_click(cx.listener(|this, _, _, cx| this.reset_changes(cx))))))
            .child(div().flex_1())
            .children(right).into_any_element()
    }
    /// What the item's lines don't say: its dust, what it could be recombined to, foil, split.
    pub(crate) fn tooltip_extras(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if let Some(chip) = &self.filter_chip { chip.update(cx, |c, _| c.within = self.frame.reach()) }
        let shown = [Num::Quality, Num::MapTier, Num::ItemLevel, Num::RequiredLevel, Num::Links, Num::Sockets];
        let gem = self.gem_tip().is_some();
        let nums: Vec<AnyElement> = Num::CHIPS.into_iter().filter(|n| !shown.contains(n) && !(gem && *n == Num::GemLevel)).chain(Num::COLOURS).filter_map(|n| self.num_chip(n, false, window, cx)).collect();
        let quality = (!self.known_by_name() && !self.adds_quality() && !self.item.raw_text.contains("\nQuality")).then(|| self.num_chip(Num::Quality, false, window, cx)).flatten();
        let mut out: Vec<AnyElement> = self.search_tabs(cx).into_iter().chain(self.map_extras(cx)).chain(self.odd_switches(false, cx)).chain(self.header_facts(cx)).chain(nums).chain(quality).collect();
        out.extend(self.filter_chip.clone().map(|c| c.into_any_element()));
        if out.is_empty() { return None }
        Some(div().marked("tip-extras").flex().flex_wrap().items_center().gap(px(4.)).px(px(12.)).pt(px(6.)).children(out).into_any_element())
    }
    /// By its mods, or as a base to craft on.
    fn base_parts(&self, at: &Spot, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if !self.can_price_as_base() && !self.has_base_search() { return vec![] }
        let base = self.facts.base || self.scope() == Scope::Base;
        [("Mods", false, "By its mods"), ("Base", true, "As a base to craft on: base, item level, influence, quality over 20")].into_iter().map(|(word, to, help)| pick(word, base == to, at).child(word).tooltip(tip(help))
            .on_click(cx.listener(move |this, _, _, cx| this.price_by(to, cx))).into_any_element()).collect()
    }
    pub(crate) fn price_by(&mut self, base: bool, cx: &mut Context<Self>) {
        if base == (self.facts.base || self.scope() == Scope::Base) { return }
        if self.scope() == Scope::Base { return self.step_scope(cx) }
        if self.can_price_as_base() { self.price_as_base(cx) } else if self.has_base_search() { self.switch_preset(BASE_ITEM, cx) }
    }
    fn roll_parts(&self, at: &Spot, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let now = self.roll_now();
        self.roll_words().into_iter().map(|word| { let part = pick(gpui::SharedString::from(format!("all-{word}")), now == Some(word), at); if word == MINE { self.widens(part, cx) } else { part }.child(word).tooltip(tip(self.roll_help(word)))
            .on_click(cx.listener(move |this, _, _, cx| match word {
                ANY => this.roll_all(RollPreset::Any, cx), MINE => this.roll_all(RollPreset::Near, cx), TOP => this.roll_all(RollPreset::Top, cx),
                SMART => this.roll_by_value(cx), _ => {}
            })).into_any_element() }).collect()
    }
}
