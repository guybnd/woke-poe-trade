//! The app's own carvings: the bar over a group of rows, and the bag slot an icon sits in.
use super::look::*;
use crate::art::{self, Set};
use crate::look::tall;
use gpui::{Div, IntoElement, Pixels, SharedString, Styled as _, canvas, div, linear_color_stop, linear_gradient, prelude::*, px};

/// The bar's picture, to lie under what is said on it. `end`: how much of its width each end takes.
pub fn bar(set: Set, end: f32) -> impl IntoElement {
    canvas(|_, _, _| (), move |b, _, w, _| if let Some(img) = set.get("category") { art::plate(w, &img, b, 24., end) }).absolute().inset_0()
}
/// The bar over a group of rows, with its words. What follows them is a child of it: a count, a fold arrow, a chip.
pub fn group(words: impl Into<SharedString>, set: Set) -> Div { plate(set).child(said(words)) }
/// The same over what folds: the arrow before its words points right when it's folded, down when it's open.
pub fn group_fold(words: impl Into<SharedString>, set: Set, open: bool) -> Div {
    plate(set).gap(px(6.)).child(div().relative().flex_none().text_color(DIM).child(icon(if open { '\u{f078}' } else { '\u{f054}' }, MD * 0.7))).child(said(words))
}
fn said(words: impl Into<SharedString>) -> Div { div().relative().min_w_0().truncate().child(words.into()) }
fn plate(set: Set) -> Div {
    div().relative().flex_none().flex().items_center().gap(px(8.)).min_h(tall(26.)).mt(px(6.)).mb(px(4.)).px(px(32.)).label(MD).spaced(0.04).text_color(c(0xe3c48d))
        .child(bar(set, 20.))
}
/// The same for a head within a part of a window: as wide as its place, words close to its ends. Let it `flex_shrink` where its words can be long.
pub fn head(words: impl Into<SharedString>) -> Div { group(words, crate::look::worn()).px(px(20.)) }

/// The bronze bar between a list and its page, 12 wide, with the shade it throws on both.
pub fn rule_down(set: Set) -> Div {
    let shade = |from: f32| div().absolute().top_0().bottom_0().w(px(8.)).bg(linear_gradient(from, linear_color_stop(ca(0, 0.45), 0.), linear_color_stop(ca(0, 0.), 1.)));
    div().relative().flex_none().w(px(12.)).child(shade(270.).left(px(-8.))).child(shade(90.).right(px(-8.)))
        .child(canvas(|_, _, _| (), move |b, _, w, _| art::rule(w, set, b, true)).size_full())
}
/// The same under a heading, 8 high.
pub fn rule_across(set: Set) -> Div {
    div().flex_none().h(px(8.)).w_full().shadow(vec![shadow(0., 4., 6., -4., ca(0, 0.55), false)]).child(canvas(|_, _, _| (), move |b, _, w, _| art::rule(w, set, b, false)).size_full())
}
/// The copper arrow before the open entry of a list, `left` from its row's edge.
pub fn marker(set: Set, left: f32) -> impl IntoElement {
    canvas(|_, _, _| (), move |b, _, w, _| if let Some(img) = set.get("marker") {
        let (s, room) = (img.size(0), (18f32, 13f32));
        let (iw, ih) = (s.width.0 as f32, s.height.0 as f32);
        let k = (room.0 / iw).min(room.1 / ih);
        let (x, y) = (f32::from(b.left()) + left + (room.0 - iw * k) / 2., f32::from(b.center().y) - ih * k / 2.);
        art::whole(w, &img, art::rect(x, y, iw * k, ih * k));
    }).absolute().inset_0()
}

pub const SLOT_LINE: gpui::Rgba = ca(0xa8884f, 0.6);
/// A slot's picture, to fill its box.
pub fn slot_art(lit: bool, set: Set) -> Div {
    div().absolute().inset_0().opacity(if lit { 0.75 } else { 0.5 })
        .child(canvas(|_, _, _| (), move |b, _, w, _| if let Some(img) = set.get("slot") { art::whole(w, &img, b) }).size_full())
}
/// The game's own bag slot, smoked; copper light in one that's lit. The icon is a child of it, `relative()`.
pub fn slot(size: impl Into<Pixels>, lit: bool, set: Set) -> Div {
    let size = size.into();
    let mut edge = vec![shadow(0., 0., 0., 1., ca(0, 0.7), false), shadow(0., 0., 0., 1., if lit { c(0xa8834c) } else { SLOT_LINE }, true)];
    if lit { edge.push(shadow(0., 0., f32::from(size) * 12. / 34., 0., ca(0xd6a050, 0.45), true)) }
    div().relative().flex_none().size(size).flex().items_center().justify_center()
        .bg(ca(0x18110a, 0.45)).shadow(edge).text_color(if lit { c(0xfff3d6) } else { c(0xa38d6d) }).child(slot_art(lit, set))
}
