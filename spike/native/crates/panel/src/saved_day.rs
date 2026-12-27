//! The last 24 hours of an item's price, as the app itself saved it about each
//! half hour (useSmartPrice.ts loadDay, InstantNinjaCard.vue). poe.ninja has one
//! price a day, so without saved ones there is no such line.
use super::ninja::About;
use serde_json::{Value, json};
use std::sync::Arc;
use woke_net::prices::book::Found;
use woke_net::prices::history::{DAY_MS, Point, saved_series};

/// Answers the app's own "market-series" with what is saved on this PC. Called off the
/// drawing thread, once a chart or a card asks: it may read files.
pub type SavedPrices = Arc<dyn Fn(Value) -> Option<Value> + Send + Sync>;

const HOUR: f64 = 3_600_000.;

/// What to ask for `points` prices of `row`, back to the league's launch on its first day.
pub(crate) struct Ask { args: Value, key: String }
impl Ask {
    pub fn new(about: &About, f: &Found, points: u32, from_launch: bool) -> Option<Ask> {
        let kind = about.kind(f);
        if f.slug.is_empty() || kind.is_empty() { return None }
        let age = about.league_start.filter(|_| from_launch).map_or(f64::INFINITY, |s| about.market.client.now() - s);
        let span = (age - HOUR / 2.).min(DAY_MS).max(HOUR);
        Some(Ask {
            args: json!({ "league": about.league, "type": kind, "span": span, "names": [f.row.name], "points": points }),
            key: format!("{}\0{}", f.row.name, f.row.variant.as_deref().unwrap_or("")),
        })
    }
    /// What the line is of: the same through a price refresh.
    pub fn of(&self) -> String { format!("{}\0{}", self.args["league"], self.key) }
    fn read(self, saved: &SavedPrices) -> Option<(Vec<f64>, Vec<Option<f64>>)> {
        let got = saved(self.args)?;
        let times = got["times"].as_array()?.iter().filter_map(Value::as_f64).collect();
        Some((times, got["rows"][&self.key].as_array().into_iter().flatten().map(Value::as_f64).collect()))
    }
    pub fn line(self, saved: &SavedPrices) -> Option<Vec<Point>> { self.read(saved).map(|(times, prices)| saved_series(&times, &prices)) }
    /// The prices alone, those missing too.
    pub fn prices(self, saved: &SavedPrices) -> Option<Vec<Option<f64>>> { self.read(saved).map(|r| r.1) }
}
