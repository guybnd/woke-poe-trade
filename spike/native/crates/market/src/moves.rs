//! What moved, against prices of a while ago: Movers, the search's change and
//! the watchlist's lines.
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;
use woke_net::prices::list::{Item, Key, List};
use woke_net::prices::trust::thin_mark;
use woke_net::prices::units::{PriceUnit, Rates};

const HOUR: f64 = 3_600_000.;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Period { H6, #[default] H24, D7 }
impl Period {
    pub const ALL: [Period; 3] = [Period::H6, Period::H24, Period::D7];
    pub fn id(self) -> &'static str { match self { Period::H6 => "6h", Period::H24 => "24h", Period::D7 => "7d" } }
    pub fn of(id: &str) -> Period { Period::ALL.into_iter().find(|p| p.id() == id).unwrap_or_default() }
    pub fn ms(self) -> f64 { match self { Period::H6 => 6. * HOUR, Period::H24 => 24. * HOUR, Period::D7 => 168. * HOUR } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Corrupted { #[default] Any, Only, Hide }
impl Corrupted {
    pub fn id(self) -> &'static str { match self { Corrupted::Any => "any", Corrupted::Only => "only", Corrupted::Hide => "hide" } }
    pub fn of(id: &str) -> Corrupted { match id { "only" => Corrupted::Only, "hide" => Corrupted::Hide, _ => Corrupted::Any } }
    pub fn lets(self, i: &Item) -> bool { match self { Corrupted::Any => true, Corrupted::Only => i.corrupted(), Corrupted::Hide => !i.corrupted() } }
}

/// Every price at a time before.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Then { prices: HashMap<(Arc<str>, Arc<str>, Arc<str>), f64>, pub divine: Option<f64>, pub exalt: Option<f64> }
impl Then {
    fn of<'a>(items: impl IntoIterator<Item = (&'a Item, f64)>, divine: Option<f64>, poe2: bool) -> Then {
        let prices: HashMap<_, _> = items.into_iter().map(|(i, c)| ((i.kind.clone(), i.name.clone(), i.variant.clone()), c)).collect();
        let mut then = Then { prices, divine, exalt: None };
        then.exalt = then.price(("Currency", "Exalted Orb", "")).filter(|e| poe2 && *e > 0.);
        then
    }
    pub fn price(&self, key: Key) -> Option<f64> { self.prices.get(&(key.0.into(), key.1.into(), key.2.into())).copied() }
    pub fn is_empty(&self) -> bool { self.prices.is_empty() }

    /// From a snapshot the app saved ("market-at"), if it isn't much older than
    /// the period: with the app closed for a while the nearest can be days old.
    pub fn saved(text: &str, from: f64, period: Period, poe2: bool) -> Option<Then> {
        let s: Snapshot = serde_json::from_str(text).ok()?;
        (!s.items.is_empty() && from - s.ts <= period.ms() / 4.).then(|| Then::of(s.items.iter().map(|i| (i, i.chaos)), s.divine, poe2))
    }
    /// From a day's rows ("market-daily-date").
    pub fn day(text: &str, poe2: bool) -> Option<Then> {
        let rows: Vec<Day> = serde_json::from_str(text).ok()?;
        (!rows.is_empty()).then(|| Then::of(rows.iter().map(|r| (&r.item, r.item.chaos)), rows.iter().find_map(|r| r.divine.filter(|d| *d != 0.)), poe2))
    }
    /// By poe.ninja's own line, when the app hasn't saved far enough back. It has none for 6 hours.
    pub fn by_line(now: &List, period: Period, poe2: bool) -> Then {
        let at = |i: &Item| match period { Period::H6 => None, Period::H24 => i.d1, Period::D7 => i.d7 };
        let then = Then::of(now.items.iter().filter_map(|i| Some((i, at(i)?))), None, poe2);
        Then { divine: then.price(("Currency", "Divine Orb", "")).filter(|d| *d >= 1.), ..then }
    }
}
/// As the app saves them.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Snapshot { pub ts: f64, pub divine: Option<f64>, pub items: Vec<Item> }
/// An item's row of a day.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Day { pub date: String, pub ts: f64, pub divine: Option<f64>, #[serde(flatten)] pub item: Item }

/// How moves are measured: in the unit the player reads, so a divine that
/// moved doesn't show as every item moving.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measure { ratio: f64, /** Its own price in itself never moves. */ orb: Option<&'static str> }
impl Measure {
    pub fn new(now: &Rates, then: &Then) -> Measure {
        let by = |now: Option<f64>, then: Option<f64>, orb| match (now, then) { (Some(n), Some(t)) if n > 0. && t > 0. => Some(Measure { ratio: t / n, orb: Some(orb) }), _ => None };
        match now.pick {
            PriceUnit::Divine => by(now.divine, then.divine, "Divine Orb"),
            PriceUnit::Exalt => by(now.exalt, then.exalt, "Exalted Orb"),
            PriceUnit::Chaos => None,
        }.unwrap_or(Measure { ratio: 1., orb: None })
    }
    /// 0.25 is a quarter more.
    pub fn change(&self, now: f64, then: f64) -> f64 { now / then * self.ratio - 1. }
    /// The same for any item: the orb it's measured in moves in chaos.
    pub fn change_of(&self, kind: &str, name: &str, now: f64, then: f64) -> f64 { if kind == "Currency" && self.orb == Some(name) { now / then - 1. } else { self.change(now, then) } }
    fn is_orb(&self, i: &Item) -> bool { self.orb.is_some_and(|o| i.key() == ("Currency", o, "")) }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mover { pub item: Item, pub then: f64, pub change: f64 }
#[derive(Clone, Copy, Debug, Default)]
pub struct Want<'a> { /** Cheaper ones are left out, in chaos. */ pub least: f64, pub kind: Option<&'a str>, pub thin: bool, pub corrupted: Corrupted }

const MOST: usize = 50;

/// The biggest moves first.
pub fn movers(now: &List, then: &Then, measure: &Measure, want: Want, poe2: bool) -> Vec<Mover> {
    let mut out: Vec<(&Item, f64, f64)> = now.items.iter()
        .filter(|i| want.kind.is_none_or(|k| k == &*i.kind) && i.chaos >= want.least && (want.thin || thin_mark(i.gaps, i.vol, poe2).is_none()) && want.corrupted.lets(i) && !measure.is_orb(i))
        .filter_map(|i| { let was = then.price(i.key()).filter(|c| *c > 0.)?; Some((i, was, measure.change(i.chaos, was))) }).collect();
    out.sort_by(|a, b| b.2.abs().total_cmp(&a.2.abs()));
    out.truncate(MOST);
    out.into_iter().map(|(i, then, change)| Mover { item: i.clone(), then, change }).collect()
}

/// The divine's own move: in exalts in PoE 2, where it's traded for them.
pub fn divine_move(now: &Rates, then: &Then) -> Option<f64> {
    let (n, t) = (now.divine.filter(|d| *d > 0.)?, then.divine.filter(|d| *d > 0.)?);
    Some(match (now.pick, now.exalt, then.exalt) { (PriceUnit::Exalt, Some(en), Some(et)) => n / en / (t / et) - 1., _ => n / t - 1. })
}

// ---- the watchlist ----

/// A watched item's own line over the last days, in the unit it's typed in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Line { pub values: Vec<f64>, pub times: Vec<f64>, /** Against 24 hours ago. */ pub change: Option<f64> }
const DAYS: usize = 14;

/// `days`: its saved days, oldest first. `orbs`: the Exalted Orb's, by date (PoE 2).
/// Today's counts at the price now: what is saved of it can be half an hour behind.
pub fn line(now: Option<(&Item, f64)>, name: &str, days: &[Day], orbs: &HashMap<String, f64>, rates: &Rates, then: &Then) -> Line {
    let u = rates.typed(name);
    let one = |divine: Option<f64>, exalt: Option<f64>| match u.label { "div" => divine, "ex" => exalt, _ => Some(1.) }.filter(|r| *r > 0.);
    let mut points: Vec<(f64, f64)> = days[days.len().saturating_sub(DAYS)..].iter().filter_map(|d| Some((d.ts, d.item.chaos / one(d.divine, orbs.get(&d.date).copied())?))).collect();
    if let (Some((item, at)), Some(last)) = (now, points.last_mut()) && woke_net::prices::poe2::utc_day(last.0) == woke_net::prices::poe2::utc_day(at) { *last = (at, item.chaos / u.chaos) }
    let change = now.and_then(|(item, _)| { let was = then.price(item.key())? / one(then.divine, then.exalt)?; (was != 0.).then(|| item.chaos / u.chaos / was - 1.) });
    Line { values: points.iter().map(|p| p.1).collect(), times: points.iter().map(|p| p.0).collect(), change }
}
