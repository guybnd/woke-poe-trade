//! What a name costs: poe.ninja's rows for it, and the trade site's price for
//! what poe.ninja can't price.
use std::collections::HashMap;
use std::sync::Arc;
use woke_net::prices::book::{PriceBook, Query, Row, is_runic_base};
use woke_net::prices::lookup::{ASSUMED_LEVEL, wombgift_level};
use woke_net::prices::list::Item;
use woke_net::prices::trust::THIN_GAPS;

/// From the trade site's listings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quote { pub chaos: f64, pub listings: f64 }

/// The versions poe.ninja has of one item, in chaos.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spread { pub min: f64, pub median: f64, pub max: f64, pub count: usize }

pub trait Prices: Send + Sync {
    fn price(&self, name: &str, variant: Option<&str>) -> Option<f64>;
    /// The days without a price of the row `price` reads, when they make it a thin market.
    fn thin(&self, name: &str, variant: Option<&str>) -> Option<u32>;
    /// `skip_thin`: without the thin ones.
    fn variants(&self, name: &str, skip_thin: bool) -> Option<Spread>;
    /// Each of its rows is a thin market.
    fn all_thin(&self, name: &str) -> bool;
    fn quote(&self, name: &str) -> Option<Quote>;
}
/// Before there are any.
pub struct NoPrices;
impl Prices for NoPrices {
    fn price(&self, _: &str, _: Option<&str>) -> Option<f64> { None }
    fn thin(&self, _: &str, _: Option<&str>) -> Option<u32> { None }
    fn variants(&self, _: &str, _: bool) -> Option<Spread> { None }
    fn all_thin(&self, _: &str) -> bool { false }
    fn quote(&self, _: &str) -> Option<Quote> { None }
}

/// The variant asked for, else the plain row, else the one a map drop has,
/// else the cheapest: what it's worth is never made more of than it is.
fn pick<'a, I: Iterator<Item = &'a Item>>(rows: impl Fn() -> I, name: &str, variant: Option<&str>) -> Option<&'a Item> {
    if let Some(v) = variant.filter(|v| !v.is_empty()) && let Some(r) = rows().find(|r| *r.variant == *v) { return Some(r) }
    let plain = || rows().filter(|r| r.variant.is_empty());
    plain().find(|r| &*r.kind == "Currency").or_else(|| plain().next())
        .or_else(|| wombgift_level(name, ASSUMED_LEVEL).and_then(|v| rows().find(|r| *r.variant == *v)))
        .or_else(|| cheapest(rows()))
}
fn spread<'a>(rows: impl Iterator<Item = &'a Item>, skip_thin: bool) -> Option<Spread> {
    let mut all: Vec<f64> = rows.filter(|r| !skip_thin || !is_thin(r)).map(|r| r.chaos).collect();
    all.sort_by(f64::total_cmp);
    let mid = all.len() / 2;
    let median = if all.len() % 2 == 1 { all[mid] } else { (all.get(mid.checked_sub(1)?)? + all[mid]) / 2. };
    Some(Spread { min: all[0], median, max: *all.last()?, count: all.len() })
}
/// PoE 1's rows as the Ctrl + Space search has them: nothing is kept twice for its answers.
pub(crate) struct Searched<'a>(pub &'a woke_search_rows::Prices);
impl Prices for Searched<'_> {
    fn price(&self, name: &str, variant: Option<&str>) -> Option<f64> { pick(|| self.0.rows(name), name, variant).map(|r| r.chaos) }
    fn thin(&self, name: &str, variant: Option<&str>) -> Option<u32> { pick(|| self.0.rows(name), name, variant).filter(|r| is_thin(r)).map(|r| r.gaps) }
    fn variants(&self, name: &str, skip_thin: bool) -> Option<Spread> { spread(self.0.rows(name), skip_thin) }
    fn all_thin(&self, name: &str) -> bool { self.0.rows(name).next().is_some() && self.0.rows(name).all(is_thin) }
    fn quote(&self, _: &str) -> Option<Quote> { None }
}

fn cheapest<'a>(rows: impl Iterator<Item = &'a Item>) -> Option<&'a Item> { rows.reduce(|m, r| if r.chaos < m.chaos { r } else { m }) }

type Quotes = Box<dyn Fn(&str) -> Option<Quote> + Send + Sync>;
/// PoE 1's rows by name, each at the price that counts.
pub struct Poe1 { rows: Vec<Item>, by_name: HashMap<Arc<str>, Vec<u32>>, quotes: Quotes }
impl Poe1 {
    pub fn new(book: &PriceBook) -> Poe1 {
        let rows: Vec<Item> = book.list().counted().map(|(i, chaos)| Item { chaos, ..i.clone() }).collect();
        let mut by_name: HashMap<Arc<str>, Vec<u32>> = HashMap::new();
        for (i, r) in rows.iter().enumerate() {
            by_name.entry(r.name.clone()).or_default().push(i as u32);
        }
        Poe1 { rows, by_name, quotes: Box::new(|_| None) }
    }
    /// The trade site's prices, by name.
    pub fn quoted(mut self, quotes: impl Fn(&str) -> Option<Quote> + Send + Sync + 'static) -> Poe1 { self.quotes = Box::new(quotes); self }
    fn named(&self, name: &str) -> impl Iterator<Item = &Item> { self.by_name.get(name).into_iter().flatten().map(|i| &self.rows[*i as usize]) }
    pub fn row(&self, name: &str, variant: Option<&str>) -> Option<&Item> { pick(|| self.named(name), name, variant) }
    /// For a search box: names that begin with it first.
    pub fn search(&self, text: &str, most: usize) -> Vec<&Item> {
        let q = woke_base::text::trim(text).to_lowercase();
        if q.encode_utf16().count() < 2 { return vec![] }
        let (mut begins, mut has) = (vec![], vec![]);
        for r in &self.rows {
            let name = r.name.to_lowercase();
            if name.starts_with(&q) { begins.push(r) } else if name.contains(&q) { has.push(r) }
            if begins.len() >= most { break }
        }
        begins.extend(has);
        begins.truncate(most);
        begins
    }
}
fn is_thin(r: &Item) -> bool { r.gaps >= THIN_GAPS }
impl Prices for Poe1 {
    fn price(&self, name: &str, variant: Option<&str>) -> Option<f64> { self.row(name, variant).map(|r| r.chaos) }
    fn thin(&self, name: &str, variant: Option<&str>) -> Option<u32> { self.row(name, variant).filter(|r| is_thin(r)).map(|r| r.gaps) }
    fn variants(&self, name: &str, skip_thin: bool) -> Option<Spread> { spread(self.named(name), skip_thin) }
    fn all_thin(&self, name: &str) -> bool { self.named(name).next().is_some() && self.named(name).all(is_thin) }
    fn quote(&self, name: &str) -> Option<Quote> { (self.quotes)(name) }
}

/// PoE 2: one price a name. An exchange row, else a unique's cheapest on a base
/// of its own.
pub struct Poe2(pub Arc<PriceBook>);
impl Prices for Poe2 {
    fn price(&self, name: &str, _: Option<&str>) -> Option<f64> {
        if name == "Chaos Orb" { return Some(1.) }
        if let Some(f) = self.0.find(&Query::item(name)) { return Some(f.row.chaos) }
        let rows = self.0.variants("UNIQUE", name);
        let runic = |r: &Row| r.variant.as_deref().is_some_and(is_runic_base);
        let only_runic = rows.iter().all(runic);
        rows.iter().filter(|r| (only_runic || !runic(r)) && r.chaos > 0.).map(|r| r.chaos).reduce(f64::min)
            .or_else(|| self.0.find(&Query::new("UNIQUE", name, None)).map(|f| f.row.chaos))
    }
    fn thin(&self, _: &str, _: Option<&str>) -> Option<u32> { None }
    fn variants(&self, name: &str, _: bool) -> Option<Spread> { self.price(name, None).map(|p| Spread { min: p, median: p, max: p, count: 1 }) }
    fn all_thin(&self, _: &str) -> bool { false }
    /// The trade site isn't asked for these in PoE 2.
    fn quote(&self, _: &str) -> Option<Quote> { None }
}
