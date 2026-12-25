//! The Legend tab: every section from Small to Tink with its map icon, from
//! your own settings (LootLegend.vue). Rare gear has its own.
use woke_ui::places::Placed as _;
use super::PageCx;
use super::gear_legend;
use crate::always::{in_game, section};
use crate::look::*;
use crate::parts::bits::{game_colour, glyph};
use crate::parts::label::label;
use gpui::{AnyElement, AnyView, App, Context, FontWeight, Window, div, prelude::*, px};
use std::sync::Arc;
use woke_loot::cats::{Cat, Kind};
use woke_loot::currency::STEP_NAMES;
use woke_loot::look::{full, rarity_text};
use woke_loot::weights::{BaseRow, base_rows};
use woke_ui::widgets::tip;

/// None: rare gear.
const TABS: [(Option<Kind>, &str, &str, &str); 12] = [
    (Some(Kind::Currency), "Currency", "Yellow", "Circle"), (Some(Kind::Uniques), "Uniques", "Brown", "Star"), (Some(Kind::Cards), "Cards", "Blue", "Moon"), (Some(Kind::Fragments), "Fragments", "Purple", "UpsideDownHouse"),
    (Some(Kind::Gems), "Gems", "Cyan", "Triangle"), (Some(Kind::Jewels), "Jewels", "Pink", "Diamond"), (Some(Kind::Maps), "Maps", "White", "Square"), (Some(Kind::Special), "Special gear", "White", "Hexagon"), (None, "Rare gear", "Green", "Hexagon"),
    (Some(Kind::League), "League", "Grey", "Pentagon"), (Some(Kind::Flasks), "Flasks", "Pink", "Raindrop"), (Some(Kind::Gold), "Gold", "Yellow", "Cross"),
];

pub fn view(p: &PageCx, _: &mut Window, cx: &mut App) -> AnyView {
    let p = p.clone();
    cx.new(|cx| {
        cx.observe(&p.filter, |_, _, cx| cx.notify()).detach();
        cx.observe(&p.nav, |this: &mut Legend, _, cx| this.asked(cx)).detach();
        let mut out = Legend { p, kind: Some(Kind::Currency), bases: None };
        out.asked(cx);
        out
    }).into()
}
struct Legend { p: PageCx, kind: Option<Kind>, bases: Option<(u64, Arc<Vec<BaseRow>>)> }
impl Legend {
    /// A Loot page's Legend button opens it on that page's class; its tab, on Currency.
    fn asked(&mut self, cx: &mut Context<Self>) {
        if self.p.nav.read(cx).tab != crate::nav::Tab::Legend { self.kind = Some(Kind::Currency); return }
        let kind = self.p.nav.update(cx, |n, _| n.legend.take());
        if let Some(k) = kind.filter(|k| TABS.iter().any(|t| t.0 == Some(*k))) { self.kind = Some(k); cx.notify() }
    }
    fn rares(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        let at = f.stamp().0;
        if self.bases.as_ref().is_none_or(|b| b.0 != at) && let Some(c) = f.ctx() { self.bases = Some((at, Arc::new(base_rows(&c, &f.cfg.presets.weights)))) }
        self.bases.as_ref().map_or_else(|| div().into_any_element(), |b| gear_legend::legend(&self.p, &b.1, cx))
    }
    fn grid(&self, kind: Kind, cx: &mut Context<Self>) -> AnyElement {
        let f = self.p.filter.read(cx);
        let (c, poe2) = (f.currency(), f.poe2());
        let cats: Vec<Cat> = Cat::ALL.iter().copied().filter(|x| x.kind() == kind && in_game(*x, poe2)).collect();
        let note = cats.iter().any(|x| rarity_text(*x, c)).then(|| {
            let one = |t: &'static str, ink: u32| div().font_weight(FontWeight::BOLD).text_color(crate::look::c(ink)).child(t);
            div().flex().body(XS).text_color(DIM).child("Text: each item's own rarity colour, ").child(one("white", 0xc8c8c8)).child(", ").child(one("magic", 0x8888ff)).child(", ").child(one("rare", 0xffff77)).child(", ").child(one("unique", 0xaf6025)).child("; shown here in the usual one.")
        });
        // Columns as wide as their widest label, as a table would. All five
        // steps fit the window: columns give way, and a label leaves out what
        // stands in brackets, which its row's name says.
        let col = || div().flex().flex_col().gap(px(4.));
        let cell = || div().h(px(22.)).flex().items_center().gap(px(3.));
        let names = col().flex_none().child(cell()).children(cats.iter().map(|x| cell().text_color(DIM).whitespace_nowrap().child(section(*x).0)));
        let steps = (1..=5u8).map(|s| col().min_w_0().child(cell().text_color(FAINT).child(STEP_NAMES[s as usize])).children(cats.iter().map(|x| {
            let look = full(s, *x, c, None, None, false);
            let mark = look.icon.clone().flatten();
            cell().child(label(section(*x).0.split(" (").next().unwrap_or_default(), &look, if poe2 { 0.55 } else { 0.6 }, false)).children(mark.map(|m| div().placed((x.as_str(), s as usize)).flex_none().text_color(game_colour(&m.color)).child(glyph(&m.shape)).tooltip(tip(format!("{} {}", m.color, m.shape)))))
        })));
        div().flex().flex_col().gap(px(8.)).children(note).child(div().w_full().flex().gap(px(if poe2 { 6. } else { 10. })).body(XS).child(names).children(steps)).into_any_element()
    }
}
impl Render for Legend {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.kind { Some(k) => self.grid(k, cx), None => self.rares(cx) };
        let tabs = TABS.map(|(kind, name, color, shape)| {
            let lit = kind == self.kind;
            div().placed(name).flex().flex_none().items_center().gap(px(4.)).px(px(8.)).py(px(2.)).border_1().rounded(px(2.)).bg(PANEL_2).body(XS).cursor_pointer().border_color(if lit { ACCENT } else { LINE }).text_color(if lit { ACCENT } else { DIM })
                .child(div().text_color(game_colour(color)).child(glyph(shape))).child(name).on_click(cx.listener(move |this, _, _, cx| { this.kind = kind; cx.notify() }))
        });
        div().placed("legend").size_full().overflow_y_scroll().flex().flex_col().gap(px(8.)).px(px(10.)).py(px(8.)).child(div().flex().flex_none().flex_wrap().gap(px(4.)).children(tabs)).child(body)
    }
}
