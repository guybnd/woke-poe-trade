//! An item by name: its picture, and the game's tooltip on hover.
use woke_ui::places::Placed as _;
use crate::model::Filter;
use crate::price::Rates;
use crate::texts::plain;
use gpui::{AnyElement, AnyView, App, Entity, SharedString, Window, div, prelude::*, px};
use woke_loot::cats::Kind;
use woke_loot::rows::Row;
use woke_panel::item_tip::words_tip;
use crate::look::*;
use woke_ui::parts::item::{self, Is, Named};
use woke_ui::widgets::{item_picture, picture_or_sign};

/// The tooltip of a named item, for `.tooltip(...)` on anything that names one.
/// `frame`: "currency", "unique", "gem" or "normal". `note`: a last line, dim.
pub fn name_tip(filter: &Entity<Filter>, name: impl Into<SharedString>, frame: &'static str, note: Option<String>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let (filter, name) = (filter.clone(), name.into());
    move |w, cx| {
        let (is, kind) = match frame { "unique" => (Is::Unique, Some("UniqueArmour")), "gem" => (Is::Gem, Some("SkillGem")), _ => (Is::Item, None) };
        // A note with its price in it says it once.
        let priced = note.as_ref().is_some_and(|n| FROM.iter().any(|f| n.starts_with(f)));
        if item::is(is, &name) || item::is(Is::Card, &name) {
            let of = Named { note: note.clone().map(Into::into), unpriced: priced, ..Named::new(name.clone()).kind(kind) };
            if let Some(tip) = item::tooltip(&of, w, cx) { return tip }
        }
        let f = filter.read(cx);
        let (poe2, texts) = (f.poe2(), f.texts.clone());
        let mut parts = vec![];
        if let Some(t) = texts.get(&name) {
            parts.push(t.stack.map(|n| (format!("Stack Size: {n}"), DIM)).into_iter().collect());
            parts.push(plain(&t.does).into_iter().map(|l| (l, MAGIC)).collect());
            parts.push(plain(&t.how).into_iter().map(|l| (l, DIM)).collect());
        }
        parts.push(note.iter().map(|n| (n.clone(), FG)).collect());
        words_tip(poe2, frame, name.to_string(), parts)(w, cx)
    }
}
/// The frame a row's item has in game.
pub fn frame_of(r: &Row) -> &'static str {
    match r.cat.kind() { Kind::Uniques => "unique", Kind::Gems => "gem", Kind::Cards | Kind::Maps | Kind::Jewels | Kind::Flasks => "normal", _ => "currency" }
}
/// Where a price in a note comes from: yours, a guess, or the site.
const FROM: [&str; 3] = ["Your price", "A guess", "poe.ninja"];
/// Its price with where that comes from, as the tooltip's last line.
pub fn price_note(f: &Filter, r: &Row) -> Option<String> { price_note_in(&f.rates(), r) }
pub fn price_note_in(rates: &Rates, r: &Row) -> Option<String> {
    if r.kind == "gold" || r.none || r.chaos <= 0. { return None }
    let from = FROM[if r.own { 0 } else if r.est { 1 } else { 2 }];
    Some(format!("{from}: {}", rates.text(r.chaos, Some(&r.name))))
}
pub fn picture(filter: &Filter, name: &str, size: f32) -> AnyElement {
    match filter.icon(name) { Some(i) => item_picture(&i, size), None => div().flex_none().size(px(size)).into_any_element() }
}
/// The same by name or "/images/…", with a small sign until it's in.
pub fn picture_or(filter: &Filter, name: &str, size: f32, sign: char) -> AnyElement {
    if name.starts_with('/') { return picture_or_sign(Some(name), size, sign) }
    picture_or_sign(filter.icon(name).as_deref(), size, sign)
}
/// A section's picture: an item's, a file's or one icon. `sign` stands in for it.
pub fn section_picture(filter: &Filter, icon_: &'static str, size: f32, sign: char) -> AnyElement {
    let mut chars = icon_.chars();
    match (chars.next(), chars.next()) {
        (Some(sign), None) => div().flex_none().w(px(size)).flex().justify_center().text_color(GOLD).child(icon(sign, px(size * 0.75))).into_any_element(),
        _ => picture_or(filter, icon_, size, sign),
    }
}
/// A chip that names an item: picture, name and tooltip.
pub fn chip(id: impl Into<SharedString>, filter: &Entity<Filter>, name: impl Into<SharedString>, frame: &'static str, cx: &App) -> gpui::Stateful<gpui::Div> {
    let name = name.into();
    div().placed(id.into()).flex().flex_none().items_center().gap(px(4.)).h(woke_ui::look::tall(22.)).px(px(6.)).border_1().border_color(CHIP_LINE).bg(CHIP_GROUND).rounded(px(2.)).body(SM).text_color(FG)
        .child(picture(filter.read(cx), &name, 16.)).child(name.clone()).tooltip(name_tip(filter, name, frame, None))
}
