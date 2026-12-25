//! Profit per hour of play over the last hours and today: what each read
//! gained, over the time out of hideouts and towns. Ported from net-worth/play-time.ts.
use crate::marks::{Marks, Times, state_at, time_in};
use woke_base::num::median;
use woke_play::stretch::State;
use woke_sessions::rates::{MIN_RUN, RateTime, per_hour};

pub const HOUR: i64 = 3_600_000;
/// A read, and what it gained; none with nothing to compare it with.
pub type Read = (i64, Option<f64>);

pub fn counted(t: Times, of: RateTime) -> f64 { t.map + t.play + if of == RateTime::Play { 0. } else { t.hub } + if of == RateTime::All { t.off } else { 0. } }
/// The part of a stretch that counts. What the log doesn't reach goes by the rest.
pub fn share(marks: &Marks, from_log: bool, of: RateTime, from: i64, to: i64) -> f64 {
    let from = marks.first().map_or(from, |m| from.max(m.0));
    if !from_log || marks.is_empty() || to <= from { 1. } else { counted(time_in(marks, from, to), of) / (to - from) as f64 }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rate {
    /// Chaos; none with too little play.
    pub per_hour: Option<f64>,
    /// All that was gained.
    pub chaos: f64,
    /// Of it, and of the time, what the rate is over.
    pub rate_chaos: f64,
    pub rate_ms: f64,
    /// Of reads with nothing but hideout since the last: crafting and selling.
    pub hub_chaos: f64,
    pub hub_only_ms: f64,
    /// There was nothing else: "No maps".
    pub hub_only: bool,
    pub times: Times,
    pub maps: usize,
    /// The middle map's, from opening it to opening the next.
    pub median_map: Option<f64>,
}
/// One that began before `from` counts for the share of its play inside.
pub fn rate(reads: &[Read], marks: &Marks, from: i64, to: i64, of: RateTime, maps: &[i64]) -> Rate {
    let mut r = Rate::default();
    let (mut opened, mut last) = (vec![], None);
    for w in reads.windows(2) {
        let (start, (at, Some(net))) = (w[0].0, w[1]) else { continue };
        if at < from || at > to { continue }
        let a = start.max(from);
        let inside = time_in(marks, a, at);
        let all = time_in(marks, start, at);
        let mut part = 1.;
        if start < from {
            let whole = counted(all, of);
            part = if whole > 0. { counted(inside, of) / whole } else { (at - from) as f64 / (at - start) as f64 };
        }
        r.chaos += net * part;
        r.times.add(inside);
        // What the log doesn't reach stays in the rate.
        if marks.first().is_some_and(|m| start >= m.0) && all.map + all.play == 0. {
            r.hub_chaos += net * part;
            r.hub_only_ms += inside.hub;
        } else {
            r.rate_chaos += net * part;
            r.rate_ms += counted(inside, of);
        }
        let here = maps.iter().copied().filter(|t| (*t > a || *t == a && a == from) && *t <= at);
        let n = opened.len();
        opened.extend(here);
        r.maps += opened.len() - n;
        last = Some(at);
        // One was running as it began.
        if start < from && !marks.is_empty() && state_at(marks, a) == Some(State::Map) { r.maps += 1 }
    }
    if let Some(end) = last {
        // The newest only once you left it.
        let ran = opened.iter().filter_map(|t| match maps.iter().find(|x| *x > t) {
            Some(next) if *next <= end => Some(time_in(marks, *t, *next).map),
            _ => (state_at(marks, end) != Some(State::Map)).then(|| time_in(marks, *t, end).map),
        });
        r.median_map = median(&ran.filter(|ms| *ms > 0.).collect::<Vec<_>>());
    }
    r.per_hour = per_hour(r.rate_chaos, r.rate_ms, MIN_RUN);
    r.hub_only = r.per_hour.is_none() && !marks.is_empty() && last.is_some() && r.times.map + r.times.play == 0. && r.times.hub > 0.;
    r
}

/// The windows on offer, by how they're saved.
pub const WINDOWS: [&str; 4] = ["1h", "2h", "3h", "today"];
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rates { pub at: i64, /** As `WINDOWS`. */ pub each: [Rate; 4], /** The log was read; else nothing is left out. */ pub from_log: bool, pub time: RateTime }
impl Rates {
    pub fn today(&self) -> &Rate { &self.each[3] }
    pub fn of(reads: &[Read], marks: &Marks, now: i64, from_log: bool, time: RateTime, maps: &[i64]) -> Rates {
        let (marks, maps) = if from_log { (marks, maps) } else { (&[][..], &[][..]) };
        Rates { at: now, each: [now - HOUR, now - 2 * HOUR, now - 3 * HOUR, woke_clock::day_start(now)].map(|from| rate(reads, marks, from, now, time, maps)), from_log, time }
    }
}

/// How far back the log is wanted: to the read before the longest window
/// began, often last night's, and two hours more for the area you were in
/// then. A day before it at most.
pub fn log_from(now: i64, reads: impl Iterator<Item = i64>) -> i64 {
    let start = woke_clock::day_start(now).min(now - 3 * HOUR);
    reads.filter(|at| *at <= start).max().unwrap_or(start).max(start - 24 * HOUR) - 2 * HOUR
}

// ---- in words ----

/// "45m", "2h 05m".
pub fn span(ms: f64) -> String {
    let m = woke_net::js::round(ms.max(0.) / 60_000.) as i64;
    if m < 60 { format!("{m}m") } else { format!("{}h {:02}m", m / 60, m % 60) }
}
/// "1m 40s" while it's under ten minutes.
pub fn short_span(ms: f64) -> String {
    let s = woke_net::js::round(ms / 1000.) as i64;
    if s >= 600 { span(ms) } else if s >= 60 { format!("{}m {:02}s", s / 60, s % 60) } else { format!("{s}s") }
}
pub const EVERYWHERE: &str = "Play, + Hideout or All changes what counts, in every tool at once";
/// A window's hover. `amount`: a sum as it's shown, "+0.8 d".
pub fn tip(window: usize, r: &Rate, from_log: bool, of: RateTime, amount: impl Fn(f64) -> String) -> String {
    let what = if of == RateTime::All { "time" } else { "play" };
    let name = ["Last hour", "Last 2 hours", "Last 3 hours", "Today"][window];
    let head = if r.hub_only { format!("{name}: no maps, only hideout and town") }
        else if r.per_hour.is_none() { format!("{name}: under 10 min of {what}") }
        else { format!("{name}: {} in {} of {what}", amount(r.rate_chaos), span(r.rate_ms)) };
    if !from_log { return format!("{head}. Client.txt not found: hideout time not left out") }
    const MIN: f64 = 60_000.;
    let hub = r.times.hub - r.hub_only_ms;
    let mut out = vec![];
    if r.hub_only_ms >= MIN && !r.hub_only { out.push(format!("{} with no map ({}: crafting, selling)", span(r.hub_only_ms), amount(r.hub_chaos))) }
    if of == RateTime::Play && hub >= MIN { out.push(format!("{} in hideout and town", span(hub))) }
    if of != RateTime::All && r.times.off >= MIN { out.push(format!("{} closed or AFK", span(r.times.off))) }
    if out.is_empty() { format!("{head}\n{EVERYWHERE}") } else { format!("{head}. Left out: {}\n{EVERYWHERE}", out.join(", ")) }
}
