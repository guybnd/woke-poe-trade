//! A run's timeline: every zone entered, level, death and time away, and when each
//! step of the guide was done. One small file a run (`run-timeline/<run id>`), read
//! only while you look at that run.
use crate::runs::{Leave, Rules, Run, Split};
use crate::soft;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use woke_feature::zone::{self, Said};
use woke_base::num::half_up;
use woke_base::text::trim;

pub const FOLDER: &str = "run-timeline";
/// A campaign is about 400 steps, 10 to 12 KB. A run left open into maps stops growing here.
const MOST: usize = 4000;
const MOST_STEPS: usize = 1000;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What { /** By its place in `zones`. */ Zone(usize), Level(i64), Death, Afk(bool) }
/// At a run time in whole seconds. Saved as `[t, "z", zone]`, `[t, "l", level]`, `[t, "d"]`, `[t, "a", 1]`.
#[derive(Clone, Copy, PartialEq, Debug, Deserialize, Serialize)]
#[serde(try_from = "Value", into = "Value")]
pub struct Event { pub t: i64, pub what: What }
impl TryFrom<Value> for Event {
    type Error = &'static str;
    fn try_from(v: Value) -> Result<Event, &'static str> {
        let n = soft::whole(&v[2]);
        let what = match (v[1].as_str(), n) {
            (Some("z"), Some(i)) => What::Zone(usize::try_from(i).map_err(|_| "a zone")?),
            (Some("l"), Some(l)) => What::Level(l),
            (Some("d"), _) => What::Death,
            (Some("a"), Some(on)) => What::Afk(on != 0),
            _ => return Err("not a step"),
        };
        Ok(Event { t: soft::whole(&v[0]).ok_or("no time")?, what })
    }
}
impl From<Event> for Value {
    fn from(e: Event) -> Value {
        match e.what { What::Zone(i) => json!([e.t, "z", i]), What::Level(l) => json!([e.t, "l", l]), What::Death => json!([e.t, "d"]), What::Afk(on) => json!([e.t, "a", i32::from(on)]) }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Timeline {
    #[serde(deserialize_with = "first_shape")] v: i64,
    #[serde(default, deserialize_with = "soft::int")] pub run_id: i64,
    /// Area id and name; the name is empty until the line that follows the area's.
    pub zones: Vec<(String, String)>,
    #[serde(deserialize_with = "soft::list")] pub ev: Vec<Event>,
    /// The last line kept, by the log's clock: one read back again counts once.
    #[serde(default, deserialize_with = "soft::int")] pub last_at: i64,
    /// Steps of the guide done, in their order: run time, step, its text.
    #[serde(default, deserialize_with = "soft::list", skip_serializing_if = "Vec::is_empty")] pub steps: Vec<(i64, usize, String)>,
    /// Made again from the log: run times are estimates between the splits.
    #[serde(default, skip_serializing_if = "is_no")] pub rebuilt: bool,
    /// Its AFK time is known.
    #[serde(default, skip_serializing_if = "is_no")] pub afk: bool,
}
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_no(b: &bool) -> bool { !b }

/// A newer app's file is not this one's to write over.
fn first_shape<'de, D: serde::Deserializer<'de>>(d: D) -> Result<i64, D::Error> { let v = i64::deserialize(d)?; if v == 1 { Ok(v) } else { Err(serde::de::Error::custom("another version's")) } }
impl Default for Timeline { fn default() -> Timeline { Timeline::new(0) } }

/// What a line of the log, or a step of the guide, puts in a run's timeline.
#[derive(Clone, PartialEq, Debug)]
pub enum Put { Area(String), Zone(String), Level(i64), Death, Afk(bool), Step(usize, String), Back(usize) }
#[derive(Clone, PartialEq, Debug)]
pub struct Note { pub run: i64, pub put: Put, /** The run's time, in milliseconds. */ pub ms: i64, /** The line's. */ pub at: i64 }

fn seconds(run_ms: f64) -> i64 { (half_up(run_ms / 1000.) as i64).max(0) }

impl Timeline {
    pub fn new(run_id: i64) -> Timeline { Timeline { v: 1, run_id, zones: vec![], ev: vec![], last_at: 0, steps: vec![], rebuilt: false, afk: true } }
    /// True when it changed anything.
    pub fn put(&mut self, n: &Note) -> bool {
        self.run_id = n.run;
        let ms = n.ms as f64;
        match &n.put {
            Put::Area(id) => self.area(id, ms, n.at),
            Put::Zone(name) => self.name(name, n.at),
            Put::Level(l) => self.level(*l, ms, n.at),
            Put::Death => self.death(ms, n.at),
            Put::Afk(on) => self.away(*on, ms, n.at),
            Put::Step(i, text) => self.step(*i, text, ms),
            Put::Back(i) => self.back_to(*i),
        }
    }

    fn zone(&mut self, id: &str) -> usize {
        self.zones.iter().position(|z| z.0 == id).unwrap_or_else(|| { self.zones.push((id.into(), String::new())); self.zones.len() - 1 })
    }
    fn afk_on(&self) -> bool { self.ev.iter().rev().find_map(|e| if let What::Afk(on) = e.what { Some(on) } else { None }).unwrap_or(false) }
    /// One step, from a line written at `at`. True when it changed anything.
    fn push(&mut self, what: What, run_ms: f64, at: i64) -> bool {
        let e = Event { t: seconds(run_ms), what };
        if (at == self.last_at && self.ev.last() == Some(&e)) || self.ev.len() >= MOST { return false }
        self.ev.push(e);
        self.last_at = at;
        true
    }
    fn area(&mut self, id: &str, run_ms: f64, at: i64) -> bool { at >= self.last_at && { let z = self.zone(id); self.push(What::Zone(z), run_ms, at) } }
    /// The name of the zone just entered.
    fn name(&mut self, name: &str, at: i64) -> bool {
        if at < self.last_at { return false }
        let Some(i) = self.ev.iter().rev().find_map(|e| if let What::Zone(i) = e.what { Some(i) } else { None }) else { return false };
        let Some(z) = self.zones.get_mut(i).filter(|z| z.1 != trim(name)) else { return false };
        z.1 = trim(name).into();
        self.last_at = at;
        true
    }
    fn level(&mut self, level: i64, run_ms: f64, at: i64) -> bool { at >= self.last_at && self.push(What::Level(level), run_ms, at) }
    fn death(&mut self, run_ms: f64, at: i64) -> bool { at >= self.last_at && self.push(What::Death, run_ms, at) }
    /// The game says it's on again when it was already.
    fn away(&mut self, on: bool, run_ms: f64, at: i64) -> bool { at >= self.last_at && self.afk_on() != on && self.push(What::Afk(on), run_ms, at) }

    /// A step of the guide done. Done again after a step back, it keeps the new time.
    fn step(&mut self, index: usize, text: &str, run_ms: f64) -> bool {
        let t = seconds(run_ms);
        match self.steps.iter().position(|s| s.1 == index) {
            Some(i) if self.steps[i].0 == t => return false,
            Some(i) => { self.steps.remove(i); }
            None if self.steps.len() >= MOST_STEPS => return false,
            None => {}
        }
        self.steps.push((t, index, woke_base::text::cut(trim(text), 80).into()));
        self.steps.sort_by_key(|s| s.1);
        true
    }
    /// Stepped back to `index`: it and those after it aren't done any more.
    fn back_to(&mut self, index: usize) -> bool {
        let had = self.steps.len();
        self.steps.retain(|s| s.1 < index);
        self.steps.len() != had
    }

    /// The levels, for the chart.
    pub fn levels(&self) -> Vec<(i64, i64)> { self.ev.iter().filter_map(|e| if let What::Level(l) = e.what { Some((e.t, l)) } else { None }).collect() }
    pub fn deaths(&self) -> usize { self.ev.iter().filter(|e| e.what == What::Death).count() }
}

// ---- a past run's, from the log ----

/// The run time at each time of the log: exact at the start and at each split (the
/// way into the act played next), straight lines between, so breaks spread over their act.
fn run_clock(run: &Run, lines: &[Heard]) -> impl Fn(i64) -> f64 + use<> {
    let mut points = vec![(run.started_at, 0)];
    let mut i = 0;
    for (k, s) in run.splits.iter().enumerate() {
        // Acts missed while the app was closed share the time of the level that filled them in: no way in is known.
        if run.splits.iter().filter(|o| o.total_ms == s.total_ms).count() > 1 { continue }
        let next = run.splits.get(k + 1).map(|n| n.act).or((run.act != s.act).then_some(run.act));
        while i < lines.len() && !next.map_or(lines[i].end, |n| lines[i].chapter == Some(n)) { i += 1 }
        let Some(l) = lines.get(i) else { break };
        let last = points[points.len() - 1];
        if l.at > last.0 && s.total_ms >= last.1 { points.push((l.at, s.total_ms)) }
    }
    let last = points[points.len() - 1];
    if let Some((at, end)) = run.ended_at.zip(end_sec(run)).filter(|(at, end)| *at > last.0 && end * 1000 >= last.1) { points.push((at, end * 1000)) }
    move |at| {
        let k = points.iter().skip(1).take_while(|p| p.0 <= at).count();
        let (w0, r0) = points[k];
        match points.get(k + 1) {
            None => (r0 + (at - w0).max(0)) as f64,
            Some((w1, r1)) => r0 as f64 + (at - w0) as f64 / (w1 - w0) as f64 * (r1 - r0) as f64,
        }
    }
}
struct Heard { at: i64, said: Option<Said>, chapter: Option<i64>, end: bool }

/// A past run's timeline from the log's lines written during it.
pub fn rebuild(run: &Run, raw: &[(&str, i64)], rules: Rules) -> Timeline {
    let mut tl = Timeline { rebuilt: true, ..Timeline::new(run.id) };
    // The log has whole seconds; a run started live begins a moment after its first zone's line.
    let lines: Vec<Heard> = raw.iter().filter(|l| l.1 >= run.started_at - 1000 && run.ended_at.is_none_or(|e| l.1 <= e)).map(|(line, at)| {
        let said = zone::read(line, rules == Rules::Poe2);
        let (chapter, end) = if let Some(Said::Area { id, .. }) = &said { (rules.chapter(id), rules.is_end(id)) } else { (None, false) };
        Heard { at: *at, said, chapter, end }
    }).collect();
    let clock = run_clock(run, &lines);
    let mine = |who: &str| !run.char_name.is_empty() && who == run.char_name;
    let (mut level, mut past_first, mut last) = (None, false, None);
    for Heard { at, said, chapter, end } in lines {
        let before = last.replace(at);
        match said {
            Some(Said::Area { id, .. }) => {
                // The first zone after act 1 is a new character's.
                if id == rules.first_area() && past_first { break }
                past_first |= chapter.is_some_and(|c| c != 1);
                tl.area(&id, clock(at), at);
                if end { break }
            }
            Some(Said::Zone(name)) => { tl.name(&name, at); }
            Some(Said::Level { who, level: l, .. }) if mine(&who) && level != Some(l) => { level = Some(l); tl.level(i64::from(l), clock(at), at); }
            Some(Said::Death(who)) if mine(&who) => { tl.death(clock(at), at); }
            Some(Said::Afk(on)) => { tl.away(on, clock(at), at); }
            // AFK ends at the game's last line: the time closed isn't AFK.
            Some(Said::Opening) => { let closed = before.unwrap_or(at).max(tl.last_at); tl.away(false, clock(closed), closed); }
            _ => {}
        }
    }
    tl
}

// ---- to look at ----

/// The run time a saved run ended at, in seconds.
pub fn end_sec(run: &Run) -> Option<i64> { run.finished.then(|| seconds(run.elapsed_ms.max(run.last_total()) as f64)) }

#[derive(Clone, PartialEq, Debug)]
pub struct Visit {
    pub area: String,
    pub name: String,
    pub act: Option<i64>,
    /// The area that ends the campaign.
    pub end: bool,
    pub town: bool,
    pub t: i64,
    /// Until the next zone. None for the last one of a run still going.
    pub dur: Option<i64>,
    /// On entering.
    pub level: Option<i64>,
    pub levels_up: usize,
    pub deaths: usize,
}
#[derive(Clone, PartialEq, Debug)]
pub struct ZoneSum { pub area: String, pub name: String, pub town: bool, pub visits: usize, pub sec: i64, pub deaths: usize, /** In the other run's same act. */ pub cmp_sec: Option<i64> }
#[derive(Clone, PartialEq, Debug)]
pub struct StepRow { pub index: usize, pub text: String, pub act: i64, pub t: i64, /** Since the step before. */ pub took: Option<i64>, pub cmp_took: Option<i64> }

/// The act you were in by the run's splits: a trip back to an earlier town counts toward the act you were doing.
fn act_at(run: &Run, t: i64, rules: Rules) -> i64 { run.splits.iter().find(|s| t < seconds(s.total_ms as f64)).map_or_else(|| rules.after_last_split(run), |s| s.act) }

/// A list by act, in the order played.
type ByAct<T> = Vec<(i64, Vec<T>)>;
fn act_list<T>(all: &mut ByAct<T>, act: i64) -> &mut Vec<T> {
    let i = all.iter().position(|a| a.0 == act).unwrap_or_else(|| { all.push((act, vec![])); all.len() - 1 });
    &mut all[i].1
}

/// Everything about one run a view asks, with its rules. `end`: the run time its last zone ends at.
#[derive(Clone)]
pub struct Review { pub run: Run, pub tl: Timeline, pub end: Option<i64>, pub rules: Rules }
impl Review {
    pub fn visits(&self) -> Vec<Visit> {
        let mut out: Vec<Visit> = vec![];
        let mut level = None;
        for e in &self.tl.ev {
            let last = out.last_mut();
            match e.what {
                What::Zone(i) => {
                    if let Some(v) = last { v.dur = Some((e.t - v.t).max(0)) }
                    let (area, name) = self.tl.zones.get(i).cloned().unwrap_or_default();
                    let town = self.rules.town_like(&area);
                    out.push(Visit { act: self.rules.chapter(&area), end: self.rules.is_end(&area), town, name: if name.is_empty() { area.clone() } else { name }, area, t: e.t, dur: None, level, levels_up: 0, deaths: 0 });
                }
                What::Level(l) => { level = Some(l); if let Some(v) = last { v.levels_up += 1 } }
                What::Death => if let Some(v) = last { v.deaths += 1 },
                What::Afk(_) => {}
            }
        }
        if let (Some(v), Some(end)) = (out.last_mut(), self.end) { v.dur = Some((end - v.t).max(0)) }
        out
    }
    /// The visits by act, without the area that ends the run, and without towns when those are left out.
    pub fn strips(&self, towns: bool) -> ByAct<Visit> {
        let mut out = vec![];
        for v in self.visits().into_iter().filter(|v| !v.end && (towns || !v.town)) { act_list(&mut out, act_at(&self.run, v.t, self.rules)).push(v) }
        out
    }
    fn sums(&self) -> ByAct<ZoneSum> {
        let mut out: ByAct<ZoneSum> = vec![];
        for v in self.visits().into_iter().filter(|v| !v.end) {
            let zones = act_list(&mut out, act_at(&self.run, v.t, self.rules));
            let i = zones.iter().position(|z| z.area == v.area).unwrap_or_else(|| { zones.push(ZoneSum { area: v.area, name: v.name, town: v.town, visits: 0, sec: 0, deaths: 0, cmp_sec: None }); zones.len() - 1 });
            let z = &mut zones[i];
            z.visits += 1;
            z.sec += v.dur.unwrap_or(0);
            z.deaths += v.deaths;
        }
        out
    }
    /// Time in each zone by act, in the order entered, beside the other run's.
    pub fn zones(&self, other: Option<&Review>) -> ByAct<ZoneSum> {
        let theirs = other.map(Review::sums).unwrap_or_default();
        let mut out = self.sums();
        for (act, zones) in &mut out {
            let Some(them) = theirs.iter().find(|t| t.0 == *act) else { continue };
            for z in zones { z.cmp_sec = them.1.iter().find(|o| o.area == z.area).map(|o| o.sec) }
        }
        out
    }
    fn step_times(&self) -> Vec<StepRow> {
        let mut before: Option<(i64, usize)> = None;
        self.tl.steps.iter().map(|(t, index, text)| {
            // Only right after the step before: a skipped one has no time, nor have steps passed in one jump.
            let took = before.replace((*t, *index)).filter(|b| b.1 + 1 == *index && *t > b.0).map(|b| t - b.0);
            StepRow { index: *index, text: text.clone(), act: act_at(&self.run, *t, self.rules), t: *t, took, cmp_took: None }
        }).collect()
    }
    /// The guide's steps done. Many share a text ("Logout"), so the nth goes with the other run's nth.
    pub fn steps(&self, other: Option<&Review>) -> Vec<StepRow> {
        fn nth(rows: &[StepRow]) -> Vec<(usize, String)> {
            let mut seen: HashMap<&str, usize> = HashMap::new();
            rows.iter().map(|r| { let n = seen.entry(&r.text).or_default(); *n += 1; (*n, r.text.clone()) }).collect()
        }
        let mut mine = self.step_times();
        let theirs = other.map(Review::step_times).unwrap_or_default();
        let theirs: HashMap<_, _> = nth(&theirs).into_iter().zip(theirs.iter().map(|r| r.took)).collect();
        for (r, key) in nth(&mine).into_iter().enumerate() { mine[r].cmp_took = theirs.get(&key).copied().flatten() }
        mine
    }
    /// Under the bars when none is pointed at: "22 zones · 3:10 in town · ☠ 2".
    pub fn summary(&self, deaths: usize) -> String {
        let visits = self.visits();
        let mut zones: Vec<&str> = visits.iter().filter(|v| !v.town).map(|v| v.area.as_str()).collect();
        zones.sort_unstable();
        zones.dedup();
        let mut out = format!("{} {}", zones.len(), if zones.len() == 1 { "zone" } else { "zones" });
        let town = town_sec(&visits);
        if town > 0 { out += &format!(" · {} in town", crate::words::clock(town * 1000)) }
        if deaths > 0 { out += &format!(" · ☠ {deaths}") }
        out
    }

    fn town_spans(&self) -> Spans { merged(self.visits().iter().filter(|v| v.town && !v.end).filter_map(|v| Some((v.t, v.t + v.dur?))).collect()) }
    /// One still on goes to the end.
    fn afk_spans(&self) -> Spans {
        let mut out = vec![];
        let mut on = None;
        for e in &self.tl.ev {
            match e.what { What::Afk(true) => { on.get_or_insert(e.t); } What::Afk(false) => if let Some(s) = on.take() { out.push((s, e.t)) }, _ => {} }
        }
        out.extend(on.zip(self.end));
        merged(out)
    }
    /// With the time left out gone: every step, split and the end come earlier by what was before them.
    pub fn without(&self, o: Leave) -> Review {
        let mut spans = if o.town { self.town_spans() } else { vec![] };
        if o.afk { spans.extend(self.afk_spans()) }
        let spans = merged(spans);
        let mut r = self.clone();
        if spans.is_empty() { return r }
        let cut = |t: i64| t - before(&spans, t as f64) as i64;
        let cut_ms = |ms: i64| half_up((ms as f64 / 1000. - before(&spans, ms as f64 / 1000.)) * 1000.) as i64;
        for e in &mut r.tl.ev { e.t = cut(e.t) }
        for s in &mut r.tl.steps { s.0 = cut(s.0) }
        r.run.elapsed_ms = cut_ms(r.run.elapsed_ms);
        for s in &mut r.run.splits { s.total_ms = cut_ms(s.total_ms) }
        for m in &mut r.run.marks { m.total_ms = cut_ms(m.total_ms) }
        r.end = r.end.map(cut);
        r
    }
    /// Time in one act, None where it can't be told.
    pub fn act_ms(&self, act: i64) -> Option<i64> { self.rules.segment(&self.run, act) }
}
pub fn town_sec(visits: &[Visit]) -> i64 { visits.iter().filter(|v| v.town).filter_map(|v| v.dur).sum() }

type Spans = Vec<(i64, i64)>;
fn merged(mut all: Spans) -> Spans {
    all.retain(|s| s.1 > s.0);
    all.sort_by_key(|s| s.0);
    let mut out: Spans = vec![];
    for s in all { match out.last_mut().filter(|l| s.0 <= l.1) { Some(l) => l.1 = l.1.max(s.1), None => out.push(s) } }
    out
}
/// Seconds of them before a run time.
fn before(spans: &Spans, t: f64) -> f64 { spans.iter().take_while(|s| (s.0 as f64) < t).map(|s| (s.1 as f64).min(t) - s.0 as f64).sum() }

/// Town and AFK time for a run timed before they were kept, from its timeline, as if
/// kept live. AFK stays unknown when that didn't have it. True when it changed the run.
pub fn fill_away(run: &mut Run, tl: &Timeline, rules: Rules) -> bool {
    if !tl.ev.iter().any(|e| matches!(e.what, What::Zone(_))) { return false }
    let end = end_sec(run).unwrap_or_else(|| seconds(run.elapsed_ms as f64));
    let r = Review { run: run.clone(), tl: tl.clone(), end: Some(end), rules };
    let town = r.town_spans();
    let afk = if tl.afk { r.afk_spans() } else { vec![] };
    let both = merged(town.iter().flat_map(|a| afk.iter().map(|b| (a.0.max(b.0), a.1.min(b.1)))).collect());
    let at = |spans: &Spans, ms: i64| Some(half_up(before(spans, ms as f64 / 1000.) * 1000.) as i64);
    let mut changed = false;
    let mut fill = |away: &mut crate::runs::Away, ms: i64| { (away.town_ms, away.afk_ms, away.both_ms) = (at(&town, ms), at(&afk, ms), at(&both, ms)); changed = true; };
    for Split { away, total_ms, .. } in &mut run.splits { if away.town_ms.is_none() || away.afk_ms.is_none() { fill(away, *total_ms) } }
    for m in &mut run.marks { if m.away.town_ms.is_none() { fill(&mut m.away, m.total_ms) } }
    if run.finished {
        if run.away.afk_ms.is_none_or(|ms| ms == 0 && !afk.is_empty()) { run.away.afk_ms = at(&afk, end * 1000); changed = true; }
        if run.away.both_ms.is_none_or(|ms| ms == 0 && !both.is_empty()) { run.away.both_ms = at(&both, end * 1000); changed = true; }
    }
    if !tl.afk && !run.afk_unknown { run.afk_unknown = true; changed = true }
    // Breaks spread over the act they were in, often onto a town: an estimate.
    if tl.rebuilt && !run.away_estimated { run.away_estimated = true; changed = true }
    changed
}
