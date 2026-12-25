//! What stands where rows would: nothing yet, nothing found, on its way, and
//! the line over them that says what went wrong.
use super::On;
use super::look::*;
use crate::places::Placed as _;
use crate::widgets::{button, tip};
use gpui::{Animation, AnimationExt as _, AnyElement, App, Div, ElementId, Pixels, Rgba, SharedString, Stateful, Window, div, linear_color_stop, linear_gradient, prelude::*, px, relative};
use std::time::Duration;

/// Nothing here: what goes here and how to fill it, with a button or two that do
/// (WEmpty). `art`: a sign (`sign`) or the picture of an item (`item::art`).
pub fn empty_with(art: Option<AnyElement>, text: impl Into<SharedString>, buttons: Vec<AnyElement>) -> Div {
    div().flex().flex_col().flex_none().items_center().gap(px(8.)).py(px(24.)).px(px(12.)).body(MD).text_color(DIM).text_center().children(art)
        .child(div().max_w(crate::look::wide(260.)).child(text.into())).when(!buttons.is_empty(), |d| d.child(div().flex().gap(px(8.)).children(buttons)))
}
/// The sign over an empty list.
pub fn sign(s: char) -> AnyElement { icon(s, px(18.)).text_color(FAINT).into_any_element() }
/// A search that leaves nothing (WNoMatch). `more`: why some things have no row at all.
pub fn no_match(typed: &str, more: Option<&str>, clear: On<()>) -> Div {
    let text = format!("Nothing matches \"{}\"{}", typed.trim(), more.map_or(String::new(), |m| format!(". {m}")));
    empty_with(Some(sign('\u{f002}')), text, vec![button("clear-search").child("Clear search").on_click(move |_, w, cx| clear((), w, cx)).into_any_element()])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone { Error, Warn, Info }
/// A line over the rows, with one button that fixes it (WBanner). The last good rows stay under it.
pub fn banner(tone: Tone, text: impl Into<SharedString>, buttons: Vec<AnyElement>) -> Div {
    let ink = match tone { Tone::Error => DOWN, Tone::Warn => WARN, Tone::Info => INFO };
    div().flex().flex_none().items_center().gap(px(8.)).px(px(12.)).py(px(6.)).body(SM).text_color(FG).bg(Rgba { a: 0.1, ..ink }).border_b_1().border_color(Rgba { a: 0.3, ..ink })
        .child(icon(if tone == Tone::Info { '\u{f05a}' } else { '\u{f06a}' }, SM).flex_none().text_color(ink)).child(div().flex_1().min_w_0().child(text.into())).children(buttons)
}

/// A grey bar with a light passing through it, `wide` of its row: something is on its way.
pub fn waiting_bar(id: impl Into<ElementId>, high: Pixels, wide: f32) -> Div {
    div().relative().h(high).w(relative(wide)).rounded(px(2.)).overflow_hidden().bg(PANEL_2).child(
        div().absolute().top_0().h_full().w(relative(4.)).flex()
            .children((0..4).map(|i| { let (a, b) = if i % 2 == 0 { (PANEL_2, PANEL_3) } else { (PANEL_3, PANEL_2) }; div().w(relative(0.25)).h_full().bg(linear_gradient(90., linear_color_stop(a, 0.), linear_color_stop(b, 1.))) }))
            .with_animation(id, Animation::new(Duration::from_millis(1400)).repeat().with_max_fps(30.), |d, t| d.left(relative(2. * t - 2.))))
}
/// Grey rows while the first ones are on their way (WSkeleton). Later ones: keep the rows, and `Head::busy`.
pub fn skeleton(id: impl Into<SharedString>, rows: usize) -> Div { skeleton_of(id, rows, true) }
/// `value`: with a short bar at the end, where a figure will be.
pub fn skeleton_of(id: impl Into<SharedString>, rows: usize, value: bool) -> Div {
    const WIDE: [f32; 6] = [0.58, 0.44, 0.51, 0.36, 0.62, 0.47];
    let id: SharedString = id.into();
    let bar = |n: usize, wide: f32| waiting_bar((id.clone(), n), px(10.), wide);
    div().flex().flex_col().flex_none().children((0..rows).map(|i| div().flex().items_center().justify_between().h(crate::look::row_height()).px(px(12.)).border_b_1().border_color(LINE_SOFT)
        .child(bar(i * 2, WIDE[i % WIDE.len()])).when(value, |d| d.child(bar(i * 2 + 1, 0.1 + ((i + 1) * 7 % 9) as f32 / 100.)))))
}

/// A share as it's shown: 0.12 is "+12%", under ten with one decimal (WDelta).
pub fn delta_text(change: Option<f64>) -> String {
    let Some(pct) = change.filter(|c| c.is_finite()).map(|c| c * 100.) else { return "—".into() };
    let by = pct.abs();
    // Never "−0.0%".
    let sign = if pct < 0. && by >= 0.05 { '−' } else { '+' };
    if by >= 10. { format!("{sign}{}%", woke_base::num::half_up(by)) } else { format!("{sign}{by:.1}%") }
}
/// Up in green, down in red, a faint dash for none.
pub fn delta(change: Option<f64>) -> Div {
    let text = delta_text(change);
    div().flex_none().whitespace_nowrap().num(MD).text_color(if text == "—" { FAINT } else if text.starts_with('−') { DOWN } else { UP }).child(text)
}

/// How old the prices at a window's foot are: a light, and "just now" (WAgeDot). `at`: when they were read; `loading`: they are on
/// their way. Green for `age.0` minutes, amber till `age.1`, then faint.
pub fn age_light(at: Option<i64>, loading: bool, age: (i64, i64), source: &str, w: &mut Window, cx: &mut App) -> Stateful<Div> {
    // The words change by the minute.
    w.use_keyed_state("age-minute", cx, |_, cx| cx.spawn(async move |this, cx| loop {
        cx.background_executor().timer(Duration::from_secs(60)).await;
        if this.update(cx, |_, cx| cx.notify()).is_err() { return }
    }));
    let now = woke_base::time::now_ms();
    let at = at.filter(|t| *t > 0);
    let mins = at.map(|t| (now - t).max(0) / 60_000);
    let ink = match mins { _ if loading => GOLD, Some(m) if m < age.0 => UP, Some(m) if m < age.1 => WARN, _ => FAINT };
    let words = if loading { "loading".into() } else { at.map_or("—".into(), |t| woke_base::time::ago(now - t)) };
    let title = match at { _ if loading => format!("Reading prices from {source}"), Some(t) => format!("Prices from {source}, read {}", read_at(t, now)), None => format!("No prices from {source} yet") };
    let light = div().flex_none().size(px(6.)).rounded_full().bg(ink);
    let light = if loading { light.with_animation("age-pulse", Animation::new(Duration::from_millis(1200)).repeat(), |d, t| d.opacity(1. - 0.75 * (1. - (2. * t - 1.).abs()))).into_any_element() } else { light.into_any_element() };
    div().placed("prices-age").flex().flex_none().items_center().gap(px(4.)).num(XS).text_color(if ink == FAINT { FAINT } else { DIM }).whitespace_nowrap().child(light).child(words).tooltip(tip(title))
}
/// "at 09:05", "yesterday at 09:05", "2026-12-22 at 09:05", on this PC's clock.
fn read_at(at: i64, now: i64) -> String {
    let ((h, m), day) = (woke_clock::time_of_day(at), woke_clock::day_start(at));
    let clock = format!("at {h:02}:{m:02}");
    if day == woke_clock::day_start(now) { clock } else if day == woke_clock::day_start(woke_clock::day_start(now) - 1) { format!("yesterday {clock}") } else { format!("{} {clock}", woke_clock::day_key(at)) }
}

/// A small box with a word or a number in it (WChip). `lit`: it's on. `chip_button` is one to click.
pub fn chip(lit: bool) -> Div {
    div().flex().flex_none().items_center().gap(px(4.)).px(px(7.)).py(px(1.)).label(MD).spaced(0.03).line_height(px(16.)).whitespace_nowrap().rounded(px(2.)).border_1()
        .map(|d| if lit { d.border_color(FRAME_HI).text_color(GOLD_HI).bg(CHIP_ON) } else { d.border_color(CHIP_LINE).text_color(DIM).bg(CHIP_GROUND) })
}
pub fn chip_button(id: impl Into<ElementId>, lit: bool) -> Stateful<Div> {
    use super::reach::ByKey as _;
    chip(lit).placed(id).cursor_pointer().reach().hover(|s| s.border_color(FRAME_HI).text_color(GOLD_HI))
}

/// A row to pick, with a second line under it and its buttons at the end (WListItem).
pub fn list_row(id: impl Into<ElementId>, lit: bool, line: impl IntoElement, under: Option<AnyElement>, buttons: Vec<AnyElement>, pick: impl Fn(&mut Window, &mut App) + 'static) -> Stateful<Div> {
    use super::reach::ByKey as _;
    div().placed(id).relative().flex().flex_none().items_center().gap(px(2.)).pr(px(6.)).border_b_1().border_color(LINE_SOFT).cursor_pointer().reach_row().hover(|s| s.bg(ACCENT_SOFT))
        .when(lit, |d| d.bg(ACCENT_SOFT).child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(ACCENT))).on_click(move |_, w, cx| pick(w, cx))
        .child(div().flex().flex_col().flex_1().min_w_0().gap(px(1.)).py(px(6.)).pl(px(12.)).body(MD).text_color(FG).child(div().flex().items_center().gap(px(8.)).min_w_0().child(line)).children(under.map(|u| div().body(SM).text_color(DIM).min_w_0().truncate().child(u))))
        .when(!buttons.is_empty(), |d| d.child(div().flex().flex_none().gap(px(2.)).children(buttons)))
}
#[cfg(test)]
mod tests {
    use super::delta_text;
    #[test]
    fn a_change_as_it_is_read() {
        let of = |c: f64| delta_text(Some(c));
        assert_eq!([of(0.12), of(-0.034), of(0.0999), of(-0.0001), of(12.345), of(-0.105), of(0.)], ["+12%", "−3.4%", "+10.0%", "+0.0%", "+1235%", "−11%", "+0.0%"]);
        assert_eq!([delta_text(None), of(f64::NAN)], ["—", "—"]);
    }
}
