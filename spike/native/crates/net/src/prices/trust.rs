//! How far to trust a poe.ninja price: one fake listing can set a thin item's.

use super::book::{GRAPH_DAYS, PriceBook, Row, graph_history};
use super::history::DAY_MS;
use super::poe2::utc_day;
use super::units::Rates;
use crate::js;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;
use crate::table::insight::median;

/// A step to this many times the usual price is suspect.
pub const HOLD_RATIO: f64 = 5.0;
pub const HOLD_MIN_JUMP: f64 = 1.0;
/// A price on one day only counts from here up (chaos).
pub const ONE_DAY_MIN: f64 = 10.0;
/// A step is real once held this many priced days.
const KEEP_DAYS: usize = 3;
/// A step this big never counts on time alone.
pub const NEVER_RATIO: f64 = 50.0;
/// PoE 1: thin with no price on this many of the last 7 days.
pub const THIN_GAPS: u32 = 3;
/// PoE 2: thin when fewer divines than this were traded.
pub const THIN_VOLUME_DIV: f64 = 0.05;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Currency,
    Cards,
    /// Uniques and gems: their lines are mostly gaps even when the price is real.
    Gear,
    Other,
}

pub fn category_of_ns(ns: &str) -> Category {
    match ns {
        "DIVINATION_CARD" => Category::Cards,
        "UNIQUE" | "GEM" => Category::Gear,
        _ => Category::Other,
    }
}

pub fn category_of_type(kind: &str) -> Category {
    match kind {
        "DivinationCard" => Category::Cards,
        "SkillGem" => Category::Gear,
        "Currency" | "Omen" => Category::Currency,
        _ if kind.starts_with("Unique") => Category::Gear,
        _ => Category::Other,
    }
}

// ---- gaps ----

/// How many of the last 7 days have no price, counted in the days the league
/// has prices for and scaled up to 7.
pub fn graph_gaps(graph: &[Option<f64>], days: usize) -> u32 {
    let window = days.min(GRAPH_DAYS);
    if window == 0 {
        return 0;
    }
    let tail = &graph[graph.len().saturating_sub(window)..];
    let gaps = window - tail.iter().flatten().count();
    js::round(gaps as f64 * GRAPH_DAYS as f64 / window as f64) as u32
}

/// A price today and none on the days before. Nothing comes before a league's first day.
pub fn priced_only_today(graph: &[Option<f64>], days: usize) -> bool {
    let tail = &graph[graph.len().saturating_sub(days.min(GRAPH_DAYS))..];
    days >= 2 && tail.split_last().is_some_and(|(today, before)| today.is_some() && before.iter().all(Option::is_none))
}

/// The longest history among these rows: how many days there are prices for.
pub fn league_days<'a>(rows: impl IntoIterator<Item = &'a Row>) -> usize {
    rows.into_iter().map(|r| graph_history(&r.graph)).max().unwrap_or(0)
}

/// Gaps of a category's row. A category poe.ninja tracks for fewer days than
/// the league counts only those. `own`: its `league_days`.
pub fn category_gaps(graph: &[Option<f64>], own: usize, days: usize) -> u32 {
    if own < days && graph.iter().all(Option::is_none) { 0 } else { graph_gaps(graph, own.min(days)) }
}

// ---- steps ----

/// poe.ninja's line as chaos a day, today last.
pub fn graph_chaos(chaos: f64, graph: &[Option<f64>]) -> Vec<Option<f64>> {
    let part = |v: f64| Some(1.0 + v / 100.0).filter(|p| *p > 0.0);
    let Some(today) = graph.last().copied().flatten().and_then(part) else { return vec![] };
    graph.iter().map(|v| v.and_then(part).map(|p| chaos * p / today)).collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Held long enough to be real.
    Confirmed,
    /// Not real yet: the price to count instead.
    From(f64),
}

/// A step up in a price series (today last, at `chaos`).
pub fn series_step(chaos: f64, series: &[Option<f64>], min_days: usize) -> Option<Step> {
    let priced: Vec<f64> = series.iter().flatten().copied().filter(|v| *v > 0.0).collect();
    if priced.len() < 2 {
        return None;
    }
    // Today back to the step.
    let held = priced.iter().rev().skip(1).take_while(|v| **v >= chaos / 2.0).count() + 1;
    let before = &priced[..priced.len() - held];
    let last = *before.last()?;
    if before.len() < min_days || chaos < last * HOLD_RATIO {
        return None;
    }
    let base = median(before);
    if chaos < base * HOLD_RATIO || chaos - base < HOLD_MIN_JUMP {
        return None;
    }
    Some(if chaos < base * NEVER_RATIO && held >= KEEP_DAYS { Step::Confirmed } else { Step::From(base) })
}

fn min_days(category: Category) -> usize { if category == Category::Gear { 3 } else { 2 } }
/// Whether `price_step` goes by the app's saved prices, not poe.ninja's line.
pub fn enough_saved(history: &[Option<f64>], category: Category) -> bool { history.iter().flatten().filter(|v| **v > 0.0).count() >= min_days(category) }

/// The step check on the app's saved prices (`history`: the days before today)
/// when it has enough, else on poe.ninja's line.
pub fn price_step(chaos: f64, graph: &[Option<f64>], history: &[Option<f64>], category: Category) -> Option<Step> {
    let min_days = min_days(category);
    let line = graph_chaos(chaos, graph);
    if !enough_saved(history, category) {
        return series_step(chaos, &line, min_days);
    }
    let with_today: Vec<_> = history.iter().copied().chain([Some(chaos)]).collect();
    let step = series_step(chaos, &with_today, min_days);
    // poe.ninja has had it 3 days too: real, unless it's a 50x step.
    let days: Vec<f64> = line.into_iter().flatten().collect();
    let line_held = days.len() >= KEEP_DAYS && days[days.len() - KEEP_DAYS..].iter().all(|v| *v >= chaos / 2.0);
    match step {
        Some(Step::From(base)) if chaos < base * NEVER_RATIO && line_held => Some(Step::Confirmed),
        s => s,
    }
}

/// With only the price a day and a week ago: the usual price a sudden step left behind.
pub fn saved_step(chaos: f64, day_ago: Option<f64>, week_ago: Option<f64>) -> Option<f64> {
    let usual = [day_ago, week_ago].into_iter().flatten().find(|v| *v > 0.0)?;
    (chaos > 0.0 && chaos >= usual * HOLD_RATIO && chaos - usual >= HOLD_MIN_JUMP).then_some(usual)
}

// ---- thin markets ----

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Thin {
    /// Days of the last 7 with no price (0 in PoE 2).
    pub gaps: u32,
    /// PoE 2: what was traded, in divines.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vol: Option<f64>,
}

pub fn thin_mark(gaps: u32, vol: Option<f64>, poe2: bool) -> Option<Thin> {
    if poe2 {
        return vol.filter(|v| *v < THIN_VOLUME_DIV).map(|v| Thin { gaps: 0, vol: Some(v) });
    }
    (gaps >= THIN_GAPS).then_some(Thin { gaps, vol: None })
}

/// "0.03 div".
pub fn vol_text(vol: f64) -> String {
    format!("{} div", if vol > 0.0 { js::num(js::precision(vol, 2)) } else { "0".into() })
}

impl Thin {
    /// The hover of the "!" after a price.
    pub fn text(&self) -> String {
        match self.vol {
            Some(v) => format!("Thin market: only {} traded on poe.ninja, so one listing can set it.", vol_text(v)),
            None => format!("Thin market: poe.ninja had no price on {} of the last 7 days, so one listing can set it.", self.gaps),
        }
    }
}

pub fn skip_thin_title(poe2: bool) -> String {
    let what = "Leave thin-market items out (the ! after a price)";
    if poe2 {
        format!("{what}: under {THIN_VOLUME_DIV} div traded on poe.ninja, so their prices are easy to fake.")
    } else {
        format!("{what}: poe.ninja had no price on {THIN_GAPS} or more of the last 7 days, so their prices are easy to fake.")
    }
}

// ---- the doubt beside a price ----

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Doubt {
    /// Priced today and on none of the days before.
    OneDay { usual: Option<f64> },
    /// A step over its usual price that hasn't held.
    Spike { usual: f64 },
    /// A card priced far over what its drop rate allows.
    DropRate,
    Thin(Thin),
    /// PoE 2, a new league's first week: a stand-in ("day1" or "tier").
    Estimate { from: String },
}

/// Why poe.ninja's price may be wrong. `days`: the book's `feed_days`.
/// `history`: the app's saved prices for the days before today, oldest first.
pub fn doubt(row: &Row, days: usize, history: &[Option<f64>], category: Category, poe2: bool) -> Option<Doubt> {
    let chaos = row.chaos;
    if !(chaos > 0.0) {
        return None;
    }
    if let Some(from) = &row.est {
        return Some(Doubt::Estimate { from: from.clone() });
    }
    // PoE 2 lines are the app's own record, so only the traded volume says thin.
    if poe2 {
        return thin_mark(0, row.vol, true).map(Doubt::Thin);
    }
    let gear = category == Category::Gear;
    if !gear && chaos >= ONE_DAY_MIN && priced_only_today(&row.graph, days) {
        let last = history.iter().rev().flatten().copied().find(|v| *v > 0.0);
        if last.is_none_or(|l| chaos >= l * HOLD_RATIO) {
            return Some(Doubt::OneDay { usual: last });
        }
    }
    match price_step(chaos, &row.graph, history, category) {
        Some(Step::From(usual)) => Some(Doubt::Spike { usual }),
        Some(Step::Confirmed) => None,
        None if gear => None,
        None => thin_mark(graph_gaps(&row.graph, days), None, false).map(Doubt::Thin),
    }
}

impl Doubt {
    /// The line under the price.
    pub fn text(&self, rates: &Rates) -> String {
        match self {
            Doubt::Estimate { from } if from == "day1" => {
                "Estimate: what it sold for in the last league's first days. poe.ninja has no price for this league yet.".into()
            }
            Doubt::Estimate { .. } => "Rough estimate from the reference filter's tier for it. poe.ninja has no price for this league yet.".into(),
            Doubt::DropRate => "Far more than a card this common can be worth for how often it drops. Likely a few fake listings.".into(),
            Doubt::Spike { usual } => format!("Usually {}. A sudden step like this is often a few fake listings.", rates.price(*usual)),
            Doubt::OneDay { usual: Some(u) } => {
                format!("Usually {}. poe.ninja priced it today only, which has been fake before.", rates.price(*u))
            }
            Doubt::OneDay { usual: None } => {
                "poe.ninja priced it today only, with no earlier price to check. Prices like this have been fake.".into()
            }
            Doubt::Thin(t) => t.text(),
        }
    }
}

/// Saved daily prices as the `days` days before `today`, oldest first. None
/// when the newest is over `fresh_days` old: a real rise since would look like a spike.
pub fn daily_series(rows: &[(String, f64)], today: &str, days: usize, fresh_days: usize) -> Option<Vec<Option<f64>>> {
    let start = js::date_parse(today)?;
    let by_date: HashMap<&str, f64> = rows.iter().filter(|(d, c)| d.as_str() < today && *c > 0.0).map(|(d, c)| (d.as_str(), *c)).collect();
    let out: Vec<_> = (1..=days).rev().map(|i| by_date.get(utc_day(start - i as f64 * DAY_MS).as_str()).copied()).collect();
    let newest = out.iter().rposition(Option::is_some)?;
    (days - newest <= fresh_days).then_some(out)
}

// ---- held prices ----

/// A price a window doesn't count as is.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Held {
    /// poe.ninja's price.
    pub ninja: f64,
    /// What counts instead; None: nothing.
    pub chaos: Option<f64>,
    /// "one-day", "spike" or "drop-rate".
    pub kind: &'static str,
}

impl<'de> Deserialize<'de> for Held {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Held, D::Error> {
        #[derive(Deserialize)]
        struct Saved { ninja: f64, #[serde(default)] chaos: Option<f64>, kind: String }
        let Saved { ninja, chaos, kind } = Saved::deserialize(d)?;
        Ok(Held { ninja, chaos, kind: ["one-day", "drop-rate"].into_iter().find(|k| *k == kind).unwrap_or("spike") })
    }
}

/// From the row's own 7-day line. A thin market alone is kept.
pub fn held_price(row: &Row, days: usize, category: Category, poe2: bool) -> Option<Held> {
    let (chaos, kind) = match doubt(row, days, &[], category, poe2)? {
        Doubt::OneDay { usual } => (usual, "one-day"),
        Doubt::Spike { usual } => (Some(usual), "spike"),
        _ => return None,
    };
    Some(Held { ninja: row.chaos, chaos, kind })
}

impl Held {
    pub fn why(&self) -> &'static str {
        match self.kind {
            "one-day" => "on the one day it had a price",
            "drop-rate" => "far more than a card this common can be worth",
            _ => "a sudden step from its usual price",
        }
    }
    pub fn text(&self, rates: &Rates) -> String {
        let (ninja, why) = (rates.price(self.ninja), self.why());
        if self.kind == "drop-rate" {
            return format!("poe.ninja: {ninja}, {why}. That's a few fake listings, so it counts as nothing.");
        }
        let counts = self.chaos.map_or("it counts as nothing".into(), |c| format!("it counts at its usual {}", rates.price(c)));
        format!("poe.ninja: {ninja}, {why}. Prices like that have been a few fake listings, so {counts} until the price holds.")
    }
}

// ---- cards against their drop rate ----

/// A card's share of what a Stacked Deck gives can't be more than this many decks' price.
const DROP_RATE_CAP: f64 = 2.0;

/// How often each card comes out of a Stacked Deck, by the Prohibited Library's weights.
#[derive(Clone, Debug, Default)]
pub struct CardChances(HashMap<String, f64>);

impl CardChances {
    /// The app's own.
    pub fn known() -> &'static CardChances {
        static KNOWN: OnceLock<CardChances> = OnceLock::new();
        KNOWN.get_or_init(|| CardChances::read(include_str!("../../../../../../renderer/src/web/woke/stacked-decks/pl-weights.json")).expect("the cards' weights"))
    }
    /// The app's stacked-decks/pl-weights.json.
    pub fn read(json: &str) -> Result<Self, String> {
        #[derive(serde::Deserialize)]
        struct File {
            weights: HashMap<String, f64>,
        }
        let File { weights } = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let sum: f64 = weights.values().sum();
        Ok(CardChances(if sum > 0.0 { weights.into_iter().map(|(k, w)| (k, w / sum)).collect() } else { HashMap::new() }))
    }
    /// 0 for a card the weights don't have.
    pub fn chance(&self, card: &str) -> f64 {
        self.0.get(card).copied().unwrap_or(0.0)
    }
    /// What a deck gives on average; a card with no price counts as 0.
    pub fn average(&self, price: impl Fn(&str) -> Option<f64>) -> Option<f64> {
        // In one order, so the sum is the same each time.
        let mut cards: Vec<_> = self.0.iter().collect();
        cards.sort_by(|a, b| a.0.cmp(b.0));
        (!cards.is_empty()).then(|| cards.into_iter().map(|(name, chance)| chance * price(name).unwrap_or(0.0)).sum())
    }
}

fn over_cap(chaos: f64, chance: f64, deck: Option<f64>) -> bool {
    chance > 0.0 && deck.is_some_and(|d| d > 0.0 && chaos * chance > DROP_RATE_CAP * d)
}

/// The most a card can be worth, None when unknown.
pub fn card_cap(chance: f64, deck: Option<f64>) -> Option<f64> {
    deck.filter(|d| *d > 0.0 && chance > 0.0).map(|d| DROP_RATE_CAP * d / chance)
}

/// `held` with the drop rate check on top. For a fake that climbs again, the
/// line's "usual" price is the earlier fake.
pub fn with_drop_rate(chaos: f64, held: Option<Held>, chance: f64, deck: Option<f64>) -> Option<Held> {
    let over = Held { ninja: chaos, chaos: None, kind: "drop-rate" };
    match held {
        Some(h) if h.chaos.is_some_and(|c| over_cap(c, chance, deck)) => Some(over),
        Some(h) => Some(h),
        None => over_cap(chaos, chance, deck).then_some(over),
    }
}

impl PriceBook {
    /// A Stacked Deck in chaos, for the drop rate check.
    pub fn deck_price(&self) -> Option<f64> {
        self.first_plain("Stacked Deck").filter(|c| *c > 0.0)
    }
    fn first_plain(&self, name: &str) -> Option<f64> {
        self.find(&super::book::Query::item(name)).map(|f| f.row.chaos)
    }
}
