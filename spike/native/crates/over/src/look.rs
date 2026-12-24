//! What every mark is drawn with: today's panel, prices with their coin.
use gpui::{Bounds, Canvas, Div, Pixels, Rgba, canvas, div, point, prelude::*, px, size};
use std::cell::RefCell;
use std::rc::Rc;
use woke_net::prices::units::{Rates, group_amount};
use woke_ui::theme::*;
use woke_ui::widgets::picture;

/// theme.css --w-corrupt.
pub const CORRUPT: Rgba = c(0xc58bd6);
/// theme.css --w-panel: a little of the game shows through.
pub const PANEL: Rgba = ca(0x0a0806, 0.96);
/// How tall a line of text is, as a share of its size.
pub const LINE_HEIGHT: f32 = 1.5;

pub fn faded(c: Rgba, a: f32) -> Rgba { Rgba { a: c.a * a, ..c } }

pub fn panel() -> Div {
    div().bg(PANEL).border_1().border_color(LINE_STRONG).rounded(px(2.)).shadow(vec![shadow(0., 10., 30., 0., ca(0, 0.55), false)])
        .body(MD).line_height(MD * LINE_HEIGHT).text_color(FG).whitespace_nowrap()
}

pub fn coin(unit: &str, poe2: bool) -> &'static str {
    match (unit, poe2) {
        ("div", false) => "divine.png",
        ("div", true) => "poe2/divine.png",
        ("ex", false) => "exa.png",
        ("ex", true) => "poe2/exa.png",
        (_, false) => "chaos.png",
        (_, true) => "poe2/chaos.png",
    }
}
/// A price as today's WPrice: the number, then its coin.
pub fn price(rates: &Rates, chaos: Option<f64>, size: Pixels, poe2: bool) -> Div {
    let row = div().flex().flex_none().items_center().gap(px(3.)).num(size);
    let Some(chaos) = chaos else { return row.child(div().text_color(FAINT).child("—")) };
    let text = rates.price(chaos);
    let (n, unit) = text.rsplit_once(' ').unwrap_or((&text, "c"));
    row.child(group_amount(n)).child(picture(coin(unit, poe2), 16.))
}
/// A gain or loss with a small coin in the text.
pub fn signed(rates: &Rates, n: f64, size: Pixels, poe2: bool) -> Div {
    let text = woke_net::prices::gems::signed(n, |v| rates.price(v));
    let (n, unit) = text.rsplit_once(' ').unwrap_or((&text, "c"));
    div().flex().flex_none().items_center().gap(px(1.)).num(size).child(n.to_owned()).child(picture(coin(unit, poe2), 12.))
}
/// Fontin's small caps have no bold: Chromium thickens the plain letters, here they're drawn twice.
pub fn heavy(text: &'static str) -> Div {
    div().relative().label(MD).child(text).child(div().absolute().top_0().left(px(0.45)).child(text))
}

/// Where the marks are drawn this time, with their shadows.
#[derive(Clone, Default)]
pub struct Places(pub Rc<RefCell<Vec<Bounds<Pixels>>>>);
/// What a panel's shadow darkens around it: sides and top, foot.
const SHADOW: (f32, f32) = (30., 40.);
impl Places {
    /// Goes in a mark as its child: notes where that ends up.
    pub fn note(&self) -> Canvas<()> { self.note_with(SHADOW.0, SHADOW.1) }
    pub fn note_with(&self, side: f32, foot: f32) -> Canvas<()> {
        let to = self.0.clone();
        canvas(move |b, _, _| to.borrow_mut().push(Bounds { origin: b.origin - point(px(side), px(side)), size: b.size + size(px(2. * side), px(side + foot)) }), |_, _, _, _| {}).absolute().top_0().left_0().size_full()
    }
}
