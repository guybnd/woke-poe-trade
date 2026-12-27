//! What a run made that isn't in the stash: listed at Faustus, sold and not
//! collected, or held on you. Also what came into the stash but isn't the
//! run's. Ported from net-worth/faustus.ts.
use crate::baseline::Diff;
use crate::item::Item;
use crate::kinds::kindless;
use crate::runs::Run;
use crate::sale::{Rates, Sale};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use woke_net::prices::tags::{POE1_TAGS, is_listed};
use woke_sessions::saved::{no, num, num_or, soft, whole};

/// Currency that came into the stash at a read.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Arrival { #[serde(deserialize_with = "whole")] pub at: i64, #[serde(deserialize_with = "soft")] pub c: String, #[serde(deserialize_with = "soft", serialize_with = "num")] pub n: f64 }
/// Your word on a sale.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mark {
    /// From before the run, or not.
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub before: Option<bool>,
    /// Of runs from before the app saw it itself.
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub collected: bool,
}
/// Not in the stash, added by a hotkey.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Held {
    #[serde(deserialize_with = "soft")]
    pub id: String,
    /// The stash's own.
    #[serde(deserialize_with = "soft")]
    pub key: String,
    /// As listings and sales have it.
    #[serde(deserialize_with = "soft")]
    pub name: String,
    #[serde(deserialize_with = "soft")]
    pub icon: String,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub count: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub unit_chaos: f64,
    #[serde(deserialize_with = "whole")]
    pub at: i64,
    /// How many of its key had come in by then.
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub tally_added: f64,
    /// Of a rolled map, which is listed by a name of its own; with its tier.
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub map_tier: Option<f64>,
}
/// Your change to a row: not counted, another count, another price for each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Edit {
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub out: bool,
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub count: Option<f64>,
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub each: Option<f64>,
}
impl Edit {
    pub fn priced(&self) -> bool { self.count.is_some() || self.each.is_some() }
    /// The count and what it's worth.
    pub fn on(&self, count: f64, chaos: f64) -> (f64, f64) {
        if !self.priced() { return (count, chaos) }
        let n = self.count.unwrap_or(count);
        (n, n.max(0.) * self.each.unwrap_or(if count > 0. { chaos / count } else { chaos }).max(0.))
    }
}
pub fn of_item(id: &str) -> String { format!("item:{id}") }
pub fn of_held(id: &str) -> String { format!("held:{id}") }
pub fn of_tally(key: &str) -> String { format!("tally:{key}") }

/// A listing or a sale of the run.
#[derive(Clone, Debug, PartialEq)]
pub struct Row { pub item: Sale, pub chaos: Option<f64>, /** From before it. */ pub before: bool, pub collected: bool, pub out: bool, pub edited: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct HeldRow { pub item: Held, pub left: f64, /** Without your change. */ pub read: f64, pub chaos: f64, /** Left by the run before. */ pub carried: bool, pub out: bool, pub edited: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outside {
    pub listed: Vec<Row>,
    pub sold: Vec<Row>,
    pub held: Vec<HeldRow>,
    pub held_chaos: f64,
    pub listed_chaos: f64,
    /// Sold, not collected.
    pub waiting_chaos: f64,
    /// Of items from before the run, and collected: no profit of its.
    pub before_chaos: f64,
    pub left_out: f64,
    /// Of that, what the stash has counted.
    pub left_out_collected: f64,
    pub unpriced: usize,
}
impl Outside {
    pub fn faustus(&self) -> f64 { self.listed_chaos + self.waiting_chaos + self.held_chaos }
    pub fn sums(&self) -> Sums { Sums { before: self.before_chaos, faustus: self.faustus(), left_out_collected: self.left_out_collected, left_out: self.left_out } }
    /// What came in of sales from before the run, by the stash's row for it.
    pub fn before_by_key(&self) -> IndexMap<&'static str, (f64, f64)> {
        let mut out: IndexMap<&'static str, (f64, f64)> = IndexMap::new();
        for r in self.sold.iter().filter(|r| r.before && r.collected) {
            let (Some(c), Some(key)) = (r.chaos, orb(&r.item.price.currency)) else { continue };
            let e = out.entry(key).or_default();
            *e = (e.0 + r.item.price.amount, e.1 + c);
        }
        out
    }
}
/// The part of it a run's totals need.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sums { pub before: f64, pub faustus: f64, pub left_out_collected: f64, pub left_out: f64 }

/// The currencies a sale's money is told apart by, today's.
fn known() -> impl Iterator<Item = &'static (&'static str, &'static str)> { POE1_TAGS.iter().filter(|t| matches!(t.0, "chaos" | "divine") || is_listed(t.0, false)) }
fn orb(tag: &str) -> Option<&'static str> { known().find(|t| t.0 == tag).map(|t| t.1) }
fn tag(orb: &str) -> Option<&'static str> { known().find(|t| t.1 == orb).map(|t| t.0) }
/// PoE 2's rows go by more than the name: "5||Divine Orb".
fn orb_of(key: &str) -> &str { key.strip_prefix("5|").and_then(|k| k.rsplit('|').next()).unwrap_or(key) }
/// The currency a read brought, less what it took.
pub fn arrivals(d: &Diff) -> Vec<Arrival> {
    let mut net: IndexMap<&str, f64> = IndexMap::new();
    for (l, sign) in d.added.iter().map(|l| (l, 1.)).chain(d.removed.iter().map(|l| (l, -1.))) { if let Some(c) = tag(orb_of(&l.key)) { *net.entry(c).or_default() += sign * l.count } }
    net.into_iter().filter(|x| x.1 > 0.).map(|(c, n)| Arrival { at: d.at, c: c.into(), n }).collect()
}

impl Run {
    pub fn is_before(&self, s: &Sale) -> bool { self.sale_marks.get(&s.id).and_then(|m| m.before).unwrap_or_else(|| self.start_listings.contains(&s.id) || self.carried_sales.contains(&s.id)) }
    /// How many of its key the reads saw come in. One held from before each kind
    /// had its own key is any of them.
    fn tallied(&self, key: &str) -> f64 {
        if kindless(key) != Some(key) { return self.tally.get(key).map_or(0., |t| t.added) }
        self.tally.iter().filter(|(k, _)| kindless(k) == Some(key)).map(|(_, t)| t.added).sum()
    }
}
fn is_held(o: &Sale, h: &Held) -> bool {
    let Some(base) = h.base.as_deref().filter(|b| !b.is_empty()) else { return o.title() == h.name };
    let i = Item { type_line: o.type_line.clone(), base_type: o.base_type.clone(), frame: o.frame, map_tier: o.map_tier, mods: o.mods(), ..Item::default() };
    i.is_rolled_map() && i.map_base() == base && !h.map_tier.zip(o.map_tier).is_some_and(|(a, b)| a != b)
}
struct Left<'a> { item: &'a Held, left: f64, stashed: f64, carried: bool }
/// What is left of each: a read that saw its key come in after, or a listing or
/// sale of the name, takes it. Those carried go first; each listing takes one.
fn left<'a, 'b>(run: &'a Run, held: &'a [Held], others: &[&'b Sale]) -> (Vec<Left<'a>>, HashSet<&'b str>) {
    let mut others = others.to_vec();
    others.sort_by_key(|o| o.at);
    let all: Vec<(&Held, bool)> = run.carried.iter().map(|h| (h, true)).chain(held.iter().map(|h| (h, false))).collect();
    // One held without its kind takes any kind's, so those that know theirs go first.
    let any = |h: &Held| kindless(&h.key) == Some(h.key.as_str());
    let (mut taken, mut by_kinds): (HashMap<&str, f64>, HashMap<&str, f64>) = Default::default();
    let mut stashed = vec![0.; all.len()];
    let order = (0..all.len()).filter(|i| !any(all[*i].0)).chain((0..all.len()).filter(|i| any(all[*i].0)));
    for i in order {
        let (h, carried) = all[i];
        let prior = taken.get(h.key.as_str()).copied().unwrap_or(0.);
        let from = if carried { prior } else { prior.max(h.tally_added) };
        let took = if any(h) { by_kinds.get(h.key.as_str()).copied().unwrap_or(0.) } else { 0. };
        stashed[i] = h.count.min((run.tallied(&h.key) - took - from).max(0.));
        taken.insert(&h.key, from + stashed[i]);
        if let Some(family) = kindless(&h.key).filter(|_| !any(h)) { *by_kinds.entry(family).or_default() += stashed[i] }
    }
    let mut used = HashSet::new();
    let rows = all.into_iter().zip(stashed).map(|((item, carried), stashed)| {
        let mut left = item.count - stashed;
        for o in &others {
            if left <= 0. { break }
            if used.contains(o.id.as_str()) || !is_held(o, item) || !carried && o.at <= item.at { continue }
            used.insert(o.id.as_str());
            left -= left.min(o.stack);
        }
        Left { item, left, stashed, carried }
    }).collect();
    (rows, used)
}
/// The sales whose currency came into the stash: each arrival covers whole
/// ones from before it, the oldest first, while it has enough for the next.
fn collected<'a>(run: &'a Run, sales: &[&'a Sale]) -> HashSet<&'a str> {
    let mut got: HashSet<&str> = run.sale_marks.iter().filter(|(_, m)| m.collected).map(|(id, _)| id.as_str()).collect();
    let mut by_time = sales.to_vec();
    by_time.sort_by_key(|s| s.at);
    let mut arrivals: Vec<&Arrival> = run.arrivals.iter().collect();
    arrivals.sort_by_key(|a| a.at);
    for a in arrivals {
        let mut left = a.n;
        for s in by_time.iter().take_while(|s| s.at < a.at) {
            if s.price.currency != a.c || got.contains(s.id.as_str()) { continue }
            if s.price.amount > left { break }
            got.insert(&s.id);
            left -= s.price.amount;
        }
    }
    got
}

pub fn of(run: &Run, sales: &[Sale], rates: &Rates) -> Outside {
    let mut sold: Vec<&Sale> = sales.iter().filter(|s| run.holds(s.at) || run.carried_sales.contains(&s.id) && s.at <= run.start_at).collect();
    sold.sort_by_key(|s| std::cmp::Reverse(s.at));
    let sold_ids: HashSet<&str> = sold.iter().map(|s| s.id.as_str()).collect();
    // One listed as it began got a new price, which moves its time.
    let listings: Vec<&Sale> = run.faustus.iter().flat_map(|f| &f.listings).filter(|l| run.holds(l.at) && !sold_ids.contains(l.id.as_str()) && !run.start_listings.contains(&l.id)).collect();
    // What was listed before the run takes nothing held in it.
    let others: Vec<&Sale> = listings.iter().copied().chain(sold.iter().copied().filter(|s| run.holds(s.at) && !run.is_before(s))).collect();
    let (held, _) = left(run, &run.held, &others);
    let carried_used = left(run, &[], &others).1;
    let mut listed: Vec<&Sale> = listings.into_iter().filter(|l| !carried_used.contains(l.id.as_str())).collect();
    listed.sort_by_key(|l| std::cmp::Reverse(l.at));
    let got = collected(run, &sold);
    let mut o = Outside::default();
    let mut row = |s: &Sale, is_sale: bool| {
        let read = if is_sale { rates.sold(s) } else { rates.chaos(&s.price) };
        let collected = is_sale && got.contains(s.id.as_str());
        let before = is_sale && run.sale_marks.get(&s.id).and_then(|m| m.before).unwrap_or_else(|| run.is_before(s) || carried_used.contains(s.id.as_str()));
        // What the stash got is what a collected one made: it can only be left out.
        let e = run.edits.get(&of_item(&s.id)).filter(|_| !before);
        let priced = !collected && (read.is_some() || e.is_some_and(|e| e.each.is_some()));
        let chaos = if priced { Some(e.copied().unwrap_or_default().on(s.stack, read.unwrap_or(0.)).1) } else { read };
        if chaos.is_none() { o.unpriced += 1 }
        Row { item: s.clone(), chaos, before, collected, out: e.is_some_and(|e| e.out), edited: priced && e.is_some_and(Edit::priced) }
    };
    let (listed, sold): (Vec<Row>, Vec<Row>) = (listed.into_iter().map(|l| row(l, false)).collect(), sold.into_iter().map(|s| row(s, true)).collect());
    for r in &listed { *if r.out { &mut o.left_out } else { &mut o.listed_chaos } += r.chaos.unwrap_or(0.) }
    for r in &sold {
        let c = r.chaos.unwrap_or(0.);
        if r.before { if r.collected { o.before_chaos += c } }
        else if r.out { o.left_out += c; if r.collected { o.left_out_collected += c } }
        else if !r.collected { o.waiting_chaos += c }
    }
    for h in held {
        let e = run.edits.get(&of_held(&h.item.id)).filter(|_| !h.carried).copied().unwrap_or_default();
        let (count, chaos) = if h.left > 0. { e.on(h.left, h.left * h.item.unit_chaos) } else { (0., 0.) };
        // One carried that came in: the stash counted it, the run shouldn't.
        if h.carried { o.before_chaos += h.stashed * h.item.unit_chaos } else if e.out { o.left_out += chaos } else { o.held_chaos += chaos }
        if h.left > 0. { o.held.push(HeldRow { item: h.item.clone(), left: count, read: h.left, chaos, carried: h.carried, out: e.out, edited: e.priced() }) }
    }
    Outside { listed, sold, ..o }
}

/// What was up as a run began: what the read has from by then, and as it holds
/// a hundred at most, what the listings were first seen with by then.
pub fn at_start(read: &[Sale], first_seen: &IndexMap<String, i64>, at: i64) -> Vec<String> {
    let mut ids: indexmap::IndexSet<String> = read.iter().filter(|l| l.at <= at).map(|l| l.id.clone()).collect();
    ids.extend(first_seen.iter().filter(|x| *x.1 <= at).map(|x| x.0.clone()));
    ids.into_iter().collect()
}
/// What a run that ended leaves to the next: held and not come in, sold and not
/// collected. Only its own.
pub fn left_over(run: &Run, sales: &[Sale], rates: &Rates) -> (Vec<Held>, Vec<String>) {
    let o = of(run, sales, rates);
    (o.held.into_iter().filter(|h| !h.carried && h.item.unit_chaos > 0.).map(|h| Held { count: h.read, tally_added: 0., ..h.item }).collect(),
        o.sold.into_iter().filter(|r| !r.collected && !r.before && run.holds(r.item.at)).map(|r| r.item.id).collect())
}
