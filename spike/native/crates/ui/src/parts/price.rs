//! A price as text, with the coins it's in for its units: "6.9 div", "40 ex", "12 c".
//! A right-click on one offers "Prices in", as every price in today's app does.
use super::look::*;
use super::popup::{Entry, Popups, open_menu};
use super::{On, on};
use crate::art;
use crate::places::Placed as _;
use crate::widgets::{picture, tip};
use gpui::{App, Div, Entity, MouseButton, MouseDownEvent, Pixels, Point, SharedString, Window, div, prelude::*, px};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// The unit the player's prices are in: "ex", "c" or "div", as `coin_file` takes them.
pub trait Units {
    fn now(&self) -> &'static str;
    fn poe2(&self) -> bool;
    /// Saved, and every window shows it.
    fn pick(&self, unit: &'static str, cx: &mut App);
}
thread_local! {
    static UNITS: RefCell<Option<Rc<dyn Units>>> = const { RefCell::new(None) };
    /// Where a price was just right-clicked, for the menu that click opens.
    static ASKED: Cell<Option<Point<Pixels>>> = const { Cell::new(None) };
}
/// From the app, for each game. Until then a price has no menu of its own.
pub fn set_units(units: Option<Rc<dyn Units>>) { UNITS.set(units) }
fn units() -> Option<Rc<dyn Units>> { UNITS.with_borrow(Clone::clone) }
/// Before each press: what the last one was on is over.
pub fn forget() { ASKED.set(None) }
/// The line for a menu opened at `at`, when a price is there.
pub(super) fn offered(at: Point<Pixels>) -> Option<Entry> { ASKED.take().filter(|p| *p == at).and(units()).map(|_| Entry::Units) }
/// For a right-click no row took: "Prices in" alone when it was on a price. False: it wasn't.
pub fn units_menu(at: Point<Pixels>, popups: &Entity<Popups>, cx: &mut App) -> bool {
    let line = offered(at);
    let any = line.is_some();
    open_menu("price-menu", line.into_iter().collect(), at, popups, cx);
    any
}
/// In a menu. It stays open after a pick, with the new one lit.
pub(super) fn units_line(popups: &Entity<Popups>) -> Option<Div> {
    let units = units()?;
    let popups = popups.clone();
    Some(unit_switch(units.now(), units.poe2(), on(move |unit, _: &mut Window, cx: &mut App| { units.pick(unit, cx); popups.update(cx, |_, cx| cx.notify()) })))
}
/// "Prices in", and a button for each unit the game has.
pub fn unit_switch(now: &str, poe2: bool, pick: On<&'static str>) -> Div {
    let line = ca(0x6b5636, 0.8);
    let all = [("ex", "Exalted"), ("c", "Chaos"), ("div", "Divines")];
    let switch = div().flex().mx(px(6.)).mt(px(2.)).mb(px(6.)).border_1().border_color(line).rounded(px(2.)).overflow_hidden()
        .children(all.into_iter().filter(|u| poe2 || u.0 != "ex").enumerate().map(|(i, (unit, word))| {
            let pick = pick.clone();
            div().placed(word).flex_1().flex().items_center().justify_center().gap(px(5.)).py(px(3.)).px(px(8.)).cursor_pointer().text_color(DIM)
                .when(i > 0, |d| d.border_l_1().border_color(line)).hover(|s| s.text_color(FG).bg(ACCENT_SOFT))
                .when(now == unit, |d| d.bg(ACCENT_SOFT).text_color(GOLD_HI).shadow(vec![shadow(0., -2., 0., 0., GOLD, true)]))
                .tooltip(tip(SharedString::from(format!("Show prices in {}, in every window", word.to_lowercase()))))
                .child(picture(coin_file(unit, poe2), 14.)).child(word)
                .on_click(move |_, w, cx| pick(unit, w, cx))
        }).collect::<Vec<_>>());
    div().flex().flex_col()
        .child(div().flex().items_center().gap(px(7.)).px(px(8.)).pt(px(7.)).pb(px(3.)).label(MD).text_color(GOLD)
            .child(icon('\u{f51e}', px(10.)).text_color(FRAME_HI)).child("Prices in"))
        .child(switch)
}

/// The picture of "c", "div" or "ex". PoE 2 has its own of each.
pub fn coin_file(unit: &str, poe2: bool) -> &'static str {
    let (one, two) = match unit {
        "div" => ("divine.png", "poe2/divine.png"),
        "ex" => ("exa.png", "poe2/exa.png"),
        _ => ("chaos.png", "poe2/chaos.png"),
    };
    if poe2 && art::image(two).is_some() { two } else { one }
}

/// Splits "6.9 div" or "281 per c": a unit counts only after a number or "per".
fn split_price(text: &str) -> Vec<(String, Option<&'static str>)> {
    let s: Vec<char> = text.chars().collect();
    let mut out: Vec<(String, Option<&'static str>)> = vec![];
    let (mut from, mut i) = (0, 0);
    let is = |at: usize, word: &str| word.chars().enumerate().all(|(k, ch)| s.get(at + k) == Some(&ch));
    while i < s.len() {
        let starts = i == 0 || !(s[i - 1].is_alphanumeric() || s[i - 1] == '.');
        let end = if !starts {
            None
        } else if is(i, "per") {
            Some(i + 3)
        } else {
            let digits = if s[i] == '-' { i + 1 } else { i };
            s.get(digits).filter(|ch| ch.is_ascii_digit()).map(|_| {
                (digits..s.len()).find(|k| !(s[*k].is_ascii_digit() || matches!(s[*k], ',' | '.'))).unwrap_or(s.len())
            })
        };
        let unit = end.and_then(|end| {
            let at = if s.get(end).is_some_and(|ch| ch.is_whitespace()) { end + 1 } else { end };
            let unit = ["div", "ex", "c"].into_iter().find(|u| is(at, u))?;
            let after = at + unit.len();
            s.get(after).is_none_or(|ch| !(ch.is_alphanumeric() || *ch == '-')).then_some((end, after, unit))
        });
        match unit {
            Some((end, after, unit)) => {
                let per = is(i, "per");
                out.push((s[from..end].iter().collect::<String>() + if per { " " } else { "" }, Some(unit)));
                (from, i) = (after, after);
            }
            None => i = end.unwrap_or(i + 1).max(i + 1),
        }
    }
    if from < s.len() { out.push((s[from..].iter().collect(), None)) }
    out
}

/// How far a coin stands from the number, and how big it is.
type Coins = (f32, f32);
/// By the size of the text, in the price check.
fn beside(size: f32) -> Coins { (size * 0.08, size.max(12.)) }
/// In a window, at any size of the text (WPrice).
const IN_WINDOW: Coins = (3., 16.);
fn coin(unit: &str, (gap, size): Coins, poe2: bool) -> Div {
    div().flex_none().ml(px(gap)).child(picture(coin_file(unit, poe2), size))
}

/// A price on one line, each unit as its coin. `size` is the text's own.
pub fn price_text(text: &str, size: f32, poe2: bool) -> Div { priced(text, size, beside(size), poe2) }
/// The same in a tool's window, with the coins its tables have.
pub fn window_price(text: &str, size: f32, poe2: bool) -> Div { priced(text, size, IN_WINDOW, poe2).digits() }
fn priced(text: &str, size: f32, coins: Coins, poe2: bool) -> Div {
    let parts = split_price(text).into_iter().map(|(t, unit)| {
        div().flex().flex_none().items_center().child(SharedString::from(t)).children(unit.map(|u| coin(u, coins, poe2)))
    });
    div().flex().flex_none().items_center().whitespace_nowrap().text_size(px(size)).children(parts)
        .map(is_price)
}
/// For a price drawn another way: a right-click on it offers "Prices in". The menu itself is the row's to open, or the window's.
pub fn is_price(d: Div) -> Div { d.when(units().is_some(), |d| d.on_mouse_down(MouseButton::Right, |e: &MouseDownEvent, _, _| ASKED.set(Some(e.position)))) }

/// The same for a sentence, which may wrap between words.
pub fn price_lines(text: &str, size: f32, poe2: bool) -> Div {
    let words = split_price(text).into_iter().flat_map(|(t, unit)| {
        let words: Vec<String> = t.split_inclusive(' ').map(String::from).collect();
        let last = words.len().saturating_sub(1);
        words.into_iter().enumerate().map(move |(i, w)| (w, unit.filter(|_| i == last)))
    });
    div().flex().flex_wrap().items_center().text_size(px(size)).children(words.map(|(w, unit)| {
        div().flex().flex_none().items_center().whitespace_nowrap().child(SharedString::from(w)).children(unit.map(|u| coin(u, beside(size), poe2)))
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn of(t: &str) -> Vec<(String, Option<&'static str>)> { split_price(t) }
    #[test]
    fn a_unit_counts_after_a_number() {
        assert_eq!(of("6.9 div"), [("6.9".into(), Some("div"))]);
        assert_eq!(of("-12c"), [("-12".into(), Some("c"))]);
        assert_eq!(of("281 per c"), [("281 per ".into(), Some("c"))]);
        assert_eq!(of("1 div / 12,000"), [("1".into(), Some("div")), (" / 12,000".into(), None)]);
        assert_eq!(of("no price"), [("no price".into(), None)]);
    }
}
