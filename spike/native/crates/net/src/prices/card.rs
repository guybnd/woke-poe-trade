//! How a poe.ninja price reads on the instant card and beside a verdict.

use super::book::{Found, PriceBook, Query, Row};
use super::units::{PriceUnit, Rates, worth_a_divine};
use crate::js;
use crate::table::rows::short_age;
use serde::Serialize;
use woke_core::Namespace;
use woke_core::parser::item::ParsedItem;

/// A price's digits here: whole from 100, else two or three that count.
pub fn num(v: f64) -> String {
    match v {
        _ if js::round(v) >= 1000.0 => js::locale(js::round(v)),
        _ if v >= 100.0 => js::num(js::round(v)),
        _ if v >= 10.0 => js::num(js::fixed(v, 1)),
        _ => js::num(js::precision(v, 2)),
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NinjaPrice {
    /// "34c", "2.4 div", or "281 per c" for items under a chaos.
    pub main: String,
    /// `main` is the price of one; false for "N per c".
    pub each: bool,
    /// The other way round: "225 per div", or "2,340c" for a div price.
    pub sub: Option<String>,
}

fn some(rate: Option<f64>) -> Option<f64> {
    rate.filter(|r| *r > 0.0)
}

/// One item at `chaos`. `is_divine`: it is a Divine Orb, which reads in the small unit.
pub fn ninja_price(chaos: f64, rates: &Rates, is_divine: bool) -> NinjaPrice {
    if !(chaos > 0.0) {
        return NinjaPrice { main: "—".into(), each: false, sub: None };
    }
    let ex = rates.small_exalt();
    let whole = |v: f64| ex.map_or_else(|| format!("{}c", num(v)), |e| format!("{} ex", num(v / e)));
    let small_each = chaos >= ex.unwrap_or(1.0);
    // Under one of the small unit, how many it buys says more than "0c".
    let small = if small_each {
        whole(chaos)
    } else {
        format!("{} per {}", num(ex.unwrap_or(1.0) / chaos), if ex.is_some() { "ex" } else { "c" })
    };
    if is_divine {
        return NinjaPrice { main: if ex.is_some() { small } else { whole(chaos) }, each: true, sub: None };
    }
    let Some(rate) = some(rates.divine) else { return NinjaPrice { main: small, each: small_each, sub: None } };
    if worth_a_divine(chaos, rate) {
        return NinjaPrice { main: format!("{} div", num(chaos / rate)), each: true, sub: Some(whole(chaos)) };
    }
    let div_each = chaos * 10.0 >= rate;
    let in_div = if div_each { format!("{} div", num(chaos / rate)) } else { format!("{} per div", num(rate / chaos)) };
    if rates.pick == PriceUnit::Divine {
        return NinjaPrice { main: in_div, each: div_each, sub: Some(small) };
    }
    NinjaPrice { main: small, each: small_each, sub: Some(in_div) }
}

/// What a stack is worth: "238c", "1.4 div", "46 ex".
pub fn ninja_total(chaos: f64, rates: &Rates) -> String {
    match (some(rates.divine), rates.small_exalt()) {
        (Some(d), _) if rates.pick == PriceUnit::Divine || worth_a_divine(chaos, d) => format!("{} div", num(chaos / d)),
        (_, Some(e)) => format!("{} ex", num(chaos / e)),
        _ => format!("{}c", num(chaos)),
    }
}

/// 0.1 to 1 divine in the small unit, for paying part of a divine.
pub fn divine_tenths(divine: f64, rates: &Rates) -> Vec<(String, String)> {
    let small = |part: f64| match rates.small_exalt() {
        Some(e) => format!("{} ex", num(js::round(part / e))),
        None => format!("{}c", num(js::round(part))),
    };
    (1..=10)
        .map(|i| {
            let div = if i == 10 { "1 div".into() } else { format!("0.{i} div") };
            (div, small(divine * f64::from(i) / 10.0))
        })
        .collect()
}

/// One side of an exchange rate: a count of the item or of a currency.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RateSide {
    pub n: String,
    /// "item", "c", "div" or "ex".
    pub of: &'static str,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NinjaRate {
    pub left: RateSide,
    pub right: RateSide,
}

/// The item against an exalt (PoE 2), a chaos and a divine: whichever side is
/// worth less gets the count. `own`: the item is that orb itself ("ex", "c",
/// "div"), which has no line of its own. `rates.exalt` whatever unit is picked.
pub fn ninja_rates(chaos: f64, rates: &Rates, own: Option<&str>) -> Vec<NinjaRate> {
    if !(chaos > 0.0) {
        return vec![];
    }
    let side = |n: String, of| RateSide { n, of };
    let row = |unit: f64, of: &'static str| {
        let worth = chaos / unit;
        if worth >= 1.0 {
            NinjaRate { left: side("1".into(), "item"), right: side(num(worth), of) }
        } else {
            NinjaRate { left: side("1".into(), of), right: side(num(1.0 / worth), "item") }
        }
    };
    let units = [(some(rates.exalt), "ex"), (Some(1.0), "c"), (some(rates.divine), "div")];
    units.into_iter().filter(|(_, of)| own != Some(of)).filter_map(|(u, of)| Some(row(u?, of))).collect()
}

/// A % line for the other side of a rate: +100% becomes -50%.
pub fn invert_graph(graph: &[Option<f64>]) -> Vec<Option<f64>> {
    let turn = |v: f64| Some(1.0 + v / 100.0).filter(|p| *p > 0.0).map(|p| (1.0 / p - 1.0) * 100.0);
    graph.iter().map(|v| v.and_then(turn)).collect()
}

/// Saved divine prices as a Chaos Orb's line, which ends near 1.
pub fn invert_saved(line: &[Option<f64>], divine: f64) -> Option<Vec<Option<f64>>> {
    (!line.is_empty() && divine > 0.0).then(|| line.iter().map(|v| v.filter(|v| *v > 0.0).map(|v| divine / v)).collect())
}

impl PriceBook {
    /// poe.ninja prices everything in chaos, so it has no row for a Chaos Orb.
    /// This one is 1c, with the Divine Orb's line turned over. No slug: there
    /// is no page of its own.
    pub fn chaos_orb(&self, item: &ParsedItem) -> Option<Found> {
        self.divine?;
        if item.info.namespace != Namespace::Item || item.info.ref_name != "Chaos Orb" {
            return None;
        }
        let line = self.find(&Query::item("Divine Orb")).map(|f| f.row.graph).unwrap_or_default();
        let row = Row { name: "Chaos Orb".into(), chaos: 1.0, graph: invert_graph(&line), ..Default::default() };
        let game = if self.poe2 { "poe2" } else { "poe1" };
        Some(Found { row, slug: String::new(), url: format!("https://poe.ninja/{game}/economy/currency") })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DataAge {
    pub text: String,
    /// Loads have been failing for hours.
    pub stale: bool,
}

/// "1 div = 150c · poe.ninja 12m ago".
pub fn data_age(rates: &Rates, updated_at: Option<f64>, now: f64, loading: bool) -> Option<DataAge> {
    let divine = some(rates.divine)?;
    let age = (now - updated_at?).max(0.0);
    let rate = match rates.small_exalt() {
        Some(e) => format!("1 div = {} ex", js::num(js::round(divine / e))),
        None => format!("1 div = {}c", js::num(js::round(divine))),
    };
    let fresh = |text| Some(DataAge { text, stale: false });
    if age > 2.0 * 3_600_000.0 {
        // After a long idle a new load is normally already on its way.
        if loading {
            return fresh(format!("{rate} · updating from poe.ninja"));
        }
        return Some(DataAge { text: format!("{rate}, but poe.ninja hasn't updated in {}, so that may be off", short_age(age)), stale: true });
    }
    let when = if age < 60_000.0 { "just now".into() } else { format!("{} ago", short_age(age)) };
    fresh(format!("{rate} · poe.ninja {when}"))
}

/// The title bar's divine rate, with a ladder of divine fractions.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DivRate {
    /// "chaos" or "ex".
    pub unit: &'static str,
    pub amount: f64,
    /// "150 c", "404 ex".
    pub text: String,
    pub orb: &'static str,
    pub ladder: Vec<DivRung>,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DivRung {
    pub div: f64,
    pub amount: f64,
    pub text: String,
}

pub fn div_rate(rates: &Rates) -> Option<DivRate> {
    let divine = some(rates.divine)?;
    let (unit, per, short, orb) = match rates.small_exalt() {
        Some(e) => ("ex", e, "ex", "Exalted Orb"),
        None => ("chaos", 1.0, "c", "Chaos Orb"),
    };
    let amount = divine / per;
    let text = |n: f64| {
        let n = if n.abs() >= 10.0 { js::locale(js::round(n)) } else { js::num(js::round(n * 10.0) / 10.0) };
        format!("{n} {short}")
    };
    let rung = |div| DivRung { div, amount: amount * div, text: text(amount * div) };
    Some(DivRate { unit, amount, text: text(amount), orb, ladder: [0.1, 0.2, 0.3, 0.5, 0.7, 0.9].map(rung).to_vec() })
}
