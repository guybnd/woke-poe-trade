//! What an answer is made from.
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use woke_core::data::GameData;
use woke_net::prices::book::{PriceBook, Row, is_runic_base, namespace_for_type};
use woke_net::prices::list::{Item, List};
use woke_net::prices::lookup::{ASSUMED_LEVEL, wombgift_level};
use woke_net::prices::units::Rates;

/// Of an unidentified price: it's being looked up, too few are listed for one, it's old, and it can be looked up now.
#[derive(Clone, Copy, Debug, Default)]
pub struct Checked { pub asked: bool, pub few: bool, pub old: bool, pub can: bool }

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
    /// How that look-up stands.
    pub checked: &'a dyn Fn(&str) -> Checked,
    /// The settings of a tool's window; none while it's off, but for League
    /// mechanics': the Syndicate rewards written over there always count.
    pub tool: &'a dyn Fn(&str) -> Option<serde_json::Value>,
    /// The maps the player ran, as Sessions logged them; none until they're read.
    pub ran: Option<&'a [Ran]>,
}
/// A map run. `area`: the game's id, "MapBurialBog"; `level`: its area's; `at`: when it was entered (ms).
#[derive(Clone, Debug, PartialEq)]
pub struct Ran { pub area: String, pub name: String, pub level: i64, pub at: f64, pub league: Option<String> }

impl Cx<'_> {
    /// `Prices::of`.
    pub fn price(&self, name: &str) -> Option<f64> { self.prices.of(name) }
    /// Of one version, when one is named.
    pub fn price_of(&self, name: &str, variant: Option<&str>) -> Option<f64> { variant.map_or_else(|| self.price(name), |v| self.prices.variant(name, v)) }
}

/// A name and its price; `guess`: a new league's, until poe.ninja has one.
pub struct Like<'a> { pub name: &'a str, pub chaos: f64, pub guess: bool }

/// A league's prices, by name.
pub struct Prices { pub book: Arc<PriceBook>, pub list: Arc<List>, by_name: HashMap<Arc<str>, Vec<u32>>, /** A new league's stand-ins, which aren't in the list. */ guesses: HashMap<String, Vec<(&'static str, Row)>> }
impl Prices {
    pub fn new(book: Arc<PriceBook>) -> Prices {
        let list = book.list();
        let mut by_name: HashMap<Arc<str>, Vec<u32>> = HashMap::with_capacity(list.items.len());
        for (i, item) in list.items.iter().enumerate() { by_name.entry(item.name.clone()).or_default().push(i as u32) }
        let mut guesses: HashMap<String, Vec<(&'static str, Row)>> = HashMap::new();
        for b in book.stand_ins() { for r in book.rows(b) { guesses.entry(r.name.clone()).or_default().push((b.ns, Row { graph: vec![], ..r })) } }
        Prices { book, list, by_name, guesses }
    }
    /// Every price of that name, in poe.ninja's order.
    pub fn rows(&self, name: &str) -> impl Iterator<Item = &Item> { self.by_name.get(name).into_iter().flatten().map(|i| &self.list.items[*i as usize]) }
    /// What a name is worth in chaos, whatever kind of thing it is: its plain
    /// price, a currency's first; else a map drop's; else its cheapest version.
    pub fn of(&self, name: &str) -> Option<f64> {
        if name == "Chaos Orb" { return Some(1.) }
        match self.row(name) {
            Some(r) => Some(r.chaos),
            None => self.guess("ITEM", name),
        }
    }
    fn guess(&self, ns: &str, name: &str) -> Option<f64> { self.guesses.get(name)?.iter().find(|g| g.0 == ns && g.1.variant.is_none()).map(|g| g.1.chaos) }
    /// Of one namespace, for a name that is two things (PoE 2's Briarpatch): its
    /// plain price; a unique's cheapest on its own base; what isn't an item
    /// goes by an item's.
    pub fn of_ns(&self, ns: &str, name: &str) -> Option<f64> {
        if name == "Chaos Orb" { return Some(1.) }
        let rows = || self.rows(name).filter(|r| namespace_for_type(&r.kind) == ns).map(|r| (&*r.variant, r.chaos))
            .chain(self.guesses.get(name).into_iter().flatten().filter(|g| g.0 == ns).map(|g| (g.1.variant.as_deref().unwrap_or(""), g.1.chaos)));
        let least = |runic: bool| rows().filter(|r| !r.0.is_empty() && r.1 > 0. && is_runic_base(r.0) == runic).map(|r| r.1).min_by(f64::total_cmp);
        let by_base = (ns == "UNIQUE").then(|| least(false).or_else(|| least(true))).flatten();
        by_base.or_else(|| rows().find(|r| r.0.is_empty()).map(|r| r.1)).or_else(|| if ns == "ITEM" { None } else { self.of_ns("ITEM", name) })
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
    /// The dearest of the names that fit, each once; what's a new league's guess comes last.
    pub fn like(&self, names: &regex::Regex, most: usize) -> Vec<Like<'_>> {
        let mut out: Vec<Like> = vec![];
        for name in self.by_name.keys().filter(|n| names.is_match(n)) { if let Some(r) = self.row(name) { out.push(Like { name, chaos: r.chaos, guess: false }) } }
        for name in self.guesses.keys().filter(|n| !self.by_name.contains_key(n.as_str()) && names.is_match(n)) { if let Some(chaos) = self.guess("ITEM", name) { out.push(Like { name, chaos, guess: true }) } }
        out.sort_by(|a, b| a.guess.cmp(&b.guess).then(b.chaos.total_cmp(&a.chaos)).then_with(|| a.name.cmp(b.name)));
        out.truncate(most);
        out
    }
    /// One version's price.
    pub fn variant(&self, name: &str, variant: &str) -> Option<f64> { self.rows(name).find(|r| &*r.variant == variant).map(|r| r.chaos) }
}
