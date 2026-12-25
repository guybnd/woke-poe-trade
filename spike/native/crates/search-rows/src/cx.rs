//! What an answer is made from.
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use woke_core::data::GameData;
use woke_net::prices::book::{PriceBook, Query, is_runic_base};
use woke_net::prices::list::{Item, List};
use woke_net::prices::lookup::{ASSUMED_LEVEL, wombgift_level};
use woke_net::prices::units::Rates;

pub struct Cx<'a> {
    pub poe2: bool,
    /// The league picked; empty when none is.
    pub league: &'a str,
    /// When the trade site says it began (ms).
    pub league_start: Option<f64>,
    /// Now (ms).
    pub now: f64,
    pub prices: &'a Prices,
    /// Prices as text, in the player's unit.
    pub rates: Rates,
    /// The items and mods of the game played.
    pub data: &'a Arc<GameData>,
    /// The folder they were read from, for a feature's own files.
    pub root: &'a Path,
    /// Whether a tool is switched on, by its kind.
    pub on: &'a dyn Fn(&str) -> bool,
    /// What an unidentified one sells for, when anybody looked it up.
    pub unid: &'a dyn Fn(&str) -> Option<f64>,
    /// The settings of a tool's window; none while it's off.
    pub tool: &'a dyn Fn(&str) -> Option<serde_json::Value>,
}
impl Cx<'_> {
    /// `Prices::of`.
    pub fn price(&self, name: &str) -> Option<f64> { self.prices.of(name) }
    /// Of one version, when one is named.
    pub fn price_of(&self, name: &str, variant: Option<&str>) -> Option<f64> { variant.map_or_else(|| self.price(name), |v| self.prices.variant(name, v)) }
}

/// A league's prices, by name.
pub struct Prices { pub book: Arc<PriceBook>, pub list: Arc<List>, by_name: HashMap<Arc<str>, Vec<u32>> }
impl Prices {
    pub fn new(book: Arc<PriceBook>) -> Prices {
        let list = book.list();
        let mut by_name: HashMap<Arc<str>, Vec<u32>> = HashMap::with_capacity(list.items.len());
        for (i, item) in list.items.iter().enumerate() { by_name.entry(item.name.clone()).or_default().push(i as u32) }
        Prices { book, list, by_name }
    }
    /// Every price of that name, in poe.ninja's order.
    pub fn rows(&self, name: &str) -> impl Iterator<Item = &Item> { self.by_name.get(name).into_iter().flatten().map(|i| &self.list.items[*i as usize]) }
    /// What a name is worth in chaos, whatever kind of thing it is: its plain
    /// price, a currency's first; else a map drop's; else its cheapest version.
    pub fn of(&self, name: &str) -> Option<f64> {
        if name == "Chaos Orb" { return Some(1.) }
        match self.row(name) {
            Some(r) => Some(r.chaos),
            // A new league's stand-ins aren't in the list.
            None => self.book.poe2.then(|| self.book.find(&Query::item(name)).map(|f| f.row.chaos)).flatten(),
        }
    }
    pub fn row(&self, name: &str) -> Option<&Item> {
        let mut plain: Option<&Item> = None;
        for r in self.rows(name).filter(|r| r.variant.is_empty()) {
            if plain.is_none_or(|p| &*r.kind == "Currency" && &*p.kind != "Currency") { plain = Some(r) }
        }
        let drop = || wombgift_level(name, ASSUMED_LEVEL).and_then(|v| self.rows(name).find(|r| *r.variant == *v));
        let cheapest = |runic: bool| self.rows(name).filter(|r| runic || !is_runic_base(&r.variant)).fold(None, |m: Option<&Item>, r| if m.is_none_or(|m| r.chaos < m.chaos) { Some(r) } else { m });
        plain.or_else(drop).or_else(|| cheapest(false)).or_else(|| cheapest(true))
    }
    /// One version's price.
    pub fn variant(&self, name: &str, variant: &str) -> Option<f64> { self.rows(name).find(|r| &*r.variant == variant).map(|r| r.chaos) }
}
