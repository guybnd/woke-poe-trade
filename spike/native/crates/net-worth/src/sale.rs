//! What each sale is worth in chaos. Ported from net-worth/sales.ts, and from
//! analytics/poe2/sales-income.ts for Sessions.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use woke_net::prices::book::PriceBook;
use woke_net::prices::tags::NINJA_CURRENCY;
use woke_net::prices::units::PriceUnit;
use woke_net::prices::worth::Worth;
use woke_sessions::sales::Sold;
use woke_sessions::saved::{num, rows, soft, whole};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Price { #[serde(deserialize_with = "soft", serialize_with = "num")] pub amount: f64, #[serde(deserialize_with = "soft")] pub currency: String }

/// Chaos per trade tag, and a divine on the days it was saved.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rates { pub of: HashMap<String, f64>, pub days: Vec<(i64, f64)> }
/// How near a saved day has to be.
const DAY_RATE: i64 = 36 * 3_600_000;
impl Rates {
    /// `book`: None while poe.ninja hasn't been read. `days`: of the same league.
    pub fn new(book: Option<&PriceBook>, days: impl Iterator<Item = (i64, Option<f64>)>) -> Rates {
        let Some(book) = book else { return Rates { of: HashMap::from([("chaos".into(), 1.)]), days: vec![] } };
        let mut all = Worth::from_book(book, PriceUnit::default(), &book.league).other;
        // PoE 1 sums up those it always did; a sale in another orb says so.
        if !book.poe2 { all.retain(|tag, _| NINJA_CURRENCY.iter().any(|t| t.0 == tag)) }
        all.insert("chaos".into(), 1.);
        if let Some(d) = book.divine.filter(|d| *d != 0.) { all.insert("divine".into(), d); }
        Rates { of: all, days: days.filter_map(|(at, d)| Some((at, d.filter(|d| *d > 0.)?))).collect() }
    }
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
