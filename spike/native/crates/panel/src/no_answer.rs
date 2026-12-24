//! The strip over the table while the trade site says nothing: from four
//! seconds that it is slow, from five Try again, at ten that it didn't answer.
use woke_ui::places::Placed as _;
use gpui::{AnyElement, App, ClickEvent, Div, FontWeight, IntoElement, SharedString, Stateful, Window, div, prelude::*, px};
use std::time::Instant;
use woke_net::trade::ask::{NO_ANSWER, Stage, refused_for};
use woke_net::trade::ratelimit::wait_clock;
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::tip;

/// An answer usually takes about a second: this many without one is worth a word.
const SLOW_AFTER: u64 = 4;

/// The trade site hasn't answered since `began`.
#[derive(Clone, Copy)]
pub(crate) struct Slow {
    pub began: Instant,
    /// The rate limit has no place for another request until then: the button counts down to it.
    refused: Option<Instant>,
}
impl Slow {
    pub fn new() -> Slow { Slow { began: Instant::now(), refused: None } }
    /// What a press of Try again came to.
    pub fn pressed(&mut self, sent: Result<(), String>) {
        self.refused = sent.err().map(|e| Instant::now() + refused_for(&e));
    }
    /// Seconds until Try again can be pressed.
    fn wait(&self) -> u64 {
        self.refused.map_or(0, |at| at.saturating_duration_since(Instant::now()).as_secs_f64().ceil() as u64)
    }
    pub fn strip(&self, stage: Stage, press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Option<AnyElement> {
        let secs = self.began.elapsed().as_secs();
        if secs < SLOW_AFTER { return None }
        let wait = self.wait();
        Some(shell("slow-answer", "The search went out and the trade site hasn't answered yet. It usually takes about a second.").child(line('\u{f252}', "Trade site slow to answer")
            .child(div().font_weight(FontWeight::SEMIBOLD).child(wait_clock(secs as f64))).child(div().flex_1())
            .map(|d| match stage {
                Stage::Early => d,
                Stage::AskedAgain => d.child(aside("asked again")),
                Stage::Ready => d.child(small("ask-again")
                    .tooltip(tip("Ask the trade site once more. The first request keeps waiting too, and whichever is answered first shows. Uses one more of your trade requests."))
                    .child("Try again").map(|d| if wait > 0 { d.gap(px(4.)).opacity(0.5).child(wait_clock(wait as f64)) } else { d.on_click(press) })),
            })).into_any_element())
    }
}

/// It never answered. `old`: the listings under it are of an earlier search.
pub(crate) fn silent_strip(old: bool, again: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, browser: impl IntoElement) -> AnyElement {
    shell("no-answer", "The search went out, but the trade site sent nothing back. It can be down or very busy. Woke doesn't try again by itself.")
        .child(line('\u{f253}', NO_ANSWER)
            .when(old, |d| d.child(div().placed("no-answer-old").tooltip(tip("These listings are from your last search of this item.")).child(aside("last search"))))
            .child(div().flex_1()).child(small("try-again").child("Try again").on_click(again)).child(browser)).into_any_element()
}

fn shell(id: &'static str, words: &'static str) -> Stateful<Div> {
    div().placed(id).mb(px(8.)).pl(px(8.)).pr(px(8.)).py(px(4.)).relative().bg(WELL).border_1().border_color(CHIP_LINE).rounded(px(2.)).num(SM).tooltip(tip(words))
        .child(div().absolute().left(px(-1.)).top(px(-1.)).bottom(px(-1.)).w(px(3.)).bg(WARN))
}
fn line(icon_: char, words: impl Into<SharedString>) -> Div {
    div().flex().items_center().gap(px(6.)).whitespace_nowrap().child(div().text_color(WARN).child(icon(icon_, px(10.)))).child(div().label(SM).text_color(WARN).child(words.into()))
}
fn aside(words: &'static str) -> Div { div().text_size(XS).text_color(FAINT).child(words) }
fn small(id: &'static str) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().h(look::tall(19.)).px(px(6.)).border_1().border_color(CHIP_LINE).rounded(px(3.)).label(XS).text_color(DIM).cursor_pointer().hover(|s| s.text_color(FG))
}
