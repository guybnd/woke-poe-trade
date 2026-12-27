//! The windows of the run timer and the lab. They only draw what their feature
//! says, and ask it for what you click.
pub mod lab;
pub mod dock;
mod review;
pub mod timer;

use crate::words::{clock, delta};
use gpui::{App, Div, ElementId, Entity, Rgba, SharedString, Stateful, Window, div, prelude::*, px};
use woke_ui::look::{row_height, tall, wide, widened};
use woke_ui::parts::On;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::places::Placed as _;
use woke_ui::widgets::tip;

const PAD: f32 = 12.;
/// Of a difference: hours, with its sign.
const GAP: f32 = 66.;
/// Not known.
const NONE: &str = "—";

/// Calls the window back with what was picked in it.
fn tell<V: 'static, T: 'static>(me: &Entity<V>, f: impl Fn(&mut V, T, &mut gpui::Context<V>) + 'static) -> On<T> {
    let me = me.clone();
    on(move |v, _: &mut Window, cx: &mut App| me.update(cx, |it, cx| { f(it, v, cx); cx.notify() }))
}

/// A line of a list, its cells beside each other.
fn row(id: impl Into<ElementId>) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().gap(px(8.)).min_h(row_height()).px(px(PAD)).border_b_1().border_color(ROW_FADE).body(MD).hover(|s| s.bg(ACCENT_SOFT))
}
/// Where you are now.
fn here(d: Stateful<Div>) -> Stateful<Div> { d.bg(ACCENT_SOFT).shadow(vec![shadow(2., 0., 0., 0., ACCENT, true)]) }
/// The names over a list's cells.
fn head() -> Div { div().flex().flex_none().items_center().gap(px(8.)).min_h(tall(24.)).px(px(PAD)).border_b_1().border_color(LINE_SOFT).label(MD).text_color(GOLD) }
/// The first cell: it has the room the others leave.
fn first() -> Div { div().flex().flex_1().min_w_0().items_center().gap(px(5.)) }
/// A cell of its own width, its words at the right.
fn cell(width: f32) -> Div { div().flex().flex_none().items_center().justify_end().w(wide(width)).whitespace_nowrap() }
fn number(width: f32, words: impl Into<SharedString>) -> Div { cell(width).num(MD).child(words.into()) }
fn time(width: f32, ms: Option<i64>) -> Div { number(width, ms.map_or(NONE.into(), clock)) }
fn tone(ms: Option<i64>) -> Rgba { match ms { None => FAINT, Some(d) if d <= 0 => UP, Some(_) => DOWN } }
/// Ahead or behind.
fn gap(width: f32, ms: Option<i64>, none: &'static str) -> Div { number(width, ms.map_or(none.into(), delta)).text_color(tone(ms)) }
/// "Dec 24", on the player's clock.
fn date(ms: i64) -> String {
    let (_, m, d) = woke_clock::local_date(ms);
    format!("{} {d}", ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][(m - 1).rem_euclid(12) as usize])
}
/// A small tag.
fn tag(id: impl Into<ElementId>, lit: bool) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().gap(px(4.)).h(tall(20.)).px(px(7.)).label(MD).whitespace_nowrap().rounded(px(2.)).border_1()
        .map(|d| if lit { d.border_color(FRAME_HI).text_color(GOLD_HI).bg(CHIP_ON) } else { d.border_color(CHIP_LINE).text_color(DIM).bg(CHIP_GROUND) })
}
/// The same to click.
fn chip(id: impl Into<ElementId>, lit: bool) -> Stateful<Div> { tag(id, lit).cursor_pointer().reach().hover(|s| s.border_color(FRAME_HI).text_color(GOLD_HI)) }
/// Words to click.
fn link(id: impl Into<ElementId>, words: impl Into<SharedString>) -> Stateful<Div> {
    div().placed(id).flex_none().text_color(ACCENT).cursor_pointer().reach().hover(|s| s.underline()).child(words.into())
}
/// "~", and why.
fn rough(id: impl Into<ElementId>, on: bool, why: &'static str) -> Option<Stateful<Div>> { on.then(|| div().placed(id).flex_none().text_color(FAINT).child("~").tooltip(tip(why))) }
/// Nothing to list: a sign and why.
fn nothing(sign: char, words: impl Into<SharedString>) -> Div {
    div().flex().flex_col().flex_none().items_center().gap(px(8.)).px(px(PAD)).py(px(20.)).body(MD).text_color(DIM).text_center()
        .child(icon(sign, px(18.)).text_color(FAINT)).child(div().max_w(px(300.)).child(words.into()))
}
/// One line over what it's about: what is wrong, or to know.
fn banner(ink: Rgba, words: impl Into<SharedString>) -> Div {
    let see = |a: f32| Rgba { a, ..ink };
    div().flex().flex_none().items_center().gap(px(8.)).px(px(PAD)).py(px(6.)).body(SM).bg(see(0.1)).border_b_1().border_color(see(0.3))
        .child(icon('\u{f06a}', SM).text_color(ink)).child(div().flex_1().min_w_0().child(words.into()))
}
