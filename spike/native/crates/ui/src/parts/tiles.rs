//! Numbers with their names over them, always in the same places: a value that
//! isn't there is a dash, so nothing beside it moves.
use super::look::*;
use crate::places::Placed as _;
use crate::widgets::tip;
use gpui::{AnyElement, Div, ElementId, Rgba, SharedString, Stateful, div, prelude::*, px, relative};

pub struct Tile { label: SharedString, value: AnyElement, ink: Rgba, big: bool, /** Its name in the numbers' letters. */ plain: bool, tip: SharedString }
impl Tile {
    /// `value`: words, or a price with its picture.
    pub fn new(label: impl Into<SharedString>, value: impl IntoElement) -> Tile { Tile { label: label.into(), value: value.into_any_element(), ink: FG, big: false, plain: false, tip: SharedString::default() } }
    /// No value yet.
    pub fn none(label: impl Into<SharedString>) -> Tile { Tile::new(label, "\u{2014}").ink(FAINT) }
    pub fn ink(self, ink: Rgba) -> Tile { Tile { ink, ..self } }
    /// Wider and in bigger letters, in a row of `cells`.
    pub fn big(self) -> Tile { Tile { big: true, ..self } }
    /// Its name in the letters of its number, as a summary's are.
    pub fn plain(self) -> Tile { Tile { plain: true, ..self } }
    pub fn tip(self, tip: impl Into<SharedString>) -> Tile { Tile { tip: tip.into(), ..self } }
    fn draw(self, i: usize) -> Stateful<Div> {
        div().placed(("tile", i)).flex().flex_col().min_w_0().overflow_hidden().num(if self.big { LG } else { MD }).line_height(relative(1.4))
            .child(div().truncate().map(|d| if self.plain { d.text_size(XS) } else { d.body(XS) }).text_color(DIM).child(self.label))
            .child(div().truncate().text_color(self.ink).child(self.value))
            .when(!self.tip.is_empty(), |d| d.tooltip(tip(self.tip)))
    }
}
/// A box each, `cols` to a row, all as wide as each other whatever they hold.
pub fn tiles(id: impl Into<ElementId>, cols: u16, all: Vec<Tile>) -> Stateful<Div> {
    div().placed(id).w_full().grid().grid_cols(cols).gap(px(4.))
        .children(all.into_iter().enumerate().map(|(i, t)| t.draw(i).px(px(6.)).pt(px(2.)).pb(px(3.)).border_1().border_color(LINE_SOFT).bg(Rgba { a: 0.03, ..FG })))
}
/// One box in a row of parts.
pub fn cells(id: impl Into<ElementId>, all: Vec<Tile>) -> Stateful<Div> {
    div().placed(id).w_full().flex().gap(px(1.)).bg(LINE_SOFT).border_1().border_color(LINE_SOFT).rounded(px(2.)).overflow_hidden()
        .children(all.into_iter().enumerate().map(|(i, t)| { let grow = if t.big { 1.6 } else { 1. }; t.draw(i).flex_basis(px(0.)).flex_grow(grow).px(px(8.)).py(px(4.)).bg(PANEL_2) }))
}
