//! Megalomaniac: its notables scored against a build's tags, and the trade search for the
//! ones picked (score.ts, cycle.ts, poe2/pool.ts).
use crate::tags::{Group, Tags};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use woke_base::num::half_up;
use woke_base::text::locale_cmp;
use woke_core::GameData;
use woke_price::filters::pick_list::stat_lines;

pub const NAME: &str = "Megalomaniac";
/// The trade site refuses a stat group with more filters than this.
pub const MAX_FILTERS: usize = 35;
/// A Megalomaniac has 3 notables.
pub const MAX_MUST: usize = 3;
/// PoE 2's "Allocates #": the notable's own number is its option. The site lists them as enchants.
const ALLOCATES: &str = "enchant.stat_2954116742";

#[derive(Clone, Debug, PartialEq)]
pub enum Find { Stat(String), Node(u64) }
#[derive(Clone, Debug)]
pub struct Notable { pub name: String, pub stats: Vec<String>, pub find: Find }
#[derive(Default)]
pub struct Pool { pub list: Vec<Notable>, /** Notables of the tree the trade site can't search for yet. */ pub unknown: usize }

/// PoE 1: any notable of a cluster jewel. `named`: its lines, by its name, without the keystones.
pub fn pool1<'a>(named: impl Iterator<Item = (&'a str, &'a [String])>, data: &GameData) -> Pool {
    let mut out = Pool::default();
    for (name, stats) in named {
        let id = data.stat_by_ref(&format!("1 Added Passive Skill is {name}")).and_then(|s| match s { woke_core::data::StatOrGroup::Stat(s) => Some(s.trade.ids.get("explicit")?.first()?.clone()), _ => None });
        match id { Some(id) => out.list.push(Notable { name: name.into(), stats: stats.iter().flat_map(|s| stat_lines(s)).collect(), find: Find::Stat(id) }), None => out.unknown += 1 }
    }
    out.list.sort_by(|a, b| locale_cmp(&a.name, &b.name));
    out
}
/// PoE 2: any notable of the tree but an ascendancy's or one that is only anointed.
pub fn pool2<'a>(notables: impl Iterator<Item = (u64, &'a str, &'a [String])>, data: &GameData) -> Pool {
    let options: HashSet<u64> = data.stat_by_ref("Allocates #").iter().flat_map(|s| s.stats()).flat_map(|s| &s.matchers).filter(|m| m.no_explicit != Some(true)).filter_map(|m| m.value).map(|v| v as u64).collect();
    let mut out = Pool::default();
    let mut had: HashSet<String> = HashSet::new();
    for (id, name, stats) in notables {
        if !options.contains(&id) { out.unknown += 1; continue }
        // Two of one name: the second shows its first line too.
        let name = if had.contains(name) { format!("{name} ({})", stats.first().map_or_else(|| id.to_string(), |s| s.split('\n').next().unwrap_or_default().to_string())) } else { name.to_string() };
        if !had.insert(name.clone()) { continue }
        out.list.push(Notable { name, stats: stats.iter().flat_map(|s| stat_lines(s)).collect(), find: Find::Node(id) });
    }
    out.list.sort_by(|a, b| locale_cmp(&a.name, &b.name));
    out
}

// ---- what a build has ----

/// What a build shows by itself. `main`: the gems its main skill is linked with.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Source { pub main: Vec<String>, pub gems: Vec<String>, pub stats: HashMap<String, f64> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found { pub found: Vec<&'static str>, pub main: Vec<&'static str> }

pub fn build_tags(s: &Source) -> Found {
    let tags = crate::tags::of(false);
    let (mut found, mut main): (HashSet<&str>, HashSet<&str>) = Default::default();
    for (i, t) in tags.list.iter().enumerate().filter(|(i, _)| tags.has_gems(*i)) {
        if s.main.iter().any(|g| tags.by_gem(i, g)) { main.insert(t.id); found.insert(t.id); } else if s.gems.iter().any(|g| tags.by_gem(i, g)) { found.insert(t.id); }
    }
    for of in [&mut main, &mut found] { if ["Fire", "Cold", "Lightning"].iter().any(|e| of.contains(e)) { of.insert("Elemental"); } }
    let n = |k: &str| s.stats.get(k).copied().unwrap_or(0.);
    if n("MinionTotalDPS") > n("CombinedDPS").max(n("TotalDPS")) { main.insert("Minions"); found.insert("Minions"); }
    if main.contains("Minions") { found.extend(["Minion damage", "Minion life"]) }
    if n("TotalDotDPS") > 0. && n("TotalDotDPS") >= n("TotalDPS") { found.insert("Damage over time"); }
    let (life, es) = (n("Life"), n("EnergyShield"));
    if life > 1. || es == 0. { found.insert("Life"); }
    if es > 0. && es >= life * 0.5 { found.insert("Energy shield"); }
    if life == 1. && es > 0. { found.insert("Chaos Inoculation"); }
    // In the list's own order, so the chips don't jump around between builds.
    let order = |ids: &HashSet<&str>| tags.list.iter().map(|t| t.id).filter(|id| ids.contains(id)).collect();
    Found { found: order(&found), main: order(&main) }
}

/// Tags you added to what was found, and those you took away.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Edits { pub add: Vec<String>, pub drop: Vec<String> }
/// The build's tags with their weight, the heaviest first: the main skill's count most.
pub fn weights(f: &Found, e: &Edits, tags: &Tags) -> Vec<(&'static str, f64)> {
    let mut out: Vec<(&'static str, f64)> = f.found.iter().filter(|id| !e.drop.iter().any(|d| d == *id)).map(|id| (*id, if f.main.contains(id) { 3. } else { 2. })).collect();
    for t in e.add.iter().filter_map(|id| tags.get(id)) { if !out.iter().any(|w| w.0 == t.id) { out.push((t.id, 2.)) } }
    out.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| tags.at(a.0).cmp(&tags.at(b.0))));
    out
}

// ---- the score ----

/// What a pool's lines name, read once: a click on a tag only adds up.
pub struct Read { pub pool: Pool, tags: &'static Tags, lit: Vec<Vec<Lit>> }
struct Lit { at: usize, minion: bool, own: bool }
#[derive(Clone, Debug)]
pub struct Scored { /** Its place in the pool. */ pub at: usize, pub tags: Vec<&'static str>, /** The build's tags it hits, strongest first. */ pub matched: Vec<&'static str>, /** Those that only light your own lines on a minion build. */ pub weak: Vec<&'static str>, score: f64, /** 0 to 100 in steps of 5: the best fit is 100. */ pub weight: f64 }
impl Read {
    pub fn new(pool: Pool, tags: &'static Tags) -> Read {
        let lit = pool.list.iter().map(|n| {
            let mut out: Vec<Lit> = vec![];
            for line in n.stats.iter().map(|l| l.to_lowercase()) {
                let (minion, defence) = (tags.minion(&line), tags.defence(&line));
                for (at, t) in tags.named(&line) {
                    if t.own && minion || t.damage && defence { continue }
                    match out.iter_mut().find(|l| l.at == at) { Some(l) => { l.minion |= minion; l.own |= !minion } None => out.push(Lit { at, minion, own: !minion }) }
                }
            }
            out
        }).collect();
        Read { pool, tags, lit }
    }
    pub fn tags(&self) -> &'static Tags { self.tags }
    pub fn of(&self, s: &Scored) -> &Notable { &self.pool.list[s.at] }
    /// How many notables each tag lights.
    pub fn counts(&self) -> BTreeMap<&'static str, usize> { let mut out = BTreeMap::new(); for l in self.lit.iter().flatten() { *out.entry(self.tags.list[l.at].id).or_default() += 1 } out }
    pub fn score(&self, weights: &[(&'static str, f64)]) -> Vec<Scored> {
        let weight = |id: &str| weights.iter().find(|w| w.0 == id).map_or(0., |w| w.1);
        let minions = weight("Minions") >= self.tags.minion_build;
        let mut rows: Vec<Scored> = self.lit.iter().enumerate().map(|(at, lit)| {
            let (mut hits, mut weak, mut score) = (vec![], vec![], 0.);
            for l in lit {
                let t = &self.tags.list[l.at];
                let w = weight(t.id);
                if w == 0. { continue }
                let off = t.damage && if minions { !l.minion } else { !l.own };
                let got = if off { weak.push(t.id); w * 0.25 } else { w };
                score += got;
                hits.push((t.id, got));
            }
            hits.sort_by(|a, b| b.1.total_cmp(&a.1));
            Scored { at, tags: lit.iter().map(|l| self.tags.list[l.at].id).collect(), matched: hits.iter().map(|h| h.0).collect(), weak, score, weight: 0. }
        }).collect();
        let best = rows.iter().map(|r| r.score).fold(0., f64::max);
        for r in &mut rows { if best > 0. { r.weight = half_up(r.score / best * 20.) * 5. } }
        // The pool is by name already.
        rows.sort_by(|a, b| b.score.total_cmp(&a.score));
        rows
    }
    /// The tags to choose from, by their group. `query`: in lower case.
    pub fn browse(&self, query: &str) -> Vec<(Group, Vec<(&'static str, usize)>)> {
        let n = self.counts();
        Group::ALL.into_iter().map(|g| (g, self.tags.list.iter().filter(|t| t.group == g && t.id.to_lowercase().contains(query)).filter_map(|t| Some((t.id, *n.get(t.id)?))).collect::<Vec<_>>())).filter(|g| !g.1.is_empty()).collect()
    }
}
/// What a new build has ticked: decent fits, at most a dozen. `rows` as scored.
pub fn default_on(rows: &[Scored]) -> HashSet<usize> { rows.iter().filter(|r| r.weight >= 40.).take(12).map(|r| r.at).collect() }

// ---- one click ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tick { Off, Want, Must }
/// Off, Want, Must, off. With as many musts as there is room for a Want goes back to off, and that is said.
pub fn next(t: Tick, musts: usize, most: usize) -> (Tick, bool) { match t { Tick::Off => (Tick::Want, false), Tick::Must => (Tick::Off, false), Tick::Want if musts >= most => (Tick::Off, true), Tick::Want => (Tick::Must, false) } }

// ---- the search ----

pub struct Pick<'a> { pub find: &'a Find, pub weight: f64, pub must: bool }
pub struct Rule { /** Else a count. */ pub weighted: bool, pub need: usize, pub least: f64, pub max_div: Option<f64> }

pub fn price_filter(max_div: Option<f64>) -> Option<Value> { max_div.filter(|m| *m > 0.).map(|m| json!({ "filters": { "price": { "max": num(m), "option": "divine" } } })) }
/// Whole numbers as such: that is how they stand in a link.
pub fn num(n: f64) -> Value { if n.fract() == 0. && n.abs() < 9e15 { json!(n as i64) } else { json!(n) } }
fn filter(p: &Pick, weight: bool) -> Value {
    let (id, option) = match p.find { Find::Stat(id) => (&**id, None), Find::Node(n) => (ALLOCATES, Some(*n)) };
    let mut value = serde_json::Map::new();
    if let Some(o) = option { value.insert("option".into(), o.into()); }
    if weight { value.insert("weight".into(), num(p.weight)); }
    if value.is_empty() { json!({ "id": id }) } else { json!({ "id": id, "value": value }) }
}
/// Every result has the musts; the count or the weights are about the rest.
pub fn query(picks: &[Pick], r: &Rule, poe2: bool) -> Value {
    let must: Vec<&Pick> = picks.iter().filter(|p| p.must).take(MAX_MUST).collect();
    let rest: Vec<&Pick> = picks.iter().filter(|p| !must.iter().any(|m| std::ptr::eq(*m, *p))).take(MAX_FILTERS - 2 * must.len()).collect();
    let mut stats = vec![];
    if !must.is_empty() { stats.push(json!({ "type": "and", "filters": must.iter().map(|p| filter(p, false)).collect::<Vec<_>>() })) }
    if r.weighted {
        stats.push(json!({ "type": "weight", "value": { "min": num(r.least) }, "filters": must.iter().chain(&rest).map(|p| filter(p, true)).collect::<Vec<_>>() }))
    } else {
        let left = r.need.min(3).saturating_sub(must.len());
        if left > 0 && !rest.is_empty() { stats.push(json!({ "type": "count", "value": { "min": left.min(rest.len()) }, "filters": rest.iter().map(|p| filter(p, false)).collect::<Vec<_>>() })) }
    }
    let mut q = json!({ "name": NAME, "type": if poe2 { "Diamond" } else { "Medium Cluster Jewel" }, "stats": stats });
    if let Some(p) = price_filter(r.max_div) { q["filters"] = json!({ "trade_filters": p }) }
    q
}
/// A weighted total that two good fits reach. `weights`: those ticked.
pub fn suggested(weights: impl Iterator<Item = f64>) -> f64 { let mut w: Vec<f64> = weights.collect(); w.sort_by(|a, b| b.total_cmp(a)); w.iter().take(2).sum() }
