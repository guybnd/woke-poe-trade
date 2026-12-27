//! What you have for sale and hasn't sold: how long each has been up, what it
//! asks against poe.ninja, where that ranks among other sellers', and the price
//! you mean to set. Ported from net-worth/pending.ts, pending-glance.ts,
//! cheapest.ts and faustus.ts.
use crate::item::is_unique;
use crate::ledger::DAY_MS;
use crate::sale::{Kind, Place, Price, Rates, Sale, versus};
use indexmap::IndexMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use woke_net::js::{date_parse, round, text};
use woke_net::prices::tags::ROLLED_UNIQUES;
use woke_net::trade::listing::Listing;
use woke_sessions::saved::{More, each, no, num, soft, whole};

/// A read of your listings. `more`: it stopped at a hundred.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Read { #[serde(deserialize_with = "whole")] pub at: i64, #[serde(deserialize_with = "each")] pub listings: Vec<Sale>, #[serde(deserialize_with = "soft", skip_serializing_if = "no")] pub more: bool }

/// The file `<league>-pending`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Listed {
    #[serde(deserialize_with = "soft")]
    pub league: String,
    #[serde(deserialize_with = "whole")]
    pub read_at: i64,
    #[serde(deserialize_with = "each")]
    pub listings: Vec<Sale>,
    /// When each was first up: a new price moves the trade site's own time.
    #[serde(deserialize_with = "times")]
    pub first_seen: IndexMap<String, i64>,
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub more: bool,
}
fn times<'de, D: Deserializer<'de>>(d: D) -> Result<IndexMap<String, i64>, D::Error> {
    Ok(match Value::deserialize(d)? { Value::Object(o) => o.into_iter().filter_map(|(k, v)| Some((k, v.as_f64()? as i64))).collect(), _ => IndexMap::new() })
}
/// First times kept of those past the newest hundred.
const KEPT: usize = 500;
/// Read by itself at most this often, on entering your hideout.
pub const REFRESH: i64 = 30 * 60_000;
/// Not this soon after a search of your own.
pub const AFTER_SEARCH: i64 = 60_000;
pub const STALE_DAYS: f64 = 3.;

impl Listed {
    /// Nothing, when the file is another league's.
    pub fn of(self, league: &str) -> Listed { if self.league == league { self } else { Listed::default() } }
    /// Read at least once.
    pub fn known(&self) -> bool { !self.league.is_empty() }
    pub fn first(&self, l: &Sale) -> i64 { self.first_seen.get(&l.id).copied().unwrap_or(l.at) }

    /// A new read: each keeps the first time it was seen, and what is gone from
    /// it (sold, or taken down) goes. One older than what is here changes nothing.
    pub fn merge(&self, league: &str, read: Read) -> Listed {
        let old = Some(self).filter(|o| o.league == league);
        if old.is_some_and(|o| read.at < o.read_at) { return self.clone() }
        let mut first_seen = IndexMap::new();
        // The older ones weren't in it: a new price that brings one back doesn't make it new.
        if let (true, Some(o)) = (read.more, old) {
            let oldest = read.listings.iter().map(|l| l.at).min().unwrap_or(i64::MAX);
            let mut kept: Vec<(&String, i64)> = o.first_seen.iter().map(|(id, at)| (id, *at)).filter(|x| x.1 < oldest).collect();
            kept.sort_by_key(|x| std::cmp::Reverse(x.1));
            first_seen.extend(kept.into_iter().take(KEPT).map(|(id, at)| (id.clone(), at)));
        }
        for l in &read.listings { first_seen.insert(l.id.clone(), old.and_then(|o| o.first_seen.get(&l.id)).copied().unwrap_or(l.at).min(l.at)); }
        Listed { league: league.into(), read_at: read.at, listings: read.listings, first_seen, more: read.more }
    }
    pub fn sold<'a>(&'a self, sales: &'a [Sale]) -> HashSet<&'a str> { sold_of(|id| self.first_seen.get(id).copied(), sales) }

    /// What was at Faustus at each time, from before reads kept it: from when a
    /// listing was first seen until it sold.
    pub fn at_times(&self, sales: &[Sale], rates: &Rates, worth: impl Fn(&Sale) -> f64, times: &[i64]) -> Vec<f64> {
        let sold = self.sold(sales);
        let mut by: HashMap<&str, &Sale> = HashMap::new();
        for s in sales.iter().filter(|s| sold.contains(s.id.as_str())) { by.entry(&s.id).or_insert(s); }
        let spans: Vec<(i64, i64, f64)> = self.listings.iter().map(|l| {
            let s = by.get(l.id.as_str());
            (self.first(l), s.map_or(i64::MAX, |s| s.at), s.and_then(|s| rates.sold(s)).unwrap_or_else(|| worth(l)))
        }).collect();
        times.iter().map(|t| spans.iter().filter(|s| s.0 <= *t && *t < s.1).map(|s| s.2).sum()).collect()
    }
}
/// The ids sold after they were first up. The two times can be a little apart.
fn sold_of<'a>(first: impl Fn(&str) -> Option<i64>, sales: &'a [Sale]) -> HashSet<&'a str> {
    sales.iter().filter(|s| first(&s.id).is_some_and(|f| s.at >= f - 60_000)).map(|s| s.id.as_str()).collect()
}

/// How far poe.ninja's price is one for yours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trust {
    /// One price for all of it.
    Sure,
    /// Its rolls, its corruption or a thin market move it.
    Rough,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ninja { pub chaos: f64, pub thin: bool, pub version: Version }
/// Whose price poe.ninja's is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Version {
    /// One of several by that name: an ask far over it is most likely another's.
    #[default]
    Any,
    /// Of just this one, by its base: an ask far over it is only too much.
    Own,
    /// Of the plain one. Yours is on a base poe.ninja has no price for.
    Plain,
    /// Of one without extra sockets.
    Sockets,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// Its place in the listings.
    pub at: usize,
    pub first: i64,
    pub age: i64,
    pub stale: bool,
    /// What it asks. None: in a currency with no price.
    pub chaos: Option<f64>,
    /// poe.ninja's for all of it.
    pub ninja: Option<f64>,
    pub versus: Option<f64>,
    pub trust: Option<Trust>,
    pub thin: bool,
    pub version: Version,
}
impl Row {
    /// What it counts for: a price to be sure of, never over what it asks, else that.
    pub fn worth(&self) -> f64 {
        let ask = self.chaos.unwrap_or(0.);
        match self.ninja.filter(|_| self.trust == Some(Trust::Sure)) { Some(n) => if ask == 0. { n } else { n.min(ask) }, None => ask }
    }
}
fn rolled(l: &Sale) -> bool { ROLLED_UNIQUES.contains(&l.name.as_str()) || ROLLED_UNIQUES.contains(&l.type_line.as_str()) }
/// A unique or a relic. A supporter's foil isn't told apart here.
fn unique(l: &Sale) -> bool { is_unique(l.frame) && l.frame != 10 }
pub fn trust(l: &Sale, n: Option<Ninja>) -> Option<Trust> {
    let n = n.filter(|n| n.chaos > 0.)?;
    Some(if unique(l) && (rolled(l) || l.corrupted) || n.thin { Trust::Rough } else { Trust::Sure })
}
/// How many it has, of gear whose mods were kept.
pub fn sockets(l: &Sale) -> usize { l.tip.as_ref().and_then(|t| t["sockets"].as_array()).map_or(0, Vec::len) }
/// `versus` with no top to it.
fn over(chaos: Option<f64>, ninja: Option<f64>, stack: f64) -> Option<f64> { Some(chaos? / (ninja.filter(|n| *n > 0.)? * stack.max(1.)) - 1.).filter(|v| *v >= -0.8) }
fn stale(age: i64, days: f64) -> bool { age as f64 >= days.max(1.) * DAY_MS as f64 }
pub fn rows(doc: &Listed, sales: &[Sale], rates: &Rates, mut ninja: impl FnMut(&Sale) -> Option<Ninja>, now: i64, stale_days: f64) -> Vec<Row> {
    let sold = doc.sold(sales);
    doc.listings.iter().enumerate().filter(|(_, l)| !sold.contains(l.id.as_str())).map(|(at, l)| {
        let first = doc.first(l);
        let age = (now - first).max(0);
        let chaos = rates.chaos(&l.price);
        let n = ninja(l).filter(|n| n.chaos > 0.);
        let (version, sure) = (n.map_or(Version::Any, |n| n.version), trust(l, n) == Some(Trust::Sure));
        let v = match version {
            Version::Plain | Version::Sockets => None,
            Version::Own if sure => over(chaos, n.map(|n| n.chaos), l.stack),
            _ => versus(chaos, n.map(|n| n.chaos), l.stack),
        };
        // So far off that it is most likely another version's.
        let trust = if n.is_some() && v.is_none() && chaos.is_some() { Some(Trust::Rough) } else { trust(l, n) };
        Row { at, first, age, stale: stale(age, stale_days), chaos, ninja: n.map(|n| n.chaos * l.stack.max(1.)), versus: v, trust, thin: n.is_some_and(|n| n.thin), version }
    }).collect()
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Totals { pub count: usize, pub asks: f64, pub worth: f64, pub stale: usize, pub stale_chaos: f64, pub unpriced: usize }
impl Totals {
    pub fn of<'a>(rows: impl IntoIterator<Item = &'a Row>) -> Totals {
        let mut t = Totals::default();
        for r in rows {
            let ask = r.chaos.unwrap_or(0.);
            t.count += 1;
            t.unpriced += r.chaos.is_none() as usize;
            t.asks += ask;
            t.worth += r.worth();
            if r.stale { t.stale += 1; t.stale_chaos += ask }
        }
        t
    }
}
/// Stale ones first, the oldest on top; then the rest, the newest first.
pub fn sort(rows: &mut [Row]) { rows.sort_by(|a, b| b.stale.cmp(&a.stale).then(if a.stale { a.first.cmp(&b.first) } else { b.first.cmp(&a.first) })) }
/// "12m", "30h", "3d".
pub fn age(ms: i64) -> String {
    let h = ms / 3_600_000;
    if h < 1 { format!("{}m", round(ms as f64 / 60_000.).max(1.)) } else if h < 48 { format!("{h}h") } else { format!("{}d", h / 24) }
}

// ---- small files: what is up, and what each counts for ----

/// The file `<league>-pending-glance`: the dock counts the stale ones by it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Glance { #[serde(deserialize_with = "soft")] pub league: String, #[serde(deserialize_with = "whole")] pub read_at: i64, #[serde(deserialize_with = "each")] pub items: Vec<Up> }
/// `[id, first seen, amount, currency]`; older files lack the price.
#[derive(Clone, Debug, PartialEq)]
pub struct Up { pub id: String, pub first: i64, pub price: Option<Price> }
impl Serialize for Up {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match &self.price { Some(p) => (&self.id, self.first, crate::baseline::Num(p.amount), &p.currency).serialize(s), None => (&self.id, self.first).serialize(s) }
    }
}
impl<'de> Deserialize<'de> for Up {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Up, D::Error> {
        let v = Value::deserialize(d)?;
        let (Some(id), Some(first)) = (v[0].as_str(), v[1].as_f64()) else { return Err(serde::de::Error::custom("no listing")) };
        Ok(Up { id: id.into(), first: first as i64, price: v[2].as_f64().zip(v[3].as_str()).map(|(n, c)| Price::new(n, c)) })
    }
}
/// The file `<league>-listed-worth`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Counted { #[serde(deserialize_with = "soft")] pub league: String, #[serde(deserialize_with = "whole")] pub at: i64, #[serde(deserialize_with = "each")] pub items: Vec<(String, f64)> }

impl Glance {
    pub fn of(doc: &Listed) -> Glance { Glance { league: doc.league.clone(), read_at: doc.read_at, items: doc.listings.iter().map(|l| Up { id: l.id.clone(), first: doc.first(l), price: Some(l.price.clone()) }).collect() } }
    fn unsold<'a>(&'a self, sales: &[Sale], out: &'a HashSet<String>) -> Vec<&'a Up> {
        let first: HashMap<&str, i64> = self.items.iter().map(|u| (u.id.as_str(), u.first)).collect();
        let sold = sold_of(|id| first.get(id).copied(), sales);
        self.items.iter().filter(|u| !sold.contains(u.id.as_str()) && !out.contains(&u.id)).collect()
    }
    /// `out`: those you left out.
    pub fn stale(&self, sales: &[Sale], now: i64, days: f64, out: &HashSet<String>) -> usize { self.stale_ids(sales, now, days, out).len() }
    pub fn stale_ids<'a>(&'a self, sales: &[Sale], now: i64, days: f64, out: &'a HashSet<String>) -> Vec<&'a str> { self.unsold(sales, out).into_iter().filter(|u| stale(now - u.first, days)).map(|u| u.id.as_str()).collect() }
    /// What the unsold ones count for: as the window priced each, else what it asks.
    pub fn total(&self, worth: &Counted, sales: &[Sale], divine: Option<f64>, out: &HashSet<String>) -> f64 {
        let known: HashMap<&str, f64> = worth.items.iter().filter(|_| worth.league == self.league).map(|(id, c)| (id.as_str(), *c)).collect();
        self.unsold(sales, out).iter().filter_map(|u| known.get(u.id.as_str()).copied().or_else(|| u.price.as_ref().and_then(|p| match p.currency.as_str() { "chaos" => Some(p.amount), "divine" => divine.filter(|d| *d != 0.).map(|d| p.amount * d), _ => None }))).sum()
    }
}

/// The file `line-out:<league>`: what you left out of the totals.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LineOut { #[serde(deserialize_with = "soft")] pub league: String, #[serde(deserialize_with = "each")] pub sale: Vec<String>, #[serde(deserialize_with = "each")] pub listed: Vec<String>, #[serde(flatten)] pub more: More }
impl LineOut {
    pub fn set(list: &mut Vec<String>, id: &str, out: bool) { list.retain(|x| x != id); if out { list.push(id.into()) } }
}

// ---- "Still cheapest?" ----

/// Where a price ranked when it was looked up. It holds while you ask that price.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Check {
    #[serde(deserialize_with = "whole")]
    pub at: i64,
    #[serde(deserialize_with = "soft")]
    pub price: Price,
    /// Other sellers who ask less, for each.
    #[serde(deserialize_with = "soft")]
    pub cheaper: usize,
    /// All that were read are, so there may be more.
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub more: bool,
    /// The cheapest of theirs, in chaos for each.
    #[serde(deserialize_with = "crate::listed::real", serialize_with = "plain")]
    pub asks: Vec<f64>,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub total: f64,
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub rough: bool,
    /// From a price check of it, by its own mods.
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub price_check: bool,
}
fn real<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<f64>, D::Error> { Ok(Value::deserialize(d)?.as_array().into_iter().flatten().filter_map(Value::as_f64).collect()) }
fn plain<S: Serializer>(l: &[f64], s: S) -> Result<S::Ok, S::Error> { s.collect_seq(l.iter().map(|n| crate::baseline::Num(*n))) }
/// The price you mean to set in game.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Target { #[serde(flatten)] pub price: Price, #[serde(deserialize_with = "whole")] pub at: i64 }
/// The file `<league>-cheapest`; the price check writes in it too.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cheapest {
    #[serde(deserialize_with = "soft")]
    pub league: String,
    #[serde(deserialize_with = "soft")]
    pub checks: IndexMap<String, Check>,
    #[serde(deserialize_with = "soft", skip_serializing_if = "IndexMap::is_empty")]
    pub targets: IndexMap<String, Target>,
}
const SAVED: usize = 300;
/// The newest of them.
fn newest<T>(m: &mut IndexMap<String, T>, at: impl Fn(&T) -> i64) { m.sort_by(|_, a, _, b| at(b).cmp(&at(a))); m.truncate(SAVED) }
impl Cheapest {
    fn own(&mut self, league: &str) { if self.league != league { *self = Cheapest { league: league.into(), ..Cheapest::default() } } }
    pub fn check(&self, l: &Sale) -> Option<&Check> { self.checks.get(&l.id).filter(|c| c.price == l.price) }
    /// While it doesn't ask that yet.
    pub fn target(&self, l: &Sale) -> Option<&Target> { self.targets.get(&l.id).filter(|t| t.price != l.price) }
    pub fn keep(&mut self, league: &str, id: &str, c: Check) { self.own(league); self.checks.insert(id.into(), c); newest(&mut self.checks, |c| c.at) }
    pub fn set(&mut self, league: &str, id: &str, t: Option<Target>) {
        self.own(league);
        self.targets.shift_remove(id);
        if let Some(t) = t { self.targets.insert(id.into(), t); }
        newest(&mut self.targets, |t| t.at)
    }
}

/// A rare's price is in its mods, a base's in its level: a search by name says
/// nothing of them. A rolled map goes by its base and tier.
pub fn can_check(l: &Sale) -> bool {
    if matches!(l.frame, 1 | 2) { return l.map_tier.is_some() }
    !(l.frame == 0 && l.kind() == Kind::Gear) && !(l.type_line.is_empty() && l.base_type.is_empty())
}
pub fn is_rough(l: &Sale) -> bool { matches!(l.frame, 1 | 2) || unique(l) && (l.corrupted || rolled(l)) }
/// The search for others' of the same item, by instant buyout, the cheapest
/// first. `gem`: a transfigured one's normal gem and which of its kinds it is.
pub fn cheapest_query(l: &Sale, gem: Option<(&str, &str)>) -> Option<Value> {
    if !can_check(l) { return None }
    let some = |n: Option<f64>| n.filter(|n| *n != 0.);
    let or = |a: &str, b: &str| if a.is_empty() { b.to_string() } else { a.to_string() };
    let (mut query, mut filters, mut misc) = (json!({ "status": { "option": "securable" }, "stats": [{ "type": "and", "filters": [] }] }), Map::new(), Map::new());
    let mut put = |group: &str, f: Value| { filters.insert(group.into(), json!({ "filters": f })); };
    if unique(l) {
        if !l.name.is_empty() { query["name"] = json!(l.name) }
        query["type"] = or(&l.base_type, &l.type_line).into();
        if l.frame == 9 { put("type_filters", json!({ "rarity": { "option": "uniquefoil" } })) }
        misc.insert("corrupted".into(), json!({ "option": l.corrupted.to_string() }));
        if let Some(n) = l.links.filter(|n| *n >= 5.) { put("socket_filters", json!({ "links": { "min": n } })) }
    } else if l.frame == 4 {
        query["type"] = gem.map_or_else(|| or(&l.type_line, &l.base_type).into(), |(option, kind)| json!({ "option": option, "discriminator": kind }));
        if let Some(n) = some(l.gem_level) { misc.insert("gem_level".into(), json!({ "min": n, "max": n })); }
        if let Some(n) = some(l.quality) { misc.insert("quality".into(), json!({ "min": n })); }
        misc.insert("corrupted".into(), json!({ "option": l.corrupted.to_string() }));
    } else {
        query["type"] = if l.map_tier.is_some() { or(&l.base_type, &l.type_line) } else { or(&l.type_line, &l.base_type) }.into();
        if matches!(l.frame, 1 | 2) { put("type_filters", json!({ "rarity": { "option": "nonunique" } })) }
    }
    if let Some(t) = l.map_tier { put("map_filters", json!({ "map_tier": { "min": t, "max": t } })) }
    if !misc.is_empty() { put("misc_filters", misc.into()) }
    query["filters"] = filters.into();
    Some(json!({ "query": query, "sort": { "price": "asc" } }))
}
/// One that was read: what it asks in chaos for each, and whether it's yours.
pub type Asked = (Option<f64>, bool);
/// `mine`: what you ask, in chaos for each. `all`: there are no more than these.
pub fn rank(l: &Sale, mine: f64, asked: &[Asked], total: f64, all: bool, at: i64) -> Check {
    // Asks this near are a tie.
    const TIE: f64 = 0.005;
    const SHOWN: usize = 5;
    let own = asked.iter().filter(|a| a.1).count();
    let mut asks: Vec<f64> = asked.iter().filter(|a| !a.1).filter_map(|a| a.0.filter(|c| *c > 0.)).collect();
    asks.sort_by(f64::total_cmp);
    let cheaper = asks.iter().filter(|a| **a < mine * (1. - TIE)).count();
    let total = (total - own as f64).max(asks.len() as f64);
    let more = !asks.is_empty() && cheaper == asks.len() && !all;
    asks.truncate(SHOWN);
    Check { at, price: l.price.clone(), cheaper, more, asks, total, rough: is_rough(l), price_check: false }
}
pub fn ordinal(n: usize) -> String {
    let s = if matches!(n % 100, 11..=13) { "th" } else { match n % 10 { 1 => "st", 2 => "nd", 3 => "rd", _ => "th" } };
    format!("{n}{s}")
}
impl Check {
    /// "1st", "~4th", "11th+".
    pub fn words(&self) -> String { format!("{}{}{}", if self.rough { "~" } else { "" }, ordinal(self.cheaper + 1), if self.more { "+" } else { "" }) }
}

// ---- what the trade site sends of yours ----

/// The search for your own, the newest first.
pub fn own_query(account: &str) -> Value {
    json!({ "query": { "status": { "option": "securable" }, "stats": [{ "type": "and", "filters": [] }], "filters": { "trade_filters": { "filters": { "account": { "input": account } } } } }, "sort": { "indexed": "desc" } })
}
/// "Level", "Map Tier": the first number in it.
fn property(item: &Value, name: &str) -> Option<f64> {
    let t = text(item["properties"].as_array()?.iter().find(|p| p["name"] == name)?["values"].get(0)?.get(0)?);
    let t = &t[t.find(|c: char| c.is_ascii_digit())?..];
    t[..t.find(|c: char| !c.is_ascii_digit()).unwrap_or(t.len())].parse().ok()
}
fn links(item: &Value) -> f64 {
    let mut of: HashMap<i64, f64> = HashMap::new();
    for g in item["sockets"].as_array().into_iter().flatten().filter_map(|s| s["group"].as_f64()) { *of.entry(g as i64).or_default() += 1. }
    of.into_values().fold(0., f64::max)
}
/// As a sale is saved. None: not an instant buyout, or with no price or time.
pub fn listing(r: &Listing) -> Option<Sale> {
    if !r.has_fee || !(r.price_amount > 0.) || r.price_currency == "no price" { return None }
    let at = date_parse(r.indexed_at.as_deref()?)?;
    let it = &r.listed_item;
    let word = |k: &str| it[k].as_str().unwrap_or_default().to_string();
    let some = |n: Option<f64>| n.filter(|n| *n != 0.);
    let frame = it["frameType"].as_i64().unwrap_or(0);
    let stack = r.stack_size.or(it["stackSize"].as_f64()).unwrap_or(1.);
    Some(Sale {
        // The item's own, as its sale will have; the listing has another.
        id: it["id"].as_str().unwrap_or(&r.id).into(), at: at as i64, name: word("name"), type_line: word("typeLine"), base_type: it["baseType"].as_str().or(it["typeLine"].as_str()).unwrap_or_default().into(), frame, icon: word("icon"), stack,
        ilvl: it["ilvl"].as_f64(), corrupted: it["corrupted"] == true, gem_level: some(property(it, "Level")).filter(|_| frame == 4), quality: some(property(it, "Quality")), map_tier: some(property(it, "Map Tier")), links: Some(links(it)).filter(|n| *n >= 5.),
        price: Price::new(r.price_amount, &r.price_currency), tab: r.stash.as_ref().map(|s| Place { name: s.name.clone(), x: s.x, y: s.y }),
        tip: (frame <= 3 && stack <= 1. && it.is_object()).then(|| Arc::clone(it)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A dump tab's 15 chaos on uniques poe.ninja has at 1.
    #[test]
    fn far_over_poe_ninja() {
        let l = Sale { id: "a".into(), name: "Lochtonial Caress".into(), type_line: "Tempered Mitts".into(), base_type: "Tempered Mitts".into(), frame: 3, stack: 1., price: Price::new(15., "chaos"), ..Sale::default() };
        let doc = |l: Sale| Listed::default().merge("L", Read { at: 1, listings: vec![l], more: false });
        let rates = Rates { of: [("chaos".to_string(), 1.)].into(), days: vec![] };
        let of = |l: &Sale, version| { let r = rows(&doc(l.clone()), &[], &rates, |_| Some(Ninja { chaos: 1., thin: false, version }), 2, 3.).remove(0); (r.versus, r.trust, r.worth()) };
        assert_eq!(of(&l, Version::Own), (Some(14.), Some(Trust::Sure), 1.), "too much for it, and it counts for what it is worth");
        for v in [Version::Any, Version::Plain, Version::Sockets] { assert_eq!(of(&l, v), (None, Some(Trust::Rough), 15.), "{v:?}: another one's price") }
        assert_eq!(of(&Sale { corrupted: true, ..l }, Version::Own), (None, Some(Trust::Rough), 15.));
    }
}
