//! What the app hands the box: everything a search is answered from. A new one
//! comes whenever any of it changes, and the last one stays in use till then.
use std::sync::{Arc, OnceLock};
use woke_base::time::now_ms;
use woke_core::GameData;
use woke_net::Client;
use woke_net::prices::book::PriceBook;
use woke_net::prices::exchange::Exchange;
use woke_net::prices::units::{PriceUnit, Rates, ago_phrase};
use woke_search::found::Section;
use woke_search::items::{Corrupted, LOADING, NOT_YET, Stock};
use woke_search::{Ask, Reading, Search};
use woke_net::prices::unid::{FRESH_MS, is_old};
use woke_search_rows::{Checked, Cx, Offers, Prices, Ran};
use woke_settings::Settings;

/// What trade had for an unidentified one of a name, or a version of one (`variable::versions`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Unid { #[default] Unknown, /** `was`: its price until the new one is there. */ Asked { was: Option<f64> }, /** Looked up, and too few listed for a price. */ TooFew { at: f64 }, Sells { chaos: f64, listings: usize, at: f64 } }

/// A league's prices, sorted by name the first time they're searched.
pub struct Shelf { pub book: Arc<PriceBook>, by_name: OnceLock<Prices> }
impl Shelf {
    pub fn new(book: Arc<PriceBook>) -> Arc<Shelf> { Arc::new(Shelf { book, by_name: OnceLock::new() }) }
    pub fn prices(&self) -> &Prices { self.by_name.get_or_init(|| Prices::new(self.book.clone())) }
}

pub struct Given {
    pub search: Arc<Search>,
    pub settings: Arc<Settings>,
    /// Kept as long as the prices are the same.
    pub shelf: Arc<Shelf>,
    /// New prices are on their way.
    pub loading: bool,
    pub unit: PriceUnit,
    pub league: String,
    pub league_start: Option<f64>,
    /// The other tools' rows.
    pub offers: Vec<Arc<dyn Offers>>,
    pub unid: Arc<dyn Fn(&str) -> Unid + Send + Sync>,
    pub ran: Option<Arc<Vec<Ran>>>,
    pub exchange: Reading<Exchange>,
    pub client: Client,
    /// Trade searches list everybody, not instant buyouts alone.
    pub everyone: bool,
    /// Craft's own key, "" for none. None: Craft is off.
    pub craft: Option<String>,
    /// Market has a window to show an item in.
    pub market: bool,
    /// What this PC saved of the prices, for Market's range under a day.
    pub saved: Option<woke_panel::SavedPrices>,
    /// In percent.
    pub ui_size: u32,
    pub version: Arc<str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range { pub label: &'static str, pub long: &'static str, pub ms: u32 }

/// How the prices are: the dot at the foot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Price { Loading, Fresh, Aging, Stale, /** A new league's estimates alone. */ Guesses, None }

impl Given {
    pub fn poe2(&self) -> bool { self.search.world.poe2 }
    pub fn data(&self) -> &Arc<GameData> { &self.search.world.data }
    pub fn book(&self) -> &PriceBook { &self.shelf.book }
    pub fn rates(&self) -> Rates { self.book().rates(self.unit) }
    pub fn entry(&self) -> &serde_json::Value { self.settings.widget(crate::KIND) }
    pub fn stock(&self) -> Arc<Stock> { self.search.stock(&self.shelf.prices().list) }

    pub fn ask<T>(&self, corrupted: Corrupted, run: impl FnOnce(&Ask) -> T) -> T {
        let on = |k: &str| self.settings.widget_on(k);
        let tool = |k: &str| Some(self.settings.widget(k)).filter(|w| !w.is_null() && (k == "woke-mechanics" || self.settings.widget_on(k))).cloned();
        let unid = |n: &str| match (self.unid)(n) { Unid::Sells { chaos, .. } => Some(chaos), Unid::Asked { was } => was, _ => None };
        let world = &self.search.world;
        let (rates, now) = (self.rates(), now_ms() as f64);
        let can = rates.divine.is_some() && (!world.poe2 || rates.exalt.is_some()) && !self.league.is_empty();
        let checked = |n: &str| match (self.unid)(n) {
            Unid::Asked { .. } => Checked { asked: true, ..Default::default() },
            Unid::Sells { at, .. } => Checked { old: is_old(at, now), can, ..Default::default() },
            Unid::TooFew { at } => Checked { few: true, can: can && now - at >= FRESH_MS, ..Default::default() },
            Unid::Unknown => Checked { can, ..Default::default() },
        };
        let cx = Cx {
            poe2: world.poe2, league: &self.league, league_start: self.league_start, now: now_ms() as f64, prices: self.shelf.prices(), rates: self.rates(), data: &world.data, root: &world.root,
            on: &on, unid: &unid, checked: &checked, tool: &tool, ran: self.ran.as_ref().map(|r| &r[..]),
        };
        run(&Ask { cx, settings: &self.settings, offers: &self.offers, corrupted, exchange: self.exchange.clone(), version: &self.version, ui_size: self.ui_size })
    }
    pub fn find(&self, typed: &str, corrupted: Corrupted) -> Vec<Section> { self.ask(corrupted, |a| self.search.find(typed, a)) }

    /// Market's range, when the table hasn't got it already and this PC saves prices for it: PoE 1's alone.
    pub fn range(&self) -> Option<Range> {
        const HOUR: u32 = 3_600_000;
        if self.poe2() || !self.market || self.saved.is_none() || self.league.is_empty() { return None }
        let (label, long, hours) = match self.settings.widget("woke-market-tracker")["priceRange"].as_str()? {
            "3h" => ("3h", "Last 3 Hours", 3), "6h" => ("6h", "Last 6 Hours", 6), "12h" => ("12h", "Last 12 Hours", 12), "2d" => ("2d", "Last 2 Days", 48), _ => return None,
        };
        Some(Range { label, long, ms: hours * HOUR })
    }

    /// How the prices are, what the foot says of them, and its hover.
    pub fn prices_say(&self) -> (Price, String, String) {
        const MINUTE: f64 = 60_000.;
        let (book, now) = (self.book(), now_ms() as f64);
        let none = |say: &str| (Price::None, say.to_string(), say.to_string());
        if book.is_empty() { return if self.loading || self.poe2() { (Price::Loading, LOADING.into(), "Loading poe.ninja prices".into()) } else { none("No saved prices yet") } }
        if book.not_live { return (Price::Guesses, NOT_YET.into(), NOT_YET.into()) }
        let Some(at) = book.updated_at else { return none("No saved prices yet") };
        let old = now - at;
        let state = if old < 15. * MINUTE { Price::Fresh } else if old < 120. * MINUTE { Price::Aging } else { Price::Stale };
        let stale = if state == Price::Stale { ". Over 2 hours old." } else { "" };
        (state, format!("poe.ninja · {} · {}", book.league, ago_phrase(Some(at), now)), format!("poe.ninja prices for {}, from {}{stale}", book.league, date_time(at as i64)))
    }
}

/// "2026-12-25 14:05", on the PC's clock.
fn date_time(ms: i64) -> String {
    let (h, m) = woke_clock::time_of_day(ms);
    format!("{} {h:02}:{m:02}", woke_clock::day_key(ms))
}
