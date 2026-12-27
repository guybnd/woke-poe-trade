//! Trades that were done: the sales log, and what it adds up to.
use crate::book::{Dir, Offer};
use crate::read::Price;
use serde::{Deserialize, Serialize};
use woke_core::js;
use woke_net::prices::book::PriceBook;

/// As it is in a league's file, which today's app and Sessions read too.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sale {
    pub id: String,
    pub dir: Dir,
    pub who: String,
    pub item: String,
    #[serde(serialize_with = "js::ser_num")]
    pub qty: f64,
    pub price: Option<Price>,
    /// What it was worth then; None when poe.ninja had no price.
    #[serde(default, serialize_with = "js::ser_opt")]
    pub chaos: Option<f64>,
    #[serde(default, serialize_with = "js::ser_opt")]
    pub divine: Option<f64>,
    #[serde(default)]
    pub league: String,
    pub at: i64,
    /// By your word: the game's log had no "Trade accepted".
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub manual: bool,
}
/// The same for the same line of the log, so that reading it again after a restart logs nothing twice.
pub fn id(o: &Offer, at: i64) -> String {
    let dir = match o.dir { Dir::Sell => "sell", Dir::Buy => "buy" };
    format!("{dir}:{}:{}:{}", o.who, o.item, at.div_euclid(1000))
}
impl Sale {
    pub fn of(o: &Offer, at: i64, chaos: Option<f64>, divine: Option<f64>, manual: bool) -> Sale {
        Sale { id: id(o, at), dir: o.dir, who: o.who.clone(), item: o.item.clone(), qty: o.qty, price: o.price.clone(), chaos, divine, league: o.league.clone(), at, manual }
    }
    /// Chaos in, or out.
    pub fn net(&self) -> f64 { self.chaos.unwrap_or(0.) * if self.dir == Dir::Sell { 1. } else { -1. } }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Totals { pub sold: f64, pub spent: f64, pub sales: usize, pub buys: usize, /** Without a price, so in no sum. */ pub unpriced: usize }
impl Totals {
    pub fn of<'a>(list: impl IntoIterator<Item = &'a Sale>) -> Totals {
        let mut t = Totals::default();
        for s in list {
            if s.chaos.is_none() { t.unpriced += 1 }
            let (sum, count) = if s.dir == Dir::Sell { (&mut t.sold, &mut t.sales) } else { (&mut t.spent, &mut t.buys) };
            *sum += s.chaos.unwrap_or(0.);
            *count += 1;
        }
        t
    }
    pub fn net(&self) -> f64 { self.sold - self.spent }
}

/// One day of the log, with its trades by their place in the list.
#[derive(Debug, PartialEq)]
pub struct Day { pub day: i64, pub net: f64, pub trades: std::ops::Range<usize>, /** More of that day isn't listed. */ pub partial: bool }
/// The first `most` of a list, newest first, by day. `day_of`: the day of a time on this PC's calendar.
pub fn days(list: &[Sale], most: usize, day_of: impl Fn(i64) -> i64) -> Vec<Day> {
    let mut out: Vec<Day> = vec![];
    for (i, s) in list.iter().take(most).enumerate() {
        let day = day_of(s.at);
        if out.last().is_none_or(|d| d.day != day) { out.push(Day { day, net: 0., trades: i..i, partial: false }) }
        if let Some(d) = out.last_mut() { d.net += s.net(); d.trades.end = i + 1 }
    }
    if let (Some(d), Some(next)) = (out.last_mut(), list.get(most)) { d.partial = day_of(next.at) == d.day }
    out
}

/// What a price is in chaos. `price`: chaos for one of a name, None without a price.
pub fn chaos(p: Option<&Price>, price: &dyn Fn(&str) -> Option<f64>) -> Option<f64> {
    let p = p?;
    if p.currency == "Chaos Orb" { Some(p.amount) } else { Some(price(&p.currency)? * p.amount) }
}
/// How a bulk price compares with poe.ninja's for the same items: -0.09 is 9% under.
pub fn delta(o: &Offer, price: &dyn Fn(&str) -> Option<f64>) -> Option<f64> {
    if !o.bulk { return None }
    let paid = chaos(o.price.as_ref(), price)?;
    let one = if o.item == "Chaos Orb" { 1. } else { price(&o.item)? };
    (one > 0. && o.qty > 0.).then(|| paid / (one * o.qty) - 1.)
}
/// The same for one unique or divination card too: a rare has no price of its own, and a gem's hangs on its level.
pub fn delta_of_any(o: &Offer, book: &PriceBook) -> Option<f64> {
    let price = |n: &str| book.worth(n);
    if o.bulk { return delta(o, &price) }
    let item = o.item.replace(',', " ").split_whitespace().collect::<Vec<_>>().join(" ");
    let unique = item.match_indices(' ').rev().find_map(|(at, _)| book.by_name("UNIQUE", &item[..at]));
    let one = unique.or_else(|| book.by_name("DIVINATION_CARD", &item))?.chaos;
    (one > 0.).then(|| chaos(o.price.as_ref(), &price)).flatten().map(|c| c / one - 1.)
}
/// Over its worth is good when you sell, under it when you buy.
pub fn good(dir: Dir, delta: f64) -> bool { if dir == Dir::Buy { delta <= 0. } else { delta >= 0. } }
