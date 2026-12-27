//! What a Soul Core does to a level 20 skill gem in PoE 1: the supports it can
//! imbue, each one's chance and price (soul-cores/imbue.ts, useImbue.ts).

use super::book::{PriceBook, Query, Row};
use super::gems::{self, GemVersion};
use super::overview::Of;
use crate::client::Client;
use crate::job::{Job, lock};
use crate::related::locale_cmp;
use serde::Deserialize;
use serde_json::Value;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Deserialize)]
struct Support { name: String, colour: char, #[serde(default)] bad: bool }
#[derive(Debug, Clone, Deserialize)]
struct Skill { c: char, s: Vec<usize> }
/// Which supports fit each skill: public/data/soul-cores.json.
#[derive(Debug, Clone, Deserialize)]
pub struct SoulData { supports: Vec<Support>, skills: HashMap<String, Skill> }
impl SoulData {
    pub fn knows(&self, skill: &str) -> bool { self.skills.contains_key(skill) }
}
/// Which core, in the order of `CORES`.
pub type Core = usize;

/// Each core's short name and the colour of support it gives; none for any.
pub const CORES: [(&str, Option<char>); 4] = [("Instability", None), ("Might", Some('r')), ("Finesse", Some('g')), ("Intellect", Some('b'))];
/// Fewer listings than this may be a joke ask: the row counts as 0.
pub const MIN_LISTINGS: f64 = 3.;

/// poe.ninja's imbued gem prices by "skill|support".
pub type ImbuedPrices = HashMap<String, f64>;

fn plain(support: &str) -> &str { support.strip_suffix(" Support").unwrap_or(support) }
fn price_key(skill: &str, support: &str) -> String { format!("{skill}|{}", plain(support)) }

#[derive(Debug, Clone, PartialEq)]
pub struct Roll { pub support: String, pub colour: char, pub bad: bool, /** `None`: too few listings, counted as 0. */ pub chaos: Option<f64> }

#[derive(Debug, Clone, PartialEq)]
pub struct CoreResult {
    pub core: &'static str,
    pub cost: Option<f64>,
    /// Most valuable first, bad ones last. All are equally likely. None in a `Ranked`.
    pub rolls: Vec<Roll>,
    pub good: usize,
    pub bad: usize,
    pub average: f64,
    /// The average less the core and the clean gem; `None` without their prices.
    pub profit: Option<f64>,
    /// The chance that a result sells for more than both.
    pub profit_chance: Option<f64>,
    pub unpriced: f64,
}
impl CoreResult {
    pub fn chance(&self) -> f64 { 1. / (self.good + self.bad) as f64 }
    pub fn bad_chance(&self) -> f64 { self.bad as f64 / (self.good + self.bad) as f64 }
}

/// What each core costs now.
pub fn costs(book: &PriceBook) -> [Option<f64>; CORES.len()] { CORES.map(|(core, _)| book.find(&Query::item(&format!("Soul Core of {core}"))).map(|f| f.row.chaos)) }

/// What one core makes of a skill; none where no support of its colour fits.
pub fn result(data: &SoulData, prices: &ImbuedPrices, core: Core, cost: Option<f64>, skill: &str, clean: Option<f64>) -> Option<CoreResult> {
    let (core, colour) = CORES[core];
    let mut rolls: Vec<Roll> = data.skills.get(skill)?.s.iter().filter_map(|i| data.supports.get(*i)).filter(|s| s.bad || colour.is_none_or(|c| c == s.colour))
        .map(|s| Roll { support: plain(&s.name).into(), colour: s.colour, bad: s.bad, chaos: prices.get(&price_key(skill, &s.name)).copied() }).collect();
    let bad = rolls.iter().filter(|r| r.bad).count();
    let good = rolls.len() - bad;
    if good == 0 { return None }
    let worth = |r: &Roll| r.chaos.unwrap_or(-1.);
    rolls.sort_by(|a, b| a.bad.cmp(&b.bad).then(worth(b).total_cmp(&worth(a))).then_with(|| a.support.to_lowercase().cmp(&b.support.to_lowercase())));
    let chance = 1. / rolls.len() as f64;
    let average = rolls.iter().fold(0., |sum, r| sum + chance * r.chaos.unwrap_or(0.));
    let spend = cost.zip(clean).map(|(core, gem)| core + gem);
    let share = |f: &dyn Fn(&Roll) -> bool| rolls.iter().filter(|r| f(r)).count() as f64 * chance;
    Some(CoreResult {
        core, cost, good, bad, average, profit: spend.map(|s| average - s), profit_chance: spend.map(|s| share(&|r| r.chaos.is_some_and(|c| c > s))),
        unpriced: share(&|r| r.chaos.is_none()), rolls,
    })
}

/// None goes last, and is as good as another none.
fn dearest(a: Option<f64>, b: Option<f64>) -> Ordering { b.unwrap_or(f64::NEG_INFINITY).total_cmp(&a.unwrap_or(f64::NEG_INFINITY)) }

/// Every core for a skill, best profit first.
pub fn results(data: &SoulData, prices: &ImbuedPrices, book: &PriceBook, skill: &str, clean: Option<f64>) -> Vec<CoreResult> {
    if !data.knows(skill) { return vec![] }
    let mut out: Vec<CoreResult> = costs(book).into_iter().enumerate().filter_map(|(core, cost)| result(data, prices, core, cost, skill, clean)).collect();
    out.sort_by(|a, b| dearest(a.profit, b.profit));
    out
}

/// One skill of a core's list. `result` is without its rolls: those of 500 skills are megabytes.
#[derive(Debug, Clone, PartialEq)]
pub struct Ranked { pub skill: String, pub colour: char, /** A clean level 20/20 copy's price. */ pub clean: Option<f64>, pub result: CoreResult }

/// What a clean level 20/20 copy of every skill sells for, read in one go.
pub fn clean_prices(data: &SoulData, book: &PriceBook) -> HashMap<String, f64> {
    let mut rows: HashMap<String, Vec<Row>> = HashMap::new();
    for r in book.blocks.iter().filter(|b| b.ns == "GEM").flat_map(|b| book.rows(b)) {
        if r.variant.is_some() && data.knows(&r.name) { rows.entry(r.name.to_string()).or_default().push(r) }
    }
    let own = gems::Kind { vaal: false, level: 20, quality: 20, corrupted: false };
    rows.into_iter().filter_map(|(name, rows)| Some((name, clean_level_20(&gems::list(&rows, &[], own), 20.)?))).collect()
}

/// Every skill a core can imbue, the best average profit first; those without one last, by average.
pub fn rank(data: &SoulData, prices: &ImbuedPrices, core: Core, cost: Option<f64>, clean: &HashMap<String, f64>) -> Vec<Ranked> {
    let mut out: Vec<Ranked> = data.skills.iter().filter_map(|(skill, s)| {
        let clean = clean.get(skill).copied();
        let result = CoreResult { rolls: vec![], ..result(data, prices, core, cost, skill, clean)? };
        Some(Ranked { skill: skill.clone(), colour: s.c, clean, result })
    }).collect();
    out.sort_by(|a, b| dearest(a.result.profit, b.result.profit).then(b.result.average.total_cmp(&a.result.average)).then_with(|| locale_cmp(&a.skill, &b.skill)));
    out
}

/// poe.ninja's ImbuedGem page. Two rows for one gem: the one with more listings.
pub fn read_lines(body: &Value) -> ImbuedPrices {
    let mut best: HashMap<String, (f64, f64)> = HashMap::new();
    for l in body["lines"].as_array().into_iter().flatten() {
        let (Some(name), Some(variant), Some(chaos)) = (l["name"].as_str(), l["variant"].as_str(), l["chaosValue"].as_f64()) else { continue };
        let listings = l["listingCount"].as_f64().unwrap_or(0.);
        let had = best.entry(price_key(name, variant)).or_insert((chaos, listings));
        if listings > had.1 { *had = (chaos, listings) }
    }
    best.into_iter().filter(|(_, p)| p.1 >= MIN_LISTINGS).map(|(k, p)| (k, p.0)).collect()
}

/// What a clean level 20 copy sells for: at your quality, else the closest
/// under it, else the cheapest.
pub fn clean_level_20(rows: &[GemVersion], quality: f64) -> Option<f64> {
    let clean = || rows.iter().filter(|r| !r.is.vaal && !r.is.corrupted && r.is.level == 20);
    let under = clean().filter(|r| f64::from(r.is.quality) <= quality).fold(None::<&GemVersion>, |b, r| if b.is_none_or(|b| r.is.quality > b.is.quality) { Some(r) } else { b });
    under.map(|r| r.chaos).or_else(|| clean().map(|r| r.chaos).min_by(f64::total_cmp))
}

// ---- loading ----

const FRESH_MS: f64 = 3_600_000.;
const RETRY_MS: f64 = 300_000.;

#[derive(Default)]
struct State { have: Option<(String, f64, Arc<ImbuedPrices>)>, failed: Option<(String, f64)>, loading: Option<String> }

/// poe.ninja's imbued prices: one request, only when a gem needs it, at most hourly.
pub struct ImbuedStore(Mutex<Option<State>>);

impl ImbuedStore {
    pub const fn new() -> ImbuedStore { ImbuedStore(Mutex::new(None)) }
    pub fn prices(&self, league: &str) -> Option<Arc<ImbuedPrices>> {
        lock(&self.0).as_ref()?.have.as_ref().filter(|h| h.0 == league).map(|h| h.2.clone())
    }
    /// Asks for a league's prices when there are none under an hour old. The
    /// answer is true when there's something new to show.
    pub fn want(&'static self, client: &Client, league: &str) -> Job<bool> {
        let league = league.to_string();
        client.job(move |c, cancel| {
            let now = c.clock.wall();
            {
                let mut s = lock(&self.0);
                let s = s.get_or_insert_default();
                let kept = s.have.as_ref().is_some_and(|h| h.0 == league && now - h.1 < FRESH_MS);
                let failed = s.failed.as_ref().is_some_and(|f| f.0 == league && now - f.1 < RETRY_MS);
                if league.is_empty() || kept || failed || s.loading.as_ref() == Some(&league) || cancel.is_cancelled() { return Ok(false) }
                s.loading = Some(league.clone());
            }
            let answer = c.overview(Of::Stash, &league, "ImbuedGem").and_then(|a| if a.ok() { a.json::<Value>() } else { Err(format!("poe.ninja answered {}", a.status)) });
            let mut s = lock(&self.0);
            let s = s.get_or_insert_default();
            s.loading = None;
            match answer {
                Ok(body) => { s.have = Some((league, now, Arc::new(read_lines(&body)))); Ok(true) }
                // In a pause nothing was asked: the next try waits only for that.
                Err(e) if c.ninja_left() > 0. => Err(e),
                Err(e) => { s.failed = Some((league, now)); Err(e) }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn cores_by_profit() {
        let data: SoulData = serde_json::from_value(json!({
            "supports": [{ "name": "Red Support", "colour": "r" }, { "name": "Green Support", "colour": "g" }, { "name": "Poverty Support", "colour": "w", "bad": true }],
            "skills": { "Fireball": { "c": "b", "s": [0, 1, 2] } },
        })).unwrap();
        let prices = read_lines(&json!({ "lines": [
            { "name": "Fireball", "variant": "Red", "chaosValue": 90, "listingCount": 5 }, { "name": "Fireball", "variant": "Red", "chaosValue": 900, "listingCount": 1 },
            { "name": "Fireball", "variant": "Green", "chaosValue": 30, "listingCount": 2 },
        ] }));
        assert_eq!(prices.len(), 1);
        let text = json!({ "itemOverviews": [] }).to_string();
        let book = PriceBook::read(format!("{}{}", &text[..text.len() - 2], r#"{"type":"Currency","lines":[{"name":"Soul Core of Might","chaos":10},{"name":"Soul Core of Instability","chaos":4}]}]}"#), "L", false, 1.).unwrap();
        let r = results(&data, &prices, &book, "Fireball", Some(5.));
        // Blue has no support to give; Finesse has no price.
        assert_eq!(r.iter().map(|r| (r.core, r.good, r.bad, r.profit)).collect::<Vec<_>>(), [("Might", 1, 1, Some(30.)), ("Instability", 2, 1, Some(21.)), ("Finesse", 1, 1, None)]);
        assert_eq!(r[0].profit_chance, Some(0.5));
        assert!(results(&data, &prices, &book, "Fireball", None).iter().all(|r| r.profit.is_none()));
        assert!(results(&data, &prices, &book, "Empower Support", None).is_empty());
    }
}
