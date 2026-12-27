//! What stands on the chart beside its line: sales as ticks at its foot, your
//! maps as columns, and round numbers along both edges. From chart-marks.ts.
use crate::ledger::clock;
pub use crate::ledger::month_day;
use woke_net::js;

const MIN: i64 = 60_000;
const STEPS: [i64; 12] = [5, 10, 15, 30, 60, 120, 180, 360, 720, 1440, 2880, 10080];
/// How long a tick stands for: about `slots` of them across.
pub fn slot(from: i64, to: i64, slots: f64) -> i64 {
    let want = (to - from).max(1) as f64 / slots;
    STEPS.iter().map(|m| m * MIN).find(|s| *s as f64 >= want).unwrap_or(STEPS[11] * MIN)
}
/// A sale on the chart: when, what it's worth in the chart's unit, and whether you left it out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sold { pub at: i64, pub worth: Option<f64>, pub out: bool }
/// A tick: at its dearest sale's time. `out`: all of them are left out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tick { pub at: i64, pub worth: Option<f64>, pub count: usize, pub out: bool }
pub fn ticks(sales: &[Sold], from: i64, to: i64, slots: f64) -> Vec<Tick> {
    let step = slot(from, to, slots);
    let mut by: indexmap::IndexMap<i64, Vec<&Sold>> = Default::default();
    for s in sales.iter().filter(|s| s.at >= from && s.at <= to) { by.entry(s.at.div_euclid(step)).or_default().push(s) }
    let mut all: Vec<Tick> = by.into_values().map(|l| {
        let top = l.iter().copied().reduce(|a, b| if b.worth.unwrap_or(-1.) > a.worth.unwrap_or(-1.) { b } else { a }).expect("one at least");
        let worth = l.iter().filter_map(|s| s.worth).fold(None, |a: Option<f64>, w| Some(a.unwrap_or(0.) + w));
        Tick { at: top.at, worth, count: l.len(), out: l.iter().all(|s| s.out) }
    }).collect();
    all.sort_by_key(|t| t.at);
    all
}
/// How many of these count, what they're worth, and how many are left out.
pub fn sold(l: &[Sold]) -> (usize, f64, usize) { let kept = l.iter().filter(|s| !s.out); (kept.clone().count(), kept.filter_map(|s| s.worth).sum(), l.iter().filter(|s| s.out).count()) }

/// One of your maps. `gain`: what the reads after it brought, in the chart's unit.
#[derive(Clone, Debug, PartialEq)]
pub struct Map { pub from: i64, pub to: i64, pub name: String, pub gain: Option<f64> }
/// The one a read at that time came after: within 20 minutes of its end.
pub fn map_of(maps: &[Map], at: i64) -> Option<&Map> { maps.iter().rfind(|m| m.from <= at).filter(|m| at - m.to <= 20 * MIN) }

/// Round numbers between the two, about that many.
pub fn values(lo: f64, hi: f64, n: f64) -> Vec<f64> {
    if hi.partial_cmp(&lo) != Some(std::cmp::Ordering::Greater) { return vec![] }
    let raw = (hi - lo) / n;
    let size = 10f64.powi(raw.log10().floor() as i32);
    let step = [1., 2., 5., 10.].map(|m| m * size).into_iter().reduce(|a, b| if (b / raw).ln().abs() < (a / raw).ln().abs() { b } else { a }).unwrap_or(size);
    let (mut v, mut out) = ((lo / step).ceil() * step, vec![]);
    while v <= hi + 1e-9 { out.push(js::round(v * 1e6) / 1e6); v += step }
    out
}
const TIMES: [i64; 12] = [15, 30, 60, 120, 180, 360, 720, 1440, 2880, 10080, 20160, 40320];
/// Round times between the two on this PC's clock, about that many; true: whole days.
pub fn times(from: i64, to: i64, n: f64) -> (Vec<i64>, bool) {
    if to <= from { return (vec![], false) }
    let want = (to - from) as f64 / n / MIN as f64;
    let min = TIMES.into_iter().find(|s| *s as f64 >= want).unwrap_or(TIMES[11]);
    let day = min >= 1440;
    let mut at = woke_clock::day_start(from);
    // By the calendar and the clock on the wall, so a change of the clocks moves no tick off midnight.
    let on = |at: i64, days: i64, mins: i64| { let ((y, m, d), (h, mi)) = (woke_clock::local_date(at), woke_clock::time_of_day(at)); woke_clock::local_ms(y, m, d + days, h, mi + mins, 0) };
    // Weeks start on a Monday.
    if min >= 10080 { at = on(at, -(weekday(at) + 6).rem_euclid(7), 0) }
    let step = |at: i64| if day { on(at, min / 1440, 0) } else { on(at, 0, min) };
    for _ in 0..10_000 { if at >= from { break } at = step(at) }
    let mut out = vec![];
    while at <= to && out.len() < 1000 { out.push(at); at = step(at) }
    (out, day)
}
/// Sunday is 0.
pub fn weekday(at: i64) -> i64 { let (y, m, d) = woke_clock::local_date(at); (woke_base::time::days_from_civil(y, m, d) + 4).rem_euclid(7) }
pub fn day_name(at: i64) -> &'static str { let (y, m, d) = woke_clock::local_date(at); woke_base::time::weekday(woke_base::time::days_from_civil(y, m, d)) }
/// The words of those times: a time of day, a weekday, or a date over more than two weeks.
pub fn time_word(at: i64, day: bool, long: bool) -> String { if !day { clock(at) } else if long { month_day(at) } else { day_name(at).into() } }
/// "09:05", "Dec 22 09:05".
pub fn day_or_time(at: i64, now: i64) -> String { if woke_clock::day_start(at) == woke_clock::day_start(now) { clock(at) } else { format!("{} {}", month_day(at), clock(at)) } }
/// "Today 09:05", "Tue, Dec 22 09:05".
pub fn when(at: i64, now: i64) -> String { if woke_clock::day_start(at) == woke_clock::day_start(now) { format!("Today {}", clock(at)) } else { format!("{}, {} {}", day_name(at), month_day(at), clock(at)) } }
