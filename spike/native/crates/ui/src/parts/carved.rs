//! The app's own carvings: the bar over a group of rows, and the bag slot an icon sits in.
use super::look::*;
use crate::art::{self, Set};
use crate::look::tall;
use gpui::{Div, IntoElement, Pixels, SharedString, Styled as _, canvas, div, prelude::*, px};

/// The bar's picture, to lie under what is said on it. `end`: how much of its width each end takes.
pub fn bar(set: Set, end: f32) -> impl IntoElement {
    canvas(|_, _, _| (), move |b, _, w, _| if let Some(img) = set.get("category") { art::plate(w, &img, b, 24., end) }).absolute().inset_0()
}
/// The bar over a group of rows, with its words. What follows them is a child of it: a count, a fold arrow, a chip.
pub fn group(words: impl Into<SharedString>, set: Set) -> Div {
    div().relative().flex_none().flex().items_center().gap(px(8.)).min_h(tall(26.)).mt(px(6.)).mb(px(4.)).px(px(32.)).label(MD).spaced(0.04).text_color(c(0xe3c48d))
        .child(bar(set, 20.)).child(div().relative().child(words.into()))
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
