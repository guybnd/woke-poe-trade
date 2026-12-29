//! An item's prices as the app itself saved them, about each half hour for three days, and
//! those we save for everybody, each hour for a week. poe.ninja has one price a day, so
//! without these a line of a day or three is a few points.
use super::ninja::About;
use super::ties::Ties;
use gpui::{App, AppContext as _};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_net::prices::book::{Found, Query, Row};
use woke_net::prices::history::{DAY_MS, Point, saved_series};

/// Answers the app's own "market-series" with what is saved on this PC. Called off the
/// drawing thread, once a chart or a card asks: it may read files.
pub type SavedPrices = Arc<dyn Fn(Value) -> Option<Value> + Send + Sync>;

/// As far back as they are kept.
pub(crate) const KEPT_DAYS: usize = 7;
/// Later than this, prices would change under the eye: the line stays as it is.
pub(crate) const PATIENCE: Duration = Duration::from_millis(400);

/// What to ask for every price of `row` over some days.
pub(crate) struct Ask { args: Value, key: String }
impl Ask {
    pub fn new(about: &About, f: &Found, days: usize) -> Option<Ask> {
        let kind = about.kind(f);
        (!f.slug.is_empty() && !kind.is_empty()).then(|| Ask::row(&about.league, &kind, &f.row, days))
    }
    fn row(league: &str, kind: &str, row: &Row, days: usize) -> Ask {
        Ask {
            args: json!({ "league": league, "type": kind, "span": days as f64 * DAY_MS, "names": [row.name], "every": true }),
            key: format!("{}\0{}", row.name, row.variant.as_deref().unwrap_or("")),
        }
    }
    /// The orbs every price is read in, each as a line.
    pub fn orbs(about: &About, orbs: &[Found], days: usize) -> Option<impl FnOnce(&SavedPrices) -> Vec<Vec<Point>> + Send + 'static> {
        let asks: Vec<Ask> = orbs.iter().map(|f| Ask::new(about, f, days)).collect::<Option<_>>()?;
        Some(move |saved: &SavedPrices| asks.into_iter().map(|a| a.line(saved).unwrap_or_default()).collect())
    }
    /// What the line is of: the same through a price refresh.
    pub fn of(&self) -> String { format!("{}\0{}", self.args["league"], self.key) }
    pub fn line(self, saved: &SavedPrices) -> Option<Vec<Point>> {
        let got = saved(self.args)?;
        let times: Vec<f64> = got["times"].as_array()?.iter().filter_map(Value::as_f64).collect();
        let prices: Vec<Option<f64>> = got["rows"][&self.key].as_array().into_iter().flatten().map(Value::as_f64).collect();
        Some(saved_series(&times, &prices))
    }
}

// ---- a tooltip's ----

struct Tip { asked: Instant, points: Rc<[Point]> }
thread_local! {
    /// Read lately, by item: a tooltip is made anew each time it shows.
    static TIPS: RefCell<HashMap<String, Tip>> = RefCell::default();
}
/// The app saves new prices about each half hour.
const FRESH: Duration = Duration::from_secs(300);
const MOST_TIPS: usize = 64;

pub(crate) fn tip_key(league: &str, ns: &str, row: &Row) -> String { format!("{league}\0{ns}\0{}\0{}", row.name, row.variant.as_deref().unwrap_or("")) }
/// What was read of it; empty until then.
pub(crate) fn tip_points(key: &str) -> Rc<[Point]> { TIPS.with_borrow(|t| t.get(key).map_or_else(|| [].into(), |t| t.points.clone())) }
/// Reads them unless they were just now, and draws the windows again once they are there.
pub(crate) fn want_tip(ns: &'static str, row: &Row, cx: &mut App) {
    let Some((files, market)) = cx.try_global::<Ties>().and_then(|t| Some((t.files.clone()?, t.market.clone()?))) else { return };
    let book = market.prices.book();
    let key = tip_key(&book.league, ns, row);
    let fresh = TIPS.with_borrow_mut(|t| {
        if t.get(&key).is_some_and(|t| t.asked.elapsed() < FRESH) { return true }
        if t.len() >= MOST_TIPS { t.clear() }
        t.entry(key.clone()).or_insert_with(|| Tip { asked: Instant::now(), points: [].into() }).asked = Instant::now();
        false
    });
    if fresh { return }
    let Some(slug) = book.find(&Query::new(ns, &row.name, row.variant.as_deref())).map(|f| f.slug) else { return };
    let Some(kind) = book.blocks.iter().find(|b| b.slug == slug).map(|b| b.kind.clone()) else { return };
    let ask = Ask::row(&book.league, &kind, row, KEPT_DAYS);
    let saved: SavedPrices = Arc::new(move |args| files("market-series", &args));
    let read = cx.background_spawn(async move { ask.line(&saved) });
    let asked = Instant::now();
    cx.spawn(async move |cx| {
        let Some(line) = read.await.filter(|l| !l.is_empty()) else { return };
        TIPS.with_borrow_mut(|t| if let Some(t) = t.get_mut(&key) { t.points = line.into() });
        if asked.elapsed() < PATIENCE { cx.update(|cx| cx.refresh_windows()) }
    }).detach();
}
