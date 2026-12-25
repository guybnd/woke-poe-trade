//! The sales log: what the league brought in, and every trade by its day.
use super::item::{PICTURE, name, picture};
use super::{PAD, Tell, nothing, signed};
use crate::book::Dir;
use crate::feature::{Do, Shown};
use crate::read::price_label;
use crate::sales::{Sale, Totals, days};
use gpui::{AnyElement, Div, Entity, MouseButton, MouseDownEvent, Rgba, SharedString, div, prelude::*, px};
use woke_core::Game;
use woke_base::time::{civil_from_days, days_from_civil, now_ms};
use woke_ui::parts::in_sight::in_sight;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::popup::{Popups, item, open_menu};
use woke_ui::parts::price::coin_file;
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::tip;

/// No more than the newest of them are listed.
const MOST: usize = 200;

/// The day on this PC's calendar, counted from 1970.
fn day_of(at: i64) -> i64 { let (y, m, d) = woke_clock::local_date(at); days_from_civil(y, m, d) }
/// "09:05" on this PC's clock.
pub fn clock(at: i64) -> String { let (h, m) = woke_clock::time_of_day(at); format!("{h:02}:{m:02}") }
/// "Today", "Yesterday", "Tue, Dec 22".
fn name_of(day: i64, today: i64) -> String {
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    // 1970 began on a Thursday.
    const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    if day == today { return "Today".into() }
    if day == today - 1 { return "Yesterday".into() }
    let (_, m, d) = civil_from_days(day);
    format!("{}, {} {d}", DAYS[day.rem_euclid(7) as usize], MONTHS[(m - 1) as usize])
}

fn sum(s: &Shown, chaos: f64) -> String { s.rates.price(chaos) }
fn net(s: &Shown, chaos: f64) -> String { if chaos == 0. { sum(s, 0.) } else { format!("{}{}", if chaos > 0. { "+" } else { "−" }, sum(s, chaos.abs())) } }

/// A figure with its name over it.
fn cell(label: &'static str, big: bool, ink: Rgba, value: String, count: Option<usize>, title: Option<String>) -> AnyElement {
    div().placed(label).flex().flex_col().flex_basis(px(0.)).min_w_0().map(|d| { let mut d = d; d.style().flex_grow = Some(if big { 1.4 } else { 1. }); d }).gap(px(1.)).px(px(6.)).py(px(4.)).bg(PANEL_2)
        .child(div().text_size(XS).text_color(FAINT).truncate().child(label))
        .child(div().flex().flex_1().items_center().gap(px(4.)).num(if big { LG } else { MD }).text_color(ink).whitespace_nowrap().children(word(|| value.clone())).child(value).children(count.map(|n| div().text_size(XS).text_color(FAINT).child(n.to_string()))))
        .when_some(title, |d, t| d.tooltip(tip(t))).into_any_element()
}
fn totals(s: &Shown, now: i64) -> Div {
    let today = day_of(now);
    // Only the day's own are looked at; the league's were added up as the log changed.
    let (all, of_today) = (s.totals, Totals::of(s.sales.iter().take_while(|x| day_of(x.at) >= today)));
    let mut cells = vec![
        cell("Today", true, signed(of_today.net() >= 0.), net(s, of_today.net()), None, None),
        cell("League net", false, signed(all.net() >= 0.), net(s, all.net()), None, None),
        cell("Sold", false, FG, sum(s, all.sold), Some(all.sales), Some(format!("Sold {} in {} trades this league", sum(s, all.sold), all.sales))),
        cell("Spent", false, FG, sum(s, all.spent), Some(all.buys), Some(format!("Spent {} in {} trades this league", sum(s, all.spent), all.buys))),
    ];
    if all.unpriced > 0 { cells.push(cell("Unpriced", false, DIM, all.unpriced.to_string(), None, Some("No poe.ninja price when they happened, so they are left out of the sums".into()))) }
    div().flex_none().px(px(PAD)).py(px(6.)).border_b_1().border_color(LINE).child(div().flex().gap(px(1.)).bg(LINE_SOFT).border_1().border_color(LINE_SOFT).rounded(px(2.)).overflow_hidden().children(cells))
}

fn sale(s: &Shown, x: &Sale, popups: &Entity<Popups>, tell: &Tell) -> AnyElement {
    let (x, game, popups, tell) = (x.clone(), s.game, popups.clone(), tell.clone());
    let tall = f32::from(woke_ui::look::row_height());
    in_sight(tall, move |_, _| {
        let sold = x.dir == Dir::Sell;
        let price = format!("{}{}", if sold { "+" } else { "−" }, price_label(x.price.as_ref(), game));
        let who = if sold { x.who.clone() } else { format!("from {}", x.who) };
        let lines = { let (tell, id) = (tell.clone(), x.id.clone()); move || { let (tell, id) = (tell.clone(), id.clone()); vec![item("Remove from the log", on(move |(), _, _| tell(Do::RemoveSale(id.clone())))).sign('\u{f1f8}').ink(DOWN).into()] } };
        div().placed(SharedString::from(format!("sale-{}", x.id))).flex().flex_none().items_center().gap(px(6.)).h(px(tall)).px(px(PAD)).border_b_1().border_color(LINE_SOFT).hover(|s| s.bg(ACCENT_SOFT))
            .on_mouse_down(MouseButton::Right, { let (popups, lines) = (popups.clone(), lines.clone()); move |e: &MouseDownEvent, _, cx| { cx.stop_propagation(); open_menu("sale-menu", lines(), e.position, &popups, cx) } })
            .child(div().flex_none().w(woke_ui::look::wide(51.)).num(MD).text_color(FAINT).child(clock(x.at)))
            .child(div().flex().flex_1().min_w_0().items_center().gap(px(6.)).child(picture(&x.item, x.qty != 1.).unwrap_or_else(|| div().flex_none().size(px(PICTURE)).into_any_element())).child(name(&x.item, x.qty, x.qty != 1., Some((&popups, Box::new(lines.clone()))))))
            .child(div().min_w_0().max_w(woke_ui::look::wide(112.)).truncate().text_size(XS).text_color(DIM).children(word(|| who.clone())).child(who))
            .child(div().flex_none().num(MD).whitespace_nowrap().text_color(signed(sold)).children(word(|| price.clone())).child(price.clone()))
            .into_any_element()
    }).into_any_element()
}

pub fn page(s: &Shown, popups: &Entity<Popups>, tell: &Tell) -> Vec<AnyElement> {
    let now = now_ms();
    let mut out = vec![totals(s, now).into_any_element()];
    if s.sales.is_empty() {
        // Still being read: rows that are on their way.
        if !s.sales_read { if s.sales_error.is_none() { out.extend((0..4).map(|_| div().flex_none().h(woke_ui::look::row_height()).px(px(PAD)).py(px(8.)).child(div().size_full().rounded(px(2.)).bg(PANEL_2)).into_any_element())) } }
        else { out.push(nothing("no-sales", coin_file("c", s.game == Game::Poe2), "Nothing traded this league yet", "A trade is logged when the trade window completes with a buyer from your offers.").into_any_element()) }
        return out
    }
    let today = day_of(now);
    for d in days(&s.sales, MOST, day_of) {
        out.push(div().placed(SharedString::from(format!("day-{}", d.day))).flex().flex_none().justify_between().gap(px(8.)).px(px(PAD)).pt(px(4.)).pb(px(2.)).label(XS).text_color(DIM).border_b_1().border_color(LINE_SOFT).child(name_of(d.day, today))
            .child(div().num(XS).text_color(signed(d.net >= 0.)).child(net(s, d.net))).when(d.partial, |x| x.tooltip(tip("Net of the trades shown; older trades this day are not listed"))).into_any_element());
        out.extend(s.sales[d.trades].iter().map(|x| sale(s, x, popups, tell)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn days_have_their_names() {
        let today = days_from_civil(2026, 12, 24);
        assert_eq!([0, 1, 2, 9].map(|n| name_of(today - n, today)), ["Today", "Yesterday", "Tue, Dec 22", "Tue, Dec 15"]);
        assert_eq!(name_of(days_from_civil(1969, 12, 31), today), "Wed, Dec 31");
    }
}
