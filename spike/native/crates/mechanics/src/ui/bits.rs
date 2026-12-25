//! Small things the window and the icon's card draw alike.
use crate::rows::{Price, Row};
use crate::table::Mechanic;
use gpui::{AnyElement, Div, ElementId, Pixels, Stateful, canvas, div, prelude::*, px};
use woke_dock::glyph;
use woke_net::prices::units::Rates;
use woke_ui::art::{self, Set};
use woke_ui::look::tall;
use woke_ui::parts::item::{self, Is, Named};
use woke_ui::parts::look::*;
use woke_ui::parts::price::price_text;
use woke_ui::places::Placed as _;
use woke_ui::widgets::{item_picture, tip};

/// Between a column's edge and what is in it.
pub const PAD: Pixels = px(12.);
/// The coins that stand for an item with no picture.
const COINS: char = '\u{f51e}';

/// Prices as the player wants them.
#[derive(Clone, Copy)]
pub struct Money { pub rates: Rates, pub poe2: bool }
impl Money {
    fn text(self, id: impl Into<ElementId>, words: String) -> Stateful<Div> { div().placed(id).flex().flex_none().justify_end().num(MD).child(price_text(&words, MD.into(), self.poe2)) }
    pub fn show(self, id: impl Into<ElementId>, chaos: f64) -> Stateful<Div> { self.text(id, self.rates.price(chaos)) }
    /// One that trades by the stack: "1 div / 12,000".
    pub fn each(self, id: impl Into<ElementId>, chaos: f64) -> Stateful<Div> { self.text(id, self.rates.unit_price(chaos)) }
}

/// The carved bar over a group of rows.
pub fn group(words: impl IntoElement, set: Set) -> Div {
    div().relative().flex_none().flex().items_center().gap(px(5.)).min_h(tall(26.)).mt(px(6.)).mb(px(4.)).px(px(28.)).label(MD).text_color(c(0xe3c48d))
        .child(canvas(|_, _, _| (), move |b, _, w, _| if let Some(img) = set.get("category") { art::plate(w, &img, b, 24., 20.) }).absolute().inset_0())
        .child(div().relative().min_w_0().truncate().child(words))
}
/// How many there are, in a heading.
pub fn count(n: usize) -> Div { div().relative().flex_none().num(SM).text_color(FAINT).child(n.to_string()) }
pub fn row() -> Div { div().relative().flex().flex_none().items_center().gap(px(8.)).min_h(woke_ui::look::row_height()).px(PAD).border_b_1().border_color(ROW_FADE).body(MD) }
pub fn faint(words: impl Into<gpui::SharedString>) -> Div { div().flex_none().px(PAD).pt(px(2.)).pb(px(6.)).body(XS).text_color(FAINT).child(words.into()) }

pub fn named(p: &Price) -> Named { Named::new(p.name.to_string()).kind(Some(p.kind.to_string())).variant((!p.variant.is_empty()).then(|| p.variant.to_string())) }
/// A row's picture. The low levels of a Flux have none of their own: they borrow level 20's.
pub fn picture(p: &Price, size: f32) -> AnyElement {
    let of = named(p);
    let level = p.name.strip_suffix(')').and_then(|n| n.rsplit_once(" (Level ")).filter(|(_, n)| n.parse::<u32>().is_ok());
    match level { Some((flux, _)) if item::picture(&of).is_none() => item::art(&Named::new(format!("{flux} (Level 20)")).kind(of.kind), size, COINS), _ => item::art(&of, size, COINS) }
}
/// What stands for a mechanic: the first of its items this game has a picture of, or one of the app's own.
pub fn art_of(m: &Mechanic) -> Option<String> {
    m.items.iter().filter(|n| item::is(Is::Item, n)).find_map(|n| item::picture(&Named::new(n.clone()))).or_else(|| m.icon.clone())
}
pub fn sign_of(m: &Mechanic) -> char { glyph(m.sign.rsplit(' ').next().unwrap_or_default()) }
/// A kind's picture: the app's own, or an item's.
pub fn kind_picture(k: &crate::table::Kind, size: f32) -> Option<AnyElement> {
    k.icon.as_ref().map(|i| item_picture(i, size)).or_else(|| k.item.as_ref().map(|i| item::art(&Named::new(i.clone()), size, COINS)))
}
/// Its price, with a "!" when one listing can set it.
pub fn price(r: &Row, each: bool, money: Money) -> Div {
    let words = if each { money.each("price", r.chaos) } else { money.show("price", r.chaos) };
    div().flex().flex_none().items_center().justify_end().gap(px(3.)).min_w(px(68.)).child(words)
        .children(r.of.thin(money.poe2).map(|t| div().placed("thin").flex_none().num(MD).bold().text_color(WARN).child("!").tooltip(tip(t.text()))))
}
