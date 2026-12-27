//! What you sold, and what is for sale: what each is worth in chaos, what kind
//! it is, and sums per range, kind and day. Ported from net-worth/sales.ts.
use crate::item::{Item, Uniques, is_unique, is_word};
use crate::kinds::kindless;
use crate::prefs::named;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use woke_net::js::{num as text, round};
use woke_net::prices::book::PriceBook;
use woke_net::prices::tags::{POE2_TAGS, is_listed};
use woke_net::prices::units::PriceUnit;
use woke_net::prices::worth::Worth;
use woke_net::related::locale_cmp;
use woke_sessions::sales::Sold;
use woke_sessions::saved::{no, num, num_or, rows, soft, whole};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Price { #[serde(deserialize_with = "soft", serialize_with = "num")] pub amount: f64, #[serde(deserialize_with = "soft")] pub currency: String }
impl Price { pub fn new(amount: f64, currency: &str) -> Price { Price { amount, currency: currency.into() } } }
/// The tab a listing is in, and where.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Place {
    #[serde(deserialize_with = "soft")]
    pub name: String,
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
}

/// As the app saves it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Sale {
    #[serde(deserialize_with = "soft")]
    pub id: String,
    /// When it sold, or was listed.
    #[serde(deserialize_with = "whole")]
    pub at: i64,
    #[serde(deserialize_with = "soft")]
    pub name: String,
    #[serde(deserialize_with = "soft")]
    pub type_line: String,
    #[serde(deserialize_with = "soft")]
    pub base_type: String,
    #[serde(rename = "frameType", deserialize_with = "whole")]
    pub frame: i64,
    #[serde(deserialize_with = "soft")]
    pub icon: String,
    #[serde(deserialize_with = "one", serialize_with = "num")]
    pub stack: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub ilvl: Option<f64>,
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub corrupted: bool,
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub gem_level: Option<f64>,
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub quality: Option<f64>,
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub map_tier: Option<f64>,
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub links: Option<f64>,
    #[serde(deserialize_with = "soft")]
    pub price: Price,
    /// Gear as the site sent it, for its tooltip.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tip: Option<Arc<Value>>,
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub tab: Option<Place>,
}
pub(crate) fn one<'de, D: serde::Deserializer<'de>>(d: D) -> Result<f64, D::Error> { Ok(Value::deserialize(d)?.as_f64().unwrap_or(1.)) }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind { Uniques, Gems, Gear, Currency, Fragments, Cards, Maps, Other }
impl Kind {
    pub const ALL: [Kind; 8] = [Kind::Uniques, Kind::Gems, Kind::Gear, Kind::Currency, Kind::Fragments, Kind::Cards, Kind::Maps, Kind::Other];
    pub fn id(self) -> &'static str { ["uniques", "gems", "gear", "currency", "fragments", "cards", "maps", "other"][self as usize] }
    pub fn label(self) -> &'static str { ["Uniques", "Gems", "Rare gear", "Currency", "Fragments & scarabs", "Div cards", "Maps", "Other"][self as usize] }
}
/// A whole word of the name: `\bMap\b`.
pub(crate) fn has_word(text: &str, w: &str) -> bool { text.match_indices(w).any(|(at, _)| !text[..at].ends_with(is_word) && !text[at + w.len()..].starts_with(is_word)) }
const FRAGMENTS: [&str; 19] = ["Scarab", "Fragment", "Splinter", "Emblem", "Writ", "Invitation", "Offering", "Crest", "Breachstone", "Reliquary Key", "Sacrifice at", "Mortal", "Key to", "Timeless", "Simulacrum", "Inscribed Ultimatum", "Chronicle of Atzoatl", "Mirrored Tablet", "Precursor Tablet"];

impl crate::away::Weigh for Sale {}
impl Sale {
    pub fn kind(&self) -> Kind {
        let (f, line, tier) = (self.frame, self.type_line.as_str(), self.map_tier.is_some_and(|t| t != 0.));
        if is_unique(f) { return if tier { Kind::Maps } else { Kind::Uniques } }
        if f == 4 { return Kind::Gems }
        if f == 6 { return Kind::Cards }
        if FRAGMENTS.iter().any(|w| has_word(line, w)) { return Kind::Fragments }
        // PoE 2's are waystones.
        if tier || has_word(line, "Map") || has_word(line, "Waystone") { return Kind::Maps }
        // Heist's come as normal and magic items.
        let job = |w: &str| line.starts_with(w) && !line[w.len()..].starts_with(is_word) || line.match_indices(&format!("{w}:")).any(|(at, _)| !line[..at].ends_with(is_word));
        if job("Blueprint") || job("Contract") { return Kind::Other }
        match f { 5 => Kind::Currency, 0..=2 => Kind::Gear, _ => Kind::Other }
    }
    pub fn title(&self) -> &str { if self.name.is_empty() { &self.type_line } else { &self.name } }
    fn count(&self) -> String { if self.stack > 1. { format!("{} × ", text(self.stack)) } else { String::new() } }
    /// "12 × Maven's Writ", "Fireball 20/20".
    pub fn label(&self) -> String { format!("{}{}", self.count(), self.one()) }
    /// The same for a row that says how many by itself.
    pub fn one(&self) -> String {
        let some = |n: Option<f64>| n.filter(|n| *n != 0.);
        let gem = some(self.gem_level).filter(|_| self.frame == 4).map(|l| format!(" {}{}", text(l), some(self.quality).map_or(String::new(), |q| format!("/{}", text(q)))));
        format!("{}{}", self.title(), gem.unwrap_or_default())
    }
    /// The same, with a magic or rare item by its base: "Doom Gambit" says nothing.
    pub fn base_label(&self) -> String {
        if matches!(self.frame, 1 | 2) && !self.base_type.is_empty() { format!("{}{}", self.count(), Item { type_line: self.type_line.clone(), base_type: self.base_type.clone(), ..Item::default() }.map_base()) } else { self.label() }
    }
    /// One thing to know beside that base.
    pub fn fact(&self) -> String {
        if !matches!(self.frame, 1 | 2) { return String::new() }
        let some = |n: Option<f64>| n.filter(|n| *n != 0.);
        if let Some(t) = some(self.map_tier) { return format!("T{}", text(t)) }
        if let Some(l) = self.links.filter(|l| *l >= 5.) { return format!("{}L", text(l)) }
        if self.corrupted { return "corrupted".into() }
        some(self.ilvl).map_or(String::new(), |l| format!("ilvl {}", text(l)))
    }
    /// The mods its tooltip has: a map's Elder guardian or conqueror is only there.
    pub fn mods(&self) -> Vec<String> {
        let Some(tip) = &self.tip else { return vec![] };
        ["implicitMods", "explicitMods"].iter().flat_map(|k| tip[*k].as_array().into_iter().flatten()).filter_map(|m| m.as_str().or_else(|| m["description"].as_str())).filter(|m| !m.is_empty()).map(String::from).collect()
    }
    /// To price it by: its mods aren't looked at.
    pub fn item(&self) -> Item {
        Item { name: self.name.clone(), type_line: self.type_line.clone(), base_type: self.base_type.clone(), frame: self.frame, stack: 1., icon: self.icon.clone(), ilvl: self.ilvl, gem_level: self.gem_level, quality: self.quality, map_tier: self.map_tier, links: self.links, corrupted: self.corrupted, mods: vec![] }
    }
    /// What the stash knows it by.
    pub fn key(&self, uniques: &Uniques, poe2: bool) -> String {
        let i = Item { stack: self.stack, mods: self.mods(), ..self.item() };
        named(&i, uniques).as_ref().unwrap_or(&i).key(poe2)
    }
}

// ---- what it's worth ----

/// Chaos per trade tag, and a divine on the days it was saved.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rates { pub of: HashMap<String, f64>, pub days: Vec<(i64, f64)> }
/// How near a saved day has to be.
const DAY_RATE: i64 = 36 * 3_600_000;
impl Rates {
    /// `book`: None while poe.ninja hasn't been read. `days`: of the same league.
    pub fn new(book: Option<&PriceBook>, days: impl Iterator<Item = (i64, Option<f64>)>) -> Rates {
        let Some(book) = book else { return Rates { of: HashMap::from([("chaos".into(), 1.)]), days: vec![] } };
        let mut all = Worth::of_sales(book, PriceUnit::default(), &book.league).other;
        // PoE 1 sums up those it always did; a sale in another orb says so.
        if !book.poe2 { all.retain(|tag, _| is_listed(tag, false)) }
        all.insert("chaos".into(), 1.);
        if let Some(d) = book.divine.filter(|d| *d != 0.) { all.insert("divine".into(), d); }
        Rates { of: all, days: days.filter_map(|(at, d)| Some((at, d.filter(|d| *d > 0.)?))).collect() }
    }
    pub fn divine(&self) -> Option<f64> { self.of.get("divine").copied() }
    fn divine_on(&self, at: i64) -> Option<f64> { self.days.iter().map(|d| ((d.0 - at).abs(), d.1)).filter(|d| d.0 <= DAY_RATE).reduce(|m, d| if d.0 < m.0 { d } else { m }).map(|d| d.1) }
    /// At today's rates.
    pub fn chaos(&self, p: &Price) -> Option<f64> {
        if p.currency == "chaos" { return Some(p.amount) }
        self.of.get(&p.currency).filter(|r| **r != 0.).map(|r| p.amount * r)
    }
    /// What it sold for: one in divines at its own day's rate.
    pub fn at(&self, p: &Price, at: i64) -> Option<f64> {
        if p.currency == "divine" && let Some(d) = self.divine_on(at) { return Some(p.amount * d) }
        self.chaos(p)
    }
    pub fn sold(&self, s: &Sale) -> Option<f64> { self.at(&s.price, s.at) }
}
/// Its unit in words: PoE 1's tag as it is, PoE 2's "ex", "div", "c" or the orb.
pub fn unit(currency: &str, poe2: bool) -> &str {
    if !poe2 { return currency }
    let known = POE2_TAGS.iter().find(|t| t.0 == currency || t.1 == currency);
    match known { Some(("divine", _)) => "div", Some(("chaos", _)) => "c", Some(("exalted", _)) => "ex", Some((tag, name)) => if tag.contains('-') { name } else { tag }, None => currency }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Range { Today, #[default] Week, Month, League }
const DAY: i64 = 86_400_000;
impl Range {
    pub const ALL: [Range; 4] = [Range::Today, Range::Week, Range::Month, Range::League];
    pub fn id(self) -> &'static str { ["today", "7d", "30d", "league"][self as usize] }
    pub fn read(id: &str) -> Option<Range> { Range::ALL.into_iter().find(|r| r.id() == id) }
    pub fn start(self, now: i64) -> i64 { match self { Range::Today => woke_clock::day_start(now), Range::Week => now - 7 * DAY, Range::Month => now - 30 * DAY, Range::League => 0 } }
    pub fn keeps(self, at: i64, now: i64) -> bool { at >= self.start(now) && at <= now + 60_000 }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Totals { pub chaos: f64, pub count: usize, pub unpriced: usize }
impl Totals {
    fn add(&mut self, c: Option<f64>) { self.count += 1; match c { Some(c) => self.chaos += c, None => self.unpriced += 1 } }
    pub fn of<'a>(sales: impl Iterator<Item = &'a Sale>, rates: &Rates) -> Totals { let mut t = Totals::default(); for s in sales { t.add(rates.sold(s)) } t }
}
#[derive(Clone, Debug, PartialEq)]
pub struct KindRow { pub kind: Kind, pub sum: Totals, /** Of the biggest kind's. */ pub share: f64, /** Its place in the sales. */ pub best: Option<usize>, pub best_chaos: f64 }
/// One a kind sold, the biggest first.
pub fn by_kind(sales: &[&Sale], rates: &Rates) -> Vec<KindRow> {
    let mut rows: IndexMap<Kind, KindRow> = IndexMap::new();
    for (i, s) in sales.iter().enumerate() {
        let kind = s.kind();
        let r = rows.entry(kind).or_insert(KindRow { kind, sum: Totals::default(), share: 0., best: None, best_chaos: 0. });
        let c = rates.sold(s);
        r.sum.add(c);
        if let Some(c) = c && (r.best.is_none() || c > r.best_chaos) { (r.best, r.best_chaos) = (Some(i), c) }
    }
    let mut out: Vec<KindRow> = rows.into_values().collect();
    out.sort_by(|a, b| b.sum.chaos.total_cmp(&a.sum.chaos).then(b.sum.count.cmp(&a.sum.count)));
    let most = out.first().map_or(1., |r| r.sum.chaos.max(1.));
    for r in &mut out { r.share = r.sum.chaos / most }
    out
}

/// Against poe.ninja's price: -0.05 is 5% under. None without one, and when
/// it's so far off that it is most likely another version's.
pub fn versus(chaos: Option<f64>, ninja: Option<f64>, stack: f64) -> Option<f64> {
    let v = chaos? / (ninja.filter(|n| *n > 0.)? * stack.max(1.)) - 1.;
    (-0.8..=2.).contains(&v).then_some(v)
}
pub fn versus_words(v: Option<f64>) -> String {
    let Some(v) = v else { return String::new() };
    if v.abs() < 0.03 { "at market".into() } else { format!("{}% {}", text(round(v.abs() * 100.)), if v < 0. { "under" } else { "over" }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column { Item, Price, Value, Market, When }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sort { pub by: Column, pub up: bool }
impl Default for Sort { fn default() -> Sort { Sort { by: Column::When, up: false } } }
impl Column {
    pub const ALL: [Column; 5] = [Column::Item, Column::Price, Column::Value, Column::Market, Column::When];
    pub fn id(self) -> &'static str { ["item", "price", "value", "market", "when"][self as usize] }
}
impl Sort {
    /// Its header clicked: names start at A, the rest at the highest or newest.
    pub fn next(self, by: Column) -> Sort { Sort { by, up: if self.by == by { !self.up } else { by == Column::Item } } }
    pub fn read(v: &Value) -> Sort {
        let by = Column::ALL.into_iter().find(|c| v["key"] == c.id());
        match (by, v["dir"].as_str()) { (Some(by), Some(d @ ("asc" | "desc"))) => Sort { by, up: d == "asc" }, _ => Sort::default() }
    }
    pub fn saved(self) -> Value { serde_json::json!({ "key": self.by.id(), "dir": if self.up { "asc" } else { "desc" } }) }
    /// Those with nothing in the column last either way, equals the newest first.
    pub fn order(self, sales: &mut [&Sale], rates: &Rates, market: impl Fn(&Sale) -> Option<f64>) {
        let names = |s: &Sale| s.title().to_lowercase();
        let dir = |o: Ordering| if self.up { o } else { o.reverse() };
        if self.by == Column::Item { return sales.sort_by_cached_key_with(|s| names(s), |a, b| dir(locale_cmp(a, b))) }
        let value = |s: &Sale| match self.by { Column::Price | Column::Value => rates.chaos(&s.price), Column::Market => market(s), _ => Some(s.at as f64) }.filter(|v| v.is_finite());
        sales.sort_by_cached_key_with(|s| value(s), |a, b| match (a, b) { (Some(a), Some(b)) => dir(a.total_cmp(b)), (a, b) => b.is_some().cmp(&a.is_some()) })
    }
}
/// Sorts by what is worked out once an entry, then the newest first.
trait ByKey { fn sort_by_cached_key_with<K>(&mut self, key: impl Fn(&Sale) -> K, by: impl Fn(&K, &K) -> Ordering); }
impl ByKey for [&Sale] {
    fn sort_by_cached_key_with<K>(&mut self, key: impl Fn(&Sale) -> K, by: impl Fn(&K, &K) -> Ordering) {
        let mut all: Vec<(K, &Sale)> = self.iter().map(|s| (key(s), *s)).collect();
        all.sort_by(|a, b| by(&a.0, &b.0).then(b.1.at.cmp(&a.1.at)));
        for (to, (_, s)) in self.iter_mut().zip(all) { *to = s }
    }
}

/// Those between two reads. With none before, of the hour before it.
pub fn between(sales: &[Sale], from: Option<i64>, to: i64) -> impl Iterator<Item = &Sale> { let from = from.unwrap_or(to - 3_600_000); sales.iter().filter(move |s| s.at <= to && s.at > from) }

/// The changes of a read, less what was sold: 10 scarabs sold of 60 gone leaves 50.
/// `row`: its key, count and chaos, both below 0 for what went.
pub fn without_sold<L: Clone>(rows: &[L], sold: &[&Sale], uniques: &Uniques, poe2: bool, of: impl Fn(&L) -> (&str, f64), less: impl Fn(&L, f64) -> L) -> Vec<L> {
    let mut gone: HashMap<String, f64> = HashMap::new();
    for s in sold {
        let key = s.key(uniques, poe2);
        // Changes saved before each kind had its own key.
        if let Some(old) = kindless(&key).filter(|k| **k != key) { *gone.entry(old.into()).or_default() += s.stack }
        *gone.entry(key).or_default() += s.stack;
    }
    rows.iter().filter_map(|l| {
        let (key, count) = of(l);
        let n = if count < 0. { gone.get(key).copied().unwrap_or(0.) } else { 0. };
        if n == 0. { Some(l.clone()) } else if n >= -count { None } else { Some(less(l, (-count - n) / -count)) }
    }).collect()
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Day { pub day: i64, pub chaos: f64, pub count: usize }
/// Every day from the first with a sale, for the bars.
pub fn per_day(sales: &[&Sale], rates: &Rates, from: i64, now: i64) -> Vec<Day> {
    let start = woke_clock::day_start;
    let mut out: Vec<Day> = std::iter::successors(Some(start(sales.iter().map(|s| s.at).min().unwrap_or(now).max(from))), |d| Some(start(d + 36 * 3_600_000))).take_while(|d| *d <= now).map(|day| Day { day, ..Day::default() }).collect();
    for s in sales {
        let day = start(s.at);
        let Ok(i) = out.binary_search_by_key(&day, |d| d.day) else { continue };
        out[i].count += 1;
        out[i].chaos += rates.sold(s).unwrap_or(0.);
    }
    out
}

// ---- for Sessions ----

/// What you sold on the trade site in `league`, as the background keeps it: no
/// site is asked. Newest first, without what you left out in Net worth; one in a
/// currency with no price has none. Made for PoE 2, where a divine
/// counts at today's rate as Net worth saves no days there; PoE 1's own tab
/// goes by `Rates::at` with its days.
///
/// `ask`: `Cx::ask`, of the game `prices` are for. Up to 5,000 sales are read, so
/// not while drawing. None: they can't be read now, so keep those there were.
pub fn sold(league: &str, prices: &PriceBook, ask: impl Fn(&str, &Value) -> Result<String, String>) -> Option<Vec<Sold>> {
    #[derive(Default, Deserialize)]
    #[serde(default)]
    struct One { #[serde(deserialize_with = "soft")] id: String, #[serde(deserialize_with = "whole")] at: i64, #[serde(deserialize_with = "soft")] price: Price }
    #[derive(Deserialize)]
    struct Reply { league: String, sales: Value }
    let said: Reply = serde_json::from_str(&ask("trade-history", &json!({ "league": league, "read": "none" })).ok()?).ok()?;
    if said.league != league || !said.sales.is_array() { return None }
    let sales: Vec<One> = rows(said.sales);
    if sales.is_empty() { return Some(vec![]) }

    // Strict: a file that is locked now isn't one that isn't there.
    // PoE 2's picks were kept with PoE 1's until 1.330.26.
    let kept = |op: &str, folder: &str| ask(op, &json!({ "collection": folder, "key": format!("line-out:{league}") })).ok().map(|t| serde_json::from_str::<Value>(&t).unwrap_or_default());
    let mut doc = kept("doc-get-strict", if prices.poe2 { "net-worth-poe2" } else { "net-worth" })?;
    if doc.is_null() && prices.poe2 { doc = kept("doc-get", "net-worth").unwrap_or_default() }
    // A damaged one leaves nothing out.
    let whole = doc["league"] == league && doc["listed"].is_array();
    let out: HashSet<&str> = doc["sale"].as_array().filter(|_| whole).into_iter().flatten().filter_map(Value::as_str).collect();

    let rates = Rates::new(Some(prices).filter(|p| p.league == league), std::iter::empty());
    Some(sales.into_iter().filter(|s| !out.contains(s.id.as_str())).map(|s| Sold { at: s.at, chaos: rates.chaos(&s.price) }).collect())
}
