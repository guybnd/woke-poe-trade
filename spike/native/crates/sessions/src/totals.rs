//! Farming's old sessions: totals, the average map, and the CSV. Ported from
//! analytics/stats.ts. Its Strategies tab is retired and has no part here.
use crate::rates::{self, RateTime};
use crate::saved::{More, each, no, num, num_or, soft, whole};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use woke_base::num::{median, round};

/// Priced once, when the session ended.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Loot {
    #[serde(rename = "type", deserialize_with = "soft")]
    pub kind: String,
    #[serde(deserialize_with = "soft")]
    pub name: String,
    #[serde(deserialize_with = "soft")]
    pub variant: String,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub qty: f64,
    /// Of one; none without a price.
    #[serde(deserialize_with = "soft", serialize_with = "num_or")]
    pub chaos: Option<f64>,
    /// Listed, but not counted.
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub out: bool,
    /// With your own price in `chaos`: the one it had. `Some(None)`: it had none.
    #[serde(deserialize_with = "was", serialize_with = "was_num", skip_serializing_if = "Option::is_none")]
    pub read: Option<Option<f64>>,
    #[serde(flatten)]
    pub more: More,
}
fn was<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Option<f64>>, D::Error> { Ok(Some(Value::deserialize(d)?.as_f64())) }
fn was_num<S: serde::Serializer>(v: &Option<Option<f64>>, s: S) -> Result<S::Ok, S::Error> { num_or(&v.flatten(), s) }
impl Loot {
    /// Yours for one; none: back to what it had.
    pub fn set_price(&mut self, chaos: Option<f64>) {
        match chaos {
            Some(c) => { self.read.get_or_insert(self.chaos); self.chaos = Some(c) }
            None => if let Some(was) = self.read.take() { self.chaos = was },
        }
    }
    fn same_as(&self, o: &Loot) -> bool { (&self.kind, &self.name, &self.variant, self.out, self.chaos, self.read) == (&o.kind, &o.name, &o.variant, o.out, o.chaos, o.read) }
}
pub fn value(loot: &[Loot]) -> f64 { loot.iter().filter(|l| !l.out).fold(0., |n, l| n + l.chaos.unwrap_or(0.) * l.qty) }

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Run {
    #[serde(deserialize_with = "soft")]
    pub area_id: String,
    #[serde(deserialize_with = "soft")]
    pub name: String,
    #[serde(deserialize_with = "whole")]
    pub level: i64,
    #[serde(deserialize_with = "whole")]
    pub entered_at: i64,
    #[serde(deserialize_with = "whole")]
    pub map_ms: i64,
    /// Elsewhere, until the next map.
    #[serde(deserialize_with = "whole")]
    pub other_ms: i64,
    #[serde(deserialize_with = "each")]
    pub loot: Vec<Loot>,
    /// Left out of the averages by you.
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub excluded: bool,
    #[serde(flatten)]
    pub more: More,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Imported { #[serde(deserialize_with = "soft", serialize_with = "num")] pub cost_chaos: f64, #[serde(deserialize_with = "soft", serialize_with = "num")] pub loot_chaos: f64 }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Session {
    #[serde(deserialize_with = "soft")]
    pub id: String,
    #[serde(deserialize_with = "soft")]
    pub league: String,
    #[serde(deserialize_with = "soft")]
    pub strategy: String,
    #[serde(deserialize_with = "whole")]
    pub started_at: i64,
    #[serde(deserialize_with = "whole")]
    pub ended_at: i64,
    #[serde(deserialize_with = "whole")]
    pub duration_ms: i64,
    /// Can be more than `runs`: those added by hand have no detail.
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub maps: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub cost_per_map_chaos: f64,
    /// From before the first map.
    #[serde(deserialize_with = "each")]
    pub loot: Vec<Loot>,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub extra_chaos: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num_or")]
    pub divine: Option<f64>,
    #[serde(deserialize_with = "each")]
    pub runs: Vec<Run>,
    /// From an older history still: totals only.
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub imported: Option<Imported>,
    #[serde(flatten)]
    pub more: More,
}

/// What amounts are shown in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Unit {
    /// At the session's own rate, else this one.
    Divine(Option<f64>),
    /// Chaos, or PoE 2's exalts at this rate.
    Small(f64),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Totals { pub loot: f64, pub cost: f64, pub profit: f64 }
/// A map, with its share of the hideout and of loot not tied to one; or a whole
/// session without detail.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece { pub profit: f64, pub ms: f64, pub at: i64, pub name: String }

impl Session {
    pub fn totals(&self) -> Totals {
        let (loot, cost) = match &self.imported {
            Some(i) => (i.loot_chaos, i.cost_chaos),
            None => (self.runs.iter().fold(value(&self.loot) + self.extra_chaos, |n, r| n + value(&r.loot)), self.cost_per_map_chaos * self.maps),
        };
        Totals { loot, cost, profit: loot - cost }
    }
    pub fn run_profit(&self, r: &Run) -> f64 { value(&r.loot) - self.cost_per_map_chaos }
    /// Chaos for one of the unit.
    pub fn rate(&self, unit: Unit) -> Option<f64> { match unit { Unit::Small(r) => Some(r), Unit::Divine(now) => self.divine.or(now) }.filter(|r| *r != 0.) }
    pub fn profit(&self, unit: Unit) -> Option<f64> { self.rate(unit).map(|r| self.totals().profit / r) }

    /// They add up to the session. `all`: maps you left out too. Hideout and AFK
    /// were kept as one time, so only `Play` leaves it out.
    pub fn pieces(&self, unit: Unit, time: RateTime, all: bool) -> Vec<Piece> {
        let Some(rate) = self.rate(unit) else { return vec![] };
        let total = self.totals().profit;
        if self.runs.is_empty() { return vec![Piece { profit: total / rate, ms: self.duration_ms as f64, at: self.ended_at, name: String::new() }] }
        let in_maps = time == RateTime::Play;
        let n = self.runs.len() as f64;
        let (ms, profit) = self.runs.iter().fold((0, 0.), |(ms, p), r| (ms + r.map_ms + r.other_ms, p + self.run_profit(r)));
        let more_ms = if in_maps { 0. } else { (self.duration_ms - ms).max(0) as f64 / n };
        let more = (total - profit) / n;
        self.runs.iter().filter(|r| all || !r.excluded).map(|r| Piece {
            profit: (self.run_profit(r) + more) / rate, ms: r.map_ms as f64 + if in_maps { 0. } else { r.other_ms as f64 } + more_ms, at: r.entered_at, name: r.name.clone(),
        }).collect()
    }
    pub fn per_hour(&self, unit: Unit, time: RateTime) -> Option<f64> {
        let (p, ms) = self.pieces(unit, time, true).iter().fold((0., 0.), |(p, ms), u| (p + u.profit, ms + u.ms));
        rates::per_hour(p, ms, rates::MIN_FARMING)
    }
    /// Far above its usual map: worth leaving out if it was once a league.
    pub fn is_big_drop(&self, run: usize) -> bool {
        let worth = value(&self.runs[run].loot);
        let others: Vec<f64> = self.runs.iter().enumerate().filter(|(i, _)| *i != run).map(|(_, r)| value(&r.loot)).collect();
        worth >= self.divine.unwrap_or(150.) && worth > median(&others).unwrap_or(0.).max(1.) * 8.
    }
    /// A loot line to another map, joined with the same one there.
    pub fn move_loot(&mut self, run: usize, line: usize, to: usize) {
        if to >= self.runs.len() || self.runs.get(run).is_none_or(|r| line >= r.loot.len()) { return }
        let l = self.runs[run].loot.remove(line);
        let there = &mut self.runs[to].loot;
        match there.iter_mut().find(|x| x.same_as(&l)) { Some(x) => x.qty += l.qty, None => there.push(l) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Range { Week, League, All }
impl Range {
    pub fn of(v: &Value) -> Range { match v.as_str() { Some("7d") => Range::Week, Some("all") => Range::All, _ => Range::League } }
    pub fn id(self) -> &'static str { match self { Range::Week => "7d", Range::League => "league", Range::All => "all" } }
}
/// A week is this league's week.
pub fn in_view(s: &Session, range: Range, league: &str, now: i64) -> bool { (range == Range::All || s.league == league) && (range != Range::Week || s.ended_at >= now - 7 * 86_400_000) }

#[derive(Clone, Debug, PartialEq)]
pub struct Tile { pub name: String, pub runs: usize, pub per_map: f64, pub typical: f64, pub minutes: f64, pub best: f64 }
/// By the map's name, over the sessions that have them one by one.
pub fn by_map<'a>(sessions: impl Iterator<Item = &'a Session>, unit: Unit, time: RateTime) -> Vec<Tile> {
    let mut groups: Vec<(String, Vec<f64>, f64)> = vec![];
    let mut at: std::collections::HashMap<String, usize> = Default::default();
    for u in sessions.filter(|s| !s.runs.is_empty()).flat_map(|s| s.pieces(unit, time, false)) {
        let i = *at.entry(u.name.clone()).or_insert_with(|| { groups.push((u.name.clone(), vec![], 0.)); groups.len() - 1 });
        groups[i].1.push(u.profit);
        groups[i].2 += u.ms;
    }
    let mut out: Vec<Tile> = groups.into_iter().map(|(name, p, ms)| {
        let n = p.len() as f64;
        Tile { name: if name.is_empty() { "Unknown map".into() } else { name }, runs: p.len(), per_map: p.iter().sum::<f64>() / n, typical: median(&p).unwrap_or(0.), minutes: ms / n / 60_000., best: p.iter().copied().fold(f64::NEG_INFINITY, f64::max) }
    }).collect();
    out.sort_by(|a, b| b.runs.cmp(&a.runs).then(b.per_map.total_cmp(&a.per_map)));
    out
}

/// A row for each map, or for a session without them. Chaos.
pub fn csv_rows(mut sessions: Vec<&Session>) -> Vec<Value> {
    sessions.sort_by_key(|s| s.started_at);
    let minutes = |ms: i64| number(round(ms as f64 / 6000.) / 10.);
    let iso = |ms: i64| woke_base::time::iso(ms);
    let mut out = vec![];
    for s in sessions {
        let mut row = |more: Value| {
            let mut m = Map::new();
            for (k, v) in [("league", json!(s.league)), ("strategy", json!(s.strategy)), ("session_start", json!(iso(s.started_at))), ("divine_chaos", s.divine.map_or(json!(""), number))] { m.insert(k.into(), v); }
            if let Value::Object(more) = more { m.extend(more) }
            out.push(Value::Object(m));
        };
        if s.runs.is_empty() {
            let t = s.totals();
            row(json!({ "map": "", "area_level": "", "entered": "", "minutes_in_map": "", "minutes_other": minutes(s.duration_ms), "loot_chaos": number(round(t.loot)), "cost_chaos": number(round(t.cost)), "profit_chaos": number(round(t.profit)), "left_out": "", "drops": "" }));
            continue
        }
        for r in &s.runs {
            let loot = value(&r.loot);
            row(json!({ "map": r.name, "area_level": r.level, "entered": iso(r.entered_at), "minutes_in_map": minutes(r.map_ms), "minutes_other": minutes(r.other_ms), "loot_chaos": number(round(loot)), "cost_chaos": number(round(s.cost_per_map_chaos)), "profit_chaos": number(round(loot - s.cost_per_map_chaos)), "left_out": if r.excluded { "yes" } else { "" }, "drops": drops(&r.loot) }));
        }
        // What isn't tied to a run, so that the rows add up.
        let (loose, cost) = (value(&s.loot) + s.extra_chaos, (s.maps - s.runs.len() as f64) * s.cost_per_map_chaos);
        if loose != 0. || cost != 0. {
            row(json!({ "map": "(not tied to a map)", "area_level": "", "entered": "", "minutes_in_map": "", "minutes_other": "", "loot_chaos": number(round(loose)), "cost_chaos": number(round(cost)), "profit_chaos": number(round(loose - cost)), "left_out": "", "drops": drops(&s.loot) }));
        }
    }
    out
}
fn number(x: f64) -> Value { if x.fract() == 0. && x.abs() < 9e15 { json!(x as i64) } else { json!(x) } }
fn drops(loot: &[Loot]) -> String {
    loot.iter().map(|l| format!("{}x {}{}{}", l.qty, l.name, if l.variant.is_empty() { String::new() } else { format!(" ({})", l.variant) }, if l.out { " (left out)" } else { "" })).collect::<Vec<_>>().join("; ")
}
