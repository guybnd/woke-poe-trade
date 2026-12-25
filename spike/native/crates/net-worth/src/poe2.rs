//! PoE 2 has no stash to read but the tabs you made public, which the trade
//! site lists: their items as the same rows, by kind, and a point a sync. Ported
//! from net-worth/poe2-ledger.ts and poe2-stash.ts.
use crate::away::{Away, Weigh};
use crate::item::Item;
use crate::ledger::{Drawn, numbers, plain};
use crate::price::{Category, Days};
use crate::sale::{Place, Price, Sale, one};
use crate::value::{Line, Off};
use indexmap::{IndexMap, IndexSet};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::cmp::Ordering;
use std::sync::Arc;
use woke_net::js::locale;
use woke_net::related::locale_cmp;
use woke_sessions::saved::{num, num_or, rows, soft, whole, whole_or};

// ---- what the sync has ----

/// One of them, as a sale: listed since the site saw it, asking its note's
/// price (no currency: no note).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Held { pub sale: Sale, pub category: String, pub read_at: i64 }
impl Weigh for Held {}
impl Held {
    pub fn tab(&self) -> &str { self.sale.tab.as_ref().map(|t| t.name.as_str()).filter(|n| !n.is_empty()).unwrap_or("Unnamed tab") }
    pub fn asks(&self) -> bool { !self.sale.price.currency.is_empty() }
    /// Currency and cards are one row by name, anything else its own.
    pub fn key(&self) -> String { let s = &self.sale; if matches!(s.frame, 5 | 6) { format!("{}|{}|{}", s.frame, s.name, s.type_line) } else { format!("id|{}", s.id) } }
    pub fn kind(&self) -> &'static str { kind(&self.sale.icon, &self.category, self.sale.frame) }
}
/// As the background sends it: a sale's own fields, all named here. With `flatten` each item would be held in a general form first, half of the time it all takes.
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Sent {
    #[serde(deserialize_with = "soft")]
    id: String,
    #[serde(deserialize_with = "soft")]
    name: String,
    #[serde(deserialize_with = "soft")]
    type_line: String,
    #[serde(deserialize_with = "soft")]
    base_type: String,
    #[serde(rename = "frameType", deserialize_with = "whole")]
    frame: i64,
    #[serde(deserialize_with = "soft")]
    icon: String,
    #[serde(deserialize_with = "one")]
    stack: f64,
    #[serde(deserialize_with = "soft")]
    ilvl: Option<f64>,
    #[serde(deserialize_with = "soft")]
    corrupted: bool,
    #[serde(deserialize_with = "soft")]
    gem_level: Option<f64>,
    #[serde(deserialize_with = "soft")]
    quality: Option<f64>,
    #[serde(deserialize_with = "soft")]
    map_tier: Option<f64>,
    #[serde(deserialize_with = "soft")]
    links: Option<f64>,
    tip: Option<Arc<Value>>,
    #[serde(deserialize_with = "soft")]
    tab: String,
    #[serde(deserialize_with = "soft")]
    x: Option<f64>,
    #[serde(deserialize_with = "soft")]
    y: Option<f64>,
    #[serde(deserialize_with = "soft")]
    ask: Option<Price>,
    #[serde(deserialize_with = "whole")]
    indexed: i64,
    #[serde(deserialize_with = "whole")]
    read_at: i64,
    #[serde(deserialize_with = "soft")]
    category: String,
}
impl<'de> Deserialize<'de> for Held {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Held, D::Error> {
        let Sent { id, name, type_line, base_type, frame, icon, stack, ilvl, corrupted, gem_level, quality, map_tier, links, tip, tab, x, y, ask, indexed, read_at, category } = Sent::deserialize(d)?;
        let sale = Sale { id, at: indexed, name, type_line, base_type, frame, icon, stack, ilvl, corrupted, gem_level, quality, map_tier, links, price: ask.unwrap_or_default(), tip, tab: Some(Place { name: tab, x, y }) };
        Ok(Held { sale, category, read_at })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Progress { #[serde(deserialize_with = "whole")] pub done: i64, #[serde(deserialize_with = "whole")] pub total: i64 }
/// Why the last one stopped.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Failed { pub kind: String, pub message: String, #[serde(deserialize_with = "whole_or")] pub retry_at: Option<i64> }
/// How the sync goes.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Status {
    #[serde(deserialize_with = "whole_or")]
    pub read_at: Option<i64>,
    pub running: bool,
    #[serde(deserialize_with = "soft")]
    pub phase: Option<String>,
    #[serde(deserialize_with = "soft")]
    pub progress: Option<Progress>,
    #[serde(deserialize_with = "whole")]
    pub waiting: i64,
    #[serde(deserialize_with = "whole")]
    pub unseen: i64,
    #[serde(deserialize_with = "soft")]
    pub error: Option<Failed>,
    /// While it waits for its share of the site's limit.
    #[serde(deserialize_with = "whole_or")]
    pub resume_at: Option<i64>,
    /// None: now.
    #[serde(deserialize_with = "whole_or")]
    pub next_sync_at: Option<i64>,
    /// The kinds left out in Settings.
    #[serde(deserialize_with = "soft")]
    pub excluded: Vec<String>,
    /// What was left out when it last read all it listed. Null: it never has;
    /// missing in files from before.
    #[serde(deserialize_with = "given")]
    pub read_once: Option<Option<Vec<String>>>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sync { pub league: String, pub items: Arc<Away<Held>>, pub status: Status }
impl Sync {
    pub fn read(v: Value) -> Option<Sync> {
        let status = Status::deserialize(&v).ok()?;
        let Value::Object(mut o) = v else { return None };
        let items = o.remove("items").filter(Value::is_array)?;
        Some(Sync { league: o["league"].as_str()?.into(), items: Arc::new(rows(items).into()), status })
    }
    /// The same straight from the answer's text, its items never in a general form. None: `read` has to look at it.
    pub fn of(text: &str) -> Option<Sync> {
        #[derive(Deserialize)]
        struct Reply { league: String, items: Vec<Held>, #[serde(flatten)] rest: serde_json::Map<String, Value> }
        let Reply { league, items, rest } = serde_json::from_str(text).ok()?;
        if rest.get("off") == Some(&Value::Bool(true)) || rest.get("statusOnly") == Some(&Value::Bool(true)) { return None }
        Some(Sync { league, items: Arc::new(items.into()), status: Status::deserialize(Value::Object(rest)).ok()? })
    }
    /// The items it had, where they are the same: what is made from them stays too.
    pub fn over(mut self, had: &Arc<Away<Held>>) -> Sync { if self.items == *had { self.items = had.clone() } self }
}
/// Missing, null, or there.
fn given<'de, D: Deserializer<'de>, T: serde::de::DeserializeOwned>(d: D) -> Result<Option<Option<T>>, D::Error> { let v = Value::deserialize(d)?; Ok(if v.is_null() { Some(None) } else { serde_json::from_value(v).ok().map(Some) }) }

/// What a total covers: the kinds left out. Null while part of the stash was
/// never read, None when the file can't say.
pub type Scope = Option<Option<String>>;
impl Status {
    pub fn scope(&self) -> Scope {
        match &self.read_once {
            None => if self.waiting > 0 || self.error.is_some() { Some(None) } else { None },
            Some(Some(once)) if once.iter().all(|k| self.excluded.contains(k)) => {
                let mut out: Vec<&str> = self.excluded.iter().map(String::as_str).collect();
                out.sort_unstable();
                Some(Some(out.join(",")))
            }
            Some(_) => Some(None),
        }
    }
    /// "Reading items 40 of 120…".
    pub fn words(&self) -> String {
        if !self.running { return String::new() }
        match self.progress {
            Some(p) if self.phase.as_deref() == Some("reading") => format!("Reading items {} of {}…", p.done, p.total),
            Some(p) => format!("Listing your tabs ({})…", crate::words::many(p.done as usize, "search", "searches")),
            None => "Starting…".into(),
        }
    }
    /// "Carries on in 3:30".
    pub fn resumes(&self, now: i64) -> Option<String> {
        let at = self.resume_at.filter(|_| self.running)?;
        let s = ((at - now) as f64 / 1000.).ceil().max(0.) as i64;
        Some(format!("Carries on in {}:{:02}", s / 60, s % 60))
    }
    /// What it couldn't read, of `items` read.
    pub fn rest(&self, items: usize) -> String {
        let n = |n: i64| locale(n as f64);
        let mut out = vec![];
        if self.waiting > 0 { out.push(format!("{} of {} read, the rest on the next sync", n(items as i64), n(items as i64 + self.waiting))) }
        if self.unseen > 0 { out.push(format!("{} items not seen (too many alike to list)", n(self.unseen))) }
        out.join(" · ")
    }
    pub fn button(&self, now: i64) -> String {
        match self.next_sync_at.filter(|at| *at > now) { Some(at) => format!("Sync now in {} min", ((at - now) as f64 / 60_000.).ceil().max(1.)), None => "Sync now".into() }
    }
    /// "Gems and Currency not counted (left out in Settings)".
    pub fn left_out(&self, label: impl Fn(&str) -> String) -> String {
        let mut names: Vec<String> = self.excluded.iter().map(|k| label(k)).collect();
        let Some(last) = names.pop() else { return String::new() };
        format!("{} not counted (left out in Settings)", if names.is_empty() { last } else { format!("{} and {last}", names.join(", ")) })
    }
}
/// Your listings, as a read of them: what has a price, once a sync is over.
pub fn listed(sync: &Sync) -> Option<(i64, Vec<Sale>)> {
    let at = sync.status.read_at.filter(|_| !sync.status.running)?;
    Some((at, sync.items.iter().filter(|h| h.asks()).map(|h| if h.sale.at > 0 { h.sale.clone() } else { Sale { at: if h.read_at != 0 { h.read_at } else { at }, ..h.sale.clone() } }).collect()))
}

// ---- kinds ----

/// Its picture's path in the game, from the site's link to it.
fn icon_path(icon: &str) -> String {
    let coded = icon.split_once("/gen/image/").and_then(|(_, r)| r.split_once('/')).map_or("", |x| x.0);
    let json = String::from_utf8_lossy(&woke_base::text::from_base64(coded)).into_owned();
    json.split_once("\"f\":\"").and_then(|(_, r)| r.split_once('"')).map_or(String::new(), |x| x.0.into())
}
/// Told by the picture: the site calls runes, essences and more all currency.
const BY_ART: [(&str, &[&str]); 9] = [
    ("Runes", &["/runes/", "soulcore", "talisman"]), ("Essences", &["/essence/"]), ("Tablets", &["precursortablet"]), ("Abyss", &["/abyss/"]), ("Expedition", &["expedition"]),
    ("Breach", &["/breach/"]), ("Delirium", &["distilled", "delirium"]), ("Ritual", &["ritual", "omen"]), ("Trials", &["sanctum", "ultimatum", "barya"]),
];
fn kind(icon: &str, category: &str, frame: i64) -> &'static str {
    let path = icon_path(icon).to_ascii_lowercase();
    if let Some((k, _)) = BY_ART.iter().find(|(_, words)| words.iter().any(|w| path.contains(w))) { return k }
    match category {
        "weapon" | "armour" | "accessory" | "flask" => "Gear", "jewel" => "Jewels", "gem" => "Gems", "map" => "Waystones", "card" => "Cards", "sanctum.relic" => "Trials",
        "" | "currency" if frame == 4 => "Gems",
        "currency" => "Currency",
        "" if frame == 5 || path.contains("/currency/") => "Currency",
        _ => "Other",
    }
}
/// PoE 1's five, for the chart's colours.
pub fn category(kind: &str) -> Category {
    match kind { "Currency" => Category::Currency, "Tablets" | "Breach" | "Delirium" | "Ritual" | "Trials" => Category::Fragments, "Cards" => Category::Cards, "Gear" | "Jewels" | "Gems" => Category::Gear, _ => Category::Other }
}

// ---- the rows ----

#[derive(Clone, Debug, PartialEq)]
pub struct KindSum { pub kind: &'static str, pub chaos: f64, /** Of its dearest. */ pub icon: Arc<str> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TabSum { pub name: String, pub count: usize, pub chaos: f64 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rows {
    /// In the order they were found, those that don't count among them.
    pub lines: Away<Line>,
    /// The kind of each.
    pub kind_of: Vec<&'static str>,
    /// The item of each, by its place in the sync: its tooltip.
    pub first: Vec<usize>,
    pub chaos: f64,
    pub unpriced: usize,
    pub ignored: usize,
    pub by_kind: IndexMap<&'static str, f64>,
    /// Dearest first.
    pub kinds: Vec<KindSum>,
    /// As the lines' `tabs` count them.
    pub tabs: Vec<TabSum>,
}
/// `price`: poe.ninja's, and its line of days.
pub fn value(items: &[Held], mut price: impl FnMut(&Item) -> Option<(f64, Option<Days>)>, mine: &IndexMap<String, f64>, ignored: &IndexSet<String>) -> Rows {
    struct Found { first: usize, count: f64, tabs: Vec<u32> }
    let mut by: IndexMap<String, Found> = IndexMap::new();
    let mut tabs: IndexMap<&str, TabSum> = IndexMap::new();
    for (at, h) in items.iter().enumerate() {
        let e = tabs.entry(h.tab());
        let tab = e.index() as u32;
        e.or_insert_with(|| TabSum { name: h.tab().into(), ..TabSum::default() }).count += 1;
        let g = by.entry(h.key()).or_insert(Found { first: at, count: 0., tabs: vec![] });
        g.count += h.sale.stack.max(1.);
        if !g.tabs.contains(&tab) { g.tabs.push(tab) }
    }
    let mut out = Rows { tabs: tabs.into_values().collect(), ..Rows::default() };
    let mut top: IndexMap<&'static str, (f64, Arc<str>)> = IndexMap::new();
    for (key, g) in by {
        let h = &items[g.first];
        let found = price(&h.sale.item());
        let ninja = found.as_ref().map(|p| p.0);
        let own = mine.get(&key).copied();
        let unit = own.filter(|m| *m >= 0.).or(ninja);
        let (kind, name): (_, Arc<str>) = (h.kind(), h.sale.title().into());
        let off = if ignored.contains(&key) { Some(Off::Ignored) } else if unit.is_some_and(|u| u > 0.) { None } else { Some(Off::Unpriced) };
        let chaos = unit.filter(|u| *u > 0.).map_or(0., |u| u * g.count);
        let icon: Arc<str> = h.sale.icon.as_str().into();
        match off {
            Some(Off::Ignored) => out.ignored += 1,
            Some(Off::Unpriced) => out.unpriced += 1,
            None => {
                out.chaos += chaos;
                *out.by_kind.entry(kind).or_default() += chaos;
                let best = top.entry(kind).or_insert((f64::NEG_INFINITY, icon.clone()));
                if chaos > best.0 { *best = (chaos, icon.clone()) }
                for t in &g.tabs { out.tabs[*t as usize].chaos += chaos / g.tabs.len() as f64 }
            }
        }
        out.first.push(g.first);
        out.kind_of.push(kind);
        out.lines.push(Line {
            key: key.into(), name: name.clone(), icon, category: category(kind), count: g.count, unit: unit.unwrap_or(0.), chaos, tabs: g.tabs, frame: h.sale.frame, tip: name, variant: None,
            graph: found.and_then(|p| p.1), mine: own.is_some(), ninja, off, held: None, solid: None, released: None,
        });
    }
    out.kinds = out.by_kind.iter().map(|(k, c)| KindSum { kind: k, chaos: *c, icon: top[k].1.clone() }).collect();
    out.kinds.sort_by(|a, b| b.chaos.total_cmp(&a.chaos));
    out
}
impl Rows {
    /// Dearest first.
    pub fn tabs_by_worth(&self) -> Vec<usize> {
        let mut at: Vec<usize> = (0..self.tabs.len()).collect();
        at.sort_by(|a, b| { let (a, b) = (&self.tabs[*a], &self.tabs[*b]); b.chaos.total_cmp(&a.chaos).then_with(|| locale_cmp(&a.name, &b.name)) });
        at
    }
}

// ---- a point a sync ----

/// All the sync before had, at its prices then and now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Kept { #[serde(serialize_with = "num")] pub was: f64, #[serde(serialize_with = "num")] pub now: f64 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Split { pub gain: f64, pub held: Kept }
type Counts = Option<IndexMap<String, f64>>;
/// The two newest keep what they counted.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Point {
    #[serde(deserialize_with = "whole")]
    pub at: i64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub chaos: f64,
    /// A divine and an exalt in chaos then.
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub divine: Option<f64>,
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub exalt: Option<f64>,
    #[serde(deserialize_with = "numbers", serialize_with = "plain")]
    pub by_kind: IndexMap<String, f64>,
    #[serde(deserialize_with = "some", serialize_with = "or_plain", skip_serializing_if = "Option::is_none")]
    pub counts: Counts,
    #[serde(deserialize_with = "some", serialize_with = "or_plain", skip_serializing_if = "Option::is_none")]
    pub units: Counts,
    /// At your own price, and left out.
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub own: Option<Vec<String>>,
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub out: Option<Vec<String>>,
    #[serde(deserialize_with = "given", skip_serializing_if = "Option::is_none")]
    pub scope: Scope,
    /// Since the sync before; null when it can't be told, missing before the two were apart.
    #[serde(deserialize_with = "given", serialize_with = "or_null", skip_serializing_if = "Option::is_none")]
    pub gain: Option<Option<f64>>,
    #[serde(deserialize_with = "given", skip_serializing_if = "Option::is_none")]
    pub held: Option<Option<Kept>>,
}
fn some<'de, D: Deserializer<'de>>(d: D) -> Result<Counts, D::Error> { let v = Value::deserialize(d)?; Ok(if v.is_object() { numbers(v).ok() } else { None }) }
fn or_plain<S: serde::Serializer>(c: &Counts, s: S) -> Result<S::Ok, S::Error> { match c { Some(c) => plain(c, s), None => s.serialize_none() } }
fn or_null<S: serde::Serializer>(g: &Option<Option<f64>>, s: S) -> Result<S::Ok, S::Error> { num_or(&g.flatten(), s) }

impl Point {
    pub fn of(at: i64, r: &Rows, divine: Option<f64>, scope: Scope, exalt: Option<f64>) -> Point {
        let rate = |r: Option<f64>| r.filter(|r| *r != 0.);
        let keys = |f: fn(&Line) -> bool| Some(r.lines.iter().filter(|l| f(l)).map(|l| l.key.to_string()).collect());
        let of = |keep: fn(&Line) -> bool, n: fn(&Line) -> f64| Some(r.lines.iter().filter(|l| keep(l)).map(|l| (l.key.to_string(), n(l))).collect());
        Point {
            at, chaos: r.chaos, divine: rate(divine), exalt: rate(exalt), by_kind: r.by_kind.iter().map(|(k, c)| (k.to_string(), *c)).collect(),
            counts: of(|l| l.off != Some(Off::Ignored), |l| l.count), units: of(|l| l.off.is_none(), |l| l.unit), own: keys(|l| l.mine && l.off != Some(Off::Ignored)), out: keys(|l| l.off == Some(Off::Ignored)), scope, gain: None, held: None,
        }
    }
    /// With what changed since the one before it, if any.
    pub fn since(mut self, points: &[Point]) -> Point {
        if let Some(before) = points.iter().rfind(|p| p.at < self.at) {
            let s = split(before, &self);
            (self.gain, self.held) = (Some(s.map(|s| s.gain)), Some(s.map(|s| s.held)));
        }
        self
    }
}
/// The same things counted: not while the first hadn't read it all.
fn comparable(a: &Point, b: &Point) -> bool { match (&a.scope, &b.scope) { (Some(None), _) => false, (None, _) | (_, None) => true, (a, b) => a == b } }
/// What came in less what went out, at the second's prices, and what moving
/// prices did to all the first had: the two make up the whole change. One at
/// your own price moves with you, not the market.
fn split(before: &Point, now: &Point) -> Option<Split> {
    if !comparable(before, now) { return None }
    fn parts(p: &Point) -> Option<(&IndexMap<String, f64>, &IndexMap<String, f64>, &[String], &[String])> { Some((p.counts.as_ref()?, p.units.as_ref()?, p.own.as_deref()?, p.out.as_deref()?)) }
    let ((had, was, own, out), (has, is, own2, out2)) = (parts(before)?, parts(now)?);
    let own: std::collections::HashSet<&String> = own.iter().chain(own2).collect();
    let out: std::collections::HashSet<&String> = out.iter().chain(out2).collect();
    let mut s = Split::default();
    for key in had.keys().chain(has.keys().filter(|k| !had.contains_key(*k))).filter(|k| !out.contains(*k)) {
        let n = |m: &IndexMap<String, f64>| m.get(key).copied();
        let (had, has, was, is) = (n(had).unwrap_or(0.), n(has).unwrap_or(0.), n(was), n(is));
        s.gain += (has - had) * is.or(was).unwrap_or(0.);
        if let (Some(was), Some(is), false) = (was, is, own.contains(key)) { s.held.was += had * was; s.held.now += had * is }
    }
    Some(s)
}
fn split_at(points: &[Point], i: usize) -> Option<Split> {
    let p = &points[i];
    if i == 0 { return None }
    match p.held { Some(held) => Some(Split { gain: p.gain.flatten()?, held: held? }), None => split(&points[i - 1], p) }
}
fn gain_at(points: &[Point], i: usize) -> Option<f64> { split_at(points, i).map(|s| s.gain) }

/// Since the last sync before `day_start`, or today's first. None when nothing
/// of today can be told.
pub fn gain_today(points: &[Point], now: &Point, day_start: i64) -> Option<f64> {
    let from = points.iter().rposition(|p| p.at < day_start).or(if points.is_empty() { None } else { Some(0) })?;
    let since = split(points.last()?, now).map(|s| s.gain);
    let gains: Vec<Option<f64>> = (from + 1..points.len()).map(|i| gain_at(points, i)).collect();
    // `now` is mostly the last sync itself, which says nothing of its own.
    let only_itself = since == Some(0.) && !gains.is_empty() && gains.iter().all(Option::is_none);
    let told: Vec<f64> = gains.into_iter().chain([since]).flatten().collect();
    (!told.is_empty() && !only_itself).then(|| told.iter().sum())
}
/// For the chart, in divines at each one's own rate.
pub fn series(points: &[Point], divine: Option<f64>) -> Vec<Drawn> {
    points.iter().enumerate().filter_map(|(i, p)| {
        let rate = p.divine.or(divine).filter(|r| *r != 0.)?;
        let mut by = [0.; 5];
        for (k, c) in &p.by_kind { by[category(k) as usize] += c / rate }
        Some(Drawn { at: p.at, div: p.chaos / rate, by, net: gain_at(points, i).map(|g| g / rate), ..Drawn::default() })
    }).collect()
}
pub fn reads(points: &[Point]) -> Vec<crate::rates::Read> { points.iter().enumerate().map(|(i, p)| (p.at, gain_at(points, i))).collect() }
/// What prices are read in: the one that goes up isn't a move on those you hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit { Divine, Exalt, Chaos }
/// How moving prices changed what was held through each, in chaos at the
/// unit's price `now`.
pub fn moves(points: &[Point], unit: Unit, now: Option<f64>) -> Vec<crate::rates::Read> {
    let of = |p: &Point| match unit { Unit::Divine => p.divine, Unit::Exalt => p.exalt, Unit::Chaos => None };
    points.iter().enumerate().map(|(i, p)| (p.at, split_at(points, i).map(|s| {
        let u = of(p);
        let moved = s.held.now - s.held.was * crate::inflation::ratio(of(&points[i - 1]), u);
        match (u.filter(|u| *u != 0.), now.filter(|n| *n != 0.)) { (Some(u), Some(n)) => moved * n / u, _ => moved }
    }))).collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Change { /** Its row. */ pub line: usize, pub count: f64, pub chaos: f64 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Since { /** None: the one before was kept without prices. */ pub chaos: Option<f64>, pub changes: Vec<Change> }
/// Between the last two syncs, at today's prices. None with nothing to compare.
/// What is gone altogether has no row, so it isn't named.
pub fn since_last(points: &[Point], r: &Rows, read_at: Option<i64>) -> Option<Since> {
    let i = points.iter().position(|p| Some(p.at) == read_at).filter(|i| *i > 0)?;
    let (before, now) = (&points[i - 1], &points[i]);
    let (had, has) = (before.counts.as_ref()?, now.counts.as_ref()?);
    if !comparable(before, now) { return None }
    // Left out or counted again is your doing: nothing came or went.
    let out: Vec<&String> = before.out.iter().chain(&now.out).flatten().collect();
    let place: std::collections::HashMap<&str, usize> = r.lines.iter().enumerate().map(|(i, l)| (&*l.key, i)).collect();
    let n = |m: &IndexMap<String, f64>, k: &str| m.get(k).copied().unwrap_or(0.);
    let mut changes: Vec<Change> = has.keys().chain(had.keys().filter(|k| !has.contains_key(*k))).filter(|k| !out.contains(k)).filter_map(|k| {
        let line = *place.get(k.as_str())?;
        let count = n(has, k) - n(had, k);
        let l = &r.lines[line];
        (count != 0.).then(|| Change { line, count, chaos: if l.off.is_some() { 0. } else { count * l.unit } })
    }).collect();
    let big = |a: f64, b: f64| b.abs().partial_cmp(&a.abs()).unwrap_or(Ordering::Equal);
    changes.sort_by(|a, b| big(a.chaos, b.chaos).then_with(|| big(a.count, b.count)).then_with(|| locale_cmp(&r.lines[a.line].name, &r.lines[b.line].name)));
    Some(Since { chaos: gain_at(points, i), changes })
}
