//! What the marks count with: the prices the app last saved, as today's pages
//! read them, so a mark over the game and a page never say two prices.
use serde::Deserialize;
use std::collections::HashMap;
use woke_net::prices::book::{PriceBook, Query};
use woke_net::prices::trust::{category_of_type, held_price, league_days};
use woke_net::prices::units::{PriceUnit, Rates};

#[derive(Clone, Debug, Default)]
pub struct Prices {
    essences: HashMap<String, f64>,
    vaal: Option<f64>,
    divine: Option<f64>,
    /// When they were loaded from poe.ninja.
    pub saved: Option<f64>,
}

#[derive(Deserialize)]
struct Saved { ts: Option<f64>, divine: Option<f64>, #[serde(default)] items: Vec<Item> }
#[derive(Deserialize)]
struct Item { #[serde(rename = "type")] kind: String, name: String, chaos: f64, held: Option<Held> }
#[derive(Deserialize)]
struct Held { chaos: Option<f64> }
impl Item {
    /// One that looks fake counts at its usual price, or not at all.
    fn counted(&self) -> Option<f64> { self.held.as_ref().map_or(Some(self.chaos), |h| h.chaos.filter(|c| *c > 0.)) }
}

impl Prices {
    /// `market-latest`'s answer: the newest saved prices in a list.
    pub fn saved(text: &str) -> Option<Prices> {
        let last = serde_json::from_str::<Vec<Saved>>(text).ok()?.into_iter().next()?;
        let mut p = Prices { divine: last.divine, saved: last.ts, ..Prices::default() };
        for i in &last.items {
            let Some(chaos) = i.counted() else { continue };
            if i.kind == "Essence" { p.essences.insert(i.name.clone(), chaos); }
            if i.name == "Vaal Orb" && p.vaal.is_none() { p.vaal = Some(chaos) }
        }
        Some(p)
    }
    /// The saved ones, or poe.ninja's as loaded when nobody saved those yet:
    /// each load is saved a moment after it came, and only with a tool on that looks back.
    pub fn newest(saved: Option<Prices>, book: Option<&PriceBook>) -> Option<Prices> {
        let Some(book) = book.filter(|b| !b.is_empty()) else { return saved };
        saved.filter(|s| book.not_live || book.updated_at.is_none_or(|at| s.saved.is_some_and(|ts| ts >= at))).or_else(|| Some(Prices::live(book)))
    }
    /// Poe.ninja's as loaded, through the same check.
    pub fn live(book: &PriceBook) -> Prices {
        let mut p = Prices { divine: book.divine, saved: book.updated_at, ..Prices::default() };
        for b in book.blocks.iter().filter(|b| b.kind == "Essence") {
            let rows = book.rows(b);
            let days = book.feed_days().min(league_days(&rows));
            for r in rows {
                let chaos = held_price(&r, days, category_of_type(&b.kind), book.poe2).map_or(Some(r.chaos), |h| h.chaos.filter(|c| *c > 0.));
                if let Some(c) = chaos { p.essences.insert(r.name.clone(), c); }
            }
        }
        p.vaal = book.find(&Query::item("Vaal Orb")).map(|f| f.row.chaos);
        p
    }
    pub fn essence(&self, name: &str) -> Option<f64> { self.essences.get(name).copied() }
    pub fn has_essences(&self) -> bool { !self.essences.is_empty() }
    pub fn vaal(&self) -> f64 { self.vaal.unwrap_or(1.) }
    /// `live`: poe.ninja's divine now, which every page shows prices by.
    pub fn rates(&self, live: Option<f64>, pick: PriceUnit) -> Rates { Rates { divine: live.or(self.divine), exalt: None, pick } }
}
