//! What the reads show: a window for each, and an icon with a card for three. They
//! draw a feature's `State` and ask it for changes; of their own they have what is
//! typed and what is open.
mod bar;
mod dock;
mod essence;
mod solver;
mod soul_cores;
mod wickerman;

pub use bar::{Bar, BarEvent, BarPlace};
pub use dock::{EssenceIcon, SolverIcon, WickermanIcon};
pub use essence::EssenceWindow;
pub use solver::SolverWindow;
pub use soul_cores::SoulCoresWindow;
pub use wickerman::WickermanWindow;

use gpui::{Div, ElementId, Pixels, Rgba, SharedString, Stateful, Window, div, prelude::*, px};
use woke_net::prices::units::Rates;
use woke_ui::parts::bits::{keys, text_width};
use woke_ui::parts::look::*;
use woke_ui::parts::price::window_price;
use woke_ui::places::Placed as _;
use woke_ui::widgets::tip;

/// Between a window's edge and what is in it.
const PAD: Pixels = px(12.);

/// A price, or a dash that says there is none.
fn price(id: impl Into<ElementId>, rates: &Rates, chaos: Option<f64>, size: Pixels, none: &'static str) -> Stateful<Div> {
    let d = div().placed(id).flex().flex_none().num(size);
    match chaos {
        Some(c) => d.child(window_price(&rates.price(c), size.into(), false)),
        None => d.text_color(FAINT).child("\u{2014}").tooltip(tip(none)),
    }
}
const NO_PRICE: &str = "No poe.ninja price yet";

/// A small round light.
fn light(ink: Rgba, glows: bool) -> Div { div().flex_none().size(px(8.)).rounded_full().bg(ink).when(glows, |d| d.shadow(vec![shadow(0., 0., 5., 0., ink, false)])) }
/// What went wrong, over all else.
fn trouble(text: &str, sign: bool) -> Div {
    div().flex().flex_none().items_start().gap(px(6.)).px(PAD).pt(px(8.)).body(XS).text_color(WARN).children(sign.then(|| icon('\u{f071}', XS).flex_none().mt(px(2.)))).child(div().flex_1().min_w_0().child(text.to_string()))
}
/// "+ key", where a key would stand: a click goes to where it's set.
fn add_key(id: &'static str, title: &'static str) -> Stateful<Div> {
    div().placed(id).flex_none().px(px(5.)).border_1().border_dashed().border_color(LINE_STRONG).rounded(px(2.)).body(XS).line_height(px(14.)).text_color(DIM).cursor_pointer()
        .hover(|s| s.text_color(GOLD_HI)).child("+ key").tooltip(tip(title))
}

/// A piece of a sentence that wraps between its words.
enum Bit<'a> { Text(&'a str), /** Lit, as today's bold. */ Lit(&'a str), Keys(&'a str) }
fn sentence(bits: Vec<Bit>) -> Div {
    let words = |t: &str, ink: Option<Rgba>| t.split_inclusive(' ').map(|w| div().flex_none().whitespace_nowrap().when_some(ink, |d, c| d.text_color(c)).child(w.to_string())).collect::<Vec<_>>();
    div().flex().flex_wrap().items_center().children(bits.into_iter().flat_map(|b| match b { Bit::Text(t) => words(t, None), Bit::Lit(t) => words(t, Some(GOLD_HI)), Bit::Keys(k) => vec![keys(k).mr(px(3.))] }))
}
/// The game doesn't say so for sure.
fn unsure(d: Div, id: impl Into<ElementId>, is: bool) -> Stateful<Div> { d.placed(id).when(is, |d| d.underline().text_decoration_color(FAINT).tooltip(tip("Not confirmed"))) }
/// How many lines a text takes in so much room.
fn lines(text: &str, width: f32, size: Pixels, w: &Window) -> usize {
    // Most are far shorter than the room: they aren't measured. A word that wraps leaves some of its line.
    let one = |l: &str| if (l.len() as f32) * f32::from(size) * 0.62 < width { 1 } else { ((text_width(l, BODY, size.into(), w) * 1.06 / width.max(40.)).ceil() as usize).max(1) };
    text.split('\n').map(one).sum()
}
fn word(id: impl Into<ElementId>, text: impl Into<SharedString>, title: impl Into<SharedString>) -> Stateful<Div> { div().placed(id).child(text.into()).tooltip(tip(title.into())) }
