//! What the window draws from: a point a read for the chart, what changed at
//! each, and the sums over them. The file `<league>-ledger`. Ported from
//! net-worth/ledger.ts and store.ts.
use crate::baseline::{Change, Diff};
use crate::history::{Cats, Day};
use crate::price::Category;
use crate::value::Line;
use indexmap::IndexMap;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use woke_core::js::{sign, truthy};
use woke_net::js::{num as text, round};
use woke_sessions::saved::{More, each, num, num_or, soft, whole};
use woke_sessions::spend::{Gain, is_spend, shares};

/// One read.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Point {
    #[serde(deserialize_with = "whole")]
    pub at: i64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub chaos: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num_or")]
    pub divine: Option<f64>,
    pub by_category: Cats,
    /// What came in less what went out since the read before. None for the
    /// first, and after other tabs were picked.
    #[serde(deserialize_with = "soft", serialize_with = "num_or")]
    pub net_chaos: Option<f64>,
    /// What changed most: "12 × Divine Orb", "−4 × Maven's Writ". A week long.
    #[serde(deserialize_with = "soft")]
    pub top: Vec<String>,
    /// What it adds to per hour when that isn't `net_chaos` (a purchase), and what was spent.
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub counted: Option<f64>,
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub spent: Option<f64>,
    /// What wasn't sold at Faustus then, when it was known.
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub listed: Option<f64>,
}
impl Point {
    pub fn gain(&self) -> Option<f64> { self.net_chaos.map(|n| self.counted.unwrap_or(n)) }
}
/// Each tab's worth at the last read and the one before.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TabChaos { #[serde(deserialize_with = "numbers", serialize_with = "plain")] pub prev: IndexMap<String, f64>, #[serde(deserialize_with = "numbers", serialize_with = "plain")] pub last: IndexMap<String, f64> }
pub(crate) fn numbers<'de, D: Deserializer<'de>>(d: D) -> Result<IndexMap<String, f64>, D::Error> {
    Ok(match Value::deserialize(d)? { Value::Object(o) => o.into_iter().filter_map(|(k, v)| Some((k, v.as_f64()?))).collect(), _ => IndexMap::new() })
}
pub(crate) fn plain<S: serde::Serializer>(m: &IndexMap<String, f64>, s: S) -> Result<S::Ok, S::Error> { s.collect_map(m.iter().map(|(k, v)| (k, crate::baseline::Num(*v)))) }

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Ledger {
    #[serde(deserialize_with = "each")]
    pub points: Vec<Point>,
    #[serde(deserialize_with = "each")]
    pub diffs: Vec<Diff>,
    #[serde(deserialize_with = "soft")]
    pub tab_chaos: TabChaos,
    #[serde(flatten)]
    pub more: More,
}

const MOST_POINTS: usize = 3000;
/// Older points keep what they were worth, not what changed.
const TOP_KEPT: i64 = 7 * DAY_MS;
pub const DAY_MS: i64 = 86_400_000;
const MOST_DIFFS: usize = 200;
const ROWS_KEPT: usize = 8;
fn tenth(n: f64) -> f64 { round(n * 10.) / 10. }

/// The three biggest changes, in words.
pub fn top_changes(d: &Diff) -> Vec<String> {
    let mut rows: Vec<(&Change, &str)> = d.added.iter().map(|c| (c, "")).chain(d.removed.iter().map(|c| (c, "−"))).collect();
    rows.sort_by(|a, b| b.0.chaos.total_cmp(&a.0.chaos));
    rows.iter().take(3).map(|(c, sign)| format!("{sign}{}{}", if c.count > 1. { format!("{} × ", text(c.count)) } else { String::new() }, c.name)).collect()
}

impl Ledger {
    pub fn add_point(&mut self, p: Point) {
        let at = p.at;
        let small = Point { chaos: tenth(p.chaos), net_chaos: p.net_chaos.map(tenth), by_category: Cats(p.by_category.0.map(tenth)), counted: p.counted.map(tenth), spent: truthy(p.spent).map(tenth), listed: truthy(p.listed).map(tenth), ..p };
        self.points.retain(|x| x.at != at);
        self.points.push(small);
        self.points.sort_by_key(|x| x.at);
        self.points.drain(..self.points.len().saturating_sub(MOST_POINTS));
        for x in self.points.iter_mut().filter(|x| at - x.at > TOP_KEPT) { x.top.clear() }
    }
    pub fn add_diff(&mut self, d: &Diff) {
        let few = |l: &[Change]| l[..l.len().min(ROWS_KEPT)].to_vec();
        let small = Diff { added: few(&d.added), removed: few(&d.removed), unpriced_in: d.unpriced_in.as_deref().map(few), unpriced_out: d.unpriced_out.as_deref().map(few), ..d.clone() };
        self.diffs.retain(|x| x.at != d.at);
        self.diffs.push(small);
        self.diffs.sort_by_key(|x| x.at);
        self.diffs.drain(..self.diffs.len().saturating_sub(MOST_DIFFS));
    }
    /// What was a purchase, from the gains: one you mark moves those after it too.
    pub fn with_spends(&mut self, gains: &[Gain]) {
        let by: HashMap<i64, _> = gains.iter().map(|g| g.at).zip(shares(gains)).collect();
        for p in &mut self.points {
            // Older than the oldest gain kept: as it was.
            let Some(s) = by.get(&p.at) else { continue };
            let counted = tenth(s.counted);
            p.counted = p.net_chaos.filter(|n| *n != counted).map(|_| counted);
            p.spent = truthy(Some(s.spent)).map(tenth);
        }
    }
}

// ---- gains, for every tool that asks what a session made ----

const MOST_GAINS: usize = 2000;
/// `divine`: the rate, or the last one saved, to tell a purchase by; `now`: only the rate itself.
pub fn gain_of(d: &Diff, since: Option<i64>, now: Option<f64>, divine: Option<f64>) -> Gain {
    Gain {
        at: d.at, since, net_chaos: d.net_chaos, net_divine: truthy(now).map(|r| d.net_chaos / r), added: d.added.len() as f64, removed: d.removed.len() as f64,
        cash_chaos: d.cash_chaos, auto: is_spend(d.net_chaos, d.cash_chaos, divine).then(|| "spend".into()), top_add_chaos: Some(d.added.first().map_or(0., |c| c.chaos)), ..Gain::default()
    }
}
/// The switch on a read: its words, and the mark a click sets; none clears yours.
pub fn mark_action(g: &Gain, back: f64) -> Option<(&'static str, Option<&'static str>)> {
    let auto = g.auto.as_deref() == Some("spend");
    match g.mark.as_deref() {
        Some("spend") => Some(("Not a purchase", None)),
        Some("counted") if auto => Some(("Count as purchase", None)),
        Some("counted") => (g.net_chaos > 0.).then_some(("Cancel the purchase", None)),
        _ if auto => Some(("Not a purchase", Some("counted"))),
        _ if back > 0. => Some(("Count as profit", Some("counted"))),
        _ => (g.net_chaos < 0.).then_some(("Count as purchase", Some("spend"))),
    }
}
pub fn add_gain(gains: &mut Vec<Gain>, g: Gain) {
    gains.retain(|x| x.at != g.at);
    gains.push(g);
    gains.sort_by_key(|x| x.at);
    gains.drain(..gains.len().saturating_sub(MOST_GAINS));
}

// ---- the chart ----

/// Reads a wrong price moved until a later one moved it back, and the chaos to
/// take off each: what isn't loot jumps over a quarter of what you own, stays,
/// and falls to half of its peak or less within a day.
const JUMP: f64 = 0.25;
const UNDONE: f64 = 0.5;
pub fn glitches(points: &[Point]) -> HashMap<i64, f64> {
    let mut out = HashMap::new();
    let mut i = 1;
    while i + 1 < points.len() {
        let a = &points[i - 1];
        let from = i;
        i += 1;
        if !(a.chaos > 0.) || out.contains_key(&a.at) { continue }
        let (mut excess, mut net, mut peak, mut end, mut net_div) = (vec![], 0., 0f64, None, 0.);
        for (k, p) in points.iter().enumerate().skip(from).take_while(|(_, p)| p.at - a.at <= DAY_MS) {
            let Some(n) = p.net_chaos else { break };
            net += n;
            let rate = truthy(p.divine);
            if let Some(r) = rate { net_div += n / r }
            let e: f64 = p.chaos - a.chaos - net;
            if k == from {
                if e.abs() < a.chaos * JUMP { break }
                // The divine's own price moves it in chaos only, or in divines only.
                if let (Some(was), Some(r)) = (truthy(a.divine), rate) {
                    let in_div = p.chaos / r - a.chaos / was - net_div;
                    if sign(in_div) != sign(e) || in_div.abs() < (a.chaos / was) * JUMP { break }
                }
                peak = e;
            } else if sign(e) != sign(peak) || e.abs() <= peak.abs() * UNDONE {
                // It's back: what is left was real from the start.
                if peak.abs() - e.abs() >= a.chaos * JUMP { end = Some(k); for x in &mut excess { *x -= e } }
                break;
            } else if e.abs() > peak.abs() { peak = e }
            excess.push(e);
        }
        let Some(end) = end else { continue };
        for (m, e) in excess.into_iter().enumerate() { out.insert(points[from + m].at, e); }
        i = end + 1;
    }
    out
}
/// The points without them, taken off the kinds that moved along.
pub fn unglitched(points: &[Point]) -> std::borrow::Cow<'_, [Point]> {
    let off = glitches(points);
    if off.is_empty() { return points.into() }
    let mut before: Option<&Point> = None;
    let one = |(i, p): (usize, &'_ Point), before: Option<&Point>, off: f64| {
        let a = before.unwrap_or(&points[i.saturating_sub(1)]);
        let chaos = (p.chaos - off).max(0.);
        let mut by = p.by_category;
        let moved: Vec<(usize, f64)> = (0..5).map(|c| (c, by.0[c] - a.by_category.0[c])).filter(|(_, d)| sign(*d) == sign(off)).collect();
        let total: f64 = moved.iter().map(|m| m.1).sum();
        if total != 0. { for (c, d) in moved { by.0[c] = (by.0[c] - off * d / total).max(0.) } } else { let k = if p.chaos > 0. { chaos / p.chaos } else { 0. }; by.0 = by.0.map(|v| v * k) }
        Point { chaos, by_category: by, ..p.clone() }
    };
    points.iter().enumerate().map(|(i, p)| match off.get(&p.at) { Some(o) => one((i, p), before, *o), None => { before = Some(p); p.clone() } }).collect::<Vec<_>>().into()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Range { ThreeHours, Day, #[default] Week, League }
impl Range {
    pub const ALL: [Range; 4] = [Range::ThreeHours, Range::Day, Range::Week, Range::League];
    pub fn id(self) -> &'static str { ["3h", "24h", "7d", "league"][self as usize] }
    pub fn read(id: &str) -> Option<Range> { Range::ALL.into_iter().find(|r| r.id() == id) }
    fn from(self, now: i64) -> i64 { [now - DAY_MS / 8, now - DAY_MS, now - 7 * DAY_MS, i64::MIN][self as usize] }
}
/// A point of the chart, in divines at its own day's rate.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawn { pub at: i64, pub div: f64, pub by: [f64; 5], pub net: Option<f64>, pub top: Vec<String>, /** A day's last read, from before reads were kept. */ pub daily: bool, pub spent: Option<f64>, pub listed: Option<f64> }

pub fn series(points: &[Point], days: &IndexMap<String, Day>, range: Range, now: i64, divine: Option<f64>) -> Vec<Drawn> {
    let points = unglitched(points);
    let from = range.from(now);
    let first = points.first().map_or(i64::MAX, |p| p.at);
    let div = |chaos: f64, rate: Option<f64>| truthy(rate.or(divine)).map_or(chaos, |r| chaos / r);
    let mut out: Vec<Drawn> = days.values().filter(|d| d.at >= from && d.at < first).map(|d| Drawn { at: d.at, div: div(d.chaos, d.divine), by: d.by_category.0.map(|c| div(c, d.divine)), daily: true, ..Drawn::default() }).collect();
    out.extend(points.iter().filter(|p| p.at >= from).map(|p| Drawn {
        at: p.at, div: div(p.chaos, p.divine), by: p.by_category.0.map(|c| div(c, p.divine)), net: p.net_chaos.map(|n| div(n, p.divine)), top: p.top.clone(), daily: false,
        spent: truthy(p.spent).map(|s| div(s, p.divine)), listed: truthy(p.listed).map(|l| div(l, p.divine)),
    }));
    out.sort_by_key(|p| p.at);
    out
}

/// When you get there at the pace so far.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal { Reached, Days(f64), /** Not rising, or under a day of points. */ Unknown }
pub fn goal(series: &[Drawn], goal: f64) -> Goal {
    let Some((first, last)) = series.first().zip(series.last()) else { return Goal::Unknown };
    if last.div >= goal { return Goal::Reached }
    let span = (last.at - first.at) as f64 / DAY_MS as f64;
    let pace = (last.div - first.div) / span;
    if span >= 1. && pace > 0. { Goal::Days((goal - last.div) / pace) } else { Goal::Unknown }
}

// ---- how prices moved ----

type Graph<'a> = &'a [Option<f64>];
/// The last day's change: poe.ninja's line is in % since its first.
pub fn change_1d(graph: Graph) -> Option<f64> {
    let mut last = graph.iter().rev().flatten();
    let (b, a) = (1. + last.next()? / 100., 1. + last.next()? / 100.);
    (a > 0.).then(|| b / a - 1.)
}
/// The week's: none under three days, or without a price today.
pub fn change_7d(graph: Graph) -> Option<f64> {
    let last = (*graph.last()?)?;
    let first = graph.iter().position(Option::is_some)?;
    let (a, b) = (1. + graph[first]? / 100., 1. + last / 100.);
    (graph.len() - 1 - first >= 3 && a > 0. && b > 0.).then(|| b / a - 1.)
}
#[derive(Clone, Debug, PartialEq)]
pub struct Move { pub at: usize, pub change: f64, /** What it did to what you hold. */ pub chaos: f64 }
/// Those that did most first, either way. `at`: its place in `lines`.
pub fn moves(lines: &[Line], change: impl Fn(&Line) -> Option<f64>) -> Vec<Move> {
    let mut out: Vec<Move> = lines.iter().enumerate().filter_map(|(at, l)| change(l).filter(|c| *c != 0. && *c > -1.).map(|change| Move { at, change, chaos: l.chaos - l.chaos / (1. + change) })).collect();
    out.sort_by(|a, b| b.chaos.abs().total_cmp(&a.chaos.abs()));
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct Selling { pub at: usize, pub d1: f64, pub d7: f64, /** Since a week ago. */ pub lost: f64 }
/// Worth a divine or more: 150 chaos while its rate isn't known.
pub fn sell_from(divine: Option<f64>) -> f64 { divine.filter(|d| *d > 0.).unwrap_or(150.) }
/// What you hold enough of that is losing worth, dearest first: down 5% today
/// and 15% this week, or 20% today with the week down too. Not at your own
/// price, held, or thin: those say nothing of a trend.
pub fn worth_selling(lines: &[Line], least: f64) -> Vec<Selling> {
    let mut out: Vec<Selling> = lines.iter().enumerate().filter_map(|(at, l)| {
        let g = l.graph.as_deref().unwrap_or(&[]);
        let trusted = l.off.is_none() && !l.mine && l.held.is_none() && l.chaos >= least && l.chaos > 0.;
        if !trusted || g.len() < 7 || g.iter().filter(|v| v.is_none()).count() >= 3 || g[g.len() - 2].is_none() { return None }
        let (d1, d7) = (change_1d(g)?, change_7d(g)?);
        (d1 <= -0.05 && d7 <= -0.15 || d1 <= -0.2 && d7 < 0.).then(|| Selling { at, d1, d7, lost: l.chaos / (1. + d7) - l.chaos })
    }).collect();
    out.sort_by(|a, b| lines[b.at].chaos.total_cmp(&lines[a.at].chaos));
    out
}

// ---- what changed ----

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Group { pub key: String, pub title: String, pub net: f64, /** Losses are below 0. */ pub rows: Vec<Change>, /** Its reads, oldest first. */ pub reads: Vec<i64> }
/// A map run, as Sessions has it.
#[derive(Clone, Debug, PartialEq)]
pub struct Ran { pub name: String, pub entered_at: i64, pub ms: i64 }

fn rows_of(diffs: &[&Diff]) -> Vec<Change> {
    let mut by: IndexMap<&str, Change> = IndexMap::new();
    for d in diffs {
        for (list, dir) in [(&d.added, 1.), (&d.removed, -1.)] {
            for c in list {
                let r = by.entry(&c.key).or_insert_with(|| Change { count: 0., chaos: 0., ..c.clone() });
                r.count += dir * c.count;
                r.chaos += dir * c.chaos;
            }
        }
    }
    let mut out: Vec<Change> = by.into_values().filter(|c| c.count != 0.).map(|c| Change { chaos: c.chaos.abs() * c.count.signum(), ..c }).collect();
    out.sort_by(|a, b| b.chaos.abs().total_cmp(&a.chaos.abs()));
    out
}
/// "9:05" on the PC's clock, always 24 hours and two digits.
pub fn clock(at: i64) -> String { let (h, m) = woke_clock::time_of_day(at); format!("{h:02}:{m:02}") }
fn length(ms: i64) -> String { format!("{}:{:02}", ms.div_euclid(60_000), ms.div_euclid(1000).rem_euclid(60)) }
fn group(key: String, title: String, diffs: &[&Diff]) -> Group { Group { key, title, net: diffs.iter().map(|d| d.net_chaos).sum(), rows: rows_of(diffs), reads: diffs.iter().map(|d| d.at).collect() } }

/// In a session: a map takes the reads up to the first after its time (the one
/// on the way back). Those after it are your hideout's: sales, crafting, trades.
pub fn by_runs(diffs: &[Diff], runs: &[Ran], start: i64) -> Vec<Group> {
    let mut groups: std::collections::BTreeMap<(i64, bool), Vec<&Diff>> = Default::default();
    let mut closed = HashSet::new();
    let mut all: Vec<&Diff> = diffs.iter().filter(|d| d.at >= start).collect();
    all.sort_by_key(|d| d.at);
    for d in all {
        let run = runs.iter().rposition(|r| r.entered_at <= d.at);
        let hub = run.is_some_and(|r| closed.contains(&r));
        if let Some(r) = run && d.at >= runs[r].entered_at + runs[r].ms { closed.insert(r); }
        groups.entry((run.map_or(-1, |r| r as i64), hub)).or_default().push(d);
    }
    groups.iter().rev().map(|((run, hub), diffs)| {
        let title = if *hub { format!("Hideout after Map {}", run + 1) } else { usize::try_from(*run).ok().map_or("Before the first map".into(), |i| format!("Map {} · {} · {}", i + 1, runs[i].name, length(runs[i].ms))) };
        group(format!("{}:{run}", if *hub { "hub" } else { "run" }), title, diffs)
    }).collect()
}
/// Else one a read, the newest first.
pub fn by_read(diffs: &[Diff], n: usize, now: i64) -> Vec<Group> {
    diffs.iter().rev().take(n).map(|d| {
        let day = if woke_clock::day_key(d.at) == woke_clock::day_key(now) { String::new() } else { format!(" · {}", month_day(d.at)) };
        group(format!("read:{}", d.at), format!("Refresh {}{day}", clock(d.at)), &[d])
    }).collect()
}
pub const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
/// "Dec 3".
pub fn month_day(at: i64) -> String { let (_, m, d) = woke_clock::local_date(at); format!("{} {d}", MONTHS[m as usize - 1]) }

/// The dock card's: the last read's three biggest, losses below 0.
pub fn card_changes<'a>(d: &'a Diff, ignored: &indexmap::IndexSet<String>) -> Vec<(&'a Change, f64)> {
    let mut all: Vec<_> = d.added.iter().map(|c| (c, 1.)).chain(d.removed.iter().map(|c| (c, -1.))).filter(|(c, _)| !ignored.contains(&c.key) && c.chaos != 0.).collect();
    all.sort_by(|a, b| b.0.chaos.abs().total_cmp(&a.0.chaos.abs()));
    all.truncate(3);
    all
}

/// Refresh from the card waits 10 minutes after a read, longer when the site asked.
pub fn refresh_wait(last_read: Option<i64>, retry_at: Option<i64>, now: i64) -> i64 { (last_read.map_or(0, |a| a + 10 * 60_000).max(retry_at.unwrap_or(0)) - now).max(0) }

// ---- the table ----

/// A kind and tabs go together; no tab is every tab.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filter { pub category: Option<Category>, pub tabs: Vec<u32>, pub query: String, pub least: f64 }
impl Filter {
    pub fn keeps(&self, l: &Line) -> bool {
        self.category.is_none_or(|c| l.category == c) && (self.tabs.is_empty() || l.tabs.iter().any(|t| self.tabs.contains(t))) && l.chaos >= self.least && {
            let q = woke_base::text::trim(&self.query);
            q.is_empty() || l.name.to_lowercase().contains(&q.to_lowercase())
        }
    }
}
