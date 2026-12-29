//! The price history chart's lines, and poe.ninja's daily prices for one item:
//! this league's, and last league's moved onto the same days.

use super::poe2::{is_exchange_type, utc_day, worth_in};
use super::past::{WEEK, past};
use super::units::{Rates, format_amount};
use crate::client::{Client, Inner};
use crate::http::Request;
use crate::job::{CANCELLED, Cancel, Job, lock};
use crate::js;
pub use crate::trade::leagues::DAY_MS;
use crate::trade::leagues::{LastLeague, last_league, league_day};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub ts: f64,
    pub chaos: f64,
}

/// Shortest first, as the chart's switch lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum ChartRange {
    #[serde(rename = "day")]
    Day,
    #[serde(rename = "3d")]
    ThreeDays,
    #[serde(rename = "week")]
    Week,
    #[serde(rename = "league")]
    League,
    /// This PC's checks of the same search.
    #[serde(rename = "mine")]
    Mine,
}

impl ChartRange {
    pub fn label(self) -> &'static str {
        match self {
            ChartRange::Day => "24h",
            ChartRange::ThreeDays => "3 days",
            ChartRange::Week => "7 days",
            ChartRange::League => "League",
            ChartRange::Mine => "My checks",
        }
    }

    /// The view the chart opens on, by the league's age.
    pub fn for_league_age(start: Option<f64>, now: f64) -> ChartRange {
        match start.filter(|s| now >= *s).map(|s| league_day(s, now)) {
            None => ChartRange::Week,
            Some(d) if d <= 1.0 => ChartRange::Day,
            Some(d) if d <= 3.0 => ChartRange::ThreeDays,
            Some(d) if d <= 7.0 => ChartRange::Week,
            Some(_) => ChartRange::League,
        }
    }

    /// `self` when it can be drawn, else the next longer view, else the first.
    pub fn opening(self, can: &[ChartRange]) -> Option<ChartRange> {
        can.iter().copied().filter(|r| *r >= self).min().or(can.first().copied())
    }
}

/// A point's price in every unit that means something, for its hover.
pub fn point_prices(chaos: f64, rates: &Rates) -> Vec<String> {
    let units = [(rates.divine, "div"), (rates.exalt, "ex"), (Some(1.0), "c")];
    let text = |(rate, unit): (Option<f64>, &str)| {
        let v = chaos / rate.filter(|r| *r > 0.0)?;
        (v >= 0.01).then(|| format!("{} {unit}", format_amount(v)))
    };
    let out: Vec<String> = units.into_iter().filter_map(text).collect();
    if out.is_empty() { vec![format!("{} c", format_amount(chaos))] } else { out }
}

/// The points of a daily line from the last `days` days.
pub fn last_days(points: &[Point], days: f64, now: f64) -> Vec<Point> {
    let from = now - days * DAY_MS - DAY_MS / 2.0;
    points.iter().filter(|p| p.ts >= from).copied().collect()
}

/// Saved half-hourly prices as a line.
pub fn saved_series(times: &[f64], prices: &[Option<f64>]) -> Vec<Point> {
    times.iter().zip(prices).filter_map(|(ts, p)| Some(Point { ts: *ts, chaos: p.filter(|c| *c > 0.0)? })).collect()
}

/// poe.ninja's 7-day line in chaos, ending today at `chaos`.
pub fn ninja_week(chaos: f64, graph: &[Option<f64>], now: f64) -> Vec<Point> {
    if !(chaos > 0.0) {
        return vec![];
    }
    let day = |i: usize| now - (graph.len() - 1 - i) as f64 * DAY_MS;
    super::trust::graph_chaos(chaos, graph).into_iter().enumerate().filter_map(|(i, c)| Some(Point { ts: day(i), chaos: c? })).collect()
}

/// Saved prices this near a moment stand for it.
const NEAR: f64 = 40.0 * 60_000.0;
/// A day's price beside saved ones this near says nothing new.
const BESIDE: f64 = 6.0 * 3_600_000.0;

/// poe.ninja's daily prices at the end of each day (UTC), without today's.
fn closes(chaos: f64, graph: &[Option<f64>], now: f64, poe2: bool) -> Vec<Point> {
    // PoE 1's all zeros is poe.ninja's "not enough data".
    if !(chaos > 0.0) || !poe2 && graph.iter().flatten().all(|v| *v == 0.0) {
        return vec![];
    }
    let (midnight, today) = ((now / DAY_MS).floor() * DAY_MS, graph.len().saturating_sub(1));
    let days = super::trust::graph_chaos(chaos, graph).into_iter().take(today).enumerate();
    days.filter_map(|(i, c)| Some(Point { ts: midnight - (today - 1 - i) as f64 * DAY_MS, chaos: c? })).collect()
}

/// The last `days` days of a price, now at `chaos`: every price the app saved,
/// and poe.ninja's daily ones where it saved none. When neither goes back to
/// the start, the line begins at the price nearest to it.
pub fn price_line(saved: &[Point], chaos: f64, graph: &[Option<f64>], now: f64, days: f64, poe2: bool) -> Vec<Point> {
    let start = now - days * DAY_MS;
    let mut line: Vec<Point> = saved.iter().filter(|p| p.chaos > 0.0 && p.ts >= start - NEAR && p.ts < now).copied().collect();
    line.sort_by(|a, b| a.ts.total_cmp(&b.ts));
    let mut daily = closes(chaos, graph, now, poe2);
    let from = if line.first().is_some_and(|p| p.ts <= start + days * DAY_MS / 4.0) {
        start
    } else {
        daily.iter().map(|p| p.ts).min_by(|a, b| (a - start).abs().total_cmp(&(b - start).abs())).unwrap_or(start)
    };
    daily.retain(|d| d.ts >= from && !line.iter().any(|p| (p.ts - d.ts).abs() < BESIDE));
    line.extend(daily);
    line.sort_by(|a, b| a.ts.total_cmp(&b.ts));
    line.extend((chaos > 0.0).then_some(Point { ts: now, chaos }));
    line
}

/// A price's line over some days, and what it did.
#[derive(Clone, Debug, PartialEq)]
pub struct Trend {
    pub line: Vec<Point>,
    /// In %.
    pub change: f64,
    /// How long the change is over, in ms: less than asked for when the prices don't go back that far.
    pub covers: f64,
    /// Prices the app saved itself are in it.
    pub own: bool,
}

impl Trend {
    /// None: nothing to draw.
    pub fn of(saved: &[Point], chaos: f64, graph: &[Option<f64>], now: f64, days: usize, poe2: bool) -> Option<Trend> {
        let line = price_line(saved, chaos, graph, now, days as f64, poe2);
        let [first, .., last] = line[..] else { return None };
        let own = saved.iter().any(|p| line.contains(p));
        // poe.ninja says itself what the week did.
        let week = (days >= WEEK).then(|| past(chaos, graph, days, poe2)).and_then(|p| Some((p.change?, p.covers() as f64 * DAY_MS)));
        let (change, covers) = week.unwrap_or(((last.chaos / first.chaos - 1.0) * 100.0, last.ts - first.ts));
        Some(Trend { line, change, covers, own })
    }
    /// In whole days, one at least.
    pub fn days(&self) -> usize {
        js::round(self.covers / DAY_MS).max(1.0) as usize
    }
    /// The days without a price that the line runs across.
    pub fn skips(&self) -> usize {
        self.line.windows(2).map(|p| (js::round((p[1].ts - p[0].ts) / DAY_MS) as usize).saturating_sub(1)).sum()
    }
}

/// Saved daily prices, the last of each day, with today's price at the end.
pub fn league_series(rows: &[Point], today: Option<Point>) -> Vec<Point> {
    let mut points: Vec<Point> = rows.iter().filter(|p| p.chaos > 0.0).copied().collect();
    points.sort_by(|a, b| a.ts.total_cmp(&b.ts));
    points.extend(today.filter(|t| t.chaos > 0.0));
    let mut out: Vec<Point> = vec![];
    for p in points {
        match out.last_mut() {
            Some(last) if utc_day(last.ts) == utc_day(p.ts) => *last = p,
            _ => out.push(p),
        }
    }
    out
}

/// From the first point to the last, as a fraction (0.06: +6%).
pub fn series_change(points: &[Point]) -> Option<f64> {
    let [first, .., last] = points else { return None };
    (first.chaos > 0.0).then(|| last.chaos / first.chaos - 1.0)
}

// ---- same day, last league ----

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SameDayLine {
    /// Last league's prices on this league's time axis.
    pub points: Vec<Point>,
    /// This league's day today.
    pub day: f64,
    /// poe.ninja's name for last league.
    pub league: String,
    /// When this league opened.
    pub start: f64,
    /// How far the prices were moved: a point's own date is `ts - shift`.
    pub shift: f64,
}

/// Last league's points moved onto this league's days, up to twice as far in,
/// or a week. None without two points to draw.
pub fn align_last_league(points: &[Point], last: &LastLeague, now: f64) -> Option<SameDayLine> {
    let day = league_day(last.this_start, now);
    if day < 1.0 {
        return None;
    }
    let shift = last.this_start - last.start;
    let end = last.this_start + (day * 2.0).max(day + 7.0) * DAY_MS;
    let moved: Vec<Point> =
        points.iter().map(|p| Point { ts: p.ts + shift, ..*p }).filter(|p| p.ts >= last.this_start && p.ts <= end).collect();
    (moved.len() >= 2).then(|| SameDayLine { points: moved, day, league: last.league.clone(), start: last.this_start, shift })
}

/// Last league's points on a chart of `series`, a far-off price running along
/// the edge so this league's own moves keep half the height.
pub fn same_day_extend(ghost: &[Point], series: &[Point]) -> Vec<Point> {
    let Some(first) = series.first() else { return vec![] };
    let (lo, hi) = series.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p.chaos), hi.max(p.chaos)));
    let half = (hi - lo).max(hi * 0.25) / 2.0;
    let (floor, ceil) = ((lo - half).max(0.0), hi + half);
    let shown: Vec<Point> =
        ghost.iter().filter(|p| p.ts >= first.ts).map(|p| Point { ts: p.ts, chaos: p.chaos.max(floor).min(ceil) }).collect();
    if shown.len() >= 2 { shown } else { vec![] }
}

/// The last point on the same league day as `ts`.
pub fn same_day_point(points: &[Point], start: f64, ts: f64) -> Option<Point> {
    let day = league_day(start, ts);
    points.iter().rev().find(|p| league_day(start, p.ts) == day).copied()
}

// ---- one item's daily prices ----

fn items<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}
fn number(v: &Value, key: &str) -> Option<f64> {
    v.get(key)?.as_f64()
}
fn date(v: &Value, key: &str) -> Option<f64> {
    js::date_parse(v.get(key)?.as_str()?)
}

/// The currency an exchange answer is read on: the most traded of those that
/// convert to chaos. A thin chaos pair can sit 30-50% under the real price.
pub fn busiest_pair(body: &Value, poe2: bool) -> Option<&str> {
    let volume = |p: &Value| items(p, "history").iter().filter_map(|h| number(h, "volumePrimaryValue")).sum::<f64>();
    let mut best: Option<(&str, f64)> = None;
    for p in items(body, "pairs") {
        let Some(id) = p.get("id").and_then(Value::as_str) else { continue };
        let usable = matches!(id, "chaos" | "divine") || (poe2 && id == "exalted");
        if usable && best.is_none_or(|(_, v)| volume(p) > v) {
            best = Some((id, volume(p)));
        }
    }
    best.map(|(id, _)| id)
}

type Days = HashMap<String, f64>;

/// How to read a details answer.
#[derive(Clone, Debug, Default)]
pub struct Reading {
    pub poe2: bool,
    /// Dates a running league's stash history, which has no end yet.
    pub now: Option<f64>,
    /// PoE 2: prices in divines.
    pub in_divines: bool,
    /// The pair's currency on each day: chaos per divine (PoE 1), or divines
    /// per orb (`in_divines`).
    pub pair_days: Option<Days>,
}

/// Daily prices from either details answer, oldest first.
pub fn details_points(body: &Value, r: &Reading) -> Vec<Point> {
    let mut out = vec![];
    if body.get("history").is_some_and(Value::is_array) {
        let ended = body.get("leagueEndAt").filter(|e| e.as_str().is_some_and(|s| !s.is_empty()));
        let Some(end) = (if ended.is_some() { date(body, "leagueEndAt") } else { r.now }) else { return out };
        for h in items(body, "history") {
            if let (Some(value), Some(ago)) = (number(h, "value").filter(|v| *v > 0.0), number(h, "daysAgo")) {
                out.push(Point { ts: end - ago * DAY_MS, chaos: value });
            }
        }
    } else if let Some(id) = busiest_pair(body, r.poe2) {
        let core = body.get("core").unwrap_or(&Value::Null);
        let today = match (r.poe2, id) {
            (true, _) if r.in_divines => worth_in(core, id, "divine"),
            (true, _) if worth_in(core, "divine", "chaos").is_none() => return out,
            (_, "chaos") => Some(1.0),
            (true, _) => worth_in(core, id, "chaos"),
            (false, _) => core
                .pointer("/rates/divine")
                .and_then(Value::as_f64)
                .filter(|d| *d > 0.0 && core.get("primary").and_then(Value::as_str) == Some("chaos"))
                .map(|d| 1.0 / d),
        };
        // The pair's currency in the answer's unit on a day.
        let per = |ts: f64| match &r.pair_days {
            Some(days) if r.in_divines && id != "divine" => days.get(&utc_day(ts)).copied(),
            Some(days) if !r.poe2 && id == "divine" => days.get(&utc_day(ts)).copied().or(today),
            _ if r.in_divines && id == "divine" => Some(1.0),
            _ => today,
        };
        let pair = items(body, "pairs").iter().find(|p| p.get("id").and_then(Value::as_str) == Some(id));
        for h in pair.map_or(&[][..], |p| items(p, "history")) {
            let Some(ts) = date(h, "timestamp") else { continue };
            if let (Some(rate), Some(scale)) = (number(h, "rate").filter(|r| *r > 0.0), per(ts)) {
                out.push(Point { ts, chaos: js::precision(rate * scale, 6) });
            }
        }
    }
    out.sort_by(|a, b| a.ts.total_cmp(&b.ts));
    out
}

/// poe.ninja's PoE 2 type for a row's.
fn poe2_type(kind: &str) -> &str {
    match kind {
        "Fragment" => "Fragments",
        "Essence" => "Essences",
        k => k,
    }
}

/// Types on the stash endpoint; the rest are on the exchange one. They move
/// over time, so the other one is tried after a 404.
const STASH_TYPES: [&str; 12] =
    ["Unique", "SkillGem", "BaseType", "Beast", "Map", "Blight", "Incubator", "Vial", "Invitation", "ClusterJewel", "Coffin", "Corpse"];

/// The details paths to try, in order; none for a PoE 2 unique.
pub fn details_paths(league: &str, kind: &str, id: &str, poe2: bool) -> Vec<String> {
    let kind = if poe2 { poe2_type(kind) } else { kind };
    let e = js::encode_uri_component;
    let q = format!("league={}&type={}&id={}", e(league), e(kind), e(id));
    if poe2 {
        return if is_exchange_type(kind) { vec![format!("/poe2/api/economy/exchange/current/details?{q}")] } else { vec![] };
    }
    let mut order = ["exchange/current", "stash/current/item"];
    if STASH_TYPES.iter().any(|t| kind.starts_with(t)) {
        order.reverse();
    }
    order.iter().map(|at| format!("/poe1/api/economy/{at}/details?{q}")).collect()
}

/// An item on poe.ninja: its category's type and its page's id (`details_id`).
#[derive(Clone, Debug, PartialEq)]
pub struct NinjaItem {
    pub league: String,
    pub kind: String,
    pub id: String,
    pub poe2: bool,
}

#[derive(Clone)]
struct Ask {
    item: NinjaItem,
    running: bool,
    in_divines: bool,
    /// For a pair currency's own days: no further day rates.
    no_days: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Kept {
    /// The day it was asked for.
    d: String,
    p: Vec<(f64, f64)>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Store {
    league: Vec<(String, Kept)>,
    last: Vec<(String, Kept)>,
}

#[derive(Default)]
struct State {
    store: Store,
    /// Items poe.ninja failed, and the day.
    failed: HashMap<String, String>,
}

/// Daily prices, one request an item a day, kept on disk.
#[derive(Clone)]
pub struct History {
    client: Client,
    file: Arc<PathBuf>,
    /// Never held while poe.ninja is asked: the window reads it.
    state: Arc<Mutex<State>>,
    /// One item at a time, so a second ask finds the first one's answer.
    turn: Arc<Mutex<()>>,
}

impl History {
    pub fn new(client: &Client, store_dir: &Path) -> Self {
        let file = store_dir.join("ninja-daily.json");
        let store = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        History { client: client.clone(), file: Arc::new(file), state: Arc::new(Mutex::new(State { store, ..Default::default() })), turn: Arc::default() }
    }

    /// Milliseconds until poe.ninja is asked again after a 429 (0: not paused).
    pub fn paused_for(&self) -> f64 {
        self.client.0.ninja_left()
    }

    /// This league's daily prices; empty when poe.ninja has none for it.
    pub fn league_prices(&self, item: NinjaItem) -> Job<Vec<Point>> {
        let me = self.clone();
        let ask = Ask { item, running: true, in_divines: false, no_days: false };
        self.client.job(move |c, cancel| { let _one = lock(&me.turn); me.ask(c, &ask, cancel) })
    }

    /// Last league's prices on this league's days. `item.league`: the league
    /// played, open since `started_at`. `chaos_per_divine`: PoE 2's rate now,
    /// as prices there are compared in divines. None: nothing to compare.
    pub fn same_day_last_league(&self, item: NinjaItem, started_at: Option<f64>, chaos_per_divine: Option<f64>) -> Job<Option<SameDayLine>> {
        let me = self.clone();
        self.client.job(move |c, cancel| {
            let poe2 = item.poe2;
            let rate = chaos_per_divine.filter(|r| *r > 0.0);
            // A Divine Orb is always 1 divine.
            if poe2 && (rate.is_none() || item.id == "divine-orb" || !is_exchange_type(poe2_type(&item.kind))) {
                return Ok(None);
            }
            let Some(last) = last_league(&item.league, started_at, poe2).filter(|_| !item.id.is_empty()) else { return Ok(None) };
            let ask = Ask { item: NinjaItem { league: last.league.clone(), ..item }, running: false, in_divines: poe2, no_days: false };
            let mut points = { let _one = lock(&me.turn); me.ask(c, &ask, cancel)? };
            if let Some(rate) = rate.filter(|_| poe2) {
                points.iter_mut().for_each(|p| p.chaos = js::precision(p.chaos * rate, 6));
            }
            Ok(align_last_league(&points, &last, c.clock.wall()))
        })
    }

    /// With `turn` in hand.
    fn ask(&self, c: &Inner, x: &Ask, cancel: &Cancel) -> Result<Vec<Point>, String> {
        let now = c.clock.wall();
        let day = utc_day(now);
        let i = &x.item;
        let key = format!("{}{}{}|{}|{}", if i.poe2 { "poe2|" } else { "" }, if x.in_divines { "div|" } else { "" }, i.league, i.kind, i.id);
        let s = lock(&self.state);
        let kept = if x.running { &s.store.league } else { &s.store.last };
        if let Some((_, k)) = kept.iter().find(|(k, v)| *k == key && v.d == day) {
            return Ok(k.p.iter().map(|&(ts, chaos)| Point { ts, chaos }).collect());
        }
        if s.failed.get(&key) == Some(&day) {
            return Err("poe.ninja failed this item today".into());
        }
        drop(s);
        let mut points = vec![];
        for path in details_paths(&i.league, &i.kind, &i.id, i.poe2) {
            if cancel.is_cancelled() {
                return Err(CANCELLED.into());
            }
            let answer = c.ask_ninja(&Request::get("poe.ninja", path))?;
            match answer.status {
                404 => continue,
                status if status >= 500 => {
                    lock(&self.state).failed.insert(key, day);
                    return Err(format!("poe.ninja answered {status}"));
                }
                status if !answer.ok() => return Err(format!("poe.ninja answered {status}")),
                _ => {}
            }
            let body: Value = answer.json()?;
            let mut reading = Reading { poe2: i.poe2, now: x.running.then_some(now), in_divines: x.in_divines, pair_days: None };
            let days_of = |id: &str| {
                if i.id == id {
                    return Days::new();
                }
                let item = NinjaItem { kind: "Currency".into(), id: id.into(), ..i.clone() };
                let points = self.ask(c, &Ask { item, no_days: true, ..x.clone() }, cancel).unwrap_or_default();
                points.into_iter().map(|p| (utc_day(p.ts), p.chaos)).collect()
            };
            match busiest_pair(&body, i.poe2) {
                Some("divine") if !i.poe2 => reading.pair_days = Some(days_of("divine-orb")),
                Some(pair @ ("exalted" | "chaos")) if x.in_divines && !x.no_days => {
                    let days = days_of(&format!("{pair}-orb"));
                    // Nothing kept: asked again next time.
                    if days.is_empty() {
                        return Err(format!("no {pair} orb days from poe.ninja"));
                    }
                    reading.pair_days = Some(days);
                }
                _ => {}
            }
            points = details_points(&body, &reading);
            break;
        }
        let mut s = lock(&self.state);
        let store = &mut s.store;
        let (list, max) = if x.running { (&mut store.league, 100) } else { (&mut store.last, 300) };
        list.retain(|(k, v)| v.d == day && *k != key);
        let extra = (list.len() + 1).saturating_sub(max);
        list.drain(..extra);
        list.push((key, Kept { d: day, p: points.iter().map(|p| (p.ts, p.chaos)).collect() }));
        let json = serde_json::to_vec(&s.store);
        drop(s);
        if let Ok(json) = json { let _ = woke_base::file::cache(&self.file, &json); }
        Ok(points)
    }
}
