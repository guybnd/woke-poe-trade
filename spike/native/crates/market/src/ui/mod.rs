//! The windows of Market and the small price tools, as they were in today's
//! app. Each shows its feature's `Shown` and asks for a `Do`; no numbers are
//! made here.
mod decks;
mod dust;
mod flips;
mod map_view;
mod market;
mod shelf;

pub use decks::{DecksIcon, DecksWindow};
pub use dust::DustWindow;
pub use flips::{FlipsIcon, FlipsWindow};
pub use market::{MarketIcon, MarketWindow};
use gpui::{AnyElement, App, Div, Rgba, SharedString, Stateful, div, prelude::*, px};
use woke_net::prices::units::Rates;
use woke_ui::parts::look::*;
use woke_ui::parts::price::window_price;
use woke_ui::parts::states::chip;
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::{picture, tip};

/// The room at a row's ends.
const PAD: f32 = 12.;
const THIN: &str = "Thin market: few poe.ninja days this week";
const NO_PRICE: &str = "No poe.ninja price yet";

/// A price in the player's unit, "!" after it where few sell (WPrice).
fn price(id: impl Into<gpui::ElementId>, chaos: Option<f64>, thin: bool, rates: &Rates, poe2: bool) -> Stateful<Div> {
    price_as(id, chaos.map(|c| rates.price(c)), thin.then(|| THIN.into()), poe2)
}
/// The same, written already. `thin`: what the "!" says.
fn price_as(id: impl Into<gpui::ElementId>, text: Option<String>, thin: Option<String>, poe2: bool) -> Stateful<Div> {
    let d = div().placed(id).flex().flex_none().items_center();
    let Some(t) = text else { return d.text_color(FAINT).children(word(|| "—")).child("—").tooltip(tip(NO_PRICE)) };
    d.children(word(|| t.clone())).child(window_price(&grouped(&t), f32::from(MD), poe2)).when_some(thin, |d, says| d.child(div().ml(px(2.)).num(SM).bold().text_color(WARN).child("!")).tooltip(tip(says)))
}
/// "12,500 c": its thousands apart, as every price reads.
fn grouped(price: &str) -> String { price.split_once(' ').filter(|p| !p.1.contains(' ')).map_or_else(|| price.into(), |(n, unit)| format!("{} {unit}", woke_net::prices::units::group_amount(n))) }
/// How many are in the list, in the title bar.
fn count(n: usize, title: String) -> AnyElement {
    let gold = div().flex().items_center().justify_center().min_w(woke_ui::look::tall(16.)).h(woke_ui::look::tall(16.)).px(px(4.)).rounded(px(8.)).num(XS).bold().whitespace_nowrap().text_color(c(0x17130c)).bg(GOLD).border_1().border_color(c(0)).shadow(vec![shadow(0., 0., 0., 1., FRAME_HI, false)]);
    // Room for its rim, which is drawn outside it.
    div().placed("count").p(px(1.)).child(gold.child(woke_net::js::locale(n as f64))).tooltip(tip(title)).into_any_element()
}
/// A small picture that says what a number is of.
fn sign(id: &'static str, file: &'static str, size: f32, title: &'static str) -> Stateful<Div> { div().placed(id).flex_none().child(picture(file, size)).tooltip(tip(title)) }
/// Two lines of a row: its name, and a small one under it.
fn named(name: impl IntoElement, under: Option<AnyElement>) -> Div {
    div().flex().flex_col().min_w_0().line_height(gpui::relative(1.25)).child(name).children(under.map(|u| div().body(XS).text_color(FAINT).truncate().child(u)))
}
/// Its name in one line, cut where there's no more room.
fn line(text: impl Into<SharedString>, ink: Rgba) -> Div { let text = text.into(); div().truncate().body(MD).text_color(ink).children(word(|| text.clone())).child(text) }
fn gain(n: f64) -> Rgba { if n > 0. { UP } else { DOWN } }
