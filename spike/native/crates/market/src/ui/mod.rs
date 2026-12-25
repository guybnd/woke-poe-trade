//! The windows of Market and the small price tools, as they were in today's
//! app. Each shows its feature's `Shown` and asks for a `Do`; no numbers are
//! made here.
mod decks;
mod dust;
mod flips;

pub use decks::{DecksIcon, DecksWindow};
pub use dust::DustWindow;
pub use flips::{FlipsIcon, FlipsWindow};
use gpui::{AnyElement, App, Div, Rgba, SharedString, Stateful, div, prelude::*, px};
use woke_net::prices::units::Rates;
use woke_ui::parts::look::*;
use woke_ui::parts::price::price_text;
use woke_ui::parts::states::chip;
use woke_ui::places::Placed as _;
use woke_ui::widgets::{picture, tip};

/// The room at a row's ends.
const PAD: f32 = 12.;
const THIN: &str = "Thin market: few poe.ninja days this week";
const NO_PRICE: &str = "No poe.ninja price yet";

/// A price in the player's unit, "!" after it where few sell (WPrice).
fn price(id: impl Into<gpui::ElementId>, chaos: Option<f64>, thin: bool, rates: &Rates, poe2: bool) -> Stateful<Div> {
    let d = div().placed(id).flex().flex_none().items_center();
    let Some(c) = chaos else { return d.text_color(FAINT).child("—").tooltip(tip(NO_PRICE)) };
    d.child(price_text(&rates.price(c), f32::from(MD), poe2)).when(thin, |d| d.child(div().ml(px(2.)).num(SM).bold().text_color(WARN).child("!")).tooltip(tip(THIN)))
}
/// How many are in the list, in the title bar.
fn count(n: usize, title: String) -> AnyElement { div().placed("count").child(chip(false).num(XS).child(woke_net::js::locale(n as f64))).tooltip(tip(title)).into_any_element() }
/// A small picture that says what a number is of.
fn sign(id: &'static str, file: &'static str, size: f32, title: &'static str) -> Stateful<Div> { div().placed(id).flex_none().child(picture(file, size)).tooltip(tip(title)) }
/// Two lines of a row: its name, and a small one under it.
fn named(name: impl IntoElement, under: Option<AnyElement>) -> Div {
    div().flex().flex_col().min_w_0().line_height(gpui::relative(1.25)).child(name).children(under.map(|u| div().num(XS).text_color(FAINT).truncate().child(u)))
}
/// Its name in one line, cut where there's no more room.
fn line(text: impl Into<SharedString>, ink: Rgba) -> Div { div().truncate().text_color(ink).child(text.into()) }
fn gain(n: f64) -> Rgba { if n > 0. { UP } else { DOWN } }
/// The tool's window, for its icon to open.
fn window_of(w: &woke_dock::play::World, kind: &str) -> Option<i64> { w.settings.borrow().widget(kind)["wmId"].as_i64() }
