//! The bar over the game while you're in a map (see [`crate::glance`]).
use super::history::mechanic;
use super::night_card::earned;
use super::words::{self, Money, clock};
use crate::feature::State;
use crate::glance::{self, Field, Here};
use crate::rates::{MIN_NIGHT, RateTime, per_hour};
use gpui::{AnyElement, Div, IntoElement, Rgba, div, prelude::*, px, relative};
use woke_dock::play::Ink;
use woke_play::stretch::QUIET;
use woke_ui::parts::look::*;
use woke_ui::parts::price::window_price;
use woke_ui::places::word;
use woke_ui::signs::glyph;
use woke_ui::theme::{WARN, icon};

fn group() -> Div { div().flex().items_center().gap(px(8.)) }
fn dim(t: impl Into<gpui::SharedString>) -> Div { div().text_color(DIM).child(t.into()) }
/// Whole minutes: it never runs ahead of the clock.
fn hours(ms: i64) -> String { words::duration((ms.max(0) / 60_000 * 60_000) as f64) }

fn time(h: &Here, now: i64) -> Div {
    let ms = h.ms(now) as f64;
    let slow = h.usual.is_some_and(|u| ms > u);
    let tone = if slow { WARN } else { ACCENT };
    let text = clock(ms);
    div().relative().flex().items_center().gap(px(4.)).when(slow, |d| d.text_color(WARN)).child(icon(glyph("fa-clock"), px(10.)).text_color(if slow { WARN } else { DIM })).children(word(|| text.clone())).child(text)
        // It fills up to your usual time.
        .children(h.usual.filter(|u| *u > 0.).map(|u| div().absolute().left_0().right_0().bottom(px(-1.)).h(px(2.)).bg(LINE).child(div().h_full().w(relative((ms / u).clamp(0., 1.) as f32)).bg(tone))))
}
fn map(s: &State, h: &Here, now: i64) -> Vec<Div> {
    let g = &s.desk.glance;
    let mut out = vec![];
    if g.has(Field::Map) { out.push(group().child(div().text_color(ACCENT).children(word(|| h.run.name.clone())).child(h.run.name.clone())).child(dim(s.desk.rules.tier_text(h.run.area_level.max(0) as u32, &h.run.name)))) }
    let died = (g.has(Field::Deaths) && h.run.deaths > 0).then(|| div().flex().items_center().gap(px(4.)).text_color(DOWN).child(icon(glyph("fa-skull"), px(11.))).child(h.run.deaths.to_string()));
    // Its picture where there is one, else its name.
    let met: Vec<AnyElement> = if g.has(Field::Mechanics) { h.run.npcs.iter().map(|n| mechanic(n).unwrap_or_else(|| dim(n.clone()).into_any_element())).collect() } else { vec![] };
    if g.has(Field::Time) || died.is_some() || !met.is_empty() {
        out.push(group().children(g.has(Field::Time).then(|| time(h, now))).children(died).children((!met.is_empty()).then(|| div().flex().items_center().gap(px(4.)).children(met))));
    }
    out
}
fn left(s: &State) -> Div {
    let Some(a) = s.after.as_ref().filter(|_| s.desk.glance.has(Field::Last)) else { return dim("Out of maps") };
    let diff = a.usual.map(|u| a.run.map_ms as f64 - u.ms()).filter(|d| d.abs() >= 1000.);
    group().child(dim("Last")).child(div().text_color(ACCENT).child(a.run.name.clone())).child(clock(a.run.map_ms as f64)).children(diff.map(|d| div().text_color(if d > 0. { DOWN } else { UP }).child(words::signed(d, clock))))
}
fn sums(s: &State, now: i64) -> Option<Div> {
    let g = &s.desk.glance;
    if !g.sums() { return None }
    let money = Money(s.desk.rates);
    let price = |text: String, tone: Rgba| window_price(&text, SM.into(), s.poe2).text_color(tone);
    let profit = |c: f64, div: Option<f64>| price(words::signed(c, |c| money.night(c, div)), if c < 0. { DOWN } else { UP });
    let rate = |c: f64, div: Option<f64>| gpui::div().flex().items_center().child(price(money.night(c, div), FG)).child("/h");
    let average = |ms: Option<f64>| ms.filter(|_| g.has(Field::Avg)).map(|ms| dim(format!("avg {}", clock(ms))));
    let has = |f| g.has(f);
    if let Some(r) = &s.desk.run {
        let maps = r.maps_now(&s.desk.rules, &s.maps);
        return Some(group().child(dim("Run"))
            .children((has(Field::Maps) && (maps > 0. || r.fights == 0.)).then(|| words::maps(maps as usize))).children((has(Field::Maps) && r.fights > 0.).then(|| words::many(r.fights as usize, "fight", "fights")))
            .children(has(Field::Profit).then(|| profit(r.profit, r.divine))).children(r.per_hour(s.desk.time).filter(|_| has(Field::PerHour)).map(|c| rate(c, r.divine)))
            .children(has(Field::Total).then(|| hours(now - r.start))).children(average(r.avg(&s.desk.rules, &s.maps))))
    }
    let n = s.live.as_ref()?;
    let made = earned(s, n, true).map(|e| e.chaos);
    // Its numbers are of its last line: what came since counts too.
    let since = (now.min(s.going.heard + QUIET) - n.ended_at).max(0);
    let counts = match s.desk.time { RateTime::All => true, RateTime::Hub => !s.going.afk, RateTime::Play => !s.going.afk && !s.going.hub };
    let per = made.and_then(|c| per_hour(c, (n.rate_ms(s.desk.time) + if counts { since } else { 0 }) as f64, MIN_NIGHT));
    // The one you're in still goes on.
    let done = &n.maps[..n.maps.len() - usize::from(s.here.is_some()).min(n.maps.len())];
    let maps = words::maps(n.maps.len());
    Some(group().child(dim("Session")).children(has(Field::Maps).then(|| div().children(word(|| maps.clone())).child(maps)))
        .children(made.filter(|_| has(Field::Profit)).map(|c| profit(c, n.divine))).children(per.filter(|_| has(Field::PerHour)).map(|c| rate(c, n.divine)))
        .children(has(Field::Total).then(|| hours(n.played_ms() + if s.going.afk { 0 } else { since }))).children(average(glance::avg(done.iter().map(|m| m.map_ms)))))
}
/// `active`: the overlay is open.
pub(super) fn bar(s: &State, now: i64, active: bool, ink: &Ink) -> AnyElement {
    let mut groups = match &s.here { Some(h) => map(s, h, now), None => vec![left(s)] };
    groups.extend(sums(s, now));
    let mut row = div().flex().items_center().gap(px(8.));
    for (i, g) in groups.into_iter().enumerate() {
        if i > 0 { row = row.child(div().w(px(1.)).h(px(14.)).bg(LINE_STRONG)) }
        row = row.child(g);
    }
    row.when(active, |d| d.child(ink.does(ink.sign("fa-cog", 11.).text_color(DIM).hover(|s| s.text_color(ACCENT)), "bar-cog", "bar-settings", "").tooltip(woke_ui::widgets::tip("What the bar shows")))).into_any_element()
}
