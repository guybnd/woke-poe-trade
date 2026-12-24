//! For tests: a price check window of a real item in either game, over a trade
//! site made up by the test and poe.ninja as saved in testing/fixtures.
use super::{Kit, Market, Panel, Sources};
use gpui::{Context, Entity, TestAppContext, VisualTestContext};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_core::{Game, GameData, parse};
use woke_net::Client;
use woke_net::client::{Clock, ClientOptions};
use woke_net::http::{Request, Response, Transport};
use woke_net::prices::history::History;
use woke_net::prices::store::Prices;
use woke_net::prices::unid::UnidPrices;

use woke_price::tables::Tables;
use woke_price::{Check, Options, create_presets};

pub(crate) type Trade = Arc<dyn Fn(&Request) -> Result<Response, String> + Send + Sync>;

pub(crate) fn public() -> PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|p| p.join("renderer/public")).find(|p| p.is_dir()).expect("renderer/public")
}
pub(crate) fn fixtures() -> PathBuf { public().join("../../testing/fixtures") }
pub(crate) fn item(game: Game, name: &str) -> String {
    let dir = if game == Game::Poe2 { "poe2" } else { "items" };
    std::fs::read_to_string(fixtures().join(dir).join(format!("{name}.txt"))).unwrap()
}
pub(crate) fn json(status: u16, body: serde_json::Value) -> Result<Response, String> {
    Ok(Response { status, body: body.to_string().into_bytes(), ..Default::default() })
}
/// A trade site with nothing for sale.
pub(crate) fn empty() -> Trade { Arc::new(|_| json(200, serde_json::json!({ "id": "Q", "total": 0, "result": [] }))) }

struct Fake { trade: Trade }
impl Transport for Fake {
    fn send(&self, req: &Request) -> Result<Response, String> {
        if req.host.contains("pathofexile.com") { return (self.trade)(req) }
        let saved = if req.path.contains("/dense/overviews") { Some("http/poe.ninja/poe1/api/economy/current/dense/overviews.json".to_owned()) }
            else if req.path.starts_with("/poe2") && !req.path.contains("/details") { req.path.split("type=").nth(1).and_then(|k| k.split('&').next()).map(|k| format!("poe2-ninja/{k}.json")) }
            else { None };
        match saved.and_then(|f| std::fs::read(fixtures().join(f)).ok()) {
            Some(body) => Ok(Response { status: 200, body, ..Default::default() }),
            None => Ok(Response { status: 404, ..Default::default() }),
        }
    }
}

/// Two hundred times as quick, so the site's rules don't hold the tests up.
struct Fast(Instant);
impl Clock for Fast {
    fn now(&self) -> f64 { self.0.elapsed().as_secs_f64() * 200_000. }
    fn wall(&self) -> f64 { 1_797_854_400_000. + self.now() }
    fn sleep(&self, ms: f64) { std::thread::sleep(Duration::from_secs_f64(ms / 200_000.)) }
}

pub(crate) struct Open<'a> { pub panel: Entity<Panel>, pub cx: &'a mut VisualTestContext }

/// `with`: what the app would add before the market. The check has not searched yet.
pub(crate) fn open<'a>(game: Game, text: &str, trade: Trade, with: impl FnOnce(Panel, &mut Context<Panel>) -> Panel + 'static, cx: &'a mut TestAppContext) -> Open<'a> {
    cx.executor().allow_parking();
    super::item_tip::set_data_root(public());
    let data = Arc::new(GameData::load(&public(), game).unwrap());
    let folder = public().join("data");
    static COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let kept = std::env::temp_dir().join(format!("woke-panel-{}-{}", std::process::id(), COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let league = "Standard";
    let kit = Arc::new(Kit::new(data.clone(), Tables::load(&folder, game).unwrap(), &folder, &kept));
    let client = Client::with(ClientOptions { poe2: game == Game::Poe2, ..Default::default() }, Box::new(Fake { trade }), Box::new(Fast(Instant::now())));
    let prices = Prices::new(&client, kept.clone(), folder.clone(), || {});
    prices.set_league(Some(league), game == Game::Poe2);
    let end = Instant::now() + Duration::from_secs(20);
    while prices.book().is_empty() && Instant::now() < end { std::thread::sleep(Duration::from_millis(5)) }
    let sources = Sources { history: History::new(&client, &kept), unid: Arc::new(UnidPrices::new(&client, kept.clone(), || {})), chances: None, league_start: None, leagues: Arc::new([league.into()]) };
    let item = Arc::new(parse(&data, text).unwrap());
    let presets = create_presets(&data, &kit.tables, &item, &Options::new(league)).unwrap();
    let market = Market { client, prices: Arc::new(prices) };
    let (panel, cx) = cx.add_window_view(|_, cx| with(Panel::new(kit, Check { item, presets }, league.into(), cx), cx).with_market(market).with_prices(sources, cx));
    let _ = std::fs::remove_dir_all(kept);
    Open { panel, cx }
}
impl Open<'_> {
    pub fn step(&mut self, step: &str) {
        self.panel.update_in(self.cx, |p, w, cx| p.show(step, w, cx));
        self.cx.run_until_parked();
    }
    pub fn note(&self) -> Option<String> { self.panel.read_with(self.cx, |p, _| p.note.as_ref().map(|n| n.to_string())) }
    /// Waits for work on other threads.
    pub fn until(&mut self, what: &str, done: impl Fn(&Panel, &gpui::App) -> bool) {
        let end = Instant::now() + Duration::from_secs(20);
        while !self.panel.read_with(self.cx, |p, cx| done(p, cx)) {
            assert!(Instant::now() < end, "never: {what}");
            std::thread::sleep(Duration::from_millis(3));
            self.cx.run_until_parked();
        }
    }
}

mod saving {
    use super::*;
    use serde_json::{Value, json};
    use std::cell::RefCell;
    use std::rc::Rc;

    fn shelf(widget: Value) -> (Rc<RefCell<Value>>, super::super::Searches, Rc<RefCell<u32>>) {
        let (kept, saves) = (Rc::new(RefCell::new(widget)), Rc::new(RefCell::new(0)));
        let (k, s) = (kept.clone(), saves.clone());
        (kept, Rc::new(move |edit, _| if edit(&mut k.borrow_mut()) { *s.borrow_mut() += 1 }), saves)
    }
    fn a_search_is_saved(game: Game, name: &str, says: &str, cx: &mut TestAppContext) {
        let poe2 = game == Game::Poe2;
        let (kept, shelf, saves) = shelf(json!({ "wmType": "woke-trade-searches", "entries": [] }));
        let mut o = open(game, &item(game, name), empty(), move |p, cx| p.with_searches(shelf, cx), cx);
        assert!(o.cx.debug_bounds("nothing").is_none());
        o.step("save");
        o.step("save-new=My gear");
        assert_eq!(*saves.borrow(), 0, "opening writes nothing");
        o.step("save-now");
        let list = if poe2 { kept.borrow()["poe2"].clone() } else { kept.borrow().clone() };
        let e = &list["entries"][0];
        assert_eq!((e["name"].as_str().unwrap(), &e["category"], &list["lastFolder"], *saves.borrow()), (says, &json!("My gear"), &json!("My gear"), 1));
        assert!(e["url"].as_str().unwrap().starts_with(if poe2 { "https://www.pathofexile.com/trade2/search/poe2/Standard" } else { "https://www.pathofexile.com/trade/search/Standard" }), "{e}");
        if poe2 { assert_eq!(kept.borrow()["entries"], json!([])) }
        assert!(o.panel.read_with(o.cx, |p, _| p.saving.is_saved()));
        o.cx.executor().advance_clock(Duration::from_secs(2));
        o.cx.run_until_parked();
        assert!(!o.panel.read_with(o.cx, |p, _| p.saving.is_saved()));
        // The same search again is the saved one: a new name, not a second entry.
        o.step("save");
        o.step("save=Renamed");
        o.step("save-now");
        let list = if poe2 { kept.borrow()["poe2"].clone() } else { kept.borrow().clone() };
        assert_eq!((list["entries"].as_array().unwrap().len(), &list["entries"][0]["name"], &list["entries"][0]["category"]), (1, &json!("Renamed"), &json!("My gear")));
    }
    #[gpui::test]
    fn a_search_is_saved_poe1(cx: &mut TestAppContext) { a_search_is_saved(Game::Poe1, "unique-carcass-jack-6l", "Carcass Jack 6L", cx) }
    #[gpui::test]
    fn a_search_is_saved_poe2(cx: &mut TestAppContext) { a_search_is_saved(Game::Poe2, "UniqueItem", "The Eternal Spark", cx) }

    #[gpui::test]
    fn no_window_no_bookmark(cx: &mut TestAppContext) {
        let (_, shelf, _) = shelf(Value::Null);
        let mut o = open(Game::Poe1, &item(Game::Poe1, "rare-ring"), empty(), move |p, cx| p.with_searches(shelf, cx), cx);
        o.step("save");
        assert!(o.panel.read_with(o.cx, |p, _| !p.saving.is_open()));
    }
    #[gpui::test]
    fn esc_shuts_the_list_then_the_box(cx: &mut TestAppContext) {
        let (kept, shelf, _) = shelf(json!({ "entries": [{ "id": 3, "name": "Other", "url": "https://www.pathofexile.com/trade/search/Standard/x", "category": "" }] }));
        let mut o = open(Game::Poe1, &item(Game::Poe1, "rare-ring"), empty(), move |p, cx| p.with_searches(shelf, cx), cx);
        o.step("save");
        o.step("save-list");
        assert!(o.panel.update(o.cx, |p, cx| p.shut_save(cx)));
        assert!(o.panel.read_with(o.cx, |p, _| p.saving.is_open()));
        o.step("save-replace=Other");
        o.step("save-now");
        assert_eq!((kept.borrow()["entries"].as_array().unwrap().len(), &kept.borrow()["entries"][0]["id"], &kept.borrow()["entries"][0]["name"]), (1, &json!(3), &json!("Other")));
        assert!(!kept.borrow()["entries"][0]["url"].as_str().unwrap().ends_with("/x"));
        o.step("save");
        assert!(o.panel.update(o.cx, |p, cx| p.shut_save(cx)));
        assert!(o.panel.read_with(o.cx, |p, _| !p.saving.is_open()));
    }
}

mod saved_day {
    use super::*;
    use serde_json::{Value, json};
    use std::sync::Mutex;
    use woke_net::prices::history::ChartRange;

    const HOUR: f64 = 3_600_000.;
    fn the_day_comes_when_the_chart_opens(game: Game, name: &str, kind: &str, cx: &mut TestAppContext) {
        let asked = Arc::new(Mutex::new(Vec::<Value>::new()));
        let seen = asked.clone();
        let mut o = open(game, &item(game, name), empty(), move |p, _| p.with_saved(Arc::new(move |q| {
            let start = 1_790_000_000_000.;
            let times: Vec<f64> = (0..13).map(|i| start + i as f64 * 2. * HOUR).collect();
            let mut prices: Vec<Value> = (0..13).map(|i| json!(10 + i)).collect();
            prices[4] = Value::Null;
            // Its row has a variant where poe.ninja names one: every key it could be.
            let of = q["names"][0].as_str().unwrap().to_owned();
            let rows: serde_json::Map<String, Value> = ["", "Organic Ring", "Utility Belt"].iter().map(|v| (format!("{of}\0{v}"), json!(prices))).collect();
            seen.lock().unwrap().push(q);
            Some(json!({ "times": times, "rows": rows }))
        })), cx);
        let day = |p: &Panel, cx: &gpui::App| p.chart_view(cx).unwrap().series(ChartRange::Day).len();
        o.cx.run_until_parked();
        assert!(asked.lock().unwrap().is_empty(), "nothing is read before the chart is asked for");
        o.step("chart");
        o.until("the saved prices", move |p, cx| day(p, cx) == 12);
        let asked = asked.lock().unwrap();
        assert_eq!((asked.len(), &asked[0]["league"], &asked[0]["type"], &asked[0]["span"], &asked[0]["points"]), (1, &json!("Standard"), &json!(kind), &json!(24. * HOUR), &json!(13)));
        assert_eq!(o.panel.read_with(o.cx, |p, cx| p.chart_view(cx).unwrap().ranges()[0]), ChartRange::Day);
    }
    #[gpui::test]
    fn the_day_comes_when_the_chart_opens_poe1(cx: &mut TestAppContext) { the_day_comes_when_the_chart_opens(Game::Poe1, "unique-will-of-uul-netol", "UniqueAccessory", cx) }
    #[gpui::test]
    fn the_day_comes_when_the_chart_opens_poe2(cx: &mut TestAppContext) { the_day_comes_when_the_chart_opens(Game::Poe2, "UniqueMageblood", "UniqueAccessories", cx) }

    #[gpui::test]
    fn without_saved_prices_there_is_no_24h(cx: &mut TestAppContext) {
        for answer in [None, Some(json!({ "times": [], "rows": {} }))] {
            let mut o = open(Game::Poe1, &item(Game::Poe1, "unique-will-of-uul-netol"), empty(), move |p, _| p.with_saved(Arc::new(move |_| answer.clone())), cx);
            o.step("chart");
            std::thread::sleep(Duration::from_millis(50));
            o.cx.run_until_parked();
            assert!(!o.panel.read_with(o.cx, |p, cx| p.chart_view(cx).unwrap().ranges()).contains(&ChartRange::Day));
        }
    }
}

mod no_answer {
    use super::*;
    use serde_json::json;
    use std::sync::Mutex;
    use std::sync::mpsc::{Sender, channel};
    use woke_net::trade::ask::Patience;

    /// Each search waits here until the test answers it.
    fn slow() -> (Trade, Arc<Mutex<Vec<Sender<u32>>>>) {
        let asked = Arc::<Mutex<Vec<Sender<u32>>>>::default();
        let list = asked.clone();
        (Arc::new(move |req| {
            if req.path.contains("/search/") {
                let (tell, wait) = channel();
                list.lock().unwrap().push(tell);
                let total = wait.recv().map_err(|_| "gone".to_owned())?;
                return super::json(200, json!({ "id": "Q", "total": total, "result": [] }));
            }
            super::json(200, json!({ "result": [] }))
        }), asked)
    }
    fn found(p: &Panel) -> Option<f64> { p.found_total() }
    fn quick<'a>(game: Game, name: &str, trade: Trade, cx: &'a mut TestAppContext) -> Open<'a> {
        let o = open(game, &item(game, name), trade, |p, _| p, cx);
        o.panel.read_with(o.cx, |p, _| p.market.as_ref().unwrap().client.set_patience(Patience { again: Duration::from_millis(60), limit: Duration::from_millis(400) }));
        o
    }

    fn asked_again_the_first_answer_shows(game: Game, name: &str, cx: &mut TestAppContext) {
        let (site, asked) = slow();
        let mut o = quick(game, name, site, cx);
        o.step("search");
        o.until("Try again", |p, _| p.can_ask_again());
        assert_eq!(asked.lock().unwrap().len(), 1, "it asks once by itself");
        o.panel.update(o.cx, |p, cx| p.ask_again(cx));
        o.until("the second request", |_, _| asked.lock().unwrap().len() == 2);
        assert!(!o.panel.read_with(o.cx, |p, _| p.can_ask_again()), "pressed once, it is gone");
        asked.lock().unwrap()[1].send(7).unwrap();
        o.until("its answer", |p, _| found(p) == Some(7.));
        // The first one's answer is late and changes nothing.
        let _ = asked.lock().unwrap()[0].send(99);
        std::thread::sleep(Duration::from_millis(60));
        o.cx.run_until_parked();
        assert_eq!(o.panel.read_with(o.cx, |p, _| found(p)), Some(7.));
    }
    #[gpui::test]
    fn asked_again_the_first_answer_shows_poe1(cx: &mut TestAppContext) { asked_again_the_first_answer_shows(Game::Poe1, "rare-ring", cx) }
    #[gpui::test]
    fn asked_again_the_first_answer_shows_poe2(cx: &mut TestAppContext) { asked_again_the_first_answer_shows(Game::Poe2, "RareItem", cx) }

    fn no_answer_is_said_and_asked_for_anew(game: Game, name: &str, cx: &mut TestAppContext) {
        let (site, asked) = slow();
        let mut o = quick(game, name, site, cx);
        o.step("search");
        o.until("that nothing came", |p, _| p.is_silent());
        assert_eq!(asked.lock().unwrap().len(), 1, "it never asks again by itself");
        o.step("search");
        o.until("the new request", |_, _| asked.lock().unwrap().len() == 2);
        asked.lock().unwrap()[1].send(3).unwrap();
        o.until("its answer", |p, _| found(p) == Some(3.));
        assert!(!o.panel.read_with(o.cx, |p, _| p.is_silent()));
    }
    #[gpui::test]
    fn no_answer_is_said_and_asked_for_anew_poe1(cx: &mut TestAppContext) { no_answer_is_said_and_asked_for_anew(Game::Poe1, "rare-ring", cx) }
    #[gpui::test]
    fn no_answer_is_said_and_asked_for_anew_poe2(cx: &mut TestAppContext) { no_answer_is_said_and_asked_for_anew(Game::Poe2, "RareItem", cx) }
}

/// The trade site refuses or breaks part of the way: what the listings say then.
mod troubles {
    use super::*;
    use crate::listings::Spot;
    use serde_json::json;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use woke_net::http::Headers;

    /// Sixty for sale. `page` answers a page of listings in its own way, by which page it is.
    fn sells(page: impl Fn(usize) -> Option<Result<Response, String>> + Send + Sync + 'static) -> (Trade, Arc<AtomicUsize>) {
        let pages = Arc::new(AtomicUsize::new(0));
        let count = pages.clone();
        (Arc::new(move |req| {
            if req.path.contains("/search/") {
                return super::json(200, json!({ "id": "Q", "total": 60, "result": (0..60).map(|i| format!("row{i}")).collect::<Vec<_>>() }));
            }
            let Some(ids) = req.path.split("/fetch/").nth(1) else { return super::json(200, json!({})) };
            if let Some(other) = page(count.fetch_add(1, Ordering::Relaxed)) { return other }
            super::json(200, json!({ "result": ids.split('?').next().unwrap().split(',').map(|id| json!({
                "id": id, "item": { "ilvl": 84, "identified": true }, "listing": {
                    "indexed": "2026-12-24T01:00:00Z", "price": { "type": "~price", "amount": id[3..].parse::<u32>().unwrap() + 1, "currency": "chaos" },
                    "account": { "name": format!("{id}#1234"), "lastCharacterName": id, "online": {} }, "whisper": "@x hi" }
            })).collect::<Vec<_>>() }))
        }), pages)
    }
    fn why(p: &Panel) -> Option<String> { p.listings.as_ref().and_then(|l| l.more_failed()).map(Into::into) }
    fn held(p: &Panel) -> f64 { p.listings.as_ref().map_or(0., |l| l.more_wait()) }
    fn more(o: &mut Open) { o.panel.update(o.cx, |p, cx| p.load_more(cx)); }
    fn searched<'a>(game: Game, name: &str, site: Trade, cx: &'a mut TestAppContext) -> Open<'a> {
        let mut o = open(game, &item(game, name), site, |p, _| p, cx);
        o.step("search");
        o.until("twenty listings", |p, _| p.settled() && p.loaded() == 20);
        o
    }

    fn a_failed_page_says_why_and_can_be_asked_for_again(game: Game, name: &str, cx: &mut TestAppContext) {
        let (site, pages) = sells(|n| (n == 2).then(|| Err("Connection reset".into())));
        let mut o = searched(game, name, site, cx);
        more(&mut o);
        o.until("the failure", |p, _| why(p).is_some());
        assert_eq!(o.panel.read_with(o.cx, |p, _| (why(p), held(p), p.loaded())), (Some("Connection reset".into()), 0., 20), "what was there stays");
        more(&mut o);
        o.until("the next listings", |p, _| p.loaded() == 40);
        o.cx.run_until_parked();
        assert_eq!((o.panel.read_with(o.cx, |p, _| why(p)), pages.load(Ordering::Relaxed)), (None, 5));
    }
    #[gpui::test]
    fn a_failed_page_says_why_and_can_be_asked_for_again_poe1(cx: &mut TestAppContext) { a_failed_page_says_why_and_can_be_asked_for_again(Game::Poe1, "rare-ring", cx) }
    #[gpui::test]
    fn a_failed_page_says_why_and_can_be_asked_for_again_poe2(cx: &mut TestAppContext) { a_failed_page_says_why_and_can_be_asked_for_again(Game::Poe2, "RareItem", cx) }

    fn a_refused_page_counts_down_and_asks_nothing(game: Game, name: &str, cx: &mut TestAppContext) {
        let (site, pages) = sells(|n| (n == 2).then(|| Ok(Response { status: 429, headers: Headers::new([("Retry-After", "60")]), body: vec![] })));
        let mut o = searched(game, name, site, cx);
        more(&mut o);
        o.until("the wait", |p, _| held(p) > 0.);
        let (left, said) = o.panel.read_with(o.cx, |p, _| (held(p), why(p)));
        assert!((50. ..=61.).contains(&left), "{left}");
        assert_eq!(said, None, "the button says it");
        more(&mut o);
        o.cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(40));
        assert_eq!((pages.load(Ordering::Relaxed), o.panel.read_with(o.cx, |p, _| p.loaded())), (3, 20));
    }
    #[gpui::test]
    fn a_refused_page_counts_down_and_asks_nothing_poe1(cx: &mut TestAppContext) { a_refused_page_counts_down_and_asks_nothing(Game::Poe1, "rare-ring", cx) }
    #[gpui::test]
    fn a_refused_page_counts_down_and_asks_nothing_poe2(cx: &mut TestAppContext) { a_refused_page_counts_down_and_asks_nothing(Game::Poe2, "RareItem", cx) }

    fn a_refused_search_says_the_sites_words(game: Game, name: &str, cx: &mut TestAppContext) {
        let site: Trade = Arc::new(|_| super::json(400, json!({ "error": { "code": 2, "message": "Query is too complex." } })));
        let mut o = open(game, &item(game, name), site, |p, _| p, cx);
        o.step("search");
        o.until("the error", |p, _| p.failure().is_some());
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.failure()), Some("Query is too complex.".into()));
    }
    #[gpui::test]
    fn a_refused_search_says_the_sites_words_poe1(cx: &mut TestAppContext) { a_refused_search_says_the_sites_words(Game::Poe1, "rare-ring", cx) }
    #[gpui::test]
    fn a_refused_search_says_the_sites_words_poe2(cx: &mut TestAppContext) { a_refused_search_says_the_sites_words(Game::Poe2, "RareItem", cx) }

    /// The site's own rule is full: searching anew would take the listings away for a wait.
    #[gpui::test]
    fn searching_anew_leaves_the_listings_while_the_site_says_wait(cx: &mut TestAppContext) {
        let (plain, _) = sells(|_| None);
        let searches = Arc::new(AtomicUsize::new(0));
        let count = searches.clone();
        let site: Trade = Arc::new(move |req| {
            let mut answer = plain(req)?;
            if req.path.contains("/search/") {
                count.fetch_add(1, Ordering::Relaxed);
                answer.headers = Headers::new([("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", "15:60:9000"), ("X-Rate-Limit-Ip-State", "15:60:9000")]);
            }
            Ok(answer)
        });
        let mut o = searched(Game::Poe1, "rare-ring", site, cx);
        o.panel.update(o.cx, |p, cx| p.refresh(cx));
        let (said, loaded) = o.panel.read_with(o.cx, |p, _| (p.said_on(Spot::Again), p.loaded()));
        assert!(said.is_some_and(|s| s.starts_with("Retry after ")));
        assert_eq!((loaded, searches.load(Ordering::Relaxed)), (20, 1));
        o.cx.executor().advance_clock(Duration::from_secs(4));
        o.cx.run_until_parked();
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.said_on(Spot::Again)), None, "gone after a moment");
    }

    #[gpui::test]
    fn pointing_at_who_opens_the_exchanges_own_menu(cx: &mut TestAppContext) {
        for (game, name) in [(Game::Poe1, "currency-divine"), (Game::Poe2, "RareItem")] {
            let o = open(game, &item(game, name), empty(), |p, _| p, cx);
            let at = gpui::point(gpui::px(40.), gpui::px(40.));
            o.panel.update(o.cx, |p, cx| p.hover_who(true, true, at, cx));
            assert!(o.panel.read_with(o.cx, |p, _| p.online.is_none()), "not at once");
            o.cx.executor().advance_clock(Duration::from_millis(90));
            o.cx.run_until_parked();
            assert_eq!(o.panel.read_with(o.cx, |p, _| p.online_is_bulk()), Some(true));
            // The exchange has no merchants to pick.
            assert_eq!(o.panel.read_with(o.cx, |p, _| p.who(true).0.to_string()), "Online");
            o.panel.update(o.cx, |p, cx| p.hover_who(false, true, at, cx));
            o.cx.executor().advance_clock(Duration::from_millis(250));
            o.cx.run_until_parked();
            assert_eq!(o.panel.read_with(o.cx, |p, _| p.online_is_bulk()), None);
        }
    }
}

mod pickers {
    use super::*;

    fn text(path: &str) -> String { std::fs::read_to_string(fixtures().join(path)).unwrap() }
    fn picks(p: &Panel) -> Vec<String> { p.preset().filters.picker.as_ref().map(|f| f.picks.clone()).unwrap_or_default() }
    fn body(o: &Open) -> String { o.panel.read_with(o.cx, |p, _| p.body().unwrap().to_string()) }

    /// Picks by typing, then takes it out: the search follows both times.
    fn a_pick_changes_the_search(game: Game, path: &str, words: &str, cx: &mut TestAppContext) {
        let mut o = open(game, &text(path), empty(), |p, _| p, cx);
        o.until("the list", |p, _| p.picks_read());
        let (was, before) = (o.panel.read_with(o.cx, |p, _| picks(p)), body(&o));
        o.step(&format!("pick-type={words}"));
        o.panel.update(o.cx, |p, cx| p.take_pick(cx));
        o.cx.run_until_parked();
        let now = o.panel.read_with(o.cx, |p, _| picks(p));
        assert_ne!(now, was, "{words} was not picked");
        assert_ne!(body(&o), before);
        assert_eq!(o.note(), None);
        let new = now.iter().find(|k| !was.contains(k)).unwrap().clone();
        o.panel.update(o.cx, |p, cx| p.toggle_pick(&new, cx));
        assert!(!o.panel.read_with(o.cx, |p, _| picks(p)).contains(&new));
    }
    #[gpui::test]
    fn a_pick_changes_the_search_poe1(cx: &mut TestAppContext) { a_pick_changes_the_search(Game::Poe1, "items/unique-forbidden-flame-unnatural-strength.txt", "endless", cx) }
    #[gpui::test]
    fn a_pick_changes_the_search_poe2(cx: &mut TestAppContext) { a_pick_changes_the_search(Game::Poe2, "pickers/poe2/megalomaniac.txt", "a", cx) }

    #[gpui::test]
    fn esc_shuts_the_open_list_first(cx: &mut TestAppContext) {
        let mut o = open(Game::Poe1, &text("items/unique-forbidden-flame-unnatural-strength.txt"), empty(), |p, _| p, cx);
        o.until("the list", |p, _| p.picks_read());
        o.step("pick-type=e");
        assert!(o.panel.update_in(o.cx, |p, w, cx| p.shut_picker(w, cx)));
        assert!(!o.panel.update_in(o.cx, |p, w, cx| p.shut_picker(w, cx)));
    }
    #[gpui::test]
    fn an_item_without_one_reads_nothing(cx: &mut TestAppContext) {
        for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareItem")] {
            let o = open(game, &item(game, name), empty(), |p, _| p, cx);
            o.cx.run_until_parked();
            assert!(o.panel.read_with(o.cx, |p, _| !p.has_lookup() && !p.picks_asked()));
        }
    }
}

/// Every real item draws, with nothing broken on the way: a fault in a part would only show as its notice.
mod drawing {
    use super::*;
    use gpui::IntoElement;

    use std::sync::atomic::{AtomicU32, Ordering};
    static FAULTS: AtomicU32 = AtomicU32::new(0);
    fn fault(_: &mut gpui::Window, _: &mut gpui::App) -> gpui::AnyElement { FAULTS.fetch_add(1, Ordering::Relaxed); gpui::Empty.into_any_element() }

    fn every_item_draws(game: Game, cx: &mut TestAppContext) {
        gpui::set_fault_view(fault);
        let mut names: Vec<String> = std::fs::read_dir(fixtures().join(if game == Game::Poe2 { "poe2" } else { "items" })).unwrap()
            .map(|f| f.unwrap().file_name().into_string().unwrap()).filter_map(|n| n.strip_suffix(".txt").map(Into::into)).collect();
        names.sort();
        let data = GameData::load(&public(), game).unwrap();
        let tables = Tables::load(&public().join("data"), game).unwrap();
        let mut drawn = 0;
        for name in names {
            let text = item(game, &name);
            let Ok(read) = parse(&data, &text) else { continue };
            if create_presets(&data, &tables, &Arc::new(read), &Options::new("Standard")).is_err() { continue }
            let mut o = open(game, &text, empty(), |p, _| p, cx);
            o.cx.run_until_parked();
            for step in ["details", "chart", "legacies"] { o.step(step) }
            drawn += 1;
        }
        assert!(drawn > 40, "{drawn}");
        assert_eq!(FAULTS.load(Ordering::Relaxed), 0);
    }
    #[gpui::test]
    fn every_item_draws_poe1(cx: &mut TestAppContext) { every_item_draws(Game::Poe1, cx) }
    #[gpui::test]
    fn every_item_draws_poe2(cx: &mut TestAppContext) { every_item_draws(Game::Poe2, cx) }
}
