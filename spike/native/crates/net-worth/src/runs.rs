//! Runs of a strategy: what you made from a start on the chart to now, or to
//! Stop, with what it used up and what came in. A run's profit is what each
//! read of it counted, so purchases count as everywhere in Net worth. Costs
//! you type are for what the stash can't see; one takes over its item, whose
//! own change is then left out. Ported from net-worth/runs.ts.
use crate::baseline::Diff;
use crate::ledger::Point;
use crate::listed::Read;
use crate::marks::Times;
use crate::outside::{Arrival, Edit, Held, Mark, Sums, arrivals, of_tally};
use crate::price::Category;
use crate::rates::counted;
use crate::sale::has_word;
use indexmap::IndexMap;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Value, json};
use std::cmp::Ordering;
use woke_net::related::locale_cmp;
use woke_sessions::rates::{MIN_RUN, RateTime, per_hour};
use woke_sessions::saved::{More, each, no, num, num_or, rows, soft, whole, whole_or};

/// What one item did over the run.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Tally {
    #[serde(deserialize_with = "soft")]
    pub name: String,
    #[serde(deserialize_with = "soft")]
    pub icon: String,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub added: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub removed: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub added_chaos: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub removed_chaos: f64,
    /// A map, scarab or fragment: what a map costs.
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub cost: bool,
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub currency: bool,
    /// It had no price when it came: what you crafted, to price by hand.
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub unpriced: bool,
    /// Such a one that left with a price: never counted as a gain, so no loss.
    #[serde(deserialize_with = "soft", serialize_with = "num", skip_serializing_if = "zero")]
    pub priced_out_chaos: f64,
}
fn zero(n: &f64) -> bool { *n == 0. }
impl Tally {
    pub fn net(&self) -> f64 { self.added - self.removed }
    pub fn chaos(&self) -> f64 { self.added_chaos - self.removed_chaos }
    /// With your change: above 0 for what came in.
    pub fn worth(&self, e: Option<&Edit>) -> f64 {
        let was = self.chaos();
        let Some(e) = e else { return was };
        // One you made that left: what it sold for counts, not your price.
        if self.unpriced && self.net() <= 0. { return was }
        if e.out { return 0. }
        let sign = if was < 0. { -1. } else { 1. };
        sign * e.on(self.net().abs(), was.abs()).1
    }
}
/// What a map takes that the stash can't see: `qty` a map.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Cost {
    #[serde(deserialize_with = "soft")]
    pub id: String,
    /// The stash item it stands for.
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(deserialize_with = "soft")]
    pub name: String,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub qty: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub unit_chaos: f64,
    /// A batch of them, to say how many are left.
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub bought: Option<f64>,
    /// At the item's price at each read, until you type one or stop.
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub live: bool,
}
impl Cost {
    /// `runs`: maps and fights.
    pub fn of(&self, runs: f64) -> f64 { self.qty.max(0.) * self.unit_chaos.max(0.) * runs }
    pub fn left(&self, runs: f64) -> Option<f64> { self.bought.map(|b| (b - self.qty * runs).max(0.)) }
}
/// Paid once.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Once { #[serde(deserialize_with = "soft")] pub id: String, #[serde(deserialize_with = "soft")] pub name: String, #[serde(deserialize_with = "soft", serialize_with = "num")] pub chaos: f64 }
/// Put in by hand, from when that could be done.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Manual {
    #[serde(deserialize_with = "soft")]
    pub id: String,
    #[serde(deserialize_with = "soft")]
    pub name: String,
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub count: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub each: f64,
    /// "in" or "out".
    #[serde(deserialize_with = "soft")]
    pub side: String,
}
impl Manual {
    pub fn is_in(&self) -> bool { self.side == "in" }
    pub fn worth(&self) -> f64 { self.count.max(0.) * self.each.max(0.) }
}
/// What a stopped one keeps for the list of past runs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Final {
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub profit_chaos: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub maps: f64,
    /// Boss arenas; each is a run of the strategy, as a map is.
    #[serde(deserialize_with = "soft", serialize_with = "num", skip_serializing_if = "zero")]
    pub fights: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num_or")]
    pub per_map_chaos: Option<f64>,
    #[serde(deserialize_with = "soft", serialize_with = "num_or")]
    pub per_hour_chaos: Option<f64>,
    #[serde(deserialize_with = "soft", serialize_with = "num", skip_serializing_if = "zero")]
    pub faustus_chaos: f64,
    /// For when the chart no longer reaches back to its start.
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub stash_chaos: Option<f64>,
    /// Older ones have only the clock.
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub time: Option<Times>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Run {
    pub id: String,
    #[serde(deserialize_with = "soft")]
    pub league: String,
    pub name: String,
    /// The read it counts from.
    #[serde(deserialize_with = "whole")]
    pub start_at: i64,
    #[serde(deserialize_with = "whole_or", skip_serializing_if = "Option::is_none")]
    pub stopped_at: Option<i64>,
    /// "craft": a crafting session, with no maps.
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    pub tally: IndexMap<String, Tally>,
    /// Some of it is from the kept changes, which are each read's biggest only.
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub tally_partial: bool,
    /// The last read in the tally.
    #[serde(deserialize_with = "whole")]
    pub tally_at: i64,
    #[serde(deserialize_with = "each")]
    pub costs: Vec<Cost>,
    #[serde(deserialize_with = "each")]
    pub once: Vec<Once>,
    #[serde(rename = "final", deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub done: Option<Final>,
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub faustus: Option<Read>,
    /// What was up as it began.
    #[serde(deserialize_with = "each", skip_serializing_if = "Vec::is_empty")]
    pub start_listings: Vec<String>,
    #[serde(deserialize_with = "each", skip_serializing_if = "Vec::is_empty")]
    pub arrivals: Vec<Arrival>,
    #[serde(deserialize_with = "soft", skip_serializing_if = "IndexMap::is_empty")]
    pub sale_marks: IndexMap<String, Mark>,
    #[serde(deserialize_with = "each", skip_serializing_if = "Vec::is_empty")]
    pub held: Vec<Held>,
    /// Left by the run before, and which that was: it leaves it once.
    #[serde(deserialize_with = "each", skip_serializing_if = "Vec::is_empty")]
    pub carried: Vec<Held>,
    #[serde(deserialize_with = "each", skip_serializing_if = "Vec::is_empty")]
    pub carried_sales: Vec<String>,
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub carried_from: Option<String>,
    #[serde(deserialize_with = "soft", skip_serializing_if = "IndexMap::is_empty")]
    pub edits: IndexMap<String, Edit>,
    #[serde(deserialize_with = "each", skip_serializing_if = "Vec::is_empty")]
    pub manual: Vec<Manual>,
    #[serde(flatten)]
    pub more: More,
}
/// The file `<league>-runs`: the one going, and those over, newest first.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Runs { pub live: Option<Run>, pub done: Vec<Run> }
impl<'de> Deserialize<'de> for Runs {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Runs, D::Error> {
        let mut v = Value::deserialize(d)?;
        let is_run = |r: &Value| r["id"].is_string() && r["name"].is_string() && r["startAt"].is_number() && r["tally"].is_object() && r["costs"].is_array() && r["once"].is_array();
        let mut done: Vec<Value> = match v["done"].take() { Value::Array(l) => l.into_iter().filter(is_run).collect(), _ => vec![] };
        done.truncate(MOST);
        Ok(Runs { live: Some(v["live"].take()).filter(is_run).and_then(|r| serde_json::from_value(r).ok()), done: rows(done.into()) })
    }
}
impl Runs {
    pub fn all(&self) -> impl Iterator<Item = &Run> { self.live.iter().chain(&self.done) }
    pub fn find(&self, id: &str) -> Option<&Run> { self.all().find(|r| r.id == id) }
}
pub const MOST: usize = 50;
const ARRIVALS: usize = 400;

/// Maps you run plain, so one that comes in is a restock.
const PLAIN: [&str; 5] = ["Map", "Blighted Map", "Blight-ravaged Map", "Originator Map", "Memory-Influenced Map"];
fn digits(s: &str) -> bool { !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) }
/// `\bMap( \(|$)`.
fn is_map(name: &str) -> bool { name.match_indices("Map").any(|(at, _)| !name[..at].ends_with(crate::item::is_word) && (name[at + 3..].is_empty() || name[at + 3..].starts_with(" ("))) }
/// A Nightmare, a Valdo, a guardian's: one that comes in is a drop.
pub fn is_special_map(name: &str) -> bool {
    if !is_map(name) { return false }
    // A row's own tail: " (T16, rare)".
    let tail = |t: &str| t == "rare" || t == "magic" || t.strip_prefix('T').is_some_and(|t| digits(t.strip_suffix(", rare").or_else(|| t.strip_suffix(", magic")).unwrap_or(t)));
    let base = name.strip_suffix(')').and_then(|n| n.rsplit_once(" (")).filter(|x| tail(x.1)).map_or(name, |x| x.0);
    let bare = base.strip_suffix(')').and_then(|n| n.rsplit_once(" (Tier ")).filter(|x| digits(x.1)).map_or(base, |x| x.0);
    !PLAIN.contains(&bare)
}
/// Maps, scarabs and fragments; in PoE 2 waystones and tablets.
pub fn is_map_cost(name: &str, category: Option<Category>) -> bool { category == Some(Category::Fragments) || is_map(name) || has_word(name, "Waystone") }
/// Rows from before they knew their category.
fn named_currency(name: &str) -> bool { ["Orb", "Shard", "Scroll", "Splinter", "Fossil", "Resonator", "Catalyst", "Oil", "Essence", "Scarab", "Prism", "Bauble", "Whetstone", "Chisel", "Sextant"].iter().any(|w| has_word(name, w)) }

/// A price for a kit's line: its item's, else by its name.
pub type Prices<'a> = &'a dyn Fn(Option<&str>, &str) -> Option<f64>;
impl Run {
    pub fn new(id: String, league: &str, name: &str, start_at: i64) -> Run {
        let name = woke_base::text::trim(name);
        Run { id, league: league.into(), name: if name.is_empty() { "Run" } else { name }.into(), start_at, tally_at: start_at, ..Run::default() }
    }
    pub fn craft(&self) -> bool { self.kind.as_deref() == Some("craft") }
    /// After its start, up to its end.
    pub fn holds(&self, at: i64) -> bool { at > self.start_at && self.stopped_at.is_none_or(|s| at <= s) }
    fn typed(&self, key: &str) -> bool { self.costs.iter().any(|c| c.key.as_deref() == Some(key)) }
    fn edit(&self, key: &str) -> Option<&Edit> { self.edits.get(&of_tally(key)) }

    /// A read's changes. False: counted before, or not of this run.
    pub fn take(&mut self, d: &Diff) -> bool {
        if d.at <= self.tally_at || !self.holds(d.at) { return false }
        let new = |l: &crate::baseline::Change| Tally { name: l.name.clone(), icon: l.icon.clone(), ..Tally::default() };
        for (l, came) in d.added.iter().map(|l| (l, true)).chain(d.removed.iter().map(|l| (l, false))) {
            let t = self.tally.entry(l.key.clone()).or_insert_with(|| new(l));
            if !came && t.unpriced { t.removed += l.count; t.priced_out_chaos += l.chaos; continue }
            t.cost |= is_map_cost(&l.name, l.category);
            t.currency |= l.category == Some(Category::Currency);
            if came { t.added += l.count; t.added_chaos += l.chaos } else { t.removed += l.count; t.removed_chaos += l.chaos }
        }
        if self.craft() {
            for (l, came) in d.unpriced_in.iter().flatten().map(|l| (l, true)).chain(d.unpriced_out.iter().flatten().map(|l| (l, false))) {
                let t = self.tally.entry(l.key.clone()).or_insert_with(|| new(l));
                t.unpriced = true;
                *if came { &mut t.added } else { &mut t.removed } += l.count;
            }
        }
        self.tally_at = d.at;
        self.arrivals.extend(arrivals(d));
        self.arrivals.drain(..self.arrivals.len().saturating_sub(ARRIVALS));
        true
    }
    /// For a start in the past, from the changes the chart kept.
    pub fn take_all(&mut self, diffs: &[Diff]) {
        let mut all: Vec<&Diff> = diffs.iter().collect();
        all.sort_by_key(|d| d.at);
        for d in &all { self.take(d); }
        self.tally_partial = all.iter().any(|d| d.at > self.start_at);
    }
    /// With the reads between its end and the next one's start: what was
    /// collected or put away then isn't left to that one.
    pub fn with_gap(&self, diffs: &[Diff], at: i64) -> Run {
        let Some(stop) = self.stopped_at else { return self.clone() };
        let mut r = Run { stopped_at: Some(at), ..self.clone() };
        let mut gap: Vec<&Diff> = diffs.iter().filter(|d| d.at > stop && d.at <= at).collect();
        gap.sort_by_key(|d| d.at);
        for d in gap { r.take(d); }
        Run { stopped_at: Some(stop), ..r }
    }
    /// Today's price on the kit's live lines. True: one moved.
    pub fn relive(&mut self, price: Prices) -> bool {
        if self.stopped_at.is_some() { return false }
        let mut moved = false;
        for c in self.costs.iter_mut().filter(|c| c.live) {
            let Some(p) = price(c.key.as_deref(), &c.name).filter(|p| *p > 0. && (p - c.unit_chaos).abs() >= 1e-6) else { continue };
            (c.unit_chaos, moved) = (p, true);
        }
        moved
    }
    /// Your change to a row; none of it left: as it was read.
    pub fn change(&mut self, key: String, f: impl FnOnce(&mut Edit)) {
        let mut e = self.edits.shift_remove(&key).unwrap_or_default();
        f(&mut e);
        if e != Edit::default() { self.edits.insert(key, e); }
    }

    /// What its reads counted. One whose start the chart no longer has keeps what Stop saved.
    pub fn stash(&self, points: &[Point]) -> f64 {
        let kept = self.done.as_ref().and_then(|f| f.stash_chaos).filter(|_| self.stopped_at.is_some() && points.first().is_none_or(|p| p.at > self.start_at));
        kept.unwrap_or_else(|| points.iter().filter(|p| self.holds(p.at)).filter_map(Point::gain).sum())
    }
    fn kit(&self, runs: f64) -> f64 { self.costs.iter().map(|c| c.of(runs)).sum() }
    /// What went down of what maps take, without what you typed.
    fn used_up(&self, also: &[&str]) -> f64 {
        self.tally.iter().filter(|(k, t)| !self.typed(k) && (t.cost || also.contains(&k.as_str()) || is_map_cost(&t.name, None))).map(|(k, t)| (-t.worth(self.edit(k))).max(0.)).sum()
    }
    /// What a map or fight took. `also`: other rows that are a map's cost.
    pub fn cost_per_run(&self, runs: f64, also: &[&str]) -> Option<f64> { (runs > 0.).then(|| (self.kit(runs) + self.used_up(also)) / runs) }

    pub fn totals(&self, points: &[Point], maps: f64, fights: f64, now: i64, also: &[&str], outside: Sums) -> Totals {
        let runs = maps + fights;
        let stash = self.stash(points);
        let typed: indexmap::IndexSet<&str> = self.costs.iter().filter_map(|c| c.key.as_deref()).collect();
        let taken_over: f64 = typed.iter().filter_map(|k| self.tally.get(*k)).map(Tally::chaos).sum();
        let (cost, once) = (self.kit(runs), self.once.iter().map(|o| o.chaos.max(0.)).sum());
        let (mut edits, mut left_out) = (0., outside.left_out);
        for (k, t) in &self.tally {
            if let Some(e) = self.edit(k).filter(|_| !typed.contains(k.as_str())) {
                let was = t.chaos();
                edits += t.worth(Some(e)) - was;
                if e.out { left_out += was.abs() }
            }
        }
        edits += self.tally.values().map(|t| t.priced_out_chaos).sum::<f64>();
        let manual: f64 = self.manual.iter().map(|m| if m.is_in() { m.worth() } else { -m.worth() }).sum();
        let profit = stash - taken_over - cost - once - outside.before + edits + manual - outside.left_out_collected;
        let ms = (self.stopped_at.unwrap_or(now) - self.start_at).max(0) as f64;
        Totals {
            stash, cost, taken_over, once, before: outside.before, profit, faustus: outside.faustus, left_out, edits, manual, maps, fights, ms,
            per_map: (runs > 0.).then(|| profit / runs), cost_per_map: self.cost_per_run(runs, also), per_hour: per_hour(profit, ms, MIN_RUN),
        }
    }

    /// The one biggest thing that came in. Trade money and what maps take never
    /// are; a Mirror is.
    pub fn top_drop(&self) -> Option<Top> {
        let drop = |k: &str, t: &Tally| !(self.typed(k) || (t.cost || is_map_cost(&t.name, None)) && !is_special_map(&t.name) || (t.currency || named_currency(&t.name)) && !t.name.starts_with("Mirror"));
        let came = self.tally.iter().filter(|(k, t)| drop(k, t)).map(|(k, t)| (&t.name, t.worth(self.edit(k))));
        let mut top: Option<(&String, f64)> = None;
        for x in came.chain(self.manual.iter().filter(|m| m.is_in()).map(|m| (&m.name, m.worth()))) { if x.1 > top.map_or(0., |t| t.1) { top = Some(x) } }
        top.map(|(name, chaos)| Top { name: name.clone(), chaos })
    }

    /// What was used up, came in and was made, by the tally's keys, the biggest first.
    pub fn rows(&self) -> Rows<'_> {
        let mut r = Rows::default();
        for (k, t) in self.tally.iter().filter(|(k, _)| !self.typed(k)) {
            let c = t.chaos();
            if c <= -0.5 { r.used.push((k, t)) } else if c >= 0.5 { r.came.push((k, t)) }
            // One that sold or went is no longer among them.
            else if t.unpriced && t.net() > 0. { r.made.push((k, t)) }
        }
        r.used.sort_by(|a, b| a.1.chaos().total_cmp(&b.1.chaos()));
        r.came.sort_by(|a, b| b.1.chaos().total_cmp(&a.1.chaos()));
        r.made.sort_by(|a, b| locale_cmp(&a.1.name, &b.1.name));
        r
    }
    /// The maps and fights to show: a stopped one keeps what Stop saved, as the
    /// log may be gone since. `read`: what was read for it now.
    pub fn counts(&self, read: Option<(f64, f64)>) -> (f64, f64) {
        let (maps, fights) = read.unwrap_or_default();
        match self.done.as_ref().filter(|_| self.stopped_at.is_some()) { Some(f) => (f.maps.max(maps), f.fights.max(fights)), None => (maps, fights) }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Rows<'a> { pub used: Vec<(&'a str, &'a Tally)>, pub came: Vec<(&'a str, &'a Tally)>, pub made: Vec<(&'a str, &'a Tally)> }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Totals {
    pub stash: f64,
    /// Typed, and the stash's change it takes over.
    pub cost: f64,
    pub taken_over: f64,
    pub once: f64,
    pub before: f64,
    pub profit: f64,
    pub faustus: f64,
    pub left_out: f64,
    pub edits: f64,
    pub manual: f64,
    pub maps: f64,
    pub fights: f64,
    pub ms: f64,
    pub per_map: Option<f64>,
    pub cost_per_map: Option<f64>,
    /// By the clock.
    pub per_hour: Option<f64>,
}
impl Totals { pub fn runs(&self) -> f64 { self.maps + self.fights } pub fn total(&self) -> f64 { self.profit + self.faustus } }
/// The time a run is rated over. A crafting session's is its hideout's.
pub fn rated_ms(split: Option<Times>, clock: f64, time: RateTime, craft: bool) -> f64 {
    let time = if craft && time == RateTime::Play { RateTime::Hub } else { time };
    split.filter(|t| t.there() > 0. && time != RateTime::All).map_or(clock, |t| counted(t, time))
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Top { #[serde(deserialize_with = "soft")] pub name: String, #[serde(deserialize_with = "soft", serialize_with = "num")] pub chaos: f64 }
/// "Without it" is worth saying: a tenth of the profit, or a run that lost.
pub fn worth_without(top: Option<&Top>, profit: f64) -> bool { top.is_some_and(|t| t.chaos > 0. && (profit <= 0. || t.chaos >= profit * 0.1)) }
/// Too little to go by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Small { /** Under 30 maps. */ pub few: bool, /** One drop is over half the profit: its part. */ pub share: Option<f64> }
pub fn small(runs: f64, profit: f64, top: Option<&Top>) -> Option<Small> {
    if runs <= 0. { return None }
    let s = Small { few: runs < 30., share: top.filter(|t| profit > 0. && t.chaos > profit * 0.5).map(|t| (t.chaos / profit).min(1.)) };
    (s.few || s.share.is_some()).then_some(s)
}
pub fn count_label(maps: f64, fights: f64) -> String {
    let n = |n: f64, w: &str| format!("{} {w}{}", woke_net::js::num(n), if n == 1. { "" } else { "s" });
    if fights > 0. { if maps > 0. { format!("{} · {}", n(maps, "map"), n(fights, "fight")) } else { n(fights, "fight") } } else { n(maps, "map") }
}
pub fn unit_of(maps: f64, fights: f64) -> &'static str { if fights > 0. { if maps > 0. { "run" } else { "fight" } } else { "map" } }

// ---- past runs side by side ----

#[derive(Clone, Debug, PartialEq)]
pub struct Compared {
    /// A run's id, or its kind and name when they are added up.
    pub id: String,
    pub name: String,
    pub count: usize,
    pub craft: bool,
    pub start_at: i64,
    pub ms: f64,
    pub maps: f64,
    pub fights: f64,
    pub profit: f64,
    pub per_map: Option<f64>,
    pub per_hour: Option<f64>,
    pub cost_per_map: Option<f64>,
    pub top: Option<Top>,
    pub without_top: Option<f64>,
    pub small: Option<Small>,
}
impl Compared { pub fn runs(&self) -> f64 { self.maps + self.fights } }
/// A row each, newest first; `by_name`: those of a name added up.
pub fn compare<'a>(done: impl IntoIterator<Item = &'a Run>, time: RateTime, by_name: bool, also: &[&str]) -> Vec<Compared> {
    // With the time it's rated over and what it cost.
    let mut all: IndexMap<String, (Compared, f64, f64)> = IndexMap::new();
    for r in done {
        let (Some(f), Some(stopped)) = (&r.done, r.stopped_at) else { continue };
        let clock = (stopped - r.start_at).max(0) as f64;
        let runs = f.maps + f.fights;
        let id = if by_name { format!("{}:{}", r.kind.as_deref().unwrap_or("maps"), r.name) } else { r.id.clone() };
        let (a, rated, cost) = all.entry(id.clone()).or_insert_with(|| (Compared { id, name: r.name.clone(), count: 0, craft: r.craft(), start_at: r.start_at, ms: 0., maps: 0., fights: 0., profit: 0., per_map: None, per_hour: None, cost_per_map: None, top: None, without_top: None, small: None }, 0., 0.));
        a.count += 1;
        a.start_at = a.start_at.max(r.start_at);
        a.ms += clock;
        *rated += rated_ms(f.time, clock, time, r.craft());
        a.maps += f.maps;
        a.fights += f.fights;
        a.profit += f.profit_chaos;
        *cost += r.cost_per_run(runs, also).unwrap_or(0.) * runs;
        if let Some(t) = r.top_drop() && a.top.as_ref().is_none_or(|o| t.chaos > o.chaos) { a.top = Some(t) }
    }
    all.into_values().map(|(a, rated, cost)| {
        let runs = a.runs();
        let each = |c: f64| (runs > 0.).then(|| c / runs);
        Compared { per_map: each(a.profit), per_hour: per_hour(a.profit, rated, MIN_RUN), cost_per_map: each(cost), without_top: each(a.profit - a.top.as_ref().map_or(0., |t| t.chaos)), small: small(runs, a.profit, a.top.as_ref()), ..a }
    }).collect()
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum By { #[default] New, Maps, Profit, PerMap, PerHour, Cost, WithoutTop }
impl By {
    pub const ALL: [By; 7] = [By::New, By::Maps, By::Profit, By::PerMap, By::PerHour, By::Cost, By::WithoutTop];
    pub fn id(self) -> &'static str { ["new", "maps", "profit", "perMap", "perHour", "cost", "noTop"][self as usize] }
    /// The most first, for costs the least; without a figure last.
    pub fn sort(self, rows: &mut [Compared]) {
        let of = |r: &Compared| match self { By::New => Some(r.start_at as f64), By::Maps => Some(r.runs()), By::Profit => Some(r.profit), By::PerMap => r.per_map, By::PerHour => r.per_hour, By::Cost => r.cost_per_map, By::WithoutTop => r.without_top };
        rows.sort_by(|a, b| match (of(a), of(b)) { (Some(a), Some(b)) => { let o = a.partial_cmp(&b).unwrap_or(Ordering::Equal); if self == By::Cost { o } else { o.reverse() } } (a, b) => b.is_some().cmp(&a.is_some()) })
    }
}

// ---- small files, for the dock and the search ----

/// The file `<league>-run-glance`: the one going.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Glance {
    pub league: String,
    pub name: String,
    #[serde(deserialize_with = "whole")]
    pub start_at: i64,
    #[serde(deserialize_with = "whole")]
    pub at: i64,
    #[serde(serialize_with = "num")]
    pub profit_chaos: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub maps: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num", skip_serializing_if = "zero")]
    pub fights: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num_or")]
    pub per_hour_chaos: Option<f64>,
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub craft: bool,
    /// From its start to `time_to`, the last read, which the profit runs to.
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub time: Option<Times>,
    #[serde(deserialize_with = "whole_or", skip_serializing_if = "Option::is_none")]
    pub time_to: Option<i64>,
    #[serde(deserialize_with = "soft", serialize_with = "num_or")]
    pub cost_per_map_chaos: Option<f64>,
    #[serde(deserialize_with = "soft", serialize_with = "num_or")]
    pub divine: Option<f64>,
    #[serde(deserialize_with = "soft", serialize_with = "num", skip_serializing_if = "zero")]
    pub faustus_chaos: f64,
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub top: Option<Top>,
}
/// The file `<league>-run-board`: past runs by name, rated each way.
pub fn board(league: &str, done: &[Run]) -> Value {
    let [play, hub, all] = [RateTime::Play, RateTime::Hub, RateTime::All].map(|t| compare(done, t, true, &[]));
    let rows: Vec<Value> = all.into_iter().enumerate().map(|(i, r)| {
        let mut v = json!({ "name": r.name, "count": r.count, "maps": n(r.maps), "fights": n(r.fights), "profitChaos": n(r.profit), "perMapChaos": r.per_map.map(n), "perHour": { "play": play[i].per_hour.map(n), "hub": hub[i].per_hour.map(n), "all": r.per_hour.map(n) },
            "costPerMapChaos": r.cost_per_map.map(n), "perMapNoTopChaos": r.without_top.map(n), "small": r.small.is_some() });
        if r.craft { v["craft"] = true.into() }
        if let Some(t) = r.top { v["top"] = json!(t) }
        v
    }).collect();
    json!({ "league": league, "rows": rows })
}
fn n(x: f64) -> Value { serde_json::to_value(crate::baseline::Num(x)).unwrap_or_default() }
