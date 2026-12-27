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
    open_made(game, |data| parse(data, text).unwrap(), trade, with, cx)
}
/// The same for an item with no copied text.
pub(crate) fn open_made<'a>(game: Game, made: impl FnOnce(&Arc<GameData>) -> woke_core::ParsedItem, trade: Trade, with: impl FnOnce(Panel, &mut Context<Panel>) -> Panel + 'static, cx: &'a mut TestAppContext) -> Open<'a> {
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
    prices.play(&woke_settings::played::Played::new(if game == Game::Poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 }, league));
    let end = Instant::now() + Duration::from_secs(20);
    while prices.book().is_empty() && Instant::now() < end { std::thread::sleep(Duration::from_millis(5)) }
    let sources = Sources { history: History::new(&client, &kept), unid: Arc::new(UnidPrices::new(&client, kept.clone(), || {})), chances: None, league_start: None, leagues: Arc::new([league.into()]) };
    let item = Arc::new(made(&data));
    let presets = create_presets(&data, &kit.tables, &item, &Options { map_search: true, ..Options::new(league) }).unwrap();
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
        assert!(o.panel.read_with(o.cx, |p, cx| p.saving_is(cx).0));
        o.cx.executor().advance_clock(Duration::from_secs(2));
        o.cx.run_until_parked();
        assert!(!o.panel.read_with(o.cx, |p, cx| p.saving_is(cx).0));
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
        assert!(o.panel.read_with(o.cx, |p, cx| !p.saving_is(cx).1));
    }
    #[gpui::test]
    fn esc_shuts_the_list_then_the_box(cx: &mut TestAppContext) {
        let (kept, shelf, _) = shelf(json!({ "entries": [{ "id": 3, "name": "Other", "url": "https://www.pathofexile.com/trade/search/Standard/x", "category": "" }] }));
        let mut o = open(Game::Poe1, &item(Game::Poe1, "rare-ring"), empty(), move |p, cx| p.with_searches(shelf, cx), cx);
        o.step("save");
        o.step("save-list");
        assert!(o.panel.update(o.cx, |p, cx| p.shut_save(cx)));
        assert!(o.panel.read_with(o.cx, |p, cx| p.saving_is(cx).1));
        o.step("save-replace=Other");
        o.step("save-now");
        assert_eq!((kept.borrow()["entries"].as_array().unwrap().len(), &kept.borrow()["entries"][0]["id"], &kept.borrow()["entries"][0]["name"]), (1, &json!(3), &json!("Other")));
        assert!(!kept.borrow()["entries"][0]["url"].as_str().unwrap().ends_with("/x"));
        o.step("save");
        assert!(o.panel.update(o.cx, |p, cx| p.shut_save(cx)));
        assert!(o.panel.read_with(o.cx, |p, cx| !p.saving_is(cx).1));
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
    fn the_day_comes_when_the_chart_opens_poe2(cx: &mut TestAppContext) { the_day_comes_when_the_chart_opens(Game::Poe2, "UniqueMageblood", "UniqueAccessory", cx) }

    /// Left open before a search, the next check opens with it, until it searches.
    fn the_chart_stays_as_you_left_it(game: Game, name: &str, cx: &mut TestAppContext) {
        let mut o = open(game, &item(game, name), empty(), |p, _| p, cx);
        let is_open = |o: &Open| o.panel.read_with(o.cx, |p, cx| p.chart_view(cx).unwrap().is_open());
        // The verdict stands in its place where poe.ninja comes first, and it searches by itself where that is on.
        o.panel.update(o.cx, |p, _| { let mut c = p.kit.player(); (c.ninja_first, c.auto_search, c.auto_search_locked) = (false, false, false); p.kit.set_player(c) });
        o.panel.update(o.cx, |p, cx| p.begin(cx));
        assert!(!is_open(&o), "{game:?}: starts shut");
        o.step("chart");
        assert!(is_open(&o) && o.panel.read_with(o.cx, |p, _| p.kit.folds.chart()), "{game:?}: kept");
        // Another item in this window, with its own parts.
        o.panel.update(o.cx, |p, cx| { p.renew_prices(cx); p.begin(cx) });
        o.cx.run_until_parked();
        assert!(is_open(&o), "{game:?}: open again");
        o.panel.update(o.cx, |p, cx| p.search(false, false, cx));
        o.cx.run_until_parked();
        assert!(!is_open(&o) && o.panel.read_with(o.cx, |p, _| p.kit.folds.chart()), "{game:?}: a search takes its place, and it's still kept");
    }
    #[gpui::test]
    fn the_chart_stays_as_you_left_it_poe1(cx: &mut TestAppContext) { the_chart_stays_as_you_left_it(Game::Poe1, "unique-will-of-uul-netol", cx) }
    #[gpui::test]
    fn the_chart_stays_as_you_left_it_poe2(cx: &mut TestAppContext) { the_chart_stays_as_you_left_it(Game::Poe2, "UniqueMageblood", cx) }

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
    use woke_net::trade::ask::Patience;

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
            let mut answer = super::json(200, json!({ "result": ids.split('?').next().unwrap().split(',').map(|id| json!({
                "id": id, "item": { "ilvl": 84, "identified": true }, "listing": {
                    "indexed": "2026-12-24T01:00:00Z", "price": { "type": "~price", "amount": id[3..].parse::<u32>().unwrap() + 1, "currency": "chaos" },
                    "account": { "name": format!("{id}#1234"), "lastCharacterName": id, "online": {} }, "whisper": "@x hi" }
            })).collect::<Vec<_>>() }))?;
            // As the real site: every answer says how much it allows.
            answer.headers = Headers::new([("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", "100:60:60"), ("X-Rate-Limit-Ip-State", "1:60:0")]);
            Ok(answer)
        }), pages)
    }
    fn why(p: &Panel) -> Option<String> { p.listings.as_ref().and_then(|l| l.more_failed()).map(Into::into) }
    fn held(p: &Panel) -> f64 { p.listings.as_ref().map_or(0., |l| l.more_wait()) }
    /// Once the site's usual limit has room for two more pages.
    fn more(o: &mut Open) { std::thread::sleep(Duration::from_millis(100)); o.panel.update(o.cx, |p, cx| p.load_more(cx)); }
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

    /// The next item in the window, or another window: pages still waiting their turn aren't sent.
    fn an_item_gone_asks_no_more_pages(game: Game, name: &str, cx: &mut TestAppContext) {
        let (tell, wait) = std::sync::mpsc::channel::<()>();
        let wait = std::sync::Mutex::new(wait);
        // Nine of ten are one seller's: it loads on until enough sellers are in.
        let (site, pages) = sells(move |n| { if n == 0 { let _ = wait.lock().unwrap().recv(); } None });
        let mut o = open(game, &item(game, name), site, |p, _| p, cx);
        o.step("search");
        o.until("the first page asked for", |_, _| pages.load(Ordering::Relaxed) >= 1);
        o.panel.update(o.cx, |p, _| p.listings = None);
        let before = pages.load(Ordering::Relaxed);
        tell.send(()).unwrap();
        std::thread::sleep(Duration::from_millis(150));
        o.cx.run_until_parked();
        assert!(before <= 2 && pages.load(Ordering::Relaxed) == before, "{before} then {}", pages.load(Ordering::Relaxed));
    }
    #[gpui::test]
    fn an_item_gone_asks_no_more_pages_poe1(cx: &mut TestAppContext) { an_item_gone_asks_no_more_pages(Game::Poe1, "rare-ring", cx) }
    #[gpui::test]
    fn an_item_gone_asks_no_more_pages_poe2(cx: &mut TestAppContext) { an_item_gone_asks_no_more_pages(Game::Poe2, "RareItem", cx) }

    /// The arrow: the same ids, but their prices are asked for again, and Bulk stays on.
    fn searching_anew_reads_the_pages_anew(game: Game, name: &str, cx: &mut TestAppContext) {
        let (site, pages) = sells(|_| None);
        let mut o = searched(game, name, site, cx);
        std::thread::sleep(Duration::from_millis(100));
        o.panel.update(o.cx, |p, cx| p.toggle_bulk(cx));
        o.until("the pages for Bulk", |p, _| p.settled() && p.loaded() == 60);
        let before = pages.load(Ordering::Relaxed);
        std::thread::sleep(Duration::from_millis(100));
        o.panel.update(o.cx, |p, cx| p.refresh(cx));
        o.until("the new listings", |p, _| p.settled() && p.loaded() == 60 && p.is_bulk());
        assert_eq!(pages.load(Ordering::Relaxed) - before, 6);
    }
    #[gpui::test]
    fn searching_anew_reads_the_pages_anew_poe1(cx: &mut TestAppContext) { searching_anew_reads_the_pages_anew(Game::Poe1, "rare-ring", cx) }
    #[gpui::test]
    fn searching_anew_reads_the_pages_anew_poe2(cx: &mut TestAppContext) { searching_anew_reads_the_pages_anew(Game::Poe2, "RareItem", cx) }

    /// With "collapse" the site sends one listing of each seller, and Bulk has nobody to show: no search asks for it.
    fn bulk_finds_who_has_more(game: Game, name: &str, cx: &mut TestAppContext) {
        let asked: Arc<std::sync::Mutex<Vec<bool>>> = Arc::default();
        let log = asked.clone();
        // Four sellers with four copies each and four with one.
        let plain: Trade = Arc::new(move |req| {
            if req.path.contains("/search/") {
                let body: serde_json::Value = serde_json::from_str(req.body.as_deref().unwrap()).unwrap();
                log.lock().unwrap().push(body.pointer("/query/filters/trade_filters/filters/collapse").is_some());
                return super::json(200, json!({ "id": "Q", "total": 20, "result": (0..20).map(|i| format!("row{i}")).collect::<Vec<_>>() }));
            }
            let Some(ids) = req.path.split("/fetch/").nth(1) else { return super::json(200, json!({})) };
            super::json(200, json!({ "result": ids.split('?').next().unwrap().split(',').map(|id| {
                let n = id[3..].parse::<u32>().unwrap();
                let who = if n < 16 { n / 4 } else { n };
                json!({ "id": id, "item": { "ilvl": 84, "identified": true }, "listing": { "indexed": "2026-12-24T01:00:00Z", "price": { "type": "~price", "amount": who + 1, "currency": "chaos" },
                    "account": { "name": format!("seller{who}#1234"), "lastCharacterName": "x", "online": {} }, "whisper": "@x hi" } })
            }).collect::<Vec<_>>() }))
        });
        // As the real site: every answer says how much it allows. Unsaid, it's one request in 5 seconds, and the second search below may be told to wait.
        let site: Trade = Arc::new(move |req| {
            let mut answer = plain(req)?;
            answer.headers = Headers::new([("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", "100:60:60"), ("X-Rate-Limit-Ip-State", "1:60:0")]);
            Ok(answer)
        });
        let lines = |p: &Panel| p.listings.as_ref().map_or(0, |l| l.lines());
        let mut o = open(game, &item(game, name), site, |p, _| p, cx);
        o.step("search");
        o.until("all of them, a seller's copies in one row", |p, _| p.settled() && p.loaded() == 20 && lines(p) == 8);
        // Five at least to begin with: nobody has them, and the ones with four are offered.
        o.panel.update(o.cx, |p, cx| p.toggle_bulk(cx));
        o.cx.run_until_parked();
        assert_eq!(o.panel.read_with(o.cx, |p, _| lines(p)), 0, "{game:?}");
        o.cx.simulate_resize(gpui::size(gpui::px(crate::WIDTH), gpui::px(1600.)));
        o.cx.run_until_parked();
        let fewer = o.cx.debug_bounds("fewer").expect("the others are offered").center();
        o.cx.simulate_click(fewer, gpui::Modifiers::none());
        o.cx.run_until_parked();
        assert_eq!(o.panel.read_with(o.cx, |p, _| (lines(p), p.kit.maps.bulk_least())), (4, 5), "{game:?}");
        o.panel.update(o.cx, |p, cx| { p.toggle_bulk(cx); p.set_bulk_least(4., cx) });
        for (on, rows) in [(true, 4), (false, 8)] {
            o.panel.update(o.cx, |p, cx| p.toggle_bulk(cx));
            o.cx.run_until_parked();
            assert_eq!(o.panel.read_with(o.cx, |p, _| (p.is_bulk(), lines(p))), (on, rows), "{game:?}");
        }
        assert_eq!(*asked.lock().unwrap(), [false], "{game:?}: one search, for every listing");
        o.panel.update(o.cx, |p, cx| { p.preset_mut().filters.trade.offline = true; p.search(true, false, cx) });
        o.until("Search bulk", |p, _| p.settled() && p.is_bulk() && lines(p) == 4);
        assert_eq!(*asked.lock().unwrap(), [false, false], "{game:?}: offline sellers too");
    }
    #[gpui::test]
    fn bulk_finds_who_has_more_poe1(cx: &mut TestAppContext) { bulk_finds_who_has_more(Game::Poe1, "map-rare-t16", cx) }
    #[gpui::test]
    fn bulk_finds_who_has_more_poe2(cx: &mut TestAppContext) { bulk_finds_who_has_more(Game::Poe2, "RareWaystoneT15Corrupted", cx) }

    /// One row for each seller, their cheapest: a click on it shows the others under it, each with its price, and one more folds them.
    fn a_seller_opens(game: Game, name: &str, cx: &mut TestAppContext) {
        // One with three prices among two with one listing each.
        let rows = [("a", 1), ("b", 2), ("a", 3), ("c", 4), ("a", 5)];
        let site: Trade = Arc::new(move |req| {
            if req.path.contains("/search/") { return super::json(200, json!({ "id": "Q", "total": 5, "result": ["0", "1", "2", "3", "4"] })) }
            let Some(ids) = req.path.split("/fetch/").nth(1) else { return super::json(200, json!({})) };
            super::json(200, json!({ "result": ids.split('?').next().unwrap().split(',').map(|id| {
                let (who, asks) = rows[id.parse::<usize>().unwrap()];
                json!({ "id": id, "item": { "ilvl": 84, "identified": true }, "listing": { "indexed": "2026-12-24T01:00:00Z", "price": { "type": "~price", "amount": asks, "currency": "chaos" },
                    "account": { "name": format!("{who}#1234"), "lastCharacterName": "x", "online": {} }, "whisper": "@x hi" } })
            }).collect::<Vec<_>>() }))
        });
        let mut o = open(game, &item(game, name), site, |p, _| p, cx);
        o.step("search");
        o.until("a row for each seller", |p, _| p.settled() && p.asks_shown() == [1., 2., 4.]);
        for shown in [&[1., 3., 5., 2., 4.][..], &[1., 2., 4.]] {
            o.cx.run_until_parked();
            let row = o.cx.debug_bounds("listing-0").unwrap().center();
            o.cx.simulate_click(row, gpui::Modifiers::none());
            o.cx.run_until_parked();
            assert_eq!(o.panel.read_with(o.cx, |p, _| p.asks_shown()), shown, "{game:?}");
        }
        // One with a single listing has nothing to open.
        let row = o.cx.debug_bounds("listing-1").unwrap().center();
        o.cx.simulate_click(row, gpui::Modifiers::none());
        o.cx.run_until_parked();
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.asks_shown()), [1., 2., 4.], "{game:?}");
        // Bulk has whoever has more than one, at whatever price.
        o.panel.update(o.cx, |p, cx| { p.set_bulk_least(2., cx); p.toggle_bulk(cx) });
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.asks_shown()), [1.], "{game:?}");
    }
    #[gpui::test]
    fn a_seller_opens_poe1(cx: &mut TestAppContext) { a_seller_opens(Game::Poe1, "map-rare-t16", cx) }
    #[gpui::test]
    fn a_seller_opens_poe2(cx: &mut TestAppContext) { a_seller_opens(Game::Poe2, "RareWaystoneT15Corrupted", cx) }

    /// The seller's menu on a check that found nothing, so nothing under it to lie on: all of it shows, and its last line takes a click.
    fn a_short_checks_menu_is_whole(game: Game, name: &str, cx: &mut TestAppContext) {
        let mut o = open(game, &item(game, name), super::empty(), |p, _| p, cx);
        o.cx.simulate_resize(gpui::size(gpui::px(crate::WIDTH), gpui::px(1600.)));
        o.step("search");
        o.until("nothing found", |p, _| p.settled());
        o.cx.run_until_parked();
        let under = o.cx.debug_bounds("who").unwrap();
        o.panel.update(o.cx, |p, cx| p.open_online(under, false, cx));
        o.cx.run_until_parked();
        let menu = o.cx.debug_bounds("online-menu").unwrap();
        assert!(menu.top() >= under.bottom() && menu.bottom() < gpui::px(1600.), "{game:?}: {menu:?} under {under:?}");
        let listed = |o: &Open| o.panel.read_with(o.cx, |p, _| p.preset().filters.trade.listed.clone());
        assert_eq!(listed(&o), None);
        o.cx.simulate_click(gpui::point(menu.left() + gpui::px(60.), menu.bottom() - gpui::px(16.)), gpui::Modifiers::none());
        o.cx.run_until_parked();
        assert_eq!(listed(&o).as_deref(), Some("2months"), "{game:?}");
    }
    #[gpui::test]
    fn a_short_checks_menu_is_whole_poe1(cx: &mut TestAppContext) { a_short_checks_menu_is_whole(Game::Poe1, "map-rare-t16", cx) }
    #[gpui::test]
    fn a_short_checks_menu_is_whole_poe2(cx: &mut TestAppContext) { a_short_checks_menu_is_whole(Game::Poe2, "RareWaystoneT15Corrupted", cx) }

    /// A changed search has to wait: the older listings stay as they were looked at, and no more of them are asked for.
    fn a_search_that_waits_loads_nothing_older(game: Game, name: &str, cx: &mut TestAppContext) {
        let (plain, pages) = sells(|_| None);
        let searches = Arc::new(AtomicUsize::new(0));
        let count = searches.clone();
        let site: Trade = Arc::new(move |req| {
            if req.path.contains("/search/") && count.fetch_add(1, Ordering::Relaxed) == 1 {
                return Ok(Response { status: 429, headers: Headers::new([("Retry-After", "60")]), body: vec![] });
            }
            plain(req)
        });
        let mut o = searched(game, name, site, cx);
        o.panel.update(o.cx, |p, cx| {
            p.preset_mut().filters.trade.offline ^= true;
            p.search(true, false, cx);
        });
        o.until("the wait", |p, _| p.settled() && p.listings.as_ref().is_some_and(|l| l.is_put_back()));
        std::thread::sleep(Duration::from_millis(150));
        o.cx.run_until_parked();
        assert_eq!((pages.load(Ordering::Relaxed), o.panel.read_with(o.cx, |p, _| (p.loaded(), p.is_bulk()))), (2, (20, false)));
    }
    #[gpui::test]
    fn a_search_that_waits_loads_nothing_older_poe1(cx: &mut TestAppContext) { a_search_that_waits_loads_nothing_older(Game::Poe1, "rare-ring", cx) }
    #[gpui::test]
    fn a_search_that_waits_loads_nothing_older_poe2(cx: &mut TestAppContext) { a_search_that_waits_loads_nothing_older(Game::Poe2, "RareItem", cx) }

    /// A search told to wait, or not answered, over older listings: the one after it is Bulk or not as it was asked for, not as the older ones are looked at.
    fn a_search_put_off_stays_as_asked(game: Game, name: &str, cx: &mut TestAppContext) {
        for silent in [false, true] {
            for bulk in [true, false] {
                let said = format!("{game:?}, silent {silent}, bulk {bulk}");
                let (plain, _) = sells(|_| None);
                let searches = Arc::new(AtomicUsize::new(0));
                let count = searches.clone();
                let (tell, wait) = std::sync::mpsc::channel::<()>();
                let wait = std::sync::Mutex::new(wait);
                let site: Trade = Arc::new(move |req| {
                    if req.path.contains("/search/") && count.fetch_add(1, Ordering::Relaxed) == 1 {
                        if silent { let _ = wait.lock().unwrap().recv(); return Err("late".into()) }
                        return Ok(Response { status: 429, headers: Headers::new([("Retry-After", "60")]), body: vec![] });
                    }
                    let mut answer = plain(req)?;
                    answer.headers = Headers::new([("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", "100:60:60"), ("X-Rate-Limit-Ip-State", "1:60:0")]);
                    Ok(answer)
                });
                let mut o = searched(game, name, site, cx);
                // The older ones are looked at the other way.
                if !bulk {
                    o.panel.update(o.cx, |p, cx| p.toggle_bulk(cx));
                    o.until("the pages for Bulk", |p, _| p.settled() && p.loaded() == 60);
                }
                let patience = |o: &Open, limit| o.panel.read_with(o.cx, |p, _| p.market.as_ref().unwrap().client.set_patience(Patience { again: Duration::from_secs(20), limit }));
                if silent { patience(&o, Duration::from_millis(100)) }
                o.panel.update(o.cx, |p, cx| {
                    p.preset_mut().filters.trade.offline ^= true;
                    p.search(bulk, false, cx);
                });
                o.until("the older listings", |p, _| p.settled() && p.listings.as_ref().is_some_and(|l| l.is_put_back()));
                assert_eq!(o.panel.read_with(o.cx, |p, _| (p.is_silent(), p.is_bulk())), (silent, !bulk), "{said}");
                if silent {
                    patience(&o, Duration::from_secs(20));
                    o.panel.update(o.cx, |p, cx| p.try_again(cx));
                } else {
                    // The site's minute on the client's quick clock.
                    std::thread::sleep(Duration::from_millis(400));
                    o.panel.update(o.cx, |p, _| p.end_wait());
                    o.cx.executor().advance_clock(Duration::from_secs(2));
                    o.cx.run_until_parked();
                }
                o.until("the search after it", |p, _| p.settled() && searches.load(Ordering::Relaxed) == 3 && p.listings.as_ref().is_some_and(|l| !l.is_put_back()) && p.loaded() == if bulk { 60 } else { 20 });
                assert_eq!(o.panel.read_with(o.cx, |p, _| p.is_bulk()), bulk, "{said}");
                let _ = tell.send(());
            }
        }
    }
    #[gpui::test]
    fn a_search_put_off_stays_as_asked_poe1(cx: &mut TestAppContext) { a_search_put_off_stays_as_asked(Game::Poe1, "rare-ring", cx) }
    #[gpui::test]
    fn a_search_put_off_stays_as_asked_poe2(cx: &mut TestAppContext) { a_search_put_off_stays_as_asked(Game::Poe2, "RareItem", cx) }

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
        let o = searched(Game::Poe1, "rare-ring", site, cx);
        o.panel.update(o.cx, |p, cx| p.refresh(cx));
        let (said, loaded) = o.panel.read_with(o.cx, |p, _| (p.said_on(Spot::Again), p.loaded()));
        assert!(said.is_some_and(|s| s.starts_with("Retry after ")));
        assert_eq!((loaded, searches.load(Ordering::Relaxed)), (20, 1));
        o.cx.executor().advance_clock(Duration::from_secs(4));
        o.cx.run_until_parked();
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.said_on(Spot::Again)), None, "gone after a moment");
    }

    #[gpui::test]
    fn a_whisper_that_never_went_out_isnt_said_to_have(cx: &mut TestAppContext) {
        for game in [Game::Poe1, Game::Poe2] {
            let site: Trade = std::sync::Arc::new(|_| super::json(200, serde_json::json!({ "id": "Q", "total": 1, "result": { "a": { "id": "a", "item": null, "listing": {
                "indexed": "2026-12-24T01:00:00Z", "account": { "name": "seller#1234", "lastCharacterName": "Seller", "online": {} }, "whisper": "@Seller I'd like your {0} for my {1}.",
                "offers": [{ "exchange": { "currency": "divine", "amount": 1, "whisper": "{0} Divine Orb" }, "item": { "currency": "annul", "amount": 9, "stock": 90, "id": "a", "whisper": "{0} Orb of Annulment" } }] } } } })));
            let mut o = open(game, "Item Class: Stackable Currency\nRarity: Currency\nOrb of Annulment\n--------\nStack Size: 1/20\n", site, |p, _| p, cx);
            o.step("search");
            o.until("offers", |p, cx| p.bulk_table().is_some_and(|b| b.read(cx).has_offers()));
            let bulk = o.panel.read_with(o.cx, |p, _| p.bulk_table()).unwrap();
            // How many: lots of 9, from one to all they have.
            let many = |o: &mut Open, up: bool| bulk.update(o.cx, |b, cx| { b.step("a", up, cx); b.asked("a") });
            assert_eq!((many(&mut o, false), many(&mut o, true)), (None, Some(18.)));
            for _ in 0..20 { many(&mut o, true); }
            assert_eq!((many(&mut o, true), many(&mut o, false)), (Some(90.), Some(81.)));
            bulk.update(o.cx, |b, cx| b.whisper(0, cx));
            let text = bulk.read_with(o.cx, |b, _| { assert!(b.said().0.unwrap().starts_with("Whispered ")); b.said().1.to_string() });
            o.panel.update(o.cx, |p, cx| p.line_lost("/hideout", cx));
            assert!(bulk.read_with(o.cx, |b, _| b.said().0.is_some()), "another line");
            o.panel.update(o.cx, |p, cx| p.line_lost(&text, cx));
            assert_eq!(bulk.read_with(o.cx, |b, _| b.said().0.map(str::to_owned)), None);
        }
    }

    #[gpui::test]
    fn pointing_at_who_opens_the_exchanges_own_menu(cx: &mut TestAppContext) {
        for (game, name) in [(Game::Poe1, "currency-divine"), (Game::Poe2, "RareItem")] {
            let o = open(game, &item(game, name), empty(), |p, _| p, cx);
            let at = gpui::bounds(gpui::point(gpui::px(40.), gpui::px(40.)), gpui::size(gpui::px(90.), gpui::px(20.)));
            o.panel.update(o.cx, |p, cx| p.hover_who(true, true, at, cx));
            assert!(o.panel.read_with(o.cx, |p, _| p.online.is_none()), "not at once");
            o.cx.executor().advance_clock(Duration::from_millis(90));
            o.cx.run_until_parked();
            assert_eq!(o.panel.read_with(o.cx, |p, _| p.online_is_bulk()), Some(true));
            // The exchange has no merchants to pick.
            assert_eq!(o.panel.read_with(o.cx, |p, _| p.who(true).0.to_string()), "Online");
            o.panel.update(o.cx, |p, cx| p.hover_who(false, true, at, cx));
            o.cx.executor().advance_clock(Duration::from_millis(350));
            o.cx.run_until_parked();
            assert_eq!(o.panel.read_with(o.cx, |p, _| p.online_is_bulk()), None);
        }
    }
}

/// The bar for an item you have for sale, and each search's own checks: both in
/// the small files the app shares.
mod kept {
    use super::*;
    use serde_json::{Value, json};
    use std::collections::HashMap;
    use std::sync::Mutex;
    type Files = Arc<Mutex<HashMap<String, Value>>>;

    fn shelf(files: &Files, sales: Value, stash: Value) -> crate::docs::Shelf {
        let files = files.clone();
        Arc::new(move |op, args| {
            let at = format!("{}/{}", args["collection"].as_str().unwrap_or(""), args["key"].as_str().unwrap_or(""));
            let mut files = files.lock().unwrap();
            match op {
                "doc-get" | "doc-get-strict" => if op == "doc-get-strict" && files.contains_key("locked") { None } else { Some(files.get(&at).cloned().unwrap_or_default()) },
                "doc-put" => { files.insert(at, args["value"].clone()); Some(json!(true)) }
                "trade-history" => { assert!(args.get("read").is_none(), "asks the site"); Some(json!({ "sales": sales })) }
                "poe2-stash" => { assert!(args.get("read").is_none(), "asks the site"); Some(stash.clone()) }
                _ => panic!("{op}"),
            }
        })
    }
    /// Ten for sale by others, from 20 of the small coin up.
    fn sells(coin: &'static str) -> Trade {
        Arc::new(move |req| {
            if req.path.contains("/search/") { return super::json(200, json!({ "id": "Q", "total": 10, "result": (0..10).map(|i| format!("row{i}")).collect::<Vec<_>>() })) }
            let Some(ids) = req.path.split("/fetch/").nth(1) else { return super::json(200, json!({})) };
            super::json(200, json!({ "result": ids.split('?').next().unwrap().split(',').map(|id| json!({
                "id": id, "item": { "ilvl": 84, "identified": true }, "listing": { "indexed": "2026-12-24T01:00:00Z", "price": { "type": "~price", "amount": id[3..].parse::<u32>().unwrap() + 20, "currency": coin },
                    "account": { "name": format!("{id}#1234"), "lastCharacterName": id, "online": {} }, "whisper": "@x hi" } })).collect::<Vec<_>>() }))
        })
    }
    fn names(text: &str) -> (String, String) {
        let (n, b) = crate::listed_rules::names(text).unwrap();
        (n.into(), b.unwrap_or(n).into())
    }
    fn mine(id: &str, name: &str, base: &str, amount: f64, coin: &str) -> Value {
        json!({ "id": id, "at": 1000, "name": name, "typeLine": base, "baseType": base, "frameType": 2, "icon": "", "stack": 1, "price": { "amount": amount, "currency": coin }, "tab": { "name": "Sell", "x": 2, "y": 0 } })
    }

    fn a_price_is_set_on_your_listing(game: Game, name: &str, cx: &mut TestAppContext) {
        let poe2 = game == Game::Poe2;
        let (coin, unit) = if poe2 { ("exalted", " ex") } else { ("chaos", "c") };
        let dir = if poe2 { "net-worth-poe2" } else { "net-worth" };
        let text = item(game, name);
        let (own, base) = names(&text);
        let files: Files = Arc::default();
        let all = json!([mine("a", &own, &base, 90., coin), mine("b", &own, &base, 95., coin), mine("gone", &own, &base, 1., coin), mine("else", "Other Thing", &base, 2., coin)]);
        files.lock().unwrap().insert(format!("{dir}/Standard-pending"), json!({ "league": "Standard", "readAt": 5000, "listings": all, "firstSeen": { "a": 1000, "b": 1000, "gone": 1000, "else": 1000 } }));
        let docs = shelf(&files, json!([{ "id": "gone", "at": 2000 }]), json!({ "off": true }));
        let mut o = open(game, &text, sells(coin), move |p, _| p.with_docs(docs, true), cx);
        o.until("your listings", |p, _| p.listed_copies() == 2);
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.listed_words()), [None, None, None], "nothing to suggest yet");
        o.step("search");
        o.until("the suggestions", |p, _| p.listed_words()[0].is_some());
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.listed_words()), [Some(format!("19{unit}")), Some(format!("20{unit}")), None]);
        assert!(!files.lock().unwrap().contains_key(&format!("{dir}/Standard-cheapest")), "no rank for a copy that wasn't picked");
        o.step("listed-under");
        o.until("it saved", |p, _| p.listed_words()[2].is_some());
        assert_eq!(files.lock().unwrap()[&format!("{dir}/Standard-cheapest")]["targets"]["a"]["amount"], json!(19.0));
        // The other copy: its rank is saved, and its own price beside the first's.
        o.step("listed-pick=1");
        o.step("listed-type=33");
        o.step("listed-save");
        o.until("both saved", |p, _| p.listed_words()[2].as_deref() == Some(&format!("33{unit}")) && !p.listed_saving());
        let doc = files.lock().unwrap()[&format!("{dir}/Standard-cheapest")].clone();
        assert_eq!((&doc["targets"]["a"]["amount"], &doc["targets"]["b"]["amount"], &doc["checks"]["b"]["cheaper"]), (&json!(19.0), &json!(33.0), &json!(10)));
        assert!(doc["checks"]["a"].is_null());
        o.step("listed-clear");
        o.until("it cleared", |p, _| p.listed_words()[2].is_none());
        // A file in use by another program is left as it is, and it's said.
        files.lock().unwrap().insert("locked".into(), Value::Null);
        o.step("listed-match");
        o.until("that it failed", |p, _| p.listed_failed());
        assert!(files.lock().unwrap()[&format!("{dir}/Standard-cheapest")]["targets"]["b"].is_null());
        // A minute later it can be written, though the window has another item by then.
        files.lock().unwrap().remove("locked");
        o.panel.update(o.cx, |p, _| p.forget_listed());
        o.cx.executor().advance_clock(Duration::from_secs(61));
        o.until("it saved after all", |_, _| files.lock().unwrap()[&format!("{dir}/Standard-cheapest")]["targets"]["b"]["amount"] == json!(20.0));
    }
    /// Net worth's Reprice: the bar is of that very listing, and the check ranks it. By name there is no text to match.
    fn reprice_is_of_that_listing(game: Game, name: &str, cx: &mut TestAppContext) {
        let poe2 = game == Game::Poe2;
        let (coin, dir) = if poe2 { ("exalted", "net-worth-poe2") } else { ("chaos", "net-worth") };
        let files: Files = Arc::default();
        let unique = |id: &str, amount: f64| { let mut l = mine(id, name, name, amount, coin); l["frameType"] = json!(3); l };
        files.lock().unwrap().insert(format!("{dir}/Standard-pending"), json!({ "league": "Standard", "readAt": 5000, "listings": [unique("a", 90.), unique("b", 95.)], "firstSeen": { "a": 1000, "b": 1000 } }));
        let docs = shelf(&files, json!([]), json!({ "off": true }));
        let mut o = open_made(game, |data| {
            let info = data.items_by_ref(woke_core::data::Namespace::Unique, name).and_then(|l| l.first().cloned()).unwrap();
            crate::by_name::made(data, &info).unwrap()
        }, sells(coin), move |p, _| { let mut p = p.with_docs(docs, true); p.set_reprice(Some("b".into())); p }, cx);
        o.until("the listing", |p, _| p.listed_copies() == 1);
        o.step("search");
        o.until("its rank", |p, _| files.lock().unwrap().contains_key(&format!("{dir}/Standard-cheapest")) && !p.listed_saving());
        let doc = files.lock().unwrap()[&format!("{dir}/Standard-cheapest")].clone();
        assert_eq!((&doc["checks"]["b"]["cheaper"], doc["checks"]["a"].is_null()), (&json!(10), true));
        // Only one with rolls is rough, checked by its name.
        assert_eq!(doc["checks"]["b"]["rough"], if poe2 { Value::Null } else { json!(true) });
    }
    #[gpui::test]
    fn reprice_is_of_that_listing_poe1(cx: &mut TestAppContext) { reprice_is_of_that_listing(Game::Poe1, "Watcher's Eye", cx) }
    #[gpui::test]
    fn reprice_is_of_that_listing_poe2(cx: &mut TestAppContext) { reprice_is_of_that_listing(Game::Poe2, "Mageblood", cx) }
    #[gpui::test]
    fn a_price_is_set_on_your_listing_poe1(cx: &mut TestAppContext) { a_price_is_set_on_your_listing(Game::Poe1, "rare-ring", cx) }
    #[gpui::test]
    fn a_price_is_set_on_your_listing_poe2(cx: &mut TestAppContext) { a_price_is_set_on_your_listing(Game::Poe2, "RareItem", cx) }

    #[gpui::test]
    fn the_poe2_stash_is_a_list_of_whats_for_sale(cx: &mut TestAppContext) {
        let text = item(Game::Poe2, "RareItem");
        let (own, base) = names(&text);
        let row = |id: &str, ask: Value| json!({ "id": id, "name": own, "typeLine": base, "baseType": base, "frameType": 2, "icon": "", "stack": 1, "tab": "Shop", "x": 0, "y": 0, "ask": ask, "indexed": 3000, "readAt": 4000 });
        let stash = json!({ "league": "Standard", "running": false, "readAt": 4000, "items": [row("a", json!({ "amount": 3, "currency": "divine" })), row("b", Value::Null)] });
        let docs = shelf(&Arc::default(), json!([]), stash);
        let mut o = open(Game::Poe2, &text, empty(), move |p, _| p.with_docs(docs, true), cx);
        o.until("the one with a price", |p, _| p.listed_copies() == 1);
    }

    fn the_coins_of_a_new_price_shut_alone(game: Game, name: &str, cx: &mut TestAppContext) {
        let (coin, dir) = if game == Game::Poe2 { ("exalted", "net-worth-poe2") } else { ("chaos", "net-worth") };
        let text = item(game, name);
        let (own, base) = names(&text);
        let files: Files = Arc::default();
        files.lock().unwrap().insert(format!("{dir}/Standard-pending"), json!({ "league": "Standard", "readAt": 5000, "listings": [mine("a", &own, &base, 90., coin)], "firstSeen": { "a": 1000 } }));
        let docs = shelf(&files, json!([]), json!({ "off": true }));
        let mut o = open(game, &text, sells(coin), move |p, _| p.with_docs(docs, true), cx);
        o.until("your listing", |p, _| p.listed_copies() == 1);
        o.step("listed-pick=0");
        o.step("listed-type=33");
        o.panel.update(o.cx, |p, cx| { p.listed.coin_open = true; cx.notify() });
        o.shuts_beside("the coins of a new price", |p| p.listed.coin_open);
    }
    #[gpui::test]
    fn the_coins_of_a_new_price_shut_alone_poe1(cx: &mut TestAppContext) { the_coins_of_a_new_price_shut_alone(Game::Poe1, "rare-ring", cx) }
    #[gpui::test]
    fn the_coins_of_a_new_price_shut_alone_poe2(cx: &mut TestAppContext) { the_coins_of_a_new_price_shut_alone(Game::Poe2, "RareItem", cx) }

    #[gpui::test]
    fn no_bar_without_net_worth_or_a_listing(cx: &mut TestAppContext) {
        for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareItem")] {
            let text = item(game, name);
            let (own, base) = names(&text);
            let files: Files = Arc::default();
            files.lock().unwrap().insert(format!("{}/Standard-pending", if game == Game::Poe2 { "net-worth-poe2" } else { "net-worth" }), json!({ "league": "Standard", "readAt": 1, "listings": [mine("a", &own, &base, 9., "chaos")], "firstSeen": {} }));
            for (listed, there) in [(false, 0), (true, 1)] {
                let docs = shelf(&files, json!([]), Value::Null);
                let o = open(game, &text, empty(), move |p, _| p.with_docs(docs, listed), cx);
                for _ in 0..40 { std::thread::sleep(Duration::from_millis(3)); o.cx.run_until_parked() }
                assert_eq!(o.panel.read_with(o.cx, |p, _| p.listed_copies()), there);
            }
        }
    }

    fn each_search_is_logged_once_it_settles(game: Game, name: &str, cx: &mut TestAppContext) {
        let files: Files = Arc::default();
        let docs = shelf(&files, json!([]), Value::Null);
        let mut o = open(game, &item(game, name), sells("divine"), move |p, _| p.with_docs(docs, false), cx);
        o.step("search");
        o.until("the listings", |p, _| p.settled() && p.loaded() == 10);
        for _ in 0..10 { std::thread::sleep(Duration::from_millis(3)); o.cx.run_until_parked() }
        assert!(!files.lock().unwrap().contains_key("price-log/checks"), "not before they settle");
        o.cx.executor().advance_clock(Duration::from_millis(2600));
        let f = files.clone();
        o.until("the log", move |_, _| f.lock().unwrap().contains_key("price-log/checks"));
        let log = files.lock().unwrap()["price-log/checks"].clone();
        let e = &log[0];
        assert_eq!(log.as_array().unwrap().len(), 1);
        assert_eq!((&e["league"], e["game"].as_str()), (&json!("Standard"), (game == Game::Poe2).then_some("poe2")));
        assert!(e["label"].as_str().unwrap().starts_with("Rare ") && e["fair"].as_f64().unwrap() > 0. && e["ts"].as_f64().unwrap() > 1e12, "{e}");
    }
    /// The price said is the one of a search with one listing of each seller, however many they have.
    fn a_flood_leaves_the_price(game: Game, name: &str, cx: &mut TestAppContext) {
        let fair = |flood: usize, cx: &mut TestAppContext| {
            let files: Files = Arc::default();
            let docs = shelf(&files, json!([]), Value::Null);
            // The cheapest seller's own come first, then twelve others.
            let site: Trade = Arc::new(move |req| {
                if req.path.contains("/search/") {
                    let ids: Vec<_> = (0..12 + flood).map(|i| format!("row{i}")).collect();
                    return super::json(200, json!({ "id": "Q", "total": ids.len(), "result": ids }));
                }
                let Some(ids) = req.path.split("/fetch/").nth(1) else { return super::json(200, json!({})) };
                super::json(200, json!({ "result": ids.split('?').next().unwrap().split(',').map(|id| {
                    let n = id[3..].parse::<usize>().unwrap();
                    let (who, asks) = if n < flood { (0, 10.) } else { (n - flood + 1, 10. + (n - flood) as f64) };
                    json!({ "id": id, "item": { "ilvl": 84, "identified": true }, "listing": { "indexed": "2026-12-24T01:00:00Z", "price": { "type": "~price", "amount": asks, "currency": "chaos" },
                        "account": { "name": format!("seller{who}#1234"), "lastCharacterName": "x", "online": {} }, "whisper": "@x hi" } })
                }).collect::<Vec<_>>() }))
            });
            let mut o = open(game, &item(game, name), site, move |p, _| p.with_docs(docs, false), cx);
            o.step("search");
            o.until("ten sellers", move |p, _| p.settled() && p.loaded() >= 12);
            o.cx.executor().advance_clock(Duration::from_millis(2600));
            let f = files.clone();
            o.until("the log", move |_, _| f.lock().unwrap().contains_key("price-log/checks"));
            let at = files.lock().unwrap()["price-log/checks"][0]["fair"].as_f64().unwrap();
            at
        };
        assert_eq!(fair(1, cx), fair(15, cx), "{game:?}");
    }
    #[gpui::test]
    fn a_flood_leaves_the_price_poe1(cx: &mut TestAppContext) { a_flood_leaves_the_price(Game::Poe1, "rare-ring", cx) }
    #[gpui::test]
    fn a_flood_leaves_the_price_poe2(cx: &mut TestAppContext) { a_flood_leaves_the_price(Game::Poe2, "RareItem", cx) }
    #[gpui::test]
    fn each_search_is_logged_once_it_settles_poe1(cx: &mut TestAppContext) { each_search_is_logged_once_it_settles(Game::Poe1, "rare-ring", cx) }
    #[gpui::test]
    fn each_search_is_logged_once_it_settles_poe2(cx: &mut TestAppContext) { each_search_is_logged_once_it_settles(Game::Poe2, "RareItem", cx) }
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
    fn a_pick_changes_the_search_poe1(cx: &mut TestAppContext) { a_pick_changes_the_search(Game::Poe1, "items/unique-forbidden-flame-unnatural-strength.txt", "a", cx) }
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
    fn ring(cx: &mut TestAppContext) -> Open<'_> {
        let mut o = open(Game::Poe2, &text("pickers/poe2/grip-of-kulemak.txt"), empty(), |p, _| p, cx);
        o.cx.simulate_resize(gpui::size(gpui::px(700.), gpui::px(1400.)));
        o.until("the list", |p, _| p.picks_read());
        draw(&mut o);
        o
    }
    fn draw(o: &mut Open) { for _ in 0..2 { o.cx.run_until_parked(); o.cx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) }) } }

    /// Its tick leaves a mod out of the search and in the list. The ring's armour is the global
    /// stat: the local one, on armour alone, finds no ring.
    #[gpui::test]
    fn an_unticked_mod_stays_in_the_list(cx: &mut TestAppContext) {
        let mut o = ring(cx);
        let (was, before) = (o.panel.read_with(o.cx, |p, _| picks(p)), body(&o));
        assert_eq!(was.len(), 2);
        assert!(before.contains("stat_2866361420") && !before.contains("stat_1062208444"), "{before}");
        for armour in [false, true] {
            let at = o.cx.debug_bounds("unpick-0").expect("the first mod's tick").center();
            o.cx.simulate_click(at, gpui::Modifiers::none());
            draw(&mut o);
            assert_eq!(o.panel.read_with(o.cx, |p, _| picks(p)), was);
            assert_eq!(body(&o).contains("stat_2866361420"), armour);
        }
        assert_eq!(body(&o), before);
    }
    /// All of them off is the list off, and one ticked then comes back by itself.
    #[gpui::test]
    fn one_mod_comes_back_alone(cx: &mut TestAppContext) {
        let mut o = ring(cx);
        let was = o.panel.read_with(o.cx, |p, _| picks(p));
        for k in &was { o.panel.update(o.cx, |p, cx| p.tick_pick(k, cx)) }
        assert!(o.panel.read_with(o.cx, |p, _| p.preset().filters.picker.as_ref().unwrap().disabled));
        assert!(!body(&o).contains("stat_2866361420"));
        o.panel.update(o.cx, |p, cx| p.tick_pick(&was[0], cx));
        let on = o.panel.read_with(o.cx, |p, _| p.preset().filters.picker.as_ref().unwrap().searched().into_iter().cloned().collect::<Vec<_>>());
        assert_eq!(on, was[..1]);
        assert_eq!(o.panel.read_with(o.cx, |p, _| picks(p)), was);
    }
    /// The ring's own numbers stand in its lines.
    #[gpui::test]
    fn a_ring_shows_what_it_rolled(cx: &mut TestAppContext) {
        let o = ring(cx);
        let rolls: Vec<f64> = o.panel.read_with(o.cx, |p, _| picks(p).iter().flat_map(|k| woke_price::filters::pickers::own_rolls(&p.item, woke_price::PickerKind::Grip, k)).map(|r| r.1).collect());
        assert_eq!(rolls.len(), 4, "{rolls:?}");
        for v in [35., 25., 11., 8.] { assert!(rolls.contains(&v), "{rolls:?}") }
    }
    /// A real one: its evasion and deflection mod, and the critical one from the list, are the global stats too.
    #[gpui::test]
    fn a_rings_evasion_and_crit_are_global(cx: &mut TestAppContext) {
        const RING: &str = "Item Class: Rings\nRarity: Unique\nGrip of Kulemak\nAbyssal Signet\n--------\nItem Level: 82\n--------\n{ Implicit Modifier }\nInflict Abyssal Wasting on Hit\n--------\n{ Unique Modifier \u{2014} Aura }\n20(30-20)% reduced Presence Area of Effect\n{ Unique Modifier }\n26(30-20)% reduced Light Radius\n{ Unique Modifier }\nAbyssal Wasting you inflict has Infinite Duration \u{2014} Unscalable Value\n{ Unique Modifier \u{2014} Damage, Elemental, Fire, Ailment }\n34(30-40)% increased Ignite Magnitude\n{ Unique Modifier }\n16(10-16)% increased Skill Effect Duration\n{ Unique Modifier }\n37(30-40)% increased Evasion Rating\nGain Deflection Rating equal to 11(10-20)% of Evasion Rating\n--------\nDrink deeply of the Well.\nLet the Abyss coil within.";
        let mut o = open(Game::Poe2, RING, empty(), |p, _| p, cx);
        o.until("the list", |p, _| p.picks_read());
        let (mine, sent) = (o.panel.read_with(o.cx, |p, _| picks(p)), body(&o));
        assert_eq!(mine.len(), 4, "{mine:?}");
        assert!(sent.contains("stat_2106365538") && sent.contains("stat_3033371881") && !sent.contains("stat_124859000"), "{sent}");
        o.panel.update(o.cx, |p, cx| p.toggle_pick(&mine[0], cx));
        o.step("pick=increased Critical Hit Chance");
        assert!(body(&o).contains("stat_587431675") && !body(&o).contains("stat_2375316951"), "{}", body(&o));
    }
    /// PoE 2's unrevealed mods are counted: all of them, or one side's.
    #[gpui::test]
    fn an_unborn_lichs_unrevealed_mods_are_counted(cx: &mut TestAppContext) {
        const LICH: &str = "Item Class: Staves\nRarity: Unique\nThe Unborn Lich\nRavenous Staff\n--------\nRequires: Level 65, 109 (augmented) Int\n--------\nItem Level: 86\n--------\nGrants Skill: Level 20 Feast of Flesh\n--------\n{ Unique Modifier }\n78(60-80)% increased Desecrated Modifier magnitudes \u{2014} Unscalable Value\n{ Prefix Modifier \"\" }\nDesecrated Prefix\n{ Prefix Modifier \"\" }\nDesecrated Prefix\n{ Suffix Modifier \"of the Veil\" }\nDesecrated Suffix\n{ Suffix Modifier \"of the Veil\" }\nDesecrated Suffix\n--------\nIn ghastly pits beneath the world,\nKulemak grows countless new bodies,\neach more powerful than the last.\nNot all of his abominations survive.";
        let mut o = open(Game::Poe2, LICH, empty(), |p, _| p, cx);
        o.until("the list", |p, _| p.picks_read());
        let sent: serde_json::Value = serde_json::from_str(&body(&o)).expect("a body");
        let asked: Vec<_> = sent["query"]["stats"].as_array().into_iter().flatten().flat_map(|g| g["filters"].as_array().into_iter().flatten())
            .filter(|f| f["id"].as_str().is_some_and(|id| id.contains("unrevealed"))).map(|f| (f["id"].as_str().unwrap_or_default().to_owned(), f["value"]["min"].as_f64(), f["disabled"] == true)).collect();
        let one = |id: &str, n, off| (format!("pseudo.pseudo_number_of_unrevealed_{id}"), Some(n), off);
        assert_eq!(asked, [one("mods", 4., false), one("prefix_mods", 2., true), one("suffix_mods", 2., true)]);
        assert!(o.panel.read_with(o.cx, |p, _| p.preset().filters.veiled.is_none() && p.item.unknown_modifiers.is_empty()));
    }
    #[gpui::test]
    fn a_mods_lines_take_ranges(cx: &mut TestAppContext) {
        use crate::numbers::{End2, NumberBox};
        let mut o = ring(cx);
        let min = |pick, line| NumberBox::PickLine(pick, line, End2::Min);
        let set = |o: &mut Open, id, v| o.panel.update(o.cx, |p, cx| p.set_number(id, Some(v), cx));
        set(&mut o, min(0, 0), 35.);
        assert!(body(&o).contains("\"min\":35"), "{}", body(&o));
        // The next mod isn't given the range of the one taken out; the wheel starts at its lowest roll.
        let first = o.panel.read_with(o.cx, |p, _| picks(p))[0].clone();
        o.panel.update(o.cx, |p, cx| p.toggle_pick(&first, cx));
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.number(min(0, 0))), None);
        o.panel.update(o.cx, |p, cx| p.step(min(0, 0), true, cx));
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.number(min(0, 0))), Some(5.));
        // "15% reduced" or more is -15 or less there.
        o.step("pick=reduced Slowing Potency");
        set(&mut o, min(1, 1), 15.);
        assert!(body(&o).contains("\"max\":-15"), "{}", body(&o));
    }
    #[gpui::test]
    fn each_lord_has_one_heading(cx: &mut TestAppContext) {
        let mut o = ring(cx);
        o.step("pick-type=");
        let mut groups = o.panel.read_with(o.cx, |p, cx| p.groups_listed(cx));
        assert!(groups.len() > 70);
        groups.dedup();
        assert_eq!(groups.into_iter().flatten().collect::<Vec<_>>(), ["Amanamu", "Kurgal", "Ulaman"]);
    }
    #[gpui::test]
    fn the_wheel_over_the_list_leaves_the_check_where_it_is(cx: &mut TestAppContext) {
        use gpui::{ScrollDelta, ScrollEvent, point, px, size};
        let mut o = ring(cx);
        // Low enough that the check scrolls too.
        o.cx.simulate_resize(size(px(700.), px(420.)));
        o.step("pick-type=");
        draw(&mut o);
        let at = |o: &mut Open| o.cx.debug_bounds("pick-list").expect("the list").intersect(&o.panel.read_with(o.cx, |p, _| p.scroll.bounds())).center();
        let tops = |o: &mut Open| o.panel.read_with(o.cx, |p, _| (p.scroll.offset().y, p.picking.scroll.offset().y));
        let turn = |o: &mut Open, by: f32| { let position = at(o); o.cx.simulate_event(ScrollEvent { position, delta: ScrollDelta::Pixels(point(px(0.), px(by))), ..Default::default() }); draw(o) };
        assert!(o.panel.read_with(o.cx, |p, _| p.scroll.max_offset().y) > px(0.), "nothing to scroll under it");
        let was = tops(&mut o);
        turn(&mut o, -60.);
        let now = tops(&mut o);
        assert!(now.0 == was.0 && now.1 < was.1, "{was:?} {now:?}");
        // And past its end.
        for _ in 0..3 { turn(&mut o, -20_000.) }
        assert_eq!(tops(&mut o).0, was.0);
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

    /// Each pseudo total opens into rows for all its mods, changes no search by it, and folds without a trace.
    fn every_total_opens(o: &mut Open, name: &str) -> usize {
        use woke_price::actions;
        let ids: Vec<_> = o.panel.read_with(o.cx, |p, _| actions::rows(p.stats()).filter(|f| actions::is_total(f)).map(|f| (f.id, f.text.clone())).collect());
        let all = |o: &mut Open| o.panel.read_with(o.cx, |p, _| (crate::edits::ticks(p.stats()), p.body()));
        for (id, text) in &ids {
            let before = all(o);
            let open = o.panel.read_with(o.cx, |p, _| p.facts.of(*id).unfolded);
            if open.is_none() { println!("{name}: nothing to open in {text}"); continue }
            o.panel.update(o.cx, |p, cx| p.toggle_unfold(*id, cx));
            let now = all(o);
            assert!(now.0.len() > before.0.len() && now.1 == before.1, "{name}: {text}");
            assert_eq!(o.panel.read_with(o.cx, |p, _| p.facts.of(*id).unfolded), Some(true), "{name}: {text}");
            o.cx.run_until_parked();
            o.panel.update(o.cx, |p, cx| p.toggle_unfold(*id, cx));
            assert_eq!(all(o), before, "{name}: {text}");
        }
        ids.len()
    }
    fn every_item_draws(game: Game, cx: &mut TestAppContext) {
        gpui::set_fault_view(fault);
        let mut names: Vec<String> = std::fs::read_dir(fixtures().join(if game == Game::Poe2 { "poe2" } else { "items" })).unwrap()
            .map(|f| f.unwrap().file_name().into_string().unwrap()).filter_map(|n| n.strip_suffix(".txt").map(Into::into)).collect();
        names.sort();
        let data = GameData::load(&public(), game).unwrap();
        let tables = Tables::load(&public().join("data"), game).unwrap();
        let (mut drawn, mut totals) = (0, 0);
        for name in names {
            let text = item(game, &name);
            let Ok(read) = parse(&data, &text) else { continue };
            if create_presets(&data, &tables, &Arc::new(read), &Options::new("Standard")).is_err() { continue }
            let mut o = open(game, &text, empty(), |p, _| p, cx);
            o.cx.run_until_parked();
            for step in ["chart", "legacies"] { o.step(step) }
            totals += every_total_opens(&mut o, &format!("{game:?} {name}"));
            drawn += 1;
        }
        assert!(drawn > 40 && totals > 20, "{drawn} {totals}");
        assert_eq!(FAULTS.load(Ordering::Relaxed), 0);
    }
    #[gpui::test]
    fn every_item_draws_poe1(cx: &mut TestAppContext) { every_item_draws(Game::Poe1, cx) }
    #[gpui::test]
    fn every_item_draws_poe2(cx: &mut TestAppContext) { every_item_draws(Game::Poe2, cx) }
}

/// The name's click and menu on magic items, and the Unidentified chip of a rolled unique.
mod header {
    use super::*;
    use crate::KeepMagicBase;
    use crate::magic_menu::Mode;
    use serde_json::{Value, json};
    use std::cell::RefCell;
    use std::rc::Rc;
    use woke_core::Namespace;

    /// Up and Down step a number, clicking into the header's turns it on, and Esc leaves the box before it closes the check.
    #[gpui::test]
    fn the_keys_of_a_number_box(cx: &mut TestAppContext) {
        use crate::numbers::{AddBox, End2, NumberBox};
        cx.update(|cx| {
            woke_ui::text_input::bind_keys(cx);
            cx.bind_keys([gpui::KeyBinding::new("escape", crate::Escape, None)]);
        });
        for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareItem")] {
            let o = open(game, &item(game, name), empty(), |p, _| p, cx);
            let on = |o: &mut Open, id| o.panel.update_in(o.cx, |p, w, cx| p.boxes.get(&id).is_some_and(|b| b.0.read(cx).is_focused(w)));
            let mut o = o;
            // Only an active window's boxes hear that they're focused.
            o.cx.update(|w, _| w.activate_window());
            let level = o.panel.read_with(o.cx, |p, _| p.level_shown());
            let row = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).find(|f| f.hidden.is_none() && f.roll.as_ref().is_some_and(|r| r.min.is_some() && !r.dp)).unwrap().id);
            o.panel.update(o.cx, |p, cx| p.set_number(NumberBox::Head(level, false), Some(50.), cx));
            for id in [NumberBox::Head(level, false), NumberBox::Row(row, End2::Min)] {
                if let NumberBox::Head(n, _) = id { o.panel.update(o.cx, |p, cx| p.switch_num(n, cx)) }
                o.cx.run_until_parked();
                let was = o.panel.read_with(o.cx, |p, _| p.number(id)).unwrap();
                o.panel.update_in(o.cx, |p, w, cx| { use gpui::Focusable; let f = p.boxes[&id].0.focus_handle(cx); w.focus(&f, cx) });
                o.cx.run_until_parked();
                assert!(on(&mut o, id));
                if let NumberBox::Head(n, _) = id { assert!(!o.panel.read_with(o.cx, |p, _| p.num(n)).unwrap().disabled) }
                o.cx.simulate_keystrokes("up");
                assert_eq!(o.panel.read_with(o.cx, |p, _| p.number(id)), Some(was + 1.));
                o.cx.simulate_keystrokes("down");
                assert_eq!(o.panel.read_with(o.cx, |p, _| p.number(id)), Some(was));
                o.cx.simulate_keystrokes("escape");
                o.cx.run_until_parked();
                assert!(!on(&mut o, id));
            }
            // Emptied while you type in it, it stays empty and goes off once you leave it. It isn't filled with a 0.
            let head = NumberBox::Head(level, false);
            o.panel.update_in(o.cx, |p, w, cx| { use gpui::Focusable; let f = p.boxes[&head].0.focus_handle(cx); w.focus(&f, cx) });
            o.cx.run_until_parked();
            o.cx.simulate_keystrokes("ctrl-a backspace");
            o.cx.run_until_parked();
            assert_eq!(o.panel.read_with(o.cx, |p, cx| p.boxes[&head].0.read(cx).value()), None, "{game:?}");
            o.cx.simulate_keystrokes("escape");
            o.cx.run_until_parked();
            assert!(o.panel.read_with(o.cx, |p, _| p.num(level)).unwrap().disabled, "{game:?}");
            // A mod added by hand: from nothing, and never below 0.
            o.panel.update_in(o.cx, |p, w, cx| p.type_added("life", true, w, cx));
            let least = NumberBox::Add(AddBox::Min(0));
            let step = |o: &mut Open, up| o.panel.update(o.cx, |p, cx| { p.set_number(least, Some(1.), cx); p.step(least, up, cx); p.step(least, up, cx); p.number(least) });
            assert_eq!((step(&mut o, true), step(&mut o, false)), (Some(3.), Some(0.)));
        }
    }

    /// A right click on a mod and its Never, then Escape: the menu goes, and the next one gets out to the window that
    /// shuts the check. With Shift counted as held (`vendor/gpui_platform_windows/src/held.rs`) only the menu went.
    #[gpui::test]
    fn escape_after_a_mods_menu_gets_out_to_the_window(cx: &mut TestAppContext) {
        let out = Rc::new(std::cell::Cell::new(0));
        cx.update(|cx| {
            cx.bind_keys([gpui::KeyBinding::new("escape", crate::Escape, None)]);
            let out = out.clone();
            cx.on_action(move |_: &crate::Escape, _| out.set(out.get() + 1));
        });
        for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareItem")] {
            let o = open(game, &item(game, name), empty(), |p, _| p, cx);
            let row = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).find(|f| f.hidden.is_none()).unwrap().id);
            for (key, gets_out) in [("shift-escape", 0), ("escape", 1)] {
                out.set(0);
                o.panel.update_in(o.cx, |p, w, cx| { p.open_menu(row, gpui::point(gpui::px(40.), gpui::px(40.)), cx); w.focus(&p.menu_focus, cx) });
                o.cx.run_until_parked();
                o.panel.update(o.cx, |p, cx| p.choose_tick(row, Some(false), cx));
                o.cx.run_until_parked();
                o.cx.simulate_keystrokes(key);
                o.cx.run_until_parked();
                assert_eq!((o.panel.read_with(o.cx, |p, _| p.menu.is_some()), out.get()), (false, 0), "{game:?} {key}: the menu first");
                o.cx.simulate_keystrokes(key);
                assert_eq!(out.get(), gets_out, "{game:?} {key}");
            }
        }
    }

    /// Ctrl down, still or moving: a lens on every mod line, whatever is in it, but not where one types
    /// and not beside the lines. Nothing is drawn for it.
    #[gpui::test]
    fn ctrl_shows_a_lens_on_a_mod_line(cx: &mut TestAppContext) {
        use gpui::{CursorStyle, Modifiers, point, px, size};
        const LENS: CursorStyle = CursorStyle::ResizeLeft;
        for (game, name) in [(Game::Poe1, "rare-body-armour-tiers"), (Game::Poe2, "RareItem")] {
            let mut o = open(game, &item(game, name), empty(), |p, _| p, cx);
            o.cx.simulate_resize(size(px(700.), px(2000.)));
            o.cx.simulate_hover();
            let draw = |o: &mut Open| for _ in 0..2 { o.cx.run_until_parked(); o.cx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) }) };
            draw(&mut o);
            let rows = o.panel.read_with(o.cx, |p, _| p.sweepable());
            let on: Vec<bool> = o.panel.read_with(o.cx, |p, _| rows.iter().map(|r| !p.row(*r).unwrap().disabled).collect());
            assert!(on.contains(&true) && on.contains(&false), "{game:?}: both kinds of line");
            let mut boxes = 0;
            for (id, on) in rows.iter().zip(on) {
                let name: &'static str = format!("row-{}", id.0).leak();
                let b = o.cx.debug_bounds(name).unwrap();
                let at = point(b.center().x, b.top() + px(12.));
                let (none, ctrl) = (Modifiers::none(), Modifiers { control: true, ..Default::default() });
                o.cx.simulate_mouse_move(at, None, none);
                let before = o.cx.cursor_style();
                assert_ne!(before, LENS, "{game:?} {name}: no key held");
                o.cx.simulate_modifiers_change(ctrl);
                assert_eq!(o.cx.cursor_style(), LENS, "{game:?} {name} ticked {on}: at once");
                o.cx.simulate_modifiers_change(none);
                assert_eq!(o.cx.cursor_style(), before, "{game:?} {name}: let go");
                // The key went down while another window had the keyboard: the mouse tells of it.
                o.cx.simulate_mouse_move(at + point(px(1.), px(0.)), None, ctrl);
                assert_eq!(o.cx.cursor_style(), LENS, "{game:?} {name}: by a move");
                o.cx.simulate_mouse_move(point(px(699.), px(1999.)), None, ctrl);
                assert_ne!(o.cx.cursor_style(), LENS, "{game:?} {name}: beside the lines");
                // All that lies in the line, from its left to its right.
                let mut seen = std::collections::HashSet::new();
                for x in (4..f32::from(b.size.width) as i32 - 4).step_by(6) { o.cx.simulate_mouse_move(point(b.left() + px(x as f32), at.y), None, ctrl); seen.insert(o.cx.cursor_style()); }
                seen.remove(&LENS);
                assert!(seen.iter().all(|c| on && *c == CursorStyle::ResizeColumn), "{game:?} {name} ticked {on}: {seen:?}");
                boxes += usize::from(!seen.is_empty());
            }
            assert!(boxes > 0, "{game:?}: no number box kept its own");
        }
    }

    /// Held over the rows, the mouse marks them, back and forth; nothing ticks or moves until it's let go.
    #[gpui::test]
    fn a_sweep_shows_first_and_ticks_when_let_go(cx: &mut TestAppContext) {
        use gpui::{Bounds, Modifiers, MouseButton, Pixels, VisualTestContext, point, px, size};
        use woke_price::RowId;
        fn draw(cx: &mut VisualTestContext) { for _ in 0..2 { cx.run_until_parked(); cx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) }) } }
        fn place(o: &mut Open, id: RowId) -> Bounds<Pixels> { let name: &'static str = format!("row-{}", id.0).leak(); o.cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} isn't drawn")) }
        // Its words, away from the boxes.
        fn at(o: &mut Open, id: RowId) -> gpui::Point<Pixels> { let b = place(o, id); point(b.left() + px(60.), b.top() + px(12.)) }
        for (game, name) in [(Game::Poe1, "rare-body-armour-tiers"), (Game::Poe2, "RareItem")] {
            let mut o = open(game, &item(game, name), empty(), |p, _| p, cx);
            o.cx.simulate_resize(size(px(700.), px(2000.)));
            draw(o.cx);
            let rows = o.panel.read_with(o.cx, |p, _| p.sweepable());
            assert!(rows.len() >= 4, "{game:?}: {} rows", rows.len());
            let ticks = |o: &mut Open| o.panel.read_with(o.cx, |p, _| rows.iter().map(|r| !p.row(*r).unwrap().disabled).collect::<Vec<_>>());
            let marks = |o: &mut Open| o.panel.read_with(o.cx, |p, _| rows.iter().map(|r| p.will_be(*r)).collect::<Vec<_>>());
            let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
            let before = ticks(&mut o);
            let to = !before[0];
            let places: Vec<_> = rows.iter().map(|r| place(&mut o, *r)).collect();
            let spots: Vec<_> = rows.iter().map(|r| at(&mut o, *r)).collect();
            o.cx.simulate_mouse_move(spots[0], None, none);
            o.cx.simulate_mouse_down(spots[0], MouseButton::Left, none);
            for (over, covered) in [(2, 3), (3, 4), (1, 2), (2, 3)] {
                o.cx.simulate_mouse_move(spots[over], held, none);
                draw(o.cx);
                assert_eq!(marks(&mut o), (0..rows.len()).map(|i| (i < covered).then_some(to)).collect::<Vec<_>>(), "{game:?}: over row {over}");
                assert_eq!(ticks(&mut o), before, "{game:?}: nothing ticks yet");
                assert_eq!(rows.iter().map(|r| place(&mut o, *r)).collect::<Vec<_>>(), places, "{game:?}: nothing moves");
            }
            o.cx.simulate_mouse_up(spots[2], MouseButton::Left, none);
            draw(o.cx);
            assert_eq!(ticks(&mut o)[..3], [to; 3], "{game:?}: let go");
            assert_eq!(ticks(&mut o)[3..], before[3..], "{game:?}: the rest stay");
            assert!(marks(&mut o).iter().all(|m| m.is_none()), "{game:?}: no mark stays");
            // With a key held there is no sweep.
            let now = ticks(&mut o);
            // An unticked row can go out of view.
            let left = o.panel.read_with(o.cx, |p, _| p.sweepable());
            let (first, second) = (at(&mut o, left[0]), at(&mut o, left[1]));
            o.cx.simulate_mouse_down(first, MouseButton::Left, Modifiers::shift());
            o.cx.simulate_mouse_move(second, held, Modifiers::shift());
            assert!(marks(&mut o).iter().all(|m| m.is_none()), "{game:?}: a key is held");
            o.cx.simulate_mouse_up(second, MouseButton::Left, Modifiers::shift());
            draw(o.cx);
            assert_eq!(ticks(&mut o), now);
            // Let go out of the window's sight: it ends without a change.
            o.cx.simulate_mouse_down(first, MouseButton::Left, none);
            o.cx.simulate_mouse_move(second, held, none);
            o.cx.simulate_mouse_move(first, None, none);
            assert_eq!((marks(&mut o).iter().all(|m| m.is_none()), ticks(&mut o)), (true, now), "{game:?}: let go unseen");
        }
    }

    /// A pseudo total opens into its mods from its left side, an implicit as an implicit, and folds
    /// back. The site is never asked for a total and one of its own mods at once.
    #[gpui::test]
    fn a_total_opens_into_its_mods(cx: &mut TestAppContext) {
        use gpui::{Modifiers, VisualTestContext, px, size};
        use woke_price::actions::{self, Keys, rolls::RollPreset};
        use woke_price::look::kind::{self, Kind, Section};
        use woke_price::look::order::{AffixSide, Line, side_of};
        use woke_price::{FilterOrGroup, RowId};
        fn draw(cx: &mut VisualTestContext) { for _ in 0..2 { cx.run_until_parked(); cx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) }) } }
        fn press(o: &mut Open, id: RowId) {
            draw(o.cx);
            let name: &'static str = format!("unfold-{}", id.0).leak();
            let at = o.cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} isn't drawn")).center();
            o.cx.simulate_mouse_move(at, None, Modifiers::none());
            o.cx.simulate_click(at, Modifiers::none());
            draw(o.cx);
        }
        let ruby = item(Game::Poe2, "RareRingResLife").replace("Gold Ring", "Ruby Ring").replace("{ Implicit Modifier }", "{ Implicit Modifier \u{2014} Elemental, Fire, Resistance }")
            .replace("12(6-15)% increased Rarity of Items found", "+25(20-30)% to Fire Resistance");
        for (game, text, mods) in [(Game::Poe1, item(Game::Poe1, "rare-ring"), 4), (Game::Poe2, ruby, 4)] {
            let mut o = open(game, &text, empty(), |p, _| p, cx);
            o.cx.simulate_resize(size(px(700.), px(2000.)));
            let rows = |o: &mut Open| o.panel.read_with(o.cx, |p, _| actions::rows(p.stats()).map(|f| (f.id, f.text.clone(), !f.disabled)).collect::<Vec<_>>());
            let on = |o: &mut Open, id: RowId| o.panel.read_with(o.cx, |p, _| !p.row(id).unwrap().disabled);
            let body = |o: &mut Open| o.panel.read_with(o.cx, |p, _| p.body().unwrap().to_string());
            let shares = |o: &mut Open| o.panel.read_with(o.cx, |p, _| actions::worth::estimate(p.stats(), &actions::worth::DEFAULT_SEED, None));
            let (before, asked, worth) = (rows(&mut o), body(&mut o), shares(&mut o));
            let total = before.iter().find(|r| r.1.contains("total Elemental Resistance")).unwrap_or_else(|| panic!("{game:?}: {before:?}")).0;
            assert!(on(&mut o, total), "{game:?}: starts ticked");

            o.step("search");
            o.until("its answer", |p, _| p.found_total() == Some(0.));
            press(&mut o, total);
            assert!(!o.panel.read_with(o.cx, |p, _| p.is_old()), "{game:?}: the prices found still stand");
            let parts: Vec<RowId> = rows(&mut o).iter().filter(|r| !before.contains(r)).map(|r| r.0).collect();
            assert_eq!(parts.len(), mods, "{game:?}: {:?}", rows(&mut o));
            assert_eq!(body(&mut o), asked, "{game:?}: looking changes nothing in the search");
            assert_eq!(shares(&mut o), worth, "{game:?}: nor what each mod is worth");
            // They stand right under the total, one after the other, the implicit too.
            o.panel.read_with(o.cx, |p, _| {
                let (mut implicit, mut under) = (0, None);
                let shown: Vec<(RowId, bool)> = p.layout.lines.iter().filter_map(|l| match l { Line::Row { at, .. } => Some((p.stats()[*at].head().id, p.layout.nested.contains(at))), _ => None }).collect();
                let at = shown.iter().position(|r| r.0 == total).unwrap();
                assert!(shown[at + 1..=at + mods].iter().all(|r| parts.contains(&r.0) && r.1), "{game:?}: {shown:?}");
                assert_eq!(shown.iter().filter(|r| r.1).count(), mods, "{game:?}: nothing else is set in");
                for l in &p.layout.lines {
                    match l {
                        Line::Heading { side, .. } => under = Some(*side),
                        Line::Row { at, .. } => {
                            let FilterOrGroup::Row(f) = &p.stats()[*at] else { continue };
                            if !parts.contains(&f.id) { continue }
                            if kind::section(f) == Section::Implicit {
                                implicit += 1;
                                assert_eq!((kind::look(f).kind == Kind::Implicit, under, side_of(f)), (true, Some(AffixSide::Suffix), None), "{game:?}: {}", f.text);
                            } else {
                                assert_eq!(under, Some(AffixSide::Suffix), "{game:?}: {}", f.text);
                                assert!(kind::look(f).kind == Kind::Explicit && kind::tier(f).starts_with('T'), "{game:?}: {}", f.text);
                            }
                        }
                        _ => {}
                    }
                }
                assert_eq!(implicit, 1, "{game:?}: one implicit");
            });

            // One of them ticked takes the total's place, and back; a sweep over all of them keeps the total.
            let click = |o: &mut Open, id: RowId| o.panel.update(o.cx, |p, cx| p.click(id, Keys::default(), cx));
            click(&mut o, parts[0]);
            click(&mut o, parts[1]);
            assert_eq!([total, parts[0], parts[1]].map(|r| on(&mut o, r)), [false, true, true], "{game:?}: a mod was ticked");
            assert!(o.panel.read_with(o.cx, |p, _| p.is_old()), "{game:?}: another search");
            click(&mut o, total);
            assert_eq!([total, parts[0], parts[1]].map(|r| on(&mut o, r)), [true, false, false], "{game:?}: the total was ticked");
            assert_eq!(body(&mut o), asked, "{game:?}: as it began");
            assert!(!o.panel.read_with(o.cx, |p, _| p.is_old()), "{game:?}: the first search again");
            click(&mut o, total);
            o.panel.update(o.cx, |p, cx| p.edit(cx, |p| { p.tick(total); p.tick(parts[0]) }));
            assert_eq!([total, parts[0]].map(|r| on(&mut o, r)), [true, false], "{game:?}: both at once");
            o.panel.update(o.cx, |p, cx| p.roll_one(parts[2], RollPreset::Near, cx));
            assert_eq!([total, parts[2]].map(|r| on(&mut o, r)), [false, true], "{game:?}: a roll button ticks too");

            // Folded, the total searches again for the mods it took back.
            press(&mut o, total);
            assert_eq!(rows(&mut o), before, "{game:?}: folded");
            assert_eq!(body(&mut o), asked, "{game:?}: folded");
            // Folded with nothing of it searched, nothing gets ticked.
            click(&mut o, total);
            press(&mut o, total);
            press(&mut o, total);
            assert!(!on(&mut o, total), "{game:?}: it was off");

            // One mod's total says so too, and opens into that mod.
            let life = before.iter().find(|r| r.1.contains("total maximum Life")).unwrap().0;
            press(&mut o, life);
            let one: Vec<_> = rows(&mut o).into_iter().filter(|r| !before.iter().any(|b| b.0 == r.0)).collect();
            assert!(matches!(&one[..], [(_, text, false)] if text.contains("to maximum Life")), "{game:?}: {one:?}");
            press(&mut o, life);
            assert_eq!(rows(&mut o).len(), before.len(), "{game:?}: folded");
        }
    }

    /// Letting go of the roll bar leaves you in the box of the end it set.
    #[gpui::test]
    fn the_roll_bar_leaves_you_in_its_box(cx: &mut TestAppContext) {
        use crate::Drag;
        use crate::numbers::{End2, NumberBox};
        use woke_price::look::slider::End;
        for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareItem")] {
            let o = open(game, &item(game, name), empty(), |p, _| p, cx);
            let row = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).find(|f| f.hidden.is_none() && f.roll.as_ref().is_some_and(|r| r.bounds.is_some_and(|b| b.max > b.min))).unwrap().id);
            o.panel.update(o.cx, |p, cx| p.slide(row, End::Min, 0.5, cx));
            o.cx.run_until_parked();
            let focused = |o: &mut Open| o.panel.update_in(o.cx, |p, w, cx| p.boxes.get(&NumberBox::Row(row, End2::Min)).unwrap().0.read(cx).is_focused(w));
            let mut o = o;
            for moved in [false, true] {
                o.panel.update_in(o.cx, |p, w, cx| { p.drag = Some(Drag::Slide { row, end: End::Min, track: Default::default(), moved }); p.drop_drag(w, cx) });
                o.cx.run_until_parked();
                assert_eq!(focused(&mut o), moved);
            }
        }
    }

    /// A cluster jewel's title picks another size and type; nothing is searched, and its own puts all back.
    #[gpui::test]
    fn a_cluster_title_picks_its_type(cx: &mut TestAppContext) {
        let searches = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let n = searches.clone();
        let site: Trade = Arc::new(move |_| { n.fetch_add(1, std::sync::atomic::Ordering::Relaxed); json(200, json!({ "id": "Q", "total": 0, "result": [] })) });
        let mut o = open(Game::Poe1, &item(Game::Poe1, "rare-cluster-large"), site, |p, _| p, cx);
        let title = |o: &mut Open| o.panel.read_with(o.cx, |p, _| p.cluster_title(p.cluster_size().unwrap()));
        let body = |o: &mut Open| o.panel.read_with(o.cx, |p, _| p.body().unwrap());
        let shown = |o: &mut Open| o.panel.read_with(o.cx, |p, _| p.cluster.is_some());
        let before = (title(&mut o), body(&mut o));
        assert_eq!(before.0, "Large Cluster Jewel \u{b7} Fire Damage");
        // Words found in no Large type go to the size that has them.
        o.step("cluster=critical chance");
        assert!(shown(&mut o));
        o.step("cluster-take");
        assert!(!shown(&mut o));
        assert_eq!(title(&mut o), "Medium Cluster Jewel \u{b7} Critical Chance");
        assert_eq!(body(&mut o)["query"]["type"], "Medium Cluster Jewel");
        // Opens on what's searched now; Shift + Tab from there goes to Small.
        o.step("cluster");
        o.step("cluster-key=shift-tab");
        o.step("cluster-take");
        assert_eq!(title(&mut o), "Small Cluster Jewel \u{b7} Life");
        o.step("cluster=fire damage");
        for _ in 0..3 { if title(&mut o) != before.0 { o.step("cluster-key=tab"); } }
        o.step("cluster=increased fire damage");
        o.step("cluster-take");
        assert_eq!((title(&mut o), body(&mut o)), before);
        assert_eq!(searches.load(std::sync::atomic::Ordering::Relaxed), 0);
    }

    /// A group's arrow opens it and searches nothing new; its links show what is asked.
    #[gpui::test]
    fn a_warrants_group_opens_without_a_tick(cx: &mut TestAppContext) {
        let text = "Item Class: Mercenary Warrants\nRarity: Normal\nMercenary Warrant\n--------\nMercenary Level: 84\nBuild: Bastion\n--------\nShield Crush\nGreater Pulverise\nGreater Fortify\nBrutality\nFaster Attacks\n--------\nDetermination\n--------\nDash";
        let mut o = open(Game::Poe1, text, empty(), |p, _| p, cx);
        let group = |o: &mut Open, at: usize| o.panel.read_with(o.cx, |p, _| {
            let gs: Vec<_> = p.stats().iter().filter_map(|s| match s { woke_price::FilterOrGroup::Group(g) => Some(g), _ => None }).collect();
            (gs[at].expanded, gs[at].meta.disabled, crate::group::gems(gs[at]))
        });
        let body = |o: &mut Open| o.panel.read_with(o.cx, |p, _| p.body().unwrap());
        let before = body(&mut o);
        let (open, off, links) = group(&mut o, 0);
        assert!(!open && off && !links.1 && links.0.len() == 5 && links.0.iter().all(|l| !l.asked), "{links:?}");
        o.step("fold=Shield Crush");
        assert_eq!((group(&mut o, 0).0, group(&mut o, 0).1), (true, true));
        assert_eq!(body(&mut o), before);
        o.step("fold=Shield Crush");
        assert!(!group(&mut o, 0).0);
        // A tick opens it, and a support's tick rings it.
        o.step("click=Shield Crush");
        o.step("click=Faster Attacks");
        let (open, off, links) = group(&mut o, 0);
        assert!(open && !off);
        assert_eq!(links.0.iter().filter(|l| l.asked).count(), 1);
        assert_ne!(body(&mut o), before, "the support is searched");
        o.step("click=Faster Attacks");
        assert!(group(&mut o, 0).2.0.iter().all(|l| !l.asked));
        // Ctrl + Click on the group's own row leaves it alone on.
        o.step("click=Determination");
        o.step("only=Shield Crush");
        let on = o.panel.read_with(o.cx, |p, _| p.stats().iter().filter(|s| !s.head().disabled).map(|s| s.head().text.clone()).collect::<Vec<_>>());
        assert_eq!(on, ["Shield Crush"]);
        assert_eq!((group(&mut o, 1).0, group(&mut o, 1).1), (false, true));
    }

    fn on_base(o: &Open) -> bool { o.panel.read_with(o.cx, |p, _| p.preset().filters.search_relaxed.as_ref().unwrap().disabled) }

    fn magic_items_remember(game: Game, name: &str, group: &str, cx: &mut TestAppContext) {
        let settings = Rc::new(RefCell::new(json!({ "widgets": [{ "wmType": "price-check" }] })));
        let s = settings.clone();
        let keep: KeepMagicBase = Rc::new(move |m, g, _| { woke_choices::keep_magic_base(&mut s.borrow_mut(), m, g); });
        let kept = |s: &Rc<RefCell<Value>>| s.borrow()["widgets"][0]["wokeMagicBase"].clone();
        let o = open(game, &item(game, name), empty(), |p, _| p.with_magic_base(keep), cx);
        assert!(!on_base(&o), "a new player's magic items start on their category");
        // The click switches this check and is remembered for its group alone.
        o.panel.update(o.cx, |p, cx| p.swap_scope(cx));
        o.cx.run_until_parked();
        assert!(on_base(&o));
        assert_eq!(kept(&settings), json!({ "mode": "group", "groups": [group] }));
        o.panel.update(o.cx, |p, cx| p.swap_scope(cx));
        o.cx.run_until_parked();
        assert!(!on_base(&o));
        assert_eq!(kept(&settings), Value::Null, "nothing is kept for what a new player has");
        // The menu: the open check follows at once, and draws.
        o.panel.update(o.cx, |p, cx| p.open_magic_menu(gpui::point(gpui::px(60.), gpui::px(60.)), cx));
        o.cx.run_until_parked();
        assert!(o.panel.read_with(o.cx, |p, _| p.magic_menu.is_some()));
        o.panel.update(o.cx, |p, cx| p.pick_magic_mode(Mode::Always, cx));
        o.cx.run_until_parked();
        assert!(on_base(&o));
        assert_eq!(kept(&settings)["mode"], "always");
        // Not per group: a click is for this check only.
        o.panel.update(o.cx, |p, cx| p.swap_scope(cx));
        o.cx.run_until_parked();
        assert!(!on_base(&o));
        assert_eq!(kept(&settings)["mode"], "always");
        o.panel.update(o.cx, |p, cx| { p.pick_magic_mode(Mode::Group, cx); p.pick_magic_group(group, cx) });
        o.cx.run_until_parked();
        assert!(on_base(&o));
        assert_eq!(kept(&settings), json!({ "mode": "group", "groups": [group] }));
        o.panel.update(o.cx, |p, cx| p.pick_magic_mode(Mode::Never, cx));
        o.cx.run_until_parked();
        assert!(!on_base(&o));
        assert_eq!(kept(&settings), json!({ "mode": "never", "groups": [group] }), "the ticks stay for later");
    }
    #[gpui::test]
    fn magic_items_remember_poe1(cx: &mut TestAppContext) { magic_items_remember(Game::Poe1, "magic-ring", "rings", cx) }
    #[gpui::test]
    fn magic_items_remember_poe2(cx: &mut TestAppContext) { magic_items_remember(Game::Poe2, "MagicRingLifeCast", "rings", cx) }

    /// The name's click: any item of the kind, this base, as a base to craft on, and round again.
    fn the_name_steps(game: Game, text: &str, base: bool, cx: &mut TestAppContext) {
        use crate::magic_menu::Scope::{self, *};
        let o = open(game, text, empty(), |p, _| p, cx);
        let now = |o: &Open| o.panel.read_with(o.cx, |p, _| p.scope());
        let body = |o: &Open| o.panel.read_with(o.cx, |p, _| p.body().unwrap().to_string());
        let all: &[Scope] = if base { &[Any, Own, Base] } else { &[Any, Own] };
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.scopes()), all);
        let from = now(&o);
        let (mut seen, mut bodies) = (vec![], vec![]);
        for _ in 0..all.len() {
            seen.push(now(&o));
            bodies.push(body(&o));
            o.panel.update(o.cx, |p, cx| p.step_scope(cx));
            o.cx.run_until_parked();
        }
        assert_eq!(now(&o), from, "round again");
        seen.sort_by_key(|s| *s as usize);
        assert_eq!(seen, all);
        bodies.sort();
        bodies.dedup();
        assert_eq!(bodies.len(), all.len(), "each is a search of its own");
    }
    #[gpui::test]
    fn the_name_steps_poe1(cx: &mut TestAppContext) { the_name_steps(Game::Poe1, &item(Game::Poe1, "rare-eldritch"), true, cx) }
    #[gpui::test]
    fn the_name_steps_poe2(cx: &mut TestAppContext) { the_name_steps(Game::Poe2, &item(Game::Poe2, "HighDamageRareItem").replace("Corrupted", ""), true, cx) }
    #[gpui::test]
    fn the_name_steps_without_a_base_search(cx: &mut TestAppContext) { the_name_steps(Game::Poe2, &item(Game::Poe2, "RareRingResLife"), false, cx) }

    /// The base step leaves what a magic item's group starts on alone.
    #[gpui::test]
    fn the_base_step_is_not_remembered(cx: &mut TestAppContext) {
        use crate::magic_menu::Scope;
        let settings = Rc::new(RefCell::new(json!({ "widgets": [{ "wmType": "price-check" }] })));
        let s = settings.clone();
        let keep: KeepMagicBase = Rc::new(move |m, g, _| { woke_choices::keep_magic_base(&mut s.borrow_mut(), m, g); });
        let text = item(Game::Poe1, "magic-ring").replace("Item Level: 7", "Item Level: 8");
        let o = open(Game::Poe1, &text, empty(), |p, _| p.with_magic_base(keep), cx);
        let kept = || settings.borrow()["widgets"][0]["wokeMagicBase"].clone();
        assert!(o.panel.read_with(o.cx, |p, _| p.has_base_search()), "one worth crafting on");
        let mut told = vec![];
        for _ in 0..3 {
            o.panel.update(o.cx, |p, cx| p.step_scope(cx));
            o.cx.run_until_parked();
            told.push((o.panel.read_with(o.cx, |p, _| p.scope()), kept()));
        }
        let rings = json!({ "mode": "group", "groups": ["rings"] });
        assert_eq!(told, [(Scope::Own, rings.clone()), (Scope::Base, rings), (Scope::Any, Value::Null)]);
    }

    /// Near, Top and Base on every ticked mod, and what the box's edge says of them.
    fn the_roll_buttons_work(game: Game, name: &str, cx: &mut TestAppContext) {
        let mut o = open(game, &item(game, name), empty(), |p, _| p, cx);
        let now = |o: &Open| o.panel.read_with(o.cx, |p, _| (p.roll_now(), p.reminded().contains(&p.roll_now().unwrap_or("none").to_string())));
        let words = o.panel.read_with(o.cx, |p, _| p.roll_words());
        assert_eq!(words, ["Base", "Any", "Near", "Top", "By value"]);
        assert_eq!(now(&o), (Some("Any"), false), "what it opened with isn't told");
        let body = |o: &Open| o.panel.read_with(o.cx, |p, _| p.body().unwrap().to_string());
        let before = body(&o);
        for (step, word) in [("near", "Near"), ("value", "By value"), ("top", "Top"), ("base", "Base")] {
            o.step(step);
            assert_eq!(now(&o), (Some(word), true));
            assert_ne!(body(&o), before, "{word} searches for something else");
        }
        o.step("base");
        assert_eq!(now(&o).0, Some("Top"), "a second click on Base puts back what was");
        o.step("any");
        assert_eq!((now(&o), body(&o)), ((Some("Any"), false), before));
    }
    #[gpui::test]
    fn the_roll_buttons_work_poe1(cx: &mut TestAppContext) { the_roll_buttons_work(Game::Poe1, "rare-ring", cx) }
    #[gpui::test]
    fn the_roll_buttons_work_poe2(cx: &mut TestAppContext) { the_roll_buttons_work(Game::Poe2, "RareRingResLife", cx) }

    /// By value is for rares with a list of wanted mods: not for a jewel or a unique in PoE 2.
    #[gpui::test]
    fn by_value_needs_a_list_in_poe2(cx: &mut TestAppContext) {
        for name in ["RareRubyJewel", "UniqueItem"] {
            let o = open(Game::Poe2, &item(Game::Poe2, name), empty(), |p, _| p, cx);
            assert!(!o.panel.read_with(o.cx, |p, _| p.roll_words()).contains(&"By value"), "{name}");
        }
    }

    /// "+ 1 empty" adds a line whose number can go to 2, for each side.
    fn open_sides_count(game: Game, text: &str, names: [&str; 2], cx: &mut TestAppContext) {
        let o = open(game, text, empty(), |p, _| p, cx);
        for (side, name) in [1., 2.].into_iter().zip(names) {
            let id = o.panel.read_with(o.cx, |p, _| woke_price::actions::rows(p.stats()).find(|r| woke_price::look::order::is_empty_row(r) && r.option == Some(side)).unwrap().id);
            let line = |o: &Open| o.panel.read_with(o.cx, |p, _| (woke_price::look::text::row_text(p.row(id).unwrap()), p.body().unwrap().to_string()));
            let listed = |o: &Open| o.panel.read_with(o.cx, |p, _| p.layout.lines.iter().any(|l| matches!(l, woke_price::look::order::Line::Row { at, .. } if p.stats()[*at].head().id == id)));
            assert!(!listed(&o));
            o.panel.update(o.cx, |p, cx| p.edit(cx, |p| p.tick(id)));
            o.cx.run_until_parked();
            let one = line(&o);
            assert!(listed(&o) && one.0 == format!("1 {name}"), "{}", one.0);
            o.panel.update(o.cx, |p, cx| p.set_number(crate::NumberBox::Row(id, crate::numbers::End2::Min), Some(2.), cx));
            o.cx.run_until_parked();
            let two = line(&o);
            assert_eq!(two.0, format!("2 {name}es"));
            assert_ne!(two.1, one.1, "the search asks for two");
            assert!(two.1.contains("\"min\":2") || two.1.contains("\"min\":2.0"), "{}", two.1);
        }
    }
    /// A hidden line ticked while they are shown stays when they are folded again, and goes once unticked.
    fn a_ticked_line_stays(game: Game, name: &str, cx: &mut TestAppContext) {
        use woke_price::look::order::Line;
        let mut o = open(game, &item(game, name), empty(), |p, _| p, cx);
        let row = |o: &Open, id| o.panel.read_with(o.cx, |p, _| p.layout.lines.iter().find_map(|l| match l { Line::Row { at, faded } if p.stats()[*at].head().id == id => Some(*faded), _ => None }));
        let hidden = |o: &Open| o.panel.read_with(o.cx, |p, _| p.layout.hidden);
        o.step("hidden");
        let id = o.panel.read_with(o.cx, |p, _| p.layout.lines.iter().find_map(|l| match l { Line::Row { at, faded: true } => Some(p.stats()[*at].head().id), _ => None }).unwrap());
        let before = hidden(&o);
        o.panel.update(o.cx, |p, cx| p.edit(cx, |p| p.tick(id)));
        assert_eq!((row(&o, id), hidden(&o)), (Some(false), before - 1), "{game:?}: like any other, and no longer one of the hidden");
        o.step("hidden");
        assert_eq!(row(&o, id), Some(false), "{game:?}: it is searched, so it stays in sight");
        o.panel.update(o.cx, |p, cx| p.edit(cx, |p| p.tick(id)));
        assert_eq!((row(&o, id), hidden(&o)), (None, before), "{game:?}");
    }
    #[gpui::test]
    fn a_ticked_line_stays_poe1(cx: &mut TestAppContext) { a_ticked_line_stays(Game::Poe1, "rare-body-armour-tiers", cx) }
    #[gpui::test]
    fn a_ticked_line_stays_poe2(cx: &mut TestAppContext) { a_ticked_line_stays(Game::Poe2, "RareRingResLife", cx) }

    /// "3/3" on a full side searches for copies with an empty one, and typing "empty" finds both.
    fn a_full_side_can_be_asked_for(game: Game, text: &str, cx: &mut TestAppContext) {
        use gpui::Modifiers;
        let o = open(game, text, empty(), |p, _| p, cx);
        o.cx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(1400.)));
        let lines = |o: &Open| o.panel.read_with(o.cx, |p, _| p.layout.lines.iter().filter_map(|l| match l { woke_price::look::order::Line::Row { at, .. } => Some(woke_price::look::text::row_text(p.stats()[*at].head())), _ => None }).collect::<Vec<_>>());
        let body = |o: &Open| o.panel.read_with(o.cx, |p, _| p.body().unwrap().to_string());
        let before = lines(&o);
        for (id, side, stat) in [("full-prefix", "Prefix", "number_of_empty_prefix_mods"), ("full-suffix", "Suffix", "number_of_empty_suffix_mods")] {
            o.cx.run_until_parked();
            let at = o.cx.debug_bounds(id).unwrap_or_else(|| panic!("{game:?}: {id} can't be clicked")).center();
            o.cx.simulate_click(at, Modifiers::none());
            let line = if game == Game::Poe2 { format!("1 Empty {side}") } else { format!("1 Empty or Crafted {side}") };
            let now = lines(&o);
            assert!(now.len() == before.len() + 1 && now.contains(&line), "{game:?}: {now:?}");
            assert!(body(&o).contains(stat), "{game:?}: {}", body(&o));
            let row = o.panel.read_with(o.cx, |p, _| woke_price::actions::rows(p.stats()).find(|r| woke_price::look::order::is_empty_row(r) && !r.disabled).cloned().unwrap());
            assert_eq!(row.roll.as_ref().map(|r| (r.value, r.min)), Some((0., Some(1.))), "{game:?}: yours has none, one is asked for");
            let at = o.cx.debug_bounds(id).unwrap().center();
            o.cx.simulate_click(at, Modifiers::none());
            assert_eq!(lines(&o), before, "{game:?}: a second click takes it off");
        }
        // Off, it is asked for as little as before it was ever there.
        assert!(!body(&o).contains("number_of_empty") || body(&o).contains("\"disabled\":true"), "{game:?}: {}", body(&o));
        o.panel.update_in(o.cx, |p, w, cx| p.type_added("empty", false, w, cx));
        o.cx.run_until_parked();
        let found = o.panel.read_with(o.cx, |p, _| p.found_mods());
        for side in ["Prefix", "Suffix"] { assert!(found.contains(&format!("# Empty {side} Modifiers")), "{game:?}: {found:?}") }
        o.panel.update_in(o.cx, |p, w, cx| p.type_added("empty prefix", true, w, cx));
        o.cx.run_until_parked();
        let added = o.panel.read_with(o.cx, |p, _| p.preset().filters.added_mods.clone());
        assert_eq!(added.iter().map(|m| (m.stat_ref.as_str(), m.min)).collect::<Vec<_>>(), [("# Empty Prefix Modifiers", Some(1.))], "{game:?}");
    }
    fn full(class: &str, base: &str) -> String {
        let mods = [("Prefix", "Hale", "+15(10-19) to maximum Life"), ("Prefix", "Beryl", "+22(20-24) to maximum Mana"), ("Prefix", "Glinting", "Adds 1 to 3 Physical Damage to Attacks"),
            ("Suffix", "of the Newt", "+8(6-10)% to Fire Resistance"), ("Suffix", "of the Inuit", "+8(6-10)% to Cold Resistance"), ("Suffix", "of the Cloud", "+8(6-10)% to Lightning Resistance")];
        let mods: Vec<_> = mods.iter().map(|(side, name, line)| format!("{{ {side} Modifier \"{name}\" (Tier: 8) }}\r\n{line}")).collect();
        format!("Item Class: {class}\r\nRarity: Rare\r\nDoom Loop\r\n{base}\r\n--------\r\nItem Level: 80\r\n--------\r\n{}", mods.join("\r\n"))
    }
    #[gpui::test]
    fn a_full_side_can_be_asked_for_poe1(cx: &mut TestAppContext) { a_full_side_can_be_asked_for(Game::Poe1, &full("Rings", "Ruby Ring"), cx) }
    #[gpui::test]
    fn a_full_side_can_be_asked_for_poe2(cx: &mut TestAppContext) { a_full_side_can_be_asked_for(Game::Poe2, &full("Rings", "Ruby Ring"), cx) }

    /// The app feels the mouse where a mod's menu reaches, and not once it has shut.
    fn a_mods_menu_is_felt(game: Game, cx: &mut TestAppContext) {
        use gpui::{Modifiers, MouseButton};
        let mut o = open(game, &full("Rings", "Ruby Ring"), empty(), |p, _| p, cx);
        o.cx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(1600.)));
        o.panel.update_in(o.cx, |p, w, cx| p.type_added("to dexterity", true, w, cx));
        o.cx.run_until_parked();
        let felt = |o: &Open| o.panel.read_with(o.cx, |p, _| p.frame.menu.get());
        assert_eq!(felt(&o), None);
        let at = o.cx.debug_bounds("added-0").unwrap().center();
        o.cx.simulate_event(gpui::MouseDownEvent { button: MouseButton::Right, position: at, modifiers: Modifiers::none(), click_count: 1, first_mouse: false });
        o.cx.run_until_parked();
        let menu = felt(&o).unwrap_or_else(|| panic!("{game:?}: not felt"));
        assert!(menu.size.width > gpui::px(100.) && menu.size.height > gpui::px(40.) && menu.contains(&(at + gpui::point(gpui::px(20.), gpui::px(20.)))), "{game:?}: {menu:?} from {at:?}");
        o.panel.update(o.cx, |p, cx| { p.shut_menu(); cx.notify() });
        o.cx.run_until_parked();
        assert_eq!(felt(&o), None, "{game:?}");
    }
    #[gpui::test]
    fn a_mods_menu_is_felt_poe1(cx: &mut TestAppContext) { a_mods_menu_is_felt(Game::Poe1, cx) }
    #[gpui::test]
    fn a_mods_menu_is_felt_poe2(cx: &mut TestAppContext) { a_mods_menu_is_felt(Game::Poe2, cx) }

    /// A right-click on an added mod: every line of its menu, inside a group and out.
    fn an_added_mod_has_a_menu(game: Game, cx: &mut TestAppContext) {
        use gpui::{Modifiers, MouseButton};
        use woke_price::actions::MenuItem;
        use woke_price::AddedGroupType::*;
        let mut o = open(game, &full("Rings", "Ruby Ring"), empty(), |p, _| p, cx);
        o.cx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(1600.)));
        for text in ["to dexterity", "to strength"] { o.panel.update_in(o.cx, |p, w, cx| p.type_added(text, true, w, cx)); o.cx.run_until_parked(); }
        o.panel.update(o.cx, |p, cx| { p.preset_mut().filters.added_mods[0].min = Some(30.); p.changed(cx) });
        // By the mouse and the keyboard: the line is found by its words.
        let pick = |o: &mut Open, at: usize, word: &str| {
            o.cx.run_until_parked();
            let place = o.cx.debug_bounds(format!("added-{at}").leak()).unwrap().center();
            o.cx.simulate_event(gpui::MouseDownEvent { button: MouseButton::Right, position: place, modifiers: Modifiers::none(), click_count: 1, first_mouse: false });
            o.cx.run_until_parked();
            let lines = o.panel.read_with(o.cx, |p, _| { assert!(p.menu.is_some(), "{game:?}: no menu on added mod {at}"); p.menu.as_ref().unwrap().items().to_vec() });
            let entries: Vec<_> = lines.iter().filter_map(|l| match l { MenuItem::Entry(e) => Some(e.label.to_string()), _ => None }).collect();
            let n = entries.iter().position(|l| l.starts_with(word)).unwrap_or_else(|| panic!("{game:?}: no {word} in {entries:?}"));
            for _ in 0..=n { o.cx.simulate_keystrokes("down") }
            o.cx.simulate_keystrokes("enter");
            o.cx.run_until_parked();
            assert!(o.panel.read_with(o.cx, |p, _| p.menu.is_none()), "{game:?}: it shuts");
        };
        let now = |o: &Open| o.panel.read_with(o.cx, |p, _| {
            let f = &p.preset().filters;
            let groups = woke_price::add::groups_of(f);
            f.added_mods.iter().map(|m| { let g = woke_price::add::home(m, &groups); (groups.iter().find(|x| x.id == g).unwrap().kind, m.min, m.disabled) }).collect::<Vec<_>>()
        });
        let groups = |o: &Open| o.panel.read_with(o.cx, |p, _| woke_price::add::groups_of(&p.preset().filters).len());
        let body = |o: &Open| o.panel.read_with(o.cx, |p, _| p.body().unwrap().to_string());
        assert_eq!(now(&o), [(And, Some(30.), false), (And, None, false)], "{game:?}");
        pick(&mut o, 0, "Leave it out");
        assert_eq!(now(&o)[0], (Not, None, false), "{game:?}: items without it, whatever its roll");
        assert!(body(&o).contains("\"type\":\"not\""), "{game:?}: {}", body(&o));
        pick(&mut o, 0, "Leave it out");
        assert_eq!((now(&o)[0], groups(&o)), ((And, Some(30.), false), 1), "{game:?}: back with its number, the Not gone");
        // A group of its own, of any kind, and back into the first.
        pick(&mut o, 0, "New group");
        for kind in [And, If, Count, Weight, Weight2, Not] {
            o.panel.update(o.cx, |p, cx| { let id = p.preset().filters.added_groups[1].id; woke_price::add::set_type(&mut p.preset_mut().filters, id, kind); p.changed(cx) });
            assert_eq!((now(&o)[0].0, groups(&o)), (kind, 2), "{game:?}");
            pick(&mut o, 1, "Search only this");
            assert_eq!(now(&o).iter().map(|m| m.2).collect::<Vec<_>>(), [true, false], "{game:?}, {kind:?}: only the other");
            assert!(o.panel.read_with(o.cx, |p, _| p.stats().iter().all(|s| s.head().disabled)), "{game:?}: nor the item's own");
            pick(&mut o, 0, "Search only this");
            assert_eq!(now(&o).iter().map(|m| m.2).collect::<Vec<_>>(), [false, true], "{game:?}, {kind:?}");
        }
        pick(&mut o, 0, "And: ");
        assert_eq!((now(&o)[0].0, groups(&o)), (And, 1), "{game:?}");
        pick(&mut o, 0, "Remove");
        assert_eq!(now(&o).len(), 1, "{game:?}");
        // Clicks on its words, as on the item's own.
        let words = |o: &mut Open| { o.cx.run_until_parked(); o.cx.debug_bounds("added-0").unwrap().center() };
        let at = words(&mut o);
        let was = now(&o)[0].2;
        o.cx.simulate_click(at, Modifiers::none());
        assert_eq!(now(&o)[0].2, !was, "{game:?}: a click ticks");
        o.cx.simulate_click(at, Modifiers::alt());
        assert_eq!(now(&o)[0].0, Not, "{game:?}: Alt + click leaves it out");
    }
    #[gpui::test]
    fn an_added_mod_has_a_menu_poe1(cx: &mut TestAppContext) { an_added_mod_has_a_menu(Game::Poe1, cx) }
    #[gpui::test]
    fn an_added_mod_has_a_menu_poe2(cx: &mut TestAppContext) { an_added_mod_has_a_menu(Game::Poe2, cx) }

    #[gpui::test]
    fn open_sides_count_poe1(cx: &mut TestAppContext) { open_sides_count(Game::Poe1, &item(Game::Poe1, "rare-eldritch"), ["Empty or Crafted Prefix", "Empty or Crafted Suffix"], cx) }
    #[gpui::test]
    fn open_sides_count_poe2(cx: &mut TestAppContext) {
        let two = "Item Class: Rings\r\nRarity: Rare\r\nDoom Loop\r\nRuby Ring\r\n--------\r\nItem Level: 80\r\n--------\r\n{ Prefix Modifier \"Hale\" (Tier: 9) }\r\n+15(10-19) to maximum Life\r\n{ Suffix Modifier \"of the Newt\" (Tier: 8) }\r\n+8(6-10)% to Fire Resistance";
        open_sides_count(Game::Poe2, two, ["Empty Prefix", "Empty Suffix"], cx)
    }

    fn a_rolled_unique_swaps(game: Game, name: &str, cx: &mut TestAppContext) {
        let searches = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let n = searches.clone();
        let site: Trade = Arc::new(move |_| { n.fetch_add(1, std::sync::atomic::Ordering::Relaxed); json(200, json!({ "id": "Q", "total": 0, "result": [] })) });
        let mut o = open_made(game, |data| {
            let info = data.items_by_ref(Namespace::Unique, name).and_then(|l| l.first().cloned()).unwrap();
            crate::by_name::made(data, &info).unwrap()
        }, site, |p, _| p.with_web(crate::Web { signs_in: true, ..Default::default() }), cx);
        let chip = |o: &mut Open, off: bool| o.panel.update(o.cx, |p, cx| {
            p.preset_mut().filters.unidentified.as_mut().unwrap().disabled = off;
            p.changed(cx);
            p.unid_clicked(cx);
        });
        assert!(o.panel.read_with(o.cx, |p, _| p.item().is_unidentified));
        o.panel.update(o.cx, |p, _| p.preset_mut().filters.trade.currency = Some("chaos".into()));
        chip(&mut o, true);
        o.until("the copy with its mods", |p, _| p.item().unid_unticked);
        o.panel.read_with(o.cx, |p, _| {
            assert!(!p.item().is_unidentified && !p.stats().is_empty());
            assert!(p.preset().filters.unidentified.unwrap().disabled, "the chip stays, off");
            assert!(p.web.signs_in && p.market.is_some());
            assert_eq!(p.currency().as_deref(), Some("chaos"), "the currency picked stays");
        });
        chip(&mut o, false);
        o.until("as it drops", |p, _| p.item().is_unidentified);
        // Clicked off and on again before the mods were read: nothing changes.
        chip(&mut o, true);
        chip(&mut o, false);
        o.cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(50));
        o.cx.run_until_parked();
        assert!(o.panel.read_with(o.cx, |p, _| p.item().is_unidentified));
        assert_eq!(searches.load(std::sync::atomic::Ordering::Relaxed), 0, "no search is spent");
    }
    #[gpui::test]
    fn a_rolled_unique_swaps_poe1(cx: &mut TestAppContext) { a_rolled_unique_swaps(Game::Poe1, "Impresence", cx) }
    #[gpui::test]
    fn a_rolled_unique_swaps_poe2(cx: &mut TestAppContext) { a_rolled_unique_swaps(Game::Poe2, "Mageblood", cx) }

    /// Every rolled unique's identified copy: its mods, rows and search, against today's app
    /// (goldens/price/rolled-golden.ts).
    #[test]
    fn rolled_copies_as_today() {
        use std::io::Read;
        crate::item_tip::set_data_root(public());
        for (game, name) in [(Game::Poe1, "poe1"), (Game::Poe2, "poe2")] {
            let data = GameData::load(&public(), game).unwrap();
            let tables = Tables::load(&public().join("data"), game).unwrap();
            let mut text = String::new();
            let file = public().join(format!("../../spike/native/goldens/price/rolled-{name}.ndjson.gz"));
            flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap()).read_to_string(&mut text).unwrap();
            let (mut n, mut wrong) = (0, vec![]);
            for g in text.lines().map(|l| serde_json::from_str::<Value>(l).unwrap()) {
                let list = data.items_by_ref(Namespace::Unique, g["name"].as_str().unwrap()).unwrap();
                let info = list.iter().find(|i| i.unique.as_ref().is_some_and(|u| g["base"] == u.base)).unwrap();
                let item = crate::by_name::rolled(&data, info, true);
                assert!(item.unid_unticked);
                let mods: Vec<Value> = item.new_mods.iter().flat_map(|m| &m.stats).map(|s| json!([s.stat.ref_, s.roll.as_ref().map(|r| r.value)])).collect();
                let made = create_presets(&data, &tables, &item, &Options::new("Mirage")).unwrap();
                let p = made.presets.iter().find(|p| p.id == made.active).unwrap();
                let rows: Vec<Value> = p.stats.iter().map(|s| json!([s.head().stat_ref, s.head().disabled])).collect();
                // The order of the names in a body, and 1 or 1.0, don't matter.
                fn plain(v: &Value) -> Value {
                    match v {
                        Value::Number(n) => json!(n.as_f64()),
                        Value::Array(a) => a.iter().map(plain).collect(),
                        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), plain(v))).collect()),
                        v => v.clone(),
                    }
                }
                for (what, mine) in [("mods", json!(mods)), ("rows", json!(rows)), ("search", woke_price::trade::search_body(&data, &p.filters, &p.stats).unwrap())] {
                    if plain(&mine) != plain(&g[what]) { wrong.push(format!("{} {what}\n  mine  {mine}\n  today {}", g["name"], g[what])) }
                }
                n += 1;
            }
            assert!(n > 15, "{n}");
            assert!(wrong.is_empty(), "{name}: {} of {n}\n{}", wrong.len(), wrong.join("\n"));
        }
    }

    /// "Search only this" on a number that can't roll: its row shows, with this item's number to search by.
    fn a_number_picked_in_the_menu_has_a_least(game: Game, name: &str, cx: &mut TestAppContext) {
        let o = open(game, &item(game, name), empty(), |p, _| p, cx);
        let id = o.panel.read_with(o.cx, |p, _| p.stats().iter().map(|s| s.head()).find(|f| woke_price::look::tiles::is_header_row(f) && f.hidden.is_some() && f.disabled && f.roll.as_ref().is_some_and(|r| r.min.is_none())).map(|f| f.id)).expect("a tile without a number to search by");
        o.panel.update(o.cx, |p, cx| p.pick(super::super::menu::Of::Row(id), woke_price::actions::Action::SearchOnly, cx));
        o.panel.read_with(o.cx, |p, _| {
            let f = p.stats().iter().map(|s| s.head()).find(|f| f.id == id).unwrap();
            assert!(!f.disabled && f.hidden.is_none() && f.roll.as_ref().unwrap().min.is_some());
            assert_eq!(p.stats().iter().filter(|s| !s.head().disabled).count(), 1);
        });
    }
    #[gpui::test]
    fn a_number_picked_in_the_menu_has_a_least_poe1(cx: &mut TestAppContext) { a_number_picked_in_the_menu_has_a_least(Game::Poe1, "unique-bubonic-trail", cx) }
    #[gpui::test]
    fn a_number_picked_in_the_menu_has_a_least_poe2(cx: &mut TestAppContext) { a_number_picked_in_the_menu_has_a_least(Game::Poe2, "SvalinnTowerShield", cx) }

    /// The step of your loot filter beside a unique: also where the item has no list of its own.
    #[gpui::test]
    fn the_filter_step_draws(cx: &mut TestAppContext) {
        use crate::related::{FilterTier, Folds, Side};
        for name in ["unique-carcass-jack-6l", "rare-ring"] {
            let o = open(Game::Poe1, &item(Game::Poe1, name), empty(), |p, _| p, cx);
            let about = o.panel.read_with(o.cx, |p, _| crate::ninja::About { item: p.item().clone(), data: p.data.clone(), market: p.market.clone().unwrap(), league: p.title.clone(), unit: p.kit.unit(), league_start: None, chances: None, own: Default::default() });
            let kept = std::env::temp_dir().join(format!("woke-side-{}", std::process::id()));
            std::fs::create_dir_all(&kept).unwrap();
            let words: Rc<RefCell<Vec<(String, bool)>>> = Default::default();
            for open in [false, true] {
                std::fs::write(kept.join("side-folds.json"), json!({ "tier": open }).to_string()).unwrap();
                let (folds, about, w) = (Arc::new(Folds::open(&kept)), about.clone(), words.clone());
                w.borrow_mut().clear();
                let draw = Rc::new(move |t: gpui::SharedString, _: f32, whole: bool| { w.borrow_mut().push((t.to_string(), whole)); gpui::IntoElement::into_any_element(gpui::Empty) });
                let tier = FilterTier { short: "Decent".into(), place: "Loot \u{203a} Uniques, Decent".into(), hidden: false, safety: false, goes: true, draw };
                let (side, cx) = o.cx.add_window_view(|_, cx| Side::new(about, folds, false, cx));
                let end = Instant::now() + Duration::from_secs(20);
                while side.read_with(cx, |s, _| s.dump() == "not loaded") && Instant::now() < end { std::thread::sleep(Duration::from_millis(3)); cx.run_until_parked(); }
                side.update(cx, |s, cx| s.set_filter_tier(Some(tier), cx));
                cx.run_until_parked();
                assert!(!side.read_with(cx, |s, _| s.is_empty()));
                let said = words.borrow();
                assert!(said.contains(&("Decent".into(), false)), "{said:?}");
                assert_eq!(said.iter().any(|w| w.1), open, "its label on the ground only when open");
            }
        }
    }

    /// A copy without the lines that head each mod says so; one with them, or an item with no mods, doesn't.
    #[gpui::test]
    fn a_copy_without_its_mods_says_so(cx: &mut TestAppContext) {
        for (game, name, says) in [
            (Game::Poe1, "unique-headhunter", true), (Game::Poe1, "map-rare-t16-330", true),
            (Game::Poe1, "rare-ring", false), (Game::Poe1, "rare-unid-gloves", false), (Game::Poe1, "normal-glorious-plate", false),
            (Game::Poe2, "SvalinnTowerShield", true), (Game::Poe2, "RareGoldenTarge", true),
            (Game::Poe2, "NormalItem", false), (Game::Poe2, "RequiresOneAttribute", false),
        ] {
            let o = open(game, &item(game, name), empty(), |p, _| p, cx);
            assert_eq!(o.panel.read_with(o.cx, |p, _| p.mods_lost_note().is_some()), says, "{name}");
        }
    }

    /// A group's box, its arrow and the boxes of the rows in it each do their own thing.
    #[gpui::test]
    fn the_rows_of_a_group_can_be_ticked(cx: &mut TestAppContext) {
        use crate::group::gems;
        use woke_price::actions::Keys;
        use woke_price::{FilterGroup, FilterOrGroup};
        const WARRANT: &str = "Item Class: Mercenary Warrants\nRarity: Normal\nMercenary Warrant\n--------\nMercenary Level: 84\nBuild: Bastion\n--------\nShield Crush\nGreater Pulverise\nGreater Fortify\nBrutality\nFaster Attacks\nGreater Leech\n--------\nDetermination\n--------\nDash";
        fn first(p: &Panel) -> &FilterGroup { p.stats().iter().find_map(|s| match s { FilterOrGroup::Group(g) => Some(g), _ => None }).unwrap() }
        for text in [WARRANT.to_owned(), item(Game::Poe1, "unique-brutal-restraint-330")] {
            let mercenary = text == WARRANT;
            let o = open(Game::Poe1, &text, empty(), |p, _| p, cx);
            let (head, row, was) = o.panel.read_with(o.cx, |p, _| { let g = first(p); let r = g.stats.last().unwrap(); (g.meta.id, r.id, r.disabled) });
            o.panel.update(o.cx, |p, cx| p.click(row, Keys::default(), cx));
            assert_eq!(o.panel.read_with(o.cx, |p, _| first(p).stats.last().unwrap().disabled), !was, "a row inside a group");
            let open = o.panel.read_with(o.cx, |p, _| first(p).expanded);
            o.panel.update(o.cx, |p, cx| p.edit(cx, |a| a.tick(head)));
            assert_eq!(o.panel.read_with(o.cx, |p, _| first(p).expanded), open, "the box alone doesn't open it");
            if !mercenary { continue }
            o.panel.update(o.cx, |p, cx| p.edit(cx, |a| a.fold_group(head)));
            o.cx.run_until_parked();
            o.panel.read_with(o.cx, |p, _| {
                let g = first(p);
                assert!(g.expanded && !g.meta.disabled);
                let (all, six) = gems(g);
                assert!(six && all.len() == 6);
                // The last row leaves a support gem out, which asks for the 6-link.
                assert!(g.stats.last().unwrap().not && all[0].asked && all[1..].iter().all(|a| !a.asked));
            });
        }
    }

    /// A skill row's gem has the whole gem tooltip, in both games.
    #[gpui::test]
    fn a_gem_named_in_a_row_has_its_tooltip(cx: &mut TestAppContext) {
        use crate::item_tip::named::{gem_by_name, read};
        let warrant = "Item Class: Mercenary Warrants\nRarity: Normal\nMercenary Warrant\n--------\nMercenary Level: 84\nBuild: Bastion\n--------\nShield Crush\nGreater Pulverise\nGreater Fortify\nBrutality\nFaster Attacks\n--------\nDetermination\n--------\nDash";
        for (game, text, gems) in [(Game::Poe1, warrant.to_owned(), vec!["Shield Crush", "Determination", "Dash"]), (Game::Poe2, item(Game::Poe2, "SvalinnTowerShield"), vec!["Cast on Block"])] {
            let o = open(game, &text, empty(), |p, _| p, cx);
            read(game == Game::Poe2);
            let (named, shop) = o.panel.read_with(o.cx, |p, _| (p.stats().iter().filter_map(|s| s.head().mercenary.as_ref().filter(|m| m.icon.is_some()).map(|_| s.head().text.clone()).or(s.head().item_tip.clone())).collect::<Vec<_>>(), p.shop()));
            assert_eq!(named, gems);
            for gem in gems {
                o.cx.update(|w, cx| assert!(gem_by_name(gem, game == Game::Poe2, None, shop.as_ref(), (0., None), w, cx).is_some(), "{gem}"));
            }
        }
    }
}

/// The listings' columns with bigger text.
mod bigger_text {
    use super::*;
    use serde_json::{Value, json};

    /// Each price twice, one of them in the other coin; `bait` puts a far cheaper one under them.
    fn site(poe2: bool, bait: bool) -> Trade {
        Arc::new(move |req| {
            let prices: &[(f64, &str)] = if bait { &[(1., if poe2 { "exalted" } else { "chaos" }), (355.5, "chaos"), (2., "divine"), (3., "divine")] } else { &[(310., "chaos"), (2., "divine"), (3., "divine")] };
            let Some(ids) = req.path.split("/fetch/").nth(1) else {
                return super::json(200, json!({ "id": "Q", "total": prices.len() * 2, "result": (0..prices.len() * 2).map(|i| format!("r{i}")).collect::<Vec<_>>() }));
            };
            let found: Vec<Value> = ids.split('?').next().unwrap().split(',').map(|id| {
                let n: usize = id[1..].parse().unwrap();
                let (amount, currency) = prices[n / 2];
                json!({ "id": id, "item": { "ilvl": 84, "frameType": 2, "name": "", "typeLine": "Ring", "properties": [], "explicitMods": [] },
                    "listing": { "indexed": "2026-12-20T00:00:00Z", "price": { "amount": amount, "currency": currency }, "account": { "name": format!("s{n}"), "lastCharacterName": "c", "online": {} } } })
            }).collect();
            super::json(200, json!({ "result": found }))
        })
    }
    fn fits(game: Game, text: f32, bait: bool, cx: &mut TestAppContext) -> (usize, bool, bool) {
        gpui::set_text_scale(text / 100.);
        let mut o = open(game, &item(game, if game == Game::Poe2 { "RareRingResLife" } else { "rare-ring" }), site(game == Game::Poe2, bait), |p, _| p, cx);
        o.step("search");
        o.until("listings", |p, _| p.table_fits().is_some());
        let fits = o.panel.read_with(o.cx, |p, _| p.table_fits().unwrap());
        gpui::set_text_scale(1.);
        fits
    }
    fn one_mod_and_yours_stay(game: Game, cx: &mut TestAppContext) {
        for text in [100., 120., 140.] {
            let (stats, coin, fit) = fits(game, text, false, cx);
            assert!(stats > 0 && coin && fit, "{text} %: {stats} columns, your coin {coin}, fits {fit}");
        }
        for text in [100., 120., 140., 150.] { assert!(fits(game, text, true, cx).2, "{text} %: the time is cut off") }
    }
    /// Corrupted copies, one twice and one of them too cheap to be true, with two rune sockets in PoE 2.
    fn corrupted(poe2: bool) -> Trade {
        let plain = site(poe2, true);
        Arc::new(move |req| {
            let mut answer = plain(req)?;
            let mut body: Value = serde_json::from_slice(&answer.body).unwrap();
            for (i, x) in body["result"].as_array_mut().unwrap().iter_mut().enumerate().filter(|(_, x)| x.is_object()) {
                x["item"]["corrupted"] = json!(true);
                x["item"]["doubleCorrupted"] = json!(i == 0);
                if poe2 { x["item"]["sockets"] = json!([{ "group": 0, "type": "rune" }, { "group": 1, "type": "rune" }]) }
            }
            answer.body = body.to_string().into_bytes();
            Ok(answer)
        })
    }
    #[gpui::test]
    fn the_time_stays_beside_corrupted_copies(cx: &mut TestAppContext) {
        for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareRingResLife"), (Game::Poe1, "rare-body-armour-tiers"), (Game::Poe2, "HighDamageRareItem")] {
            for text in [100., 115., 125., 150.] {
                gpui::set_text_scale(text / 100.);
                let mut o = open(game, &item(game, name), corrupted(game == Game::Poe2), |p, _| p, cx);
                o.step("search");
                o.until("listings", |p, _| p.table_fits().is_some());
                assert!(o.panel.read_with(o.cx, |p, _| p.table_fits().unwrap().2), "{name} at {text} %: the time is cut off");
            }
        }
        gpui::set_text_scale(1.);
    }
    /// A line nobody picked wraps only once it has the whole row.
    #[gpui::test]
    fn a_line_uses_its_whole_row(cx: &mut TestAppContext) {
        let mut wrapped = [0; 2];
        for (game, name) in [(Game::Poe1, "rare-body-armour-tiers"), (Game::Poe1, "unique-belt-catalysed"), (Game::Poe1, "rare-eldritch"), (Game::Poe2, "RareTimeLostSapphire"), (Game::Poe2, "HighDamageRareItem")] {
            for text in [100., 115., 125., 150.] {
                gpui::set_text_scale(text / 100.);
                let o = open(game, &item(game, name), empty(), move |mut p, _| {
                    // Its long mods come ticked.
                    if name == "RareTimeLostSapphire" {
                        for s in &mut p.preset_mut().stats { if let woke_price::FilterOrGroup::Row(r) = s { r.disabled = true } }
                    }
                    p
                }, cx);
                // Tall enough for every line: one cut off at the bottom would pass for the height of a line.
                o.cx.simulate_resize(gpui::size(gpui::px(crate::WIDTH), gpui::px(1600.)));
                o.cx.run_until_parked();
                woke_ui::places::on();
                woke_ui::places::taken();
                o.cx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) });
                let all = woke_ui::places::taken()[0].clone();
                let words: Vec<_> = all.iter().filter_map(|p| Some((p.0.strip_prefix("words-")?, p.1))).collect();
                assert!(!words.is_empty(), "{name}: no lines in {all:?}");
                let one = words.iter().map(|w| w.1[3]).min().unwrap();
                for (id, [_, _, w, h]) in words {
                    let row = all.iter().find(|p| p.0 == format!("row-{id}")).unwrap().1;
                    if h * 2 < one * 3 { continue }
                    wrapped[(game == Game::Poe2) as usize] += 1;
                    let tier = all.iter().find(|p| p.0 == format!("tier-{id}")).map_or(0, |p| p.1[2]);
                    assert!(w + tier >= row[2] * 9 / 10, "{name} at {text} %: line {id} wraps at {w} with a tier of {tier} in a row of {}", row[2]);
                }
            }
        }
        gpui::set_text_scale(1.);
        assert!(wrapped.iter().all(|n| *n > 0), "nothing long enough to wrap: {wrapped:?}");
    }
    #[gpui::test]
    fn one_mod_and_yours_stay_poe1(cx: &mut TestAppContext) { one_mod_and_yours_stay(Game::Poe1, cx) }
    #[gpui::test]
    fn one_mod_and_yours_stay_poe2(cx: &mut TestAppContext) { one_mod_and_yours_stay(Game::Poe2, cx) }
}

/// The trade allowance with the app's own count: the PoE 2 stash sync's share, and its pause.
mod allowance {
    use std::rc::Rc;
    use super::*;
    use crate::frame::Framed;
    use serde_json::{Value, json};
    use std::sync::Mutex;

    #[gpui::test]
    fn the_stash_sync_can_be_paused(cx: &mut TestAppContext) {
        for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareItem")] {
            let paused = Arc::new(Mutex::new(false));
            let p = paused.clone();
            let ask: crate::allowance::Ask = Arc::new(move |op, args| Some(match op {
                "trade-allowance" => json!({ "at": 1000, "search": { "readAt": 1000, "blockedUntil": 9000, "fullest": { "hits": 5, "max": 5, "period": 10 } },
                    "usage": [{ "period": 10, "byTool": { "price-check": { "searches": 3, "fetches": 0 }, "stash-sync": { "searches": 2, "fetches": 0 } }, "byType": [] }] }),
                "poe2-stash-sync-pause" => {
                    if let Some(m) = args["minutes"].as_f64() { *p.lock().unwrap() = m > 0. }
                    json!({ "pausedUntil": if *p.lock().unwrap() { json!(3_601_000) } else { Value::Null } })
                }
                _ => json!({}),
            }));
            let o = open(game, &item(game, name), empty(), |p, _| p, cx);
            let settle = |o: &mut Open| { o.cx.executor().advance_clock(Duration::from_secs(6)); o.cx.run_until_parked() };
            let mut o = o;
            o.panel.update(o.cx, |p, cx| { p.frame().ask_with(ask); cx.notify() });
            settle(&mut o);
            let line = |o: &Open| o.panel.read_with(o.cx, |p, _| p.frame.meter.traffic(p.frame.client.as_ref().unwrap()));
            assert_eq!(line(&o).why().unwrap(), ("5 searches in 10 s (limit 5): 3 price checks, 2 stash sync.".into(), 2));
            // Only PoE 2 has a stash sync.
            assert_eq!(line(&o).sync.is_some(), game == Game::Poe2);
            if game == Game::Poe1 { continue }
            for (minutes, left) in [(60, 3_600_000.), (0, 0.)] {
                o.panel.update(o.cx, |p, cx| crate::allowance::ask_app(p, "poe2-stash-sync-pause", json!({ "minutes": minutes }), cx));
                o.cx.run_until_parked();
                assert_eq!(line(&o).sync.unwrap().paused_for, left);
            }
            assert!(!*paused.lock().unwrap());
        }
    }

    /// A kind left out of the stash sync comes back with Undo.
    #[gpui::test]
    fn exclude_can_be_undone(cx: &mut TestAppContext) {
        let asked: Arc<Mutex<Vec<Value>>> = Default::default();
        let log = asked.clone();
        let ask: crate::allowance::Ask = Arc::new(move |op, args| {
            if op == "poe2-sync-exclusions" && args["category"].is_string() { log.lock().unwrap().push(args.clone()) }
            Some(json!({}))
        });
        let o = open(Game::Poe2, &item(Game::Poe2, "RareItem"), empty(), |p, _| p, cx);
        o.panel.update(o.cx, |p, cx| { p.frame().ask_with(ask); crate::allowance::leave_out(p, "gem", cx) });
        o.cx.run_until_parked();
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.note.clone()).as_deref(), Some("Left out of the stash sync"));
        // As its button and Ctrl + Z do: while the panel, which it changes, is in use.
        o.panel.update(o.cx, |p, cx| p.undo_note(cx));
        o.cx.run_until_parked();
        assert_eq!(*asked.lock().unwrap(), [json!({ "category": "gem", "excluded": true }), json!({ "category": "gem", "excluded": false })]);
    }

    /// An Undo may change the very part whose note it stands in.
    fn an_undo_may_change_its_own_part(game: Game, cx: &mut TestAppContext) {
        let o = open(game, &item(game, if game == Game::Poe2 { "RareItem" } else { "rare-ring" }), empty(), |p, _| p, cx);
        let me = o.panel.downgrade();
        o.panel.update(o.cx, |p, cx| { p.say_with("Changed", Some(Rc::new(move |cx| { let _ = me.update(cx, |p, cx| p.say("Back", cx)); })), cx); p.undo_note(cx) });
        o.cx.run_until_parked();
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.note.clone()).as_deref(), Some("Back"));
        // The lists beside it have a note of their own.
        let about = o.panel.read_with(o.cx, |p, _| crate::ninja::About { item: p.item().clone(), data: p.data.clone(), market: p.market.clone().unwrap(), league: p.title.clone(), unit: p.kit.unit(), league_start: None, chances: None, own: Default::default() });
        let folds = Arc::new(crate::related::Folds::open(&std::env::temp_dir().join(format!("woke-side-undo-{}-{}", std::process::id(), game as u8))));
        let undone = Rc::new(std::cell::Cell::new(false));
        let (side, cx) = o.cx.add_window_view(|_, cx| crate::related::Side::new(about, folds, false, cx));
        let (me, did) = (side.downgrade(), undone.clone());
        side.update(cx, |s, cx| { s.say("Changed".into(), Some(Rc::new(move |cx| did.set(me.update(cx, |_, cx| cx.notify()).is_ok()))), cx); s.undo_said(cx) });
        cx.run_until_parked();
        assert!(undone.get());
    }
    #[gpui::test]
    fn an_undo_may_change_its_own_part_poe1(cx: &mut TestAppContext) { an_undo_may_change_its_own_part(Game::Poe1, cx) }
    #[gpui::test]
    fn an_undo_may_change_its_own_part_poe2(cx: &mut TestAppContext) { an_undo_may_change_its_own_part(Game::Poe2, cx) }

    /// Size steps the window's text size and stops at the ends.
    #[gpui::test]
    fn the_look_menu_says_a_new_size(cx: &mut TestAppContext) {
        assert_eq!([(16., 1.), (32., 1.), (10., -1.), (31.5, 1.)].map(|(at, by)| crate::frame::sized(at, by)), [17., 32., 10., 32.]);
        let mut o = open(Game::Poe1, &item(Game::Poe1, "rare-ring"), empty(), |p, _| p, cx);
        o.step("look");
    }
}

/// What today's price check does that this one did not.
mod as_today {
    use super::*;
    use gpui::{Modifiers, VisualTestContext, px, size};
    use serde_json::json;
    use std::sync::atomic::{AtomicU32, Ordering};

    fn draw(cx: &mut VisualTestContext) { for _ in 0..2 { cx.run_until_parked(); cx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) }) } }

    /// Until one is picked there is only the question: nothing is searched, by itself or when asked.
    fn an_unread_unique_waits_for_the_pick(game: Game, text: &str, cx: &mut TestAppContext) {
        let asked = Arc::new(AtomicU32::new(0));
        let count = asked.clone();
        let mut o = open(game, text, Arc::new(move |r| { count.fetch_add(r.path.contains("/search/") as u32, Ordering::SeqCst); json(200, json!({ "id": "Q", "total": 0, "result": [] })) }), |p, cx| p.with_unid(cx), cx);
        assert!(o.panel.read_with(o.cx, |p, _| p.asks_which()));
        o.panel.update(o.cx, |p, cx| { p.begin_for(true, cx); p.search(false, false, cx); p.search(true, true, cx) });
        o.step("list");
        draw(o.cx);
        assert!(o.panel.read_with(o.cx, |p, _| p.listings.is_none()), "nothing on its way");
        assert!(o.cx.debug_bounds("filters").is_none(), "the bare base's filters");
        o.step("take");
        assert!(!o.panel.read_with(o.cx, |p, _| p.asks_which()));
        o.panel.update(o.cx, |p, cx| p.search(false, false, cx));
        o.until("the pick's search", |p, _| p.listings.is_some());
        draw(o.cx);
        assert!(o.cx.debug_bounds("filters").is_some());
        let end = Instant::now() + Duration::from_secs(20);
        while asked.load(Ordering::SeqCst) == 0 { assert!(Instant::now() < end, "never searched"); std::thread::sleep(Duration::from_millis(3)) }
    }
    #[gpui::test]
    fn an_unread_unique_waits_for_the_pick_poe1(cx: &mut TestAppContext) { an_unread_unique_waits_for_the_pick(Game::Poe1, "Item Class: Rings\r\nRarity: Unique\r\nTwo-Stone Ring\r\n--------\r\nItem Level: 85\r\n--------\r\nUnidentified\r\n", cx) }
    #[gpui::test]
    fn an_unread_unique_waits_for_the_pick_poe2(cx: &mut TestAppContext) { an_unread_unique_waits_for_the_pick(Game::Poe2, &item(Game::Poe2, "UnidentifiedUnique"), cx) }

    const THREE: [&str; 3] = ["a0", "a1", "a2"];
    fn three() -> Trade {
        Arc::new(|req| {
            if req.path.contains("/search/") { return json(200, json!({ "id": "Q", "total": 3, "result": THREE })) }
            let Some(ids) = req.path.split("/fetch/").nth(1) else { return json(200, json!({})) };
            json(200, json!({ "result": ids.split('?').next().unwrap().split(',').map(|id| {
                let online = match id { "a0" => json!({ "league": "Standard" }), "a1" => json!({ "league": "Standard", "status": "afk" }), _ => json!(null) };
                json!({ "id": id, "item": { "name": "", "typeLine": "Vaal Regalia", "baseType": "Vaal Regalia", "ilvl": 84, "identified": true },
                    "listing": { "indexed": "2026-12-24T01:00:00Z", "price": { "type": "~price", "amount": 1, "currency": "divine" }, "account": { "name": format!("Longsellername{id}#1234"), "lastCharacterName": id, "online": online }, "whisper": "@x hi" } })
            }).collect::<Vec<_>>() }))
        })
    }
    /// With no mod ticked the list says so, on as many lines as it takes.
    fn the_warning_wraps(game: Game, name: &str, cx: &mut TestAppContext) {
        let mut o = open(game, &item(game, name), three(), |p, _| p, cx);
        while o.panel.read_with(o.cx, |p, _| p.stats().iter().any(|s| !s.head().disabled)) { o.panel.update(o.cx, |p, cx| p.edit(cx, |a| a.toggle_all())) }
        o.cx.simulate_resize(size(px(crate::WIDTH), px(2400.)));
        o.step("search");
        o.until("the listings", |p, _| p.listings.as_ref().is_some_and(|l| l.lines() == 3));
        draw(o.cx);
        let (row, says) = (o.cx.debug_bounds("listing-0").unwrap(), o.cx.debug_bounds("warning").expect("said under the list"));
        assert!(says.right() <= row.right() && says.size.height > px(30.), "{game:?}: {says:?} in {row:?}");
    }
    #[gpui::test]
    fn the_warning_wraps_poe1(cx: &mut TestAppContext) { the_warning_wraps(Game::Poe1, "rare-ring", cx) }
    #[gpui::test]
    fn the_warning_wraps_poe2(cx: &mut TestAppContext) { the_warning_wraps(Game::Poe2, "RareRingResLife", cx) }

    /// Slowly from the button to the menu, from wherever the mouse came onto it, and shut once it's off both.
    fn the_mouse_gets_to_the_sellers_menu(game: Game, name: &str, cx: &mut TestAppContext) {
        let mut o = open(game, &item(game, name), three(), |p, _| p, cx);
        o.cx.simulate_resize(size(px(crate::WIDTH), px(2400.)));
        o.step("search");
        o.until("the listings", |p, _| p.listings.as_ref().is_some_and(|l| l.lines() == 3));
        draw(o.cx);
        let who = o.cx.debug_bounds("who").unwrap();
        fn to(o: &mut Open, x: gpui::Pixels, y: gpui::Pixels) {
            o.cx.simulate_mouse_move(gpui::point(x, y), None, Modifiers::none());
            draw(o.cx);
            o.cx.executor().advance_clock(Duration::from_millis(400));
            draw(o.cx);
        }
        let is_open = |o: &Open| o.panel.read_with(o.cx, |p, _| p.online_is_bulk()).is_some();
        for (from, click) in [(who.top() + px(1.), false), (who.bottom() - px(1.), false), (who.center().y, true)] {
            to(&mut o, who.center().x, from);
            if click { o.cx.simulate_click(gpui::point(who.center().x, from), Modifiers::none()); draw(o.cx) }
            assert!(is_open(&o), "{game:?}: opens");
            let menu = o.cx.debug_bounds("online-menu").unwrap();
            let mut y = from;
            while y < menu.top() + px(20.) { y += px(1.); to(&mut o, who.center().x, y); assert!(is_open(&o), "{game:?}: gone at {y:?}, button {who:?}, menu {menu:?}") }
            to(&mut o, menu.right() - px(12.), menu.bottom() - px(12.));
            assert!(is_open(&o) && o.panel.read_with(o.cx, |p, _| p.frame.menu.get()).is_some_and(|m| m.contains(&menu.center())));
            to(&mut o, px(2.), px(2390.));
            assert!(!is_open(&o) && o.panel.read_with(o.cx, |p, _| p.frame.menu.get()).is_none(), "{game:?}: off both");
        }
    }
    #[gpui::test]
    fn the_mouse_gets_to_the_sellers_menu_poe1(cx: &mut TestAppContext) { the_mouse_gets_to_the_sellers_menu(Game::Poe1, "rare-ring", cx) }
    #[gpui::test]
    fn the_mouse_gets_to_the_sellers_menu_poe2(cx: &mut TestAppContext) { the_mouse_gets_to_the_sellers_menu(Game::Poe2, "RareRingResLife", cx) }

    /// With every mod a column of its own: a dot only on those away, and a long name to read.
    fn who_sells_on_a_crowded_table(game: Game, name: &str, cx: &mut TestAppContext) {
        let mut o = open(game, &item(game, name), three(), |p, _| p, cx);
        o.panel.update(o.cx, |p, cx| p.edit(cx, |a| a.toggle_all()));
        o.cx.simulate_resize(size(px(crate::WIDTH), px(2400.)));
        o.step("search");
        o.until("the listings", |p, _| p.listings.as_ref().is_some_and(|l| l.lines() == 3));
        draw(o.cx);
        assert_eq!([0, 1, 2].map(|i| o.cx.debug_bounds(["away-0", "away-1", "away-2"][i]).is_some()), [false, true, true]);
        for i in 0..3 {
            let at = o.cx.debug_bounds(["listing-0", "listing-1", "listing-2"][i]).unwrap();
            o.cx.simulate_mouse_move(at.center(), None, Modifiers::none());
            draw(o.cx);
            let seller = o.cx.debug_bounds(["seller-0", "seller-1", "seller-2"][i]).unwrap();
            assert!(seller.size.width >= px(44.), "{game:?}: {:?}", seller.size.width);
            assert!(seller.right() <= at.right(), "{game:?}: cut at the end");
        }
    }
    #[gpui::test]
    fn who_sells_on_a_crowded_table_poe1(cx: &mut TestAppContext) { who_sells_on_a_crowded_table(Game::Poe1, "rare-body-armour-es", cx) }
    #[gpui::test]
    fn who_sells_on_a_crowded_table_poe2(cx: &mut TestAppContext) { who_sells_on_a_crowded_table(Game::Poe2, "HighDamageRareItem", cx) }

    /// Sockets are a number of the gem's own: with them there is something to search.
    #[gpui::test]
    fn a_gem_with_sockets_says_nothing_is_missing(cx: &mut TestAppContext) {
        for (name, says) in [("SkillGemSockets", false), ("Logbook", true)] {
            let o = open(Game::Poe2, &item(Game::Poe2, name), empty(), |p, _| p, cx);
            o.cx.simulate_resize(size(px(crate::WIDTH), px(1600.)));
            draw(o.cx);
            assert_eq!(o.cx.debug_bounds("no-stats").is_some(), says, "{name}");
        }
    }
}

/// Pointing at a listing: its item's tooltip, and whose it is at its time.
mod pointed {
    use super::*;
    use gpui::{Modifiers, VisualTestContext, point, px, size};
    use serde_json::{Value, json};

    /// Eighteen by one seller each, but the fourth, fifth and sixth are one's.
    fn who(i: usize) -> String { format!("{}#1234", if (3..6).contains(&i) { "Trio".into() } else { format!("Seller{i}") }) }
    fn sells(kind: Value) -> Trade {
        Arc::new(move |req| {
            if req.path.contains("/search/") { return json(200, json!({ "id": "Q", "total": 18, "result": (0..18).map(|i| format!("row{i}")).collect::<Vec<_>>() })) }
            let Some(ids) = req.path.split("/fetch/").nth(1) else { return json(200, json!({})) };
            json(200, json!({ "result": ids.split('?').next().unwrap().split(',').map(|id| {
                let i: usize = id[3..].parse().unwrap();
                json!({ "id": id, "item": kind, "listing": { "indexed": "2026-12-24T01:00:00Z", "hideout_token": "pass", "price": { "type": "~price", "amount": i + 1, "currency": "divine" },
                    "account": { "name": who(i), "lastCharacterName": id, "online": { "league": "Standard" } }, "whisper": "@x hi" } })
            }).collect::<Vec<_>>() }))
        })
    }
    fn draw(cx: &mut VisualTestContext) { for _ in 0..2 { cx.run_until_parked(); cx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) }) } }

    fn every_listing_says_what_and_whose(game: Game, name: &str, kind: Value, cx: &mut TestAppContext) {
        let mut o = open(game, &item(game, name), sells(kind), |p, _| p, cx);
        super::super::item_tip::set_data_root(public());
        super::super::related::read_tips(&o.panel.read_with(o.cx, |p, _| p.data.clone()));
        o.cx.simulate_resize(size(px(1500.), px(1600.)));
        o.step("search");
        o.until("the listings", |p, _| p.listings.as_ref().is_some_and(|l| l.lines() >= 10));
        o.panel.update(o.cx, |p, cx| p.open_sellers(cx));
        draw(o.cx);
        let n = o.panel.read_with(o.cx, |p, _| p.listings.as_ref().unwrap().lines());
        let place = |o: &mut Open, what: &str, i: usize| { let id: &'static str = format!("{what}-{i}").leak(); o.cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} isn't drawn")) };
        let mut wrong = vec![];
        // Straight from line to line in one column, down, up, and by jumps; a frame between, or none.
        let ways: [Vec<usize>; 3] = [(0..n).collect(), (0..n).rev().collect(), (0..n).map(|i| i * 7 % n).collect()];
        for (w, way) in ways.iter().enumerate() {
            for column in ["price", "way", "middle", "time"] {
                for frame in [true, false] {
                    for &i in way {
                        let row = place(&mut o, "listing", i);
                        let at = match column {
                            "price" => point(row.left() + px(20.), row.center().y),
                            "way" => place(&mut o, "way", i).center(),
                            "middle" => row.center(),
                            _ => place(&mut o, "listed", i).center(),
                        };
                        o.cx.simulate_mouse_move(at, None, Modifiers::none());
                        if frame { draw(o.cx) }
                        o.cx.executor().advance_clock(Duration::from_millis(700));
                        draw(o.cx);
                        if o.cx.debug_bounds("item-tip").is_none() { wrong.push(format!("way {w}, {column}, frame {frame}: no tooltip on line {i}")) }
                        let lit = o.panel.read_with(o.cx, |p, _| p.listings.as_ref().unwrap().lit().map(str::to_owned));
                        if lit != Some(who(i)) { wrong.push(format!("way {w}, {column}, frame {frame}: line {i} says {lit:?}, not {}", who(i))) }
                        for (what, id) in [("the row", format!("seller-{i}")), ("the tooltip", "tip-seller".into())] {
                            if o.cx.debug_bounds(id.leak()).is_none() { wrong.push(format!("way {w}, {column}, frame {frame}: {what} doesn't name line {i}'s seller")) }
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{game:?}: {} wrong\n{}", wrong.len(), wrong.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
        let tip = |o: &mut Open| { o.cx.executor().advance_clock(Duration::from_millis(900)); draw(o.cx); o.cx.debug_bounds("item-tip").is_some() };
        let over = |o: &Open| o.panel.read_with(o.cx, |p, _| p.listings.as_ref().unwrap().over);
        // After a turn of the wheel with the mouse at rest: another line's, with no move of the mouse.
        o.cx.simulate_resize(size(px(1500.), px(600.)));
        draw(o.cx);
        for from in [0, 2, 4] {
            let at = place(&mut o, "listing", from).center();
            o.cx.simulate_mouse_move(at, None, Modifiers::none());
            assert!(tip(&mut o), "{game:?}: line {from}");
            let was = place(&mut o, "listing", from);
            o.cx.simulate_event(gpui::ScrollEvent { position: at, delta: gpui::ScrollDelta::Pixels(point(px(0.), -was.size.height * 2.)), ..Default::default() });
            draw(o.cx);
            assert_ne!(place(&mut o, "listing", from), was, "{game:?}: it scrolled");
            assert!(tip(&mut o), "{game:?}: no tooltip after a scroll from line {from}");
            let now = over(&o).unwrap();
            assert!(now != from && place(&mut o, "listing", now).contains(&at), "{game:?}: over {now}");
        }
        // A refresh puts other lines under the mouse, and the window may have been left.
        o.panel.update(o.cx, |p, cx| p.refresh(cx));
        o.until("the listings again", |p, _| p.listings.as_ref().is_some_and(|l| l.lines() >= 10));
        draw(o.cx);
        for i in [1, 2, 4] {
            let at = place(&mut o, "listing", i).center();
            o.cx.simulate_mouse_move(at, None, Modifiers::none());
            assert!(tip(&mut o) && over(&o) == Some(i), "{game:?}: line {i} after a refresh");
            if i == 1 { o.cx.deactivate_window() }
        }
        // Travel clicked, then the next line.
        let door = place(&mut o, "way", 1).center();
        o.cx.simulate_mouse_move(door, None, Modifiers::none());
        o.cx.simulate_click(door, Modifiers::none());
        let at = place(&mut o, "listing", 2).center();
        o.cx.simulate_mouse_move(at, None, Modifiers::none());
        assert!(tip(&mut o), "{game:?}: the line after a click on Travel");
        // Off the list nothing stays.
        o.cx.simulate_mouse_move(point(px(1400.), px(1500.)), None, Modifiers::none());
        draw(o.cx);
        assert!(o.cx.debug_bounds("item-tip").is_none() && o.panel.read_with(o.cx, |p, _| p.listings.as_ref().unwrap().lit().is_none()), "{game:?}: gone with the mouse");
    }
    /// Copies with nothing known of them, and things that are no gear: each says what it is.
    fn nothing_known(game: Game, name: &str, kind: Value, cx: &mut TestAppContext) {
        let mut o = open(game, &item(game, name), sells(kind.clone()), |p, _| p, cx);
        super::super::related::read_tips(&o.panel.read_with(o.cx, |p, _| p.data.clone()));
        o.cx.simulate_resize(size(px(1500.), px(1600.)));
        o.step("search");
        o.until("the listings", |p, _| p.listings.as_ref().is_some_and(|l| l.lines() >= 10));
        draw(o.cx);
        let at = o.cx.debug_bounds("listing-1").unwrap().center();
        o.cx.simulate_mouse_move(at, None, Modifiers::none());
        o.cx.executor().advance_clock(Duration::from_millis(700));
        draw(o.cx);
        let (all, seller) = (o.cx.debug_bounds("item-tip"), o.cx.debug_bounds("tip-seller"));
        let (all, seller) = (all.unwrap_or_else(|| panic!("{game:?}: no tooltip for {kind}")), seller.unwrap());
        assert!(all.size.height > seller.size.height * 2., "{game:?}: it only names the seller of {kind}: {all:?}");
    }
    /// What is said under a short item wraps in its width, so its bar reaches both edges.
    fn the_bar_reaches_both_edges(game: Game, name: &str, base: &str, cx: &mut TestAppContext) {
        let plain = sells(json!({ "frameType": 0, "name": "", "typeLine": base, "baseType": base, "identified": true }));
        let long: Trade = Arc::new(move |req| {
            let mut answer = plain(req)?;
            answer.body = String::from_utf8(answer.body).unwrap().replace("#", "WithAVeryLongAccountNameThatGoesOnAndOn#").into_bytes();
            Ok(answer)
        });
        for text in [1., 1.5] {
            gpui::set_text_scale(text);
            let mut o = open(game, &item(game, name), long.clone(), |p, _| p, cx);
            super::super::related::read_tips(&o.panel.read_with(o.cx, |p, _| p.data.clone()));
            o.cx.simulate_resize(size(px(1500.), px(2400.)));
            o.step("search");
            o.until("the listings", |p, _| p.listings.as_ref().is_some_and(|l| l.lines() >= 10));
            draw(o.cx);
            let at = o.cx.debug_bounds("listing-1").unwrap().center();
            o.cx.simulate_mouse_move(at, None, Modifiers::none());
            o.cx.executor().advance_clock(Duration::from_millis(700));
            draw(o.cx);
            let (of, seller) = (o.cx.debug_bounds("tip-item").unwrap(), o.cx.debug_bounds("tip-seller").unwrap());
            gpui::set_text_scale(1.);
            assert!(of.size.width >= px(200.) && (of.size.width - seller.size.width).abs() < px(1.), "{game:?}, text {text}: {of:?} over {seller:?}");
            assert!(seller.size.height > px(30.), "{game:?}, text {text}: the words don't wrap, so nothing was tried: {seller:?}");
        }
    }
    #[gpui::test]
    fn the_bar_of_a_short_tooltip_reaches_both_edges(cx: &mut TestAppContext) {
        the_bar_reaches_both_edges(Game::Poe1, "rare-ring", "Mirror of Nothing", cx);
        the_bar_reaches_both_edges(Game::Poe2, "UniqueItem", "Mirror of Nothing", cx);
        // As the test's own trade site answers: no name at all.
        the_bar_reaches_both_edges(Game::Poe1, "rare-ring", "", cx);
    }
    #[gpui::test]
    fn a_copy_with_nothing_known_has_a_tooltip(cx: &mut TestAppContext) {
        let unid = |frame: i64, base: &str| json!({ "frameType": frame, "name": "", "typeLine": base, "baseType": base, "ilvl": 80, "identified": false });
        for (game, name, base) in [(Game::Poe1, "rare-ring", "Tempered Mitts"), (Game::Poe2, "UniqueItem", "Ruby Ring")] {
            for frame in [1, 2, 3] { nothing_known(game, name, unid(frame, base), cx) }
            nothing_known(game, name, json!({ "frameType": 5, "name": "", "typeLine": "Divine Orb", "baseType": "Divine Orb", "identified": true }), cx);
        }
    }

    /// Long names, sellers with several lines and none, any number of columns, narrow and wide, big text:
    /// the name stands in the time's cell and nothing else moves.
    fn a_name_keeps_to_its_cell(game: Game, name: &str, kind: Value, cx: &mut TestAppContext) {
        let plain = sells(kind);
        let long: Trade = Arc::new(move |req| {
            let mut answer = plain(req)?;
            let text = String::from_utf8(answer.body).unwrap().replace("Trio#", "TheLongestAccountNameThereIs#").replace("Seller2#", "AnotherVeryLongAccountName#");
            answer.body = text.into_bytes();
            Ok(answer)
        });
        let mut seen = std::collections::BTreeSet::new();
        for (text, wide) in [(100., 0.), (100., 260.), (115., 0.), (150., 0.), (150., 260.)] {
            for ticked in [0, 1, 2, 5] {
                gpui::set_text_scale(text / 100.);
                let mut o = open(game, &item(game, name), long.clone(), |p, _| p, cx);
                o.cx.simulate_resize(size(px(2500.), px(2400.)));
                let ids: Vec<_> = o.panel.read_with(o.cx, |p, _| p.stats().iter().filter(|s| matches!(s, woke_price::FilterOrGroup::Row(r) if r.sources.len() == 1 && r.roll.is_some())).map(|s| s.head().id).collect());
                o.panel.update(o.cx, |p, cx| {
                    p.frame.width += wide;
                    p.width_changed(cx);
                    p.edit(cx, |p| { let all: Vec<_> = woke_price::actions::rows(p.stats).filter(|r| !r.disabled).map(|r| r.id).collect(); for id in all { p.tick(id) } for id in ids.iter().take(ticked) { p.tick(*id) } });
                });
                o.step("search");
                o.until("the listings", |p, _| p.listings.as_ref().is_some_and(|l| l.lines() >= 8));
                draw(o.cx);
                seen.insert(o.panel.read_with(o.cx, |p, _| p.table_fits().unwrap().0));
                for i in [0, 2, 3, 4] {
                    let id = |what: &str| -> &'static str { format!("{what}-{i}").leak() };
                    let at = o.cx.debug_bounds(id("listing")).unwrap().center();
                    o.cx.simulate_mouse_move(point(px(2400.), px(2300.)), None, Modifiers::none());
                    draw(o.cx);
                    let cell = o.cx.debug_bounds("last-cell").unwrap();
                    assert!(o.cx.debug_bounds(id("seller")).is_none());
                    o.cx.simulate_mouse_move(at, None, Modifiers::none());
                    draw(o.cx);
                    let why = format!("{game:?}, {text} %, {wide} wider, {ticked} ticked, line {i}");
                    let (now, all, said) = (o.cx.debug_bounds("last-cell").unwrap(), o.cx.debug_bounds(id("listed")).unwrap(), o.cx.debug_bounds(id("seller")).unwrap_or_else(|| panic!("{why}: no name")));
                    assert_eq!((now.left(), now.size.width), (cell.left(), cell.size.width), "{why}: the cell stays");
                    let within = |a: gpui::Bounds<gpui::Pixels>| a.left() >= cell.left() - px(0.6) && a.right() <= cell.right() + px(0.6);
                    assert!(within(all) && within(said), "{why}: {said:?} in {all:?} leaves {cell:?}");
                    assert!(said.size.width >= px(18.), "{why}: only {:?} of the name", said.size.width);
                }
            }
        }
        gpui::set_text_scale(1.);
        assert!(seen.contains(&0) && seen.len() > 2, "{game:?}: columns seen {seen:?}");
    }
    /// The price check in a window that scrolls, as the app draws it.
    struct Framed(Entity<Panel>);
    impl gpui::Render for Framed {
        fn render(&mut self, _: &mut gpui::Window, cx: &mut Context<Self>) -> impl gpui::IntoElement { use gpui::{ParentElement, Styled}; gpui::div().h_full().w(px(self.0.read(cx).frame.width)).child(woke_ui::look::check(1., self.0.clone())) }
    }
    /// Every line's cells end inside it, with whatever columns, at any width and text size.
    fn no_cell_leaves_its_line(game: Game, name: &str, kind: Value, cx: &mut TestAppContext) {
        let (mut wrong, mut seen) = (vec![], 0);
        for text in [100., 115., 130., 150.] {
            gpui::set_text_scale(text / 100.);
            // Every fourth seller several times, one of them twice at one price; some corrupted, some with runes.
            let kind = kind.clone();
            let trade: Trade = Arc::new(move |req| {
                if req.path.contains("/search/") { return json(200, json!({ "id": "Q", "total": 24, "result": (0..24).map(|i| format!("row{i}")).collect::<Vec<_>>() })) }
                let Some(ids) = req.path.split("/fetch/").nth(1) else { return json(200, json!({})) };
                json(200, json!({ "result": ids.split('?').next().unwrap().split(',').map(|id| {
                    let i: usize = id[3..].parse().unwrap();
                    let mut of = kind.clone();
                    if i % 5 == 4 { of["corrupted"] = json!(false) }
                    json!({ "id": id, "item": of, "listing": { "indexed": "2026-12-24T01:00:00Z", "hideout_token": "pass", "price": { "type": "~price", "amount": 45 + i / 2, "currency": "divine" },
                        "account": { "name": format!("Seller{}#1", i / 2 % 5), "lastCharacterName": id, "online": { "league": "Standard" } }, "whisper": "@x hi" } })
                }).collect::<Vec<_>>() }))
            });
            let mut o = open(game, &item(game, name), trade, |p, _| p, cx);
            o.step("search");
            o.until("the five sellers", |p, _| p.settled() && p.listings.as_ref().is_some_and(|l| l.lines() == 5));
            o.panel.update(o.cx, |p, cx| p.open_sellers(cx));
            assert!(o.panel.read_with(o.cx, |p, _| p.listings.as_ref().unwrap().lines()) >= 8);
            // As the app shows it, on a screen too low for all of it: the scroll bar takes room of its own.
            let shown = o.panel.clone();
            o.cx.update(|w, _| w.remove_window());
            let (_, cx) = o.cx.add_window_view(|_, _| Framed(shown));
            o.cx = cx;
            for (wide, high) in (-60..=320).step_by(19).flat_map(|w| [(w, 6000.), (w, 420.)]) {
                o.cx.simulate_resize(size(px(2500.), px(high)));
                o.panel.update(o.cx, |p, cx| { p.frame.width += wide as f32; p.width_changed(cx) });
                draw(o.cx);
                draw(o.cx);
                let (bar, over) = o.panel.read_with(o.cx, |p, _| (p.frame.bar > 0., p.scroll.max_offset().y));
                assert_eq!(bar, high < 1000., "{game:?} {name}, {text} %, {wide} wider, {high} high: a scroll bar, {over:?} more than fits");
                for i in 0..4 {
                    let id = |what: &str| -> &'static str { format!("{what}-{i}").leak() };
                    let (line, listed) = (o.cx.debug_bounds(id("listing")).unwrap(), o.cx.debug_bounds(id("listed")).unwrap());
                    seen += 1;
                    if listed.right() > line.right() + px(0.6) { wrong.push(format!("{game:?} {name}, {text} %, {wide} wider, {high} high, line {i}: {:?} too far, fits {:?}", listed.right() - line.right(), o.panel.read_with(o.cx, |p, _| p.table_fits()))) }
                }
                o.panel.update(o.cx, |p, _| p.frame.width -= wide as f32);
            }
        }
        gpui::set_text_scale(1.);
        assert!(seen > 0 && wrong.is_empty(), "{} of {seen} wrong\n{}", wrong.len(), wrong.iter().take(25).cloned().collect::<Vec<_>>().join("\n"));
    }
    #[gpui::test]
    fn no_cell_leaves_its_line_poe1(cx: &mut TestAppContext) {
        for (name, kind) in [("rare-ring", unique(json!([]))), ("rare-body-armour-tiers", corrupted(json!([])))] { no_cell_leaves_its_line(Game::Poe1, name, kind, cx) }
    }
    #[gpui::test]
    fn no_cell_leaves_its_line_poe2(cx: &mut TestAppContext) {
        let runes = json!([{ "group": 0, "type": "rune" }, { "group": 1, "type": "rune" }]);
        for name in ["RareRingResLife", "WandRareItem", "RareSpear", "UniqueItem"] { no_cell_leaves_its_line(Game::Poe2, name, corrupted(runes.clone()), cx) }
    }
    fn corrupted(sockets: Value) -> Value { let mut v = unique(sockets); v["corrupted"] = json!(true); v }

    #[gpui::test]
    fn a_name_keeps_to_its_cell_poe1(cx: &mut TestAppContext) { a_name_keeps_to_its_cell(Game::Poe1, "rare-ring", unique(json!([])), cx) }
    #[gpui::test]
    fn a_name_keeps_to_its_cell_poe2(cx: &mut TestAppContext) { a_name_keeps_to_its_cell(Game::Poe2, "RareRingResLife", unique(json!([{ "group": 0, "type": "rune" }, { "group": 1, "type": "rune" }])), cx) }

    fn unique(sockets: Value) -> Value { json!({ "frameType": 3, "rarity": "Unique", "name": "Lochtonial Caress", "typeLine": "Tempered Mitts", "baseType": "Tempered Mitts", "ilvl": 80, "identified": true, "sockets": sockets, "explicitMods": ["12% increased Skill Speed", "+24 to Armour", "+53 to maximum Life"] }) }
    #[gpui::test]
    fn every_listing_says_what_and_whose_poe1(cx: &mut TestAppContext) { every_listing_says_what_and_whose(Game::Poe1, "rare-ring", unique(json!([])), cx) }
    #[gpui::test]
    fn every_listing_says_what_and_whose_poe2(cx: &mut TestAppContext) { every_listing_says_what_and_whose(Game::Poe2, "UniqueItem", unique(json!([{ "group": 0, "type": "rune" }, { "group": 1, "type": "rune" }])), cx) }
}

mod shown {
    use super::*;
    use super::super::{flash, item_tip::inspect::{self, Say}};
    use gpui::{Context, Modifiers, Render, Window, div, point, prelude::*, px, size};

    struct Rows(Arc<GameData>);
    impl Render for Rows {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let row = |id: &'static str| div().id(id).w(px(80.)).h(px(20.)).tooltip(super::super::by_name::name_tip(&self.0, "Headhunter"));
            div().size_full().child(row("one")).child(div().h(px(560.))).child(row("two"))
        }
    }
    fn shows(cx: &mut VisualTestContext) -> bool {
        cx.run_until_parked();
        cx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) });
        cx.debug_bounds("item-tip").is_some()
    }
    fn alt_keeps_a_tooltip(game: Game, keyword: bool, cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        super::super::item_tip::set_data_root(public());
        let data = Arc::new(GameData::load(&public(), game).unwrap());
        super::super::related::read_tips(&data);
        let (_, cx) = cx.add_window_view(|_, _| Rows(data));
        cx.simulate_resize(size(px(1200.), px(800.)));
        let (one, two, off, alt) = (point(px(20.), px(10.)), point(px(20.), px(590.)), point(px(900.), px(700.)), Modifiers::alt());
        let hover = |cx: &mut VisualTestContext| {
            cx.simulate_mouse_move(one, None, Modifiers::none());
            cx.executor().advance_clock(Duration::from_millis(600));
            assert!(shows(cx));
        };
        hover(cx);
        cx.simulate_mouse_move(off, None, Modifiers::none());
        assert!(!shows(cx), "it goes with the pointer");
        hover(cx);
        let at = cx.debug_bounds("item-tip").unwrap();
        for p in [off, two] {
            cx.simulate_mouse_move(p, None, alt);
            cx.executor().advance_clock(Duration::from_millis(600));
            assert!(shows(cx), "Alt keeps it");
            assert_eq!(cx.debug_bounds("item-tip").map(|b| b.origin), Some(at.origin), "where it was, whatever row is under the pointer");
        }
        let mut said = vec![];
        let (mut x, mut y) = (at.left(), at.top());
        while y < at.bottom() {
            while x < at.right() {
                cx.simulate_mouse_move(point(x, y), None, alt);
                shows(cx);
                if let Some(s) = inspect::open() { if !said.contains(&s) { said.push(s) } }
                x += px(25.);
            }
            (x, y) = (at.left(), y + px(12.));
        }
        assert_eq!(said.iter().any(|s| matches!(&**s, Say::Keyword { term, means } if !term.is_empty() && !means.is_empty() && !means.contains('['))), keyword, "{said:?}");
        cx.simulate_mouse_move(off, None, Modifiers::none());
        assert!(!shows(cx), "and it goes with Alt");
        assert!(inspect::open().is_none());
    }
    /// A listing's tooltip over its row, with the skill it gives.
    struct Listed { data: Arc<GameData>, item: Arc<serde_json::Value> }
    impl Render for Listed {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(div().id("row").mt(px(300.)).w(px(80.)).h(px(20.)).tooltip(crate::item_tip::item_tip(self.data.clone(), self.item.clone())))
        }
    }
    /// The skill's own tooltip opens over a listing's with Alt held, and stays while the pointer goes to it.
    fn a_listings_skill_opens(game: Game, item: serde_json::Value, skill: &str, of: &str, level: u32, cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        crate::item_tip::set_data_root(public());
        woke_ui::places::on();
        let data = Arc::new(GameData::load(&public(), game).unwrap());
        let (_, cx) = cx.add_window_view(|_, _| Listed { data, item: Arc::new(item) });
        cx.simulate_resize(size(px(1200.), px(800.)));
        cx.simulate_mouse_move(point(px(20.), px(310.)), None, Modifiers::none());
        cx.executor().advance_clock(Duration::from_millis(600));
        assert!(shows(cx));
        let scale = cx.update(|w, _| w.scale_factor());
        let place = |cx: &mut VisualTestContext, name: &str| {
            let _ = woke_ui::places::taken();
            shows(cx);
            woke_ui::places::taken().into_iter().flatten().find(|(n, _)| n == name).map(|(_, b)| b.map(|v| v as f32 / scale))
        };
        // Its text is read once it's asked for.
        let from = Instant::now();
        let name = format!("skill {skill}");
        let [x, y, w, h] = loop {
            if let Some(b) = place(cx, &name) { break b }
            assert!(from.elapsed() < Duration::from_secs(20), "{name}");
            std::thread::sleep(Duration::from_millis(5));
        };
        let middle = point(px(x + w / 2.), px(y + h / 2.));
        cx.simulate_mouse_move(middle, None, Modifiers::alt());
        shows(cx);
        assert!(matches!(inspect::open().as_deref(), Some(Say::Skill(s)) if s.name == skill && s.of == of && s.level == Some((level, level))), "{:?}", inspect::open());
        let [x, y, w, h] = place(cx, "word-card").expect("its card");
        assert!(w > 200. && h > 80., "{w} by {h}");
        assert!(!gpui::Bounds::new(point(px(x), px(y)), size(px(w), px(h))).contains(&middle), "not over the word");
        cx.simulate_mouse_move(middle, None, Modifiers::none());
        assert!(!shows(cx), "it all goes with Alt");
    }
    #[gpui::test]
    fn a_listings_skill_opens_poe1(cx: &mut TestAppContext) {
        let boots = serde_json::json!({ "frameType": 3, "name": "Bubonic Trail", "typeLine": "Murder Boots", "baseType": "Murder Boots", "ilvl": 84, "explicitMods": ["Triggers Level 20 Death Walk when Equipped", "10% increased maximum Life"] });
        a_listings_skill_opens(Game::Poe1, boots, "Death Walk", "Death Walk", 20, cx)
    }
    #[gpui::test]
    fn a_listings_skill_opens_poe2(cx: &mut TestAppContext) {
        let crown = serde_json::json!({ "frameType": 3, "name": "The Hallowed Monarch", "typeLine": "Lavish Crown", "baseType": "Lavish Crown", "ilvl": 80, "grantedSkills": [{ "name": "Grants Skill", "values": [["Level 17 Holyflame Link", 0]] }], "explicitMods": ["50% increased Light Radius"] });
        a_listings_skill_opens(Game::Poe2, crown, "Holyflame Link", "Holyflame Link", 17, cx)
    }
    /// Byrnabas gives one of two skills called Storm Caster: each belt opens its own.
    #[gpui::test]
    fn byrnabas_opens_its_own_storm_poe2(cx: &mut TestAppContext) {
        for (mods, of) in [(["34% increased Flask Charges gained", "Cannot be Chilled"], "Storm Caster"), (["+34% to Lightning Resistance", "Cannot be Shocked"], "Storm Caster (Lightning)")] {
            let belt = serde_json::json!({ "frameType": 3, "name": "Byrnabas", "typeLine": "Wide Belt", "baseType": "Wide Belt", "ilvl": 80, "grantedSkills": [{ "name": "Grants Skill", "values": [["Level 12 Storm Caster", 0]] }], "explicitMods": mods });
            a_listings_skill_opens(Game::Poe2, belt, "Storm Caster", of, 12, cx);
        }
    }
    #[gpui::test]
    fn alt_keeps_a_tooltip_poe1(cx: &mut TestAppContext) { alt_keeps_a_tooltip(Game::Poe1, false, cx) }
    #[gpui::test]
    fn alt_keeps_a_tooltip_poe2(cx: &mut TestAppContext) { alt_keeps_a_tooltip(Game::Poe2, true, cx) }

    /// Drawn in place, each underlined word opens what it means under the pointer, with no key held; so does a line outside a tooltip.
    struct InPlace { tip: gpui::AnyView, line: &'static str, poe2: bool }
    impl Render for InPlace {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().flex().flex_col().child(self.tip.clone()).child(div().h(px(60.)).child(crate::item_tip::explained("line", self.line, self.poe2)))
        }
    }
    fn words_open_in_place(game: Game, unique: &str, line: &'static str, terms: &[&str], cx: &mut TestAppContext) {
        use crate::item_tip::{Here, in_place, is_prepared, prepare};
        cx.executor().allow_parking();
        crate::item_tip::set_data_root(public());
        woke_ui::places::on();
        let data = Arc::new(GameData::load(&public(), game).unwrap());
        prepare(&data);
        while !is_prepared(&data) { std::thread::sleep(Duration::from_millis(5)) }
        let tips = super::super::related::read_tips(&data).unwrap();
        let info = data.items_by_ref(woke_core::Namespace::Unique, unique).unwrap()[0].clone();
        let mods = woke_net::related::made::shown_mods(&data, &tips, &info).unwrap();
        let of = Here { name: unique.into(), mods, ..Here::default() };
        let (_, cx) = cx.add_window_view(|w, cx| InPlace { tip: in_place(&data, &of, 460., w, cx).unwrap(), line, poe2: game == Game::Poe2 });
        cx.simulate_resize(size(px(1200.), px(800.)));
        shows(cx);
        let _ = woke_ui::places::taken();
        assert!(!shows(cx));
        let scale = cx.update(|w, _| w.scale_factor());
        let all: Vec<_> = woke_ui::places::taken().into_iter().flatten().filter_map(|(n, b)| Some((n.strip_prefix("keyword ").or(n.strip_prefix("skill "))?.to_string(), b.map(|v| px(v as f32 / scale))))).collect();
        for t in terms { assert!(all.iter().any(|a| a.0 == *t), "{t}: {all:?}") }
        for (term, [x, y, w, h]) in all {
            cx.simulate_mouse_move(point(x + w / 2., y + h / 2.), None, Modifiers::none());
            cx.executor().advance_clock(Duration::from_millis(600));
            assert!(shows(cx), "{term}");
            cx.simulate_mouse_move(point(px(1100.), px(700.)), None, Modifiers::none());
            assert!(!shows(cx), "{term} goes with the pointer");
        }
    }
    #[gpui::test]
    fn words_open_in_place_poe1(cx: &mut TestAppContext) { words_open_in_place(Game::Poe1, "Cloak of Tawm'r Isley", "You have Onslaught while on Low Life", &["Blind", "Onslaught"], cx) }
    #[gpui::test]
    fn skills_open_in_place_poe2(cx: &mut TestAppContext) { words_open_in_place(Game::Poe2, "The Hallowed Monarch", "Grants Skill: Level (1-20) Spark", &["Holyflame Link", "Spark"], cx) }
    #[gpui::test]
    fn words_open_in_place_poe2(cx: &mut TestAppContext) { words_open_in_place(Game::Poe2, "Greentusk", "Bow: 16% increased Projectile Speed", &["Parried", "Hit Damage", "Projectile"], cx) }

    use gpui::{Bounds, Entity, MouseButton, Pixels, Point};
    use woke_ui::kept::KeptTips;

    /// Rows of names with the kept tooltips over them, as the overlay has them.
    struct Table { data: Arc<GameData>, names: [&'static str; 2], tips: Entity<KeptTips> }
    impl Render for Table {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let row = |id: &'static str, n: usize| div().id(id).w(px(80.)).h(px(20.)).tooltip(super::super::by_name::name_tip(&self.data, self.names[n]));
            div().size_full().relative().child(row("one", 0)).child(div().h(px(560.))).child(row("two", 1))
                .children(self.tips.read(cx).busy().then(|| self.tips.clone()))
        }
    }
    const OFF: Point<Pixels> = point(px(2300.), px(850.));
    fn table<'a>(game: Game, names: [&'static str; 2], cx: &'a mut TestAppContext) -> (Entity<KeptTips>, &'a mut VisualTestContext) {
        cx.executor().allow_parking();
        super::super::item_tip::set_data_root(public());
        let data = Arc::new(GameData::load(&public(), game).unwrap());
        super::super::related::read_tips(&data);
        let tips = cx.update(KeptTips::host);
        let kept = tips.clone();
        let (_, cx) = cx.add_window_view(|_, cx| { cx.observe(&kept, |_, _, cx| cx.notify()).detach(); Table { data, names, tips: kept } });
        cx.simulate_resize(size(px(2400.), px(900.)));
        (tips, cx)
    }
    fn at(cx: &mut VisualTestContext, what: &'static str) -> Option<Bounds<Pixels>> { shows(cx); shows(cx); cx.debug_bounds(what) }
    fn point_at(cx: &mut VisualTestContext, p: Point<Pixels>) {
        cx.simulate_mouse_move(OFF, None, Modifiers::none());
        cx.simulate_mouse_move(p, None, Modifiers::none());
        cx.executor().advance_clock(Duration::from_millis(600));
        assert!(shows(cx));
    }
    /// Grabs what is at `from` and lets it go at `to`.
    fn drag(cx: &mut VisualTestContext, from: Point<Pixels>, to: Point<Pixels>) {
        let alt = Modifiers::alt();
        cx.simulate_mouse_move(from, None, alt);
        shows(cx);
        cx.simulate_mouse_down(from, MouseButton::Left, alt);
        for p in [from + point(px(6.), px(0.)), to] { shows(cx); cx.simulate_mouse_move(p, Some(MouseButton::Left), alt) }
        shows(cx);
        cx.simulate_mouse_up(to, MouseButton::Left, alt);
        shows(cx);
    }
    fn click(cx: &mut VisualTestContext, p: Point<Pixels>) { cx.simulate_mouse_move(p, None, Modifiers::none()); shows(cx); cx.simulate_click(p, Modifiers::none()); shows(cx); }

    fn a_tooltip_is_dragged_off_and_compared(game: Game, cx: &mut TestAppContext) {
        let (tips, cx) = table(game, ["Headhunter", "Mageblood"], cx);
        let grip = |b: Bounds<Pixels>| b.origin + point(px(60.), px(14.));
        point_at(cx, point(px(20.), px(10.)));
        assert!(at(cx, "tip-handle").is_none(), "only with Alt");
        assert!(!tips.read_with(cx, |t, _| t.busy()), "nothing is drawn for it before");
        cx.simulate_mouse_move(point(px(21.), px(10.)), None, Modifiers::alt());
        let from = grip(at(cx, "tip-handle").unwrap());
        drag(cx, from, point(px(500.), px(80.)));
        cx.simulate_mouse_move(OFF, None, Modifiers::none());
        let first = at(cx, "kept-1").expect("it stays without Alt and the pointer");
        assert_eq!(grip(first), point(px(500.), px(80.)), "where it was dropped");

        // A press and let go without a move leaves it.
        click(cx, grip(first));
        assert_eq!(at(cx, "kept-1"), Some(first));

        point_at(cx, point(px(20.), px(590.)));
        cx.simulate_mouse_move(point(px(21.), px(590.)), None, Modifiers::alt());
        // Both are in the frame, and the one at the pointer is drawn last.
        let from = grip(at(cx, "tip-handle").unwrap());
        drag(cx, from, first.center());
        let second = at(cx, "kept-2").unwrap();
        assert_eq!((second.left(), second.top()), (first.right(), first.top()), "side by side");
        assert_eq!(tips.read_with(cx, |t, _| t.pairs()), [(1, Some(2)), (2, Some(1))]);
        assert!(tips.read_with(cx, |t, _| t.lacks(1) > 0 && t.lacks(2) > 0), "each has lines the other lacks: {:?}", tips.read_with(cx, |t, _| (t.lacks(1), t.lacks(2))));
        cx.simulate_mouse_move(OFF, None, Modifiers::none());
        drag(cx, grip(second), point(px(1700.), px(400.)));
        assert_eq!(tips.read_with(cx, |t, _| t.pairs()), [(1, None), (2, None)], "dragged apart");

        // Escape closes the one under the mouse, else says there is none.
        assert!(!tips.update(cx, |t, cx| t.escape(OFF, cx)));
        assert!(tips.update(cx, |t, cx| t.escape(first.center(), cx)));
        assert!(at(cx, "kept-1").is_none() && at(cx, "kept-2").is_some());
        let x = at(cx, "tip-close").unwrap().center();
        click(cx, x);
        assert!(at(cx, "kept-2").is_none());
        assert!(!tips.read_with(cx, |t, _| t.busy()));
    }
    #[gpui::test]
    fn a_tooltip_is_dragged_off_and_compared_poe1(cx: &mut TestAppContext) { a_tooltip_is_dragged_off_and_compared(Game::Poe1, cx) }
    #[gpui::test]
    fn a_tooltip_is_dragged_off_and_compared_poe2(cx: &mut TestAppContext) { a_tooltip_is_dragged_off_and_compared(Game::Poe2, cx) }

    /// Its pin leaves it over the game, where only Alt gives it the mouse.
    fn a_kept_tooltip_stays_over_the_game(game: Game, cx: &mut TestAppContext) {
        let (tips, cx) = table(game, ["Headhunter", "Mageblood"], cx);
        point_at(cx, point(px(20.), px(10.)));
        cx.simulate_mouse_move(point(px(21.), px(10.)), None, Modifiers::alt());
        let from = at(cx, "tip-handle").unwrap().origin + point(px(60.), px(14.));
        drag(cx, from, point(px(500.), px(80.)));
        cx.simulate_mouse_move(OFF, None, Modifiers::none());
        tips.update(cx, |t, cx| t.opened(false, cx));
        assert!(at(cx, "kept-1").is_none(), "without its pin it goes with the overlay");
        tips.update(cx, |t, cx| t.opened(true, cx));
        assert!(!tips.read_with(cx, |t, _| t.in_play()));
        let pin = at(cx, "tip-over").expect("and comes back with it").center();
        click(cx, pin);
        cx.simulate_mouse_move(OFF, None, Modifiers::none());
        tips.update(cx, |t, cx| t.opened(false, cx));
        let there = at(cx, "kept-1").unwrap();
        assert!(at(cx, "tip-close").is_none(), "clicks go to the game");
        assert_eq!(tips.read_with(cx, |t, _| t.areas()), (vec![(1, there)], false));
        tips.update(cx, |t, cx| t.alt(true, cx));
        assert!(tips.read_with(cx, |t, _| t.areas().1), "until Alt is held");
        let x = at(cx, "tip-close").unwrap().center();
        click(cx, x);
        assert_eq!(tips.read_with(cx, |t, _| t.areas()), (vec![], true));
        assert!(!tips.read_with(cx, |t, _| t.busy()));
    }
    #[gpui::test]
    fn a_kept_tooltip_stays_over_the_game_poe1(cx: &mut TestAppContext) { a_kept_tooltip_stays_over_the_game(Game::Poe1, cx) }
    #[gpui::test]
    fn a_kept_tooltip_stays_over_the_game_poe2(cx: &mut TestAppContext) { a_kept_tooltip_stays_over_the_game(Game::Poe2, cx) }

    /// Over the game too, where it's closed with Alt held as the tooltip is, and goes with it.
    #[gpui::test]
    fn a_keywords_card_is_held_over_the_game(cx: &mut TestAppContext) {
        let (tips, cx) = table(Game::Poe2, ["Headhunter", "Mageblood"], cx);
        point_at(cx, point(px(20.), px(10.)));
        cx.simulate_mouse_move(point(px(21.), px(10.)), None, Modifiers::alt());
        let from = at(cx, "tip-handle").unwrap().origin + point(px(60.), px(14.));
        drag(cx, from, point(px(500.), px(80.)));
        let pin = at(cx, "tip-over").unwrap().center();
        click(cx, pin);
        cx.simulate_mouse_move(OFF, None, Modifiers::none());
        tips.update(cx, |t, cx| { t.opened(false, cx); t.alt(true, cx) });
        let (tip, alt) = (at(cx, "kept-1").unwrap(), Modifiers::alt());
        for again in [false, true] {
            let (mut p, mut found) = (tip.origin, false);
            while !found && p.y < tip.bottom() {
                cx.simulate_mouse_move(p, None, alt);
                shows(cx);
                found = matches!(inspect::open().as_deref(), Some(Say::Keyword { .. }));
                if !found { p.x += px(20.); if p.x > tip.right() { p = point(tip.left(), p.y + px(10.)) } }
            }
            assert!(found);
            cx.simulate_mouse_down(p, MouseButton::Left, alt);
            cx.simulate_mouse_up(p, MouseButton::Left, alt);
            let card = at(cx, "kept-word-0").expect("it stays");
            let areas = tips.read_with(cx, |t, _| t.areas());
            assert!(areas.1 && areas.0.len() == 2 && areas.0[1].1.size == card.size && areas.0[1].1.contains(&card.center()), "its card takes the mouse as the tooltip does: {areas:?}");
            let x = at(cx, if again { "tip-close" } else { "word-close" }).unwrap().center();
            click(cx, x);
            assert!(at(cx, "kept-word-0").is_none());
            assert_eq!(tips.read_with(cx, |t, _| t.areas().0.len()), if again { 0 } else { 1 });
        }
    }

    /// Alt + click on a keyword's card holds it; the same word opens no second one.
    #[gpui::test]
    fn a_keywords_card_is_held(cx: &mut TestAppContext) {
        let (tips, cx) = table(Game::Poe2, ["Headhunter", "Mageblood"], cx);
        point_at(cx, point(px(20.), px(10.)));
        let (tip, alt) = (at(cx, "item-tip").unwrap(), Modifiers::alt());
        let (mut p, mut found) = (tip.origin, false);
        while !found && p.y < tip.bottom() {
            cx.simulate_mouse_move(p, None, alt);
            shows(cx);
            found = matches!(inspect::open().as_deref(), Some(Say::Keyword { .. }));
            if !found { p.x += px(20.); if p.x > tip.right() { p = point(tip.left(), p.y + px(10.)) } }
        }
        assert!(found);
        cx.simulate_mouse_down(p, MouseButton::Left, alt);
        cx.simulate_mouse_up(p, MouseButton::Left, alt);
        assert!(at(cx, "kept-word-0").is_some());
        assert!(inspect::open().is_none(), "its word is open already");
        // It is over the tooltip its word is in, which the mouse would hit there too.
        let x = at(cx, "word-close").unwrap().center();
        assert!(at(cx, "item-tip").is_some());
        cx.simulate_mouse_move(x, None, alt);
        shows(cx);
        cx.simulate_click(x, alt);
        assert!(at(cx, "kept-word-0").is_none(), "its X is on top");
        cx.simulate_mouse_move(p, None, alt);
        shows(cx);
        cx.simulate_mouse_down(p, MouseButton::Left, alt);
        cx.simulate_mouse_up(p, MouseButton::Left, alt);
        cx.simulate_mouse_move(OFF, None, Modifiers::none());
        let card = at(cx, "kept-word-0").expect("it stays");
        assert!(tips.update(cx, |t, cx| t.escape(card.center(), cx)));
        assert!(at(cx, "kept-word-0").is_none());
    }

    /// The wheel takes a PoE 2 gem's tooltip through its levels.
    #[gpui::test]
    fn the_wheel_turns_a_gems_level(cx: &mut TestAppContext) {
        let (_, cx) = table(Game::Poe2, ["Mageblood", "Headhunter"], cx);
        let gem = serde_json::json!({ "frameType": 4, "typeLine": "Fireball", "baseType": "Fireball" });
        let view = cx.update(|w, _| super::super::item_tip::gem::GemView::read(&gem, w)).expect("Fireball has a tooltip");
        let (at, _, most) = view.levels().unwrap();
        let view = cx.new(|_| view);
        let turn = |cx: &mut VisualTestContext, up: f32| cx.update(|w, cx| view.update(cx, |g, cx| g.wheel(up, w, cx)));
        assert!(turn(cx, 100.));
        assert_eq!(view.read_with(cx, |g, _| g.levels().unwrap().0), at + 1);
        assert!(turn(cx, -20.) && turn(cx, -20.));
        assert_eq!(view.read_with(cx, |g, _| g.levels().unwrap().0), at + 1, "a touchpad's small steps add up");
        assert!(turn(cx, -20.));
        assert_eq!(view.read_with(cx, |g, _| g.levels().unwrap().0), at);
        for _ in at..most { assert!(turn(cx, 100.)) }
        assert!(!turn(cx, 100.), "at the top the list under it scrolls");
        assert_eq!(view.read_with(cx, |g, _| g.levels().unwrap().0), most);
    }

    /// A part below the window's edge is scrolled to, flashed, and left alone after.
    fn show_me(game: Game, name: &str, cx: &mut TestAppContext) {
        let o = open(game, &item(game, name), empty(), |p, _| p, cx);
        o.cx.simulate_resize(size(px(500.), px(260.)));
        o.cx.run_until_parked();
        o.panel.update(o.cx, |p, cx| p.flash("add-mod", cx));
        let (end, mut flashed) = (Instant::now() + Duration::from_secs(8), false);
        while flash::now().is_some() {
            assert!(Instant::now() < end, "never ends");
            o.cx.update(|w, cx| { w.refresh(); w.draw(cx).clear(cx) });
            flashed |= flash::now() == Some(true);
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(flashed);
        assert!(o.panel.read_with(o.cx, |p, _| p.scroll.offset().y) < px(0.), "scrolled to it");
    }
    #[gpui::test]
    fn show_me_poe1(cx: &mut TestAppContext) { show_me(Game::Poe1, "rare-body-armour-tiers", cx) }
    #[gpui::test]
    fn show_me_poe2(cx: &mut TestAppContext) { show_me(Game::Poe2, "HighDamageRareItem", cx) }
}

/// Names in the window, and the menu of what they stand for.
mod names {
    use super::*;
    use gpui::px;
    use crate::item_menu::Named;

    fn a_name_has_its_items_menu(game: Game, check: &str, names: &[(Named, &str, bool)], cx: &mut TestAppContext) {
        let o = open(game, &item(game, check), empty(), |p, _| p, cx);
        for (name, plate, priced) in names {
            o.panel.update(o.cx, |p, cx| { p.item_menu = None; p.open_name_menu(name, gpui::point(px(40.), px(40.)), cx) });
            o.cx.run_until_parked();
            o.panel.read_with(o.cx, |p, _| {
                let e = p.item_menu.as_ref().and_then(|m| m.item.as_ref()).unwrap_or_else(|| panic!("no menu for {plate}"));
                assert_eq!((e.plate.as_str(), e.check.is_some()), (*plate, *priced));
            });
        }
        o.panel.update(o.cx, |p, cx| { p.item_menu = None; p.open_name_menu(&Named::Item("Nothing Of The Kind".into()), Default::default(), cx) });
        assert!(o.panel.read_with(o.cx, |p, _| p.item_menu.is_none()));
    }
    #[gpui::test]
    fn a_name_has_its_items_menu_poe1(cx: &mut TestAppContext) {
        let of = |n: &str| Named::Item(n.into());
        a_name_has_its_items_menu(Game::Poe1, "rare-ring", &[
            (of("Headhunter"), "Rarity: Unique\nHeadhunter", true), (of("Enlighten Support"), "Rarity: Gem\nEnlighten Support", true),
            (of("Craicic Croaker"), "Rarity: Normal\nCraicic Croaker", true), (Named::Room("Locus of Corruption (Tier 3)".into()), "Rarity: Normal\nLocus of Corruption (Tier 3)", false),
        ], cx)
    }
    #[gpui::test]
    fn a_name_has_its_items_menu_poe2(cx: &mut TestAppContext) {
        let of = |n: &str| Named::Item(n.into());
        a_name_has_its_items_menu(Game::Poe2, "RareItem", &[(of("Iron Rune"), "Rarity: Normal\nIron Rune", true), (of("Mageblood"), "Rarity: Unique\nMageblood", true)], cx)
    }

    /// A row that names a gem opens both menus as one, and they close together.
    #[gpui::test]
    fn a_rows_item_stands_over_its_own_menu(cx: &mut TestAppContext) {
        let o = open(Game::Poe1, &item(Game::Poe1, "rare-ring"), empty(), |p, _| p, cx);
        let id = o.panel.update(o.cx, |p, cx| {
            let id = woke_price::actions::rows(p.stats()).next().unwrap().id;
            p.row_mut(id).unwrap().item_tip = Some("Fireball".into());
            p.open_menu(id, gpui::point(px(40.), px(40.)), cx);
            id
        });
        o.cx.run_until_parked();
        o.panel.update(o.cx, |p, cx| {
            assert!(p.menu.is_some() && p.item_menu.is_some() && p.item_menu_layer(cx).is_none());
            p.shut_menu();
            assert!(p.menu.is_none() && p.item_menu.is_none());
            p.row_mut(id).unwrap().item_tip = None;
            p.open_menu(id, Default::default(), cx);
            assert!(p.menu.is_some() && p.item_menu.is_none());
        });
    }
}

/// A tool's list, a menu or a paste asks for a check: what today's page sends for one, and what is searched.
mod asked_for {
    use super::*;
    use crate::by_name::asked;
    use serde_json::{Value, json};
    use woke_core::parser::meta::ItemCategory;

    /// `[name, kind, a unique's base]` as the page has it.
    fn named(name: &str, kind: &str, base: Option<&str>) -> Value {
        json!({ "rawText": "VIRTUAL_ITEM", "info": { "refName": name, "namespace": kind, "unique": base.map(|b| json!({ "base": b })) } })
    }
    fn by_name(game: Game, unique: (&str, &str), base: (&str, ItemCategory), gem: &str) {
        crate::item_tip::set_data_root(public());
        let data = GameData::load(&public(), game).unwrap();
        let made = |v: Value| asked(&data, "VIRTUAL_ITEM", &v);
        let u = made(named(unique.0, "UNIQUE", Some(unique.1))).unwrap();
        assert_eq!((u.info.ref_name.as_str(), u.info.unique.as_ref().unwrap().base.as_str()), unique);
        let b = made(named(base.0, "ITEM", None)).unwrap();
        assert_eq!((b.info.ref_name.as_str(), b.category.as_ref(), b.item_level), (base.0, Some(&base.1), Some(86.)));
        assert_eq!(made(named(gem, "GEM", None)).unwrap().gem_level, Some(1.));
        assert!(made(named("No Such Thing", "ITEM", None)).is_err());
        // One with its mods comes with a text, each roll at its lowest.
        let text = u.raw_text.clone();
        let mut v = named(unique.0, "UNIQUE", Some(unique.1));
        v["rollsFromData"] = json!(true);
        let again = asked(&data, &text, &v).unwrap();
        assert!(u.rolls_from_data && again.rolls_from_data && !u.new_mods.is_empty());
        assert_eq!((again.new_mods.len(), again.is_corrupted), (u.new_mods.len(), false));
        // A copy, or what stands for one.
        let own = item(game, if game == Game::Poe2 { "RareItem" } else { "rare-ring" });
        assert_eq!(asked(&data, &own, &Value::Null).unwrap().raw_text, parse(&data, &own).unwrap().raw_text);
    }
    /// The page's item comes over as JSON of the same shape as ours, with what it knows of the copy.
    #[test]
    fn a_pages_item_is_the_same_one() {
        crate::item_tip::set_data_root(public());
        for (game, all) in [
            (Game::Poe1, &["Headhunter", "Watcher's Eye", "Leather Belt", "Expedition Logbook", "Chronicle of Atzoatl", "Divine Orb", "The Doctor", "Enlighten Support", "Vaal Grace", "Craicic Croaker", "Incandescent Invitation"][..]),
            (Game::Poe2, &["Headhunter", "Heavy Belt", "Exalted Orb", "Iron Rune", "Fireball"][..]),
        ] {
            let data = GameData::load(&public(), game).unwrap();
            use woke_core::Namespace::*;
            for name in all {
                let info = [Unique, Gem, DivinationCard, Item, CapturedBeast].into_iter().find_map(|ns| data.items_by_ref(ns, name)?.first().cloned()).unwrap_or_else(|| panic!("{name}"));
                let ours = if info.namespace == Item { woke_net::related::made::make(&data, &info, true, None) } else { crate::by_name::made(&data, &info) }.unwrap_or_else(|| panic!("{name}"));
                let sent = serde_json::to_value(&ours).unwrap();
                let got = asked(&data, &ours.raw_text, &sent).unwrap_or_else(|e| panic!("{name}: {e}"));
                assert_eq!(serde_json::to_value(&got).unwrap(), sent, "{name}");
            }
        }
        let data = GameData::load(&public(), Game::Poe1).unwrap();
        // Each base of a unique on several is its own item, and one asked for as it drops has no mods.
        for i in data.items_by_ref(woke_core::Namespace::Unique, "Grand Spectrum").unwrap() {
            let mut v = named("Grand Spectrum", "UNIQUE", i.unique.as_ref().map(|u| u.base.as_str()));
            v["isUnidentified"] = json!(true);
            let got = asked(&data, "VIRTUAL_ITEM", &v).unwrap();
            assert_eq!((got.info.unique.as_ref().map(|u| &u.base), got.is_unidentified, got.new_mods.len()), (i.unique.as_ref().map(|u| &u.base), true, 0));
        }
        let mut v = named("Chronicle of Atzoatl", "ITEM", None);
        v["areaLevel"] = json!(83);
        assert_eq!(asked(&data, "VIRTUAL_ITEM", &v).unwrap().area_level, Some(83.));
    }
    #[test]
    fn by_name_poe1() { by_name(Game::Poe1, ("Headhunter", "Leather Belt"), ("Vaal Regalia", ItemCategory::BodyArmour), "Arc") }
    #[test]
    fn by_name_poe2() { by_name(Game::Poe2, ("Headhunter", "Heavy Belt"), ("Sapphire Ring", ItemCategory::Ring), "Arc") }

    /// From a tool a base is searched at once, and poe.ninja's price doesn't stand in for listings.
    fn searches(game: Game, base: &str, coin: &str, cx: &mut TestAppContext) {
        for (name, wanted) in [(base, false), (base, true), (coin, false), (coin, true)] {
            let v = named(name, "ITEM", None);
            let text = format!("Item Class: Stackable Currency\nRarity: Currency\n{name}\n--------\nStack Size: 1/1\n");
            let o = open_made(game, move |data| if name == base { asked(data, "VIRTUAL_ITEM", &v) } else { asked(data, &text, &Value::Null) }.unwrap(), empty(), |p, _| p, cx);
            let itself = o.panel.read_with(o.cx, |p, _| { p.kit.set_player(woke_choices::Choices::read(&json!({}), game == Game::Poe2)); p.searches_itself(wanted) });
            assert_eq!(itself, wanted, "{name}, {wanted}");
        }
    }
    #[gpui::test]
    fn searches_poe1(cx: &mut TestAppContext) { searches(Game::Poe1, "Vaal Regalia", "Divine Orb", cx) }
    #[gpui::test]
    fn searches_poe2(cx: &mut TestAppContext) { searches(Game::Poe2, "Sapphire Ring", "Divine Orb", cx) }
}

/// Items by name in the tools' own windows (`woke_ui::parts::item`).
mod by_name {
    use super::*;
    use crate::item_menu::Names;
    use crate::ties::{MenuTies, Ties, Undo};
    use gpui::{App, IntoElement, Pixels, Point, Render, Window, div, point, prelude::*, px};
    use std::cell::RefCell;
    use std::rc::Rc;
    use woke_ui::parts::item::{self, Is, Items, Named};
    use woke_ui::parts::popup::{Did, Entry, Popups, item as line};
    use woke_ui::parts::on;

    type Log = Rc<RefCell<Vec<String>>>;
    struct Menu(Log);
    impl Menu { fn say(&self, t: String) { self.0.borrow_mut().push(t) } }
    impl MenuTies for Menu {
        fn stash(&self, name: &str) { self.say(format!("stash {name}")) }
        fn search_keys(&self) -> Option<String> { None }
        fn search(&self, _: &str, _: &mut App) {}
        fn check(&self, i: woke_core::ParsedItem, listing: Option<String>, _: Point<Pixels>, _: &mut App) { self.say(format!("check {}{}", i.info.ref_name, listing.map_or(String::new(), |l| format!(" of {l}")))) }
        fn trade(&self, url: &str, _: &mut App) { self.say(format!("trade {url}")) }
        fn wiki(&self, _: &str, _: &mut App) {}
        fn lookup(&self, _: &'static str, _: &str, _: &mut App) {}
        fn watched(&self, _: &str, _: &str, _: &str) -> Option<bool> { Some(false) }
        fn menu_hint(&self) -> bool { false }
        fn menu_known(&self, _: &mut App) {}
        fn watch(&self, kind: &str, name: &str, variant: &str, on: bool, _: &mut App) -> Undo {
            self.say(format!("watch {kind}/{name}/{variant} {on}"));
            let log = self.0.clone();
            Rc::new(move |_| log.borrow_mut().push("undone".into()))
        }
    }
    struct Host(Entity<Popups>);
    impl Render for Host { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().child(self.0.clone()) } }

    struct Tip(gpui::AnyView);
    impl Render for Tip { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().child(self.0.clone()) } }

    /// Its market and data are lent as the app does.
    fn lent(game: Game, cx: &mut TestAppContext) -> (Rc<Names>, Log) {
        let o = open(game, &item(game, if game == Game::Poe2 { "RareItem" } else { "rare-ring" }), empty(), |p, _| p, cx);
        let (kit, market) = o.panel.read_with(o.cx, |p, _| (p.kit.clone(), p.market.clone()));
        let log = Log::default();
        let menu = Rc::new(Menu(log.clone()));
        let data = kit.data.clone();
        o.cx.update(|_, cx| cx.set_global(Ties { market, sources: None, kit: Some(kit), menu: Some(menu), stash: None, files: None, bosses: Default::default() }));
        (Rc::new(Names { data, league: "Standard".into() }), log)
    }

    #[gpui::test]
    fn each_game_knows_its_own(cx: &mut TestAppContext) {
        let (one, _) = lent(Game::Poe1, cx);
        assert!(one.is(Is::Unique, "Windscream") && one.is(Is::Unique, "Foulborn Mageblood") && one.is(Is::Gem, "Empower Support") && one.is(Is::Card, "The Doctor") && one.is(Is::Item, "Titan Greaves"));
        assert!(!one.is(Is::Item, "Windscream") && !one.is(Is::Item, "Iron Rune") && !one.is(Is::Unique, "Doom Fang"));
        assert_eq!(one.bases("Windscream"), ["Reinforced Greaves"]);
        assert!(one.bases("Titan Greaves").is_empty());
        let (two, _) = lent(Game::Poe2, cx);
        assert!(two.is(Is::Item, "Iron Rune") && !two.is(Is::Card, "The Doctor") && two.is(Is::Unique, "Mageblood"));
        assert!(!two.bases("Mageblood").is_empty() && two.bases("Mageblood") != one.bases("Mageblood"), "{:?} {:?}", two.bases("Mageblood"), one.bases("Mageblood"));
        // What the windows ask changes with the game.
        item::set(Some(one));
        assert!(item::is(Is::Card, "The Doctor"));
        item::set(Some(two));
        assert!(!item::is(Is::Card, "The Doctor") && item::is(Is::Item, "Iron Rune"));
        item::set(None);
        assert!(!item::is(Is::Item, "Iron Rune"));
    }
    /// Briarpatch is a unique and a gem in PoE 2: what the list says it is decides.
    #[gpui::test]
    fn the_kind_settles_a_name_that_is_two_things(cx: &mut TestAppContext) {
        let (two, _) = lent(Game::Poe2, cx);
        assert!(two.is(Is::Unique, "Briarpatch") && two.is(Is::Gem, "Briarpatch"));
        let art = |k: Option<&'static str>| two.picture(&Named::new("Briarpatch").kind(k)).unwrap();
        assert_ne!(art(Some("SkillGem")), art(None));
        assert_eq!(art(Some("UniqueArmour")), art(None));
    }
    /// The game's data has no picture of a Viscera: PoE 1's list from poe.ninja does.
    #[gpui::test]
    fn a_picture_the_data_lacks(cx: &mut TestAppContext) {
        let head = Named::new("Al-Hezmin's Head");
        let (one, _) = lent(Game::Poe1, cx);
        let art = one.picture(&head.clone().kind(Some("Viscera"))).unwrap();
        assert!(art.starts_with("https://web.poecdn.com/gen/image/") && art.ends_with("VisceraAlHezminsHead.png"), "{art}");
        assert_eq!(one.picture(&Named::new("Nothing like it").kind(Some("Viscera"))), None);
        let (two, _) = lent(Game::Poe2, cx);
        assert_eq!(two.picture(&head.kind(Some("Viscera"))), None);
    }
    /// A row's own lines stand in its tooltip, of an item the data knows and of one it doesn't.
    #[gpui::test]
    fn a_rows_note_is_in_its_tooltip(cx: &mut TestAppContext) {
        for (game, name) in [(Game::Poe1, "Windscream"), (Game::Poe2, "Iron Rune"), (Game::Poe1, "Nothing like it")] {
            let (names, _) = lent(game, cx);
            woke_ui::places::on();
            let (_, cx) = cx.add_window_view(|w, cx| Tip(names.tip(&Named::new(name).note("Few sales\nLast 7 days"), w, cx)));
            cx.run_until_parked();
            let all = woke_ui::places::taken();
            for line in ["Few sales", "Last 7 days"] { assert!(all.iter().any(|w| w.iter().any(|p| p.0 == line)), "{name}: {all:?}") }
        }
    }

    fn the_menu_works(game: Game, name: &'static str, kind: &'static str, cx: &mut TestAppContext) {
        let (names, log) = lent(game, cx);
        woke_ui::places::on();
        let (host, cx) = cx.add_window_view(|_, cx| Host(cx.new(|_| Popups::alone())));
        let popups = host.read_with(cx, |h, _| h.0.clone());
        let notes: Rc<RefCell<Vec<(String, Option<on_undo::Undo>)>>> = Rc::default();
        let heard = notes.clone();
        let _sub = cx.update(|_, cx| cx.subscribe(&popups, move |_, d: &Did, _| heard.borrow_mut().push((d.0.to_string(), d.1.clone()))));
        let (l, p) = (log.clone(), popups.clone());
        let of = Named::new(name).kind(Some(kind));
        let press = |cx: &mut VisualTestContext, button: &'static str| {
            let (l, of) = (l.clone(), of.clone());
            cx.update(|w, cx| names.menu(&of, vec![Entry::from(line("Hide it", on(move |(), _, _| l.borrow_mut().push("hidden".into()))))], point(px(40.), px(40.)), &p, w, cx));
            cx.run_until_parked();
            let (all, scale) = (woke_ui::places::taken()[0].clone(), cx.update(|w, _| w.scale_factor()));
            let [x, y, w, h] = all.iter().rev().find(|a| a.0 == button).unwrap_or_else(|| panic!("no {button}: {all:?}")).1;
            cx.simulate_click(point(px((x + w / 2) as f32 / scale), px((y + h / 2) as f32 / scale)), Default::default());
            assert!(!p.read_with(cx, |p, _| p.any()), "{button} closes it");
        };
        press(cx, "Price");
        press(cx, "Trade");
        press(cx, "Stash");
        press(cx, "Watch");
        let said = notes.borrow().last().cloned().unwrap();
        assert_eq!(said.0, format!("Watching {name} in Market"));
        cx.update(|w, cx| said.1.unwrap()((), w, cx));
        press(cx, "Copy");
        assert_eq!(cx.read_from_clipboard().and_then(|c| c.text()).as_deref(), Some(name));
        let got = log.borrow().clone();
        assert_eq!((got[0].as_str(), got[2].as_str(), got[3].as_str(), got[4].as_str()), (format!("check {name}").as_str(), format!("stash {name}").as_str(), format!("watch {kind}/{name}/ true").as_str(), "undone"));
        assert!(got[1].starts_with(if game == Game::Poe2 { "trade https://www.pathofexile.com/trade2/search/poe2/Standard" } else { "trade https://www.pathofexile.com/trade/search/Standard" }), "{}", got[1]);
        // Its tooltip draws.
        cx.update(|w, cx| { names.tip(&Named::new(name).kind(Some(kind)), w, cx); });
    }
    /// "Price check" on a listing of yours: the check knows which it is, one of any other item doesn't.
    #[gpui::test]
    fn a_check_knows_your_listing(cx: &mut TestAppContext) {
        for (game, name) in [(Game::Poe1, "Orb of Annulment"), (Game::Poe2, "Orb of Annulment")] {
            let (names, log) = lent(game, cx);
            let (_, cx) = cx.add_window_view(|_, cx| Host(cx.new(|_| Popups::alone())));
            let text = format!("Item Class: Stackable Currency\nRarity: Currency\n{name}");
            let check = |cx: &mut VisualTestContext, id: Option<&str>| cx.update(|w, cx| names.check(&text, id, point(px(40.), px(40.)), w, cx));
            assert!(check(cx, Some("u1")) && check(cx, None));
            assert_eq!(*log.borrow(), [format!("check {name} of u1"), format!("check {name}")]);
        }
    }
    /// A sold gem the data doesn't know says its level and quality, one it does its own text.
    #[gpui::test]
    fn an_unknown_gem_says_what_the_row_does(cx: &mut TestAppContext) {
        for (game, known) in [(Game::Poe1, "Empower Support"), (Game::Poe2, "Fireball")] {
            for (name, says) in [("Gem of Nowhere", true), (known, false)] {
                let (names, _) = lent(game, cx);
                woke_ui::places::on();
                let of = Named::new(name).kind(Some("SkillGem")).instead("Level: 20\nQuality: +20%");
                let (_, cx) = cx.add_window_view(|w, cx| Tip(names.tip(&of, w, cx)));
                let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
                let has = |t: &str, all: &[Vec<woke_ui::places::Place>; 2]| all.iter().any(|w| w.iter().any(|p| p.0 == t));
                loop {
                    cx.run_until_parked();
                    cx.update(|w, _| w.refresh());
                    cx.run_until_parked();
                    let all = woke_ui::places::taken();
                    if !says || has("Quality: +20%", &all) { assert!(says || !has("Quality: +20%", &all), "{name}: {all:?}"); break }
                    assert!(std::time::Instant::now() < end, "{name}: {all:?}");
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
            }
        }
    }
    mod on_undo { pub type Undo = woke_ui::parts::On<()>; }
    #[gpui::test]
    fn the_menu_works_poe1(cx: &mut TestAppContext) { the_menu_works(Game::Poe1, "Windscream", "UniqueArmour", cx) }
    #[gpui::test]
    fn the_menu_works_poe2(cx: &mut TestAppContext) { the_menu_works(Game::Poe2, "Iron Rune", "Runes", cx) }
}

/// Another league is picked in the app while a check is there: it stays the check it was, as in today's app.
mod leagues {
    use super::*;
    use woke_net::table::local::Results;
    use crate::numbers::{End2, NumberBox};
    use serde_json::{Value, json};
    use std::sync::Mutex;

    const ELSEWHERE: &str = "Elsewhere";
    type Asked = Arc<Mutex<Vec<String>>>;

    /// The site's answers allow a lot, so a quick test isn't told to wait.
    fn room(status: u16, body: Value) -> Result<Response, String> {
        let mut answer = super::json(status, body)?;
        answer.headers = woke_net::http::Headers::new([("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", "100:60:60"), ("X-Rate-Limit-Ip-State", "1:60:0")]);
        Ok(answer)
    }
    /// Twenty for sale at 1 to 20 divines, and each search's address.
    fn sells() -> (Trade, Asked) {
        let asked = Asked::default();
        let log = asked.clone();
        (Arc::new(move |req| {
            if req.path.contains("/search/") {
                log.lock().unwrap().push(req.path.to_string());
                return room(200, json!({ "id": "Q", "total": 20, "result": (0..20).map(|i| format!("row{i}")).collect::<Vec<_>>() }));
            }
            if req.path.contains("/exchange/") { log.lock().unwrap().push(req.path.to_string()); return room(200, json!({ "id": "Q", "total": 0, "result": {} })) }
            let Some(ids) = req.path.split("/fetch/").nth(1) else { return room(200, json!({})) };
            room(200, json!({ "result": ids.split('?').next().unwrap().split(',').map(|id| json!({
                "id": id, "item": { "ilvl": 84, "identified": true }, "listing": {
                    "indexed": "2026-12-24T01:00:00Z", "price": { "type": "~price", "amount": id[3..].parse::<u32>().unwrap() + 1, "currency": "divine" },
                    "account": { "name": format!("{id}#1234"), "lastCharacterName": id, "online": {} }, "whisper": "@x hi" }
            })).collect::<Vec<_>>() }))
        }), asked)
    }
    /// The app goes to a league: its prices, then the check is told.
    fn go(o: &mut Open, game: Game, league: &'static str) {
        let of = if game == Game::Poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 };
        o.panel.update(o.cx, |p, cx| {
            let prices = p.market.as_ref().unwrap().prices.clone();
            prices.play(&woke_settings::played::Played::new(of, league));
            p.set_league(league, None, Arc::new(["Standard".into(), ELSEWHERE.into()]), cx);
        });
        o.cx.run_until_parked();
    }
    fn who(o: &Open) -> String { o.panel.read_with(o.cx, |p, _| p.who(false).0.to_string()) }
    fn rated(o: &Open) -> bool { o.panel.read_with(o.cx, |p, _| p.listings.as_ref().unwrap().rated) }

    fn it_stays(game: Game, name: &str, cx: &mut TestAppContext) {
        let (site, asked) = sells();
        let mut o = open(game, &item(game, name), site, |p, _| p, cx);
        let row = o.panel.read_with(o.cx, |p, _| p.stats().iter().find(|s| s.head().roll.is_some()).unwrap().head().id);
        let (first, typed) = (NumberBox::Row(row, End2::Min), Some(3.));
        o.panel.update(o.cx, |p, cx| { p.set_number(first, typed, cx); p.row_mut(row).unwrap().disabled = false; p.changed(cx) });
        o.step("search");
        o.until("twenty listings", |p, _| p.settled() && p.loaded() == 20);
        assert!(rated(&o), "a divine has a worth here");
        // Edited since: these listings are of the rows before.
        o.panel.update(o.cx, |p, cx| p.set_number(NumberBox::Row(row, End2::Max), Some(900.), cx));
        let of = |p: &Panel| (p.body(), p.number(first), p.number(NumberBox::Row(row, End2::Max)), p.row(row).unwrap().disabled, p.loaded(), p.listings.as_ref().map(|l| (matches!(l.now, Results::Current), l.asked.clone())));
        let was = o.panel.read_with(o.cx, |p, _| of(p));
        assert_eq!((was.1, was.2, was.3), (typed, Some(900.), false));
        go(&mut o, game, ELSEWHERE);
        o.cx.executor().advance_clock(Duration::from_secs(5));
        o.cx.run_until_parked();
        assert_eq!(o.panel.read_with(o.cx, |p, _| of(p)), was, "ticks, numbers and listings");
        assert_eq!(asked.lock().unwrap().len(), 1, "nothing is searched by itself");
        assert_eq!((o.panel.read_with(o.cx, |p, _| p.title.clone()), who(&o)), (ELSEWHERE.into(), "Merchant Only, Standard".into()));
        assert!(!rated(&o), "a divine of the other league weighs nothing here");
        // Its own next search is still in the league it was checked in.
        o.step("search");
        let log = asked.clone();
        o.until("the listings again", move |p, _| p.settled() && p.loaded() == 20 && log.lock().unwrap().len() == 2);
        assert!(asked.lock().unwrap()[1].ends_with("/Standard"), "{asked:?}");
        // Picked in its menu it goes along, and that searches.
        o.panel.update(o.cx, |p, cx| p.search_in(ELSEWHERE, cx));
        let log = asked.clone();
        o.until("the listings there", move |p, _| p.settled() && p.loaded() == 20 && log.lock().unwrap().len() == 3);
        assert!(asked.lock().unwrap().last().unwrap().ends_with("/Elsewhere"), "{asked:?}");
        assert_eq!((who(&o), o.panel.read_with(o.cx, |p, _| p.number(first))), ("Merchant Only".into(), typed));
    }
    #[gpui::test]
    fn it_stays_poe1(cx: &mut TestAppContext) { it_stays(Game::Poe1, "rare-ring", cx) }
    #[gpui::test]
    fn it_stays_poe2(cx: &mut TestAppContext) { it_stays(Game::Poe2, "RareItem", cx) }

    /// Shut while its league came back: the prices weren't told, so it has to know that its listings were weighed without.
    #[gpui::test]
    fn one_that_was_shut_knows_it_was_weighed_without_prices(cx: &mut TestAppContext) {
        for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareItem")] {
            let mut o = open(game, &item(game, name), sells().0, |p, _| p, cx);
            let weighed = |o: &Open| o.panel.read_with(o.cx, |p, _| p.is_weighed());
            assert!(!weighed(&o), "no listings");
            o.step("search");
            o.until("twenty listings", |p, _| p.settled() && p.loaded() == 20);
            assert!(weighed(&o));
            go(&mut o, game, ELSEWHERE);
            assert!(weighed(&o), "without prices, and there are none");
            let of = if game == Game::Poe2 { woke_settings::Game::Poe2 } else { woke_settings::Game::Poe1 };
            o.panel.read_with(o.cx, |p, _| p.market.as_ref().unwrap().prices.play(&woke_settings::played::Played::new(of, "Standard")));
            o.until("the prices of its league", |p, _| !p.market.as_ref().unwrap().prices.book().is_empty());
            assert!(!weighed(&o));
            o.panel.update(o.cx, |p, cx| p.prices_changed(cx));
            assert!(weighed(&o) && rated(&o));
        }
    }
    /// A check's own strip is worked out from the prices, also when its listings have no need to be weighed again.
    #[gpui::test]
    fn the_nightmare_strip_goes_and_comes_with_the_prices(cx: &mut TestAppContext) {
        let mut o = open(Game::Poe1, &item(Game::Poe1, "map-nightmare-330"), sells().0, |p, _| p, cx);
        o.until("its worth", |p, _| p.maps.nightmare.is_some());
        o.step("search");
        o.until("twenty listings", |p, _| p.settled() && p.loaded() == 20);
        go(&mut o, Game::Poe1, ELSEWHERE);
        assert!(o.panel.read_with(o.cx, |p, _| p.maps.nightmare.is_none()), "the worth of the league before");
        // The prices come while it is shut.
        o.until("the prices there", |p, _| !p.market.as_ref().unwrap().prices.book().is_empty());
        o.panel.update(o.cx, |p, cx| p.back_again(cx));
        o.until("its worth there", |p, _| p.maps.nightmare.is_some());
        assert!(!rated(&o));
    }

    const ORB: &str = "Item Class: Stackable Currency\nRarity: Currency\nOrb of Annulment\n--------\nStack Size: 1/20\n";
    /// poe.ninja's price is of the league picked, so a check in another one has none.
    #[gpui::test]
    fn poe_ninjas_price_goes_and_comes_with_its_league(cx: &mut TestAppContext) {
        for game in [Game::Poe1, Game::Poe2] {
            let (site, asked) = sells();
            let mut o = open(game, ORB, site, |p, _| p, cx);
            let found = |p: &Panel| p.parts.as_ref().unwrap().about.found().is_some();
            assert!(o.panel.read_with(o.cx, |p, _| found(p)));
            go(&mut o, game, ELSEWHERE);
            assert!(!o.panel.read_with(o.cx, |p, _| found(p)));
            assert!(asked.lock().unwrap().is_empty(), "nothing is asked by itself: {asked:?}");
            // In its own menu the league with prices is picked: they show again.
            go(&mut o, game, "Standard");
            o.until("the prices again", |p, _| found(p));
            o.panel.update(o.cx, |p, cx| p.search_in(ELSEWHERE, cx));
            assert!(!o.panel.read_with(o.cx, |p, _| found(p)), "searched elsewhere than poe.ninja's prices are of");
            assert_eq!(o.panel.read_with(o.cx, |p, _| p.who(true).0.to_string()), "Online, Elsewhere");
            o.panel.update(o.cx, |p, cx| p.search_in("Standard", cx));
            assert!(o.panel.read_with(o.cx, |p, _| found(p)));
        }
    }

    /// The bar for what you have for sale is of the league picked, and no rank of another league's listings is saved in it.
    #[gpui::test]
    fn what_you_have_for_sale_is_of_the_league_picked(cx: &mut TestAppContext) {
        for (game, name, dir) in [(Game::Poe1, "rare-ring", "net-worth"), (Game::Poe2, "RareItem", "net-worth-poe2")] {
            let text = item(game, name);
            let (own, base) = crate::listed_rules::names(&text).unwrap();
            let mine = |id: &str| json!({ "id": id, "at": 1000, "name": own, "typeLine": base.unwrap_or(own), "baseType": base.unwrap_or(own), "frameType": 2, "icon": "", "stack": 1, "price": { "amount": 9, "currency": "divine" }, "tab": { "name": "Sell", "x": 2, "y": 0 } });
            let of = |league: &str, all: Value| (format!("{dir}/{league}-pending"), json!({ "league": league, "readAt": 5000, "listings": all, "firstSeen": {} }));
            let files: Arc<Mutex<std::collections::HashMap<String, Value>>> = Arc::new(Mutex::new([of("Standard", json!([mine("a"), mine("b")])), of(ELSEWHERE, json!([mine("c")]))].into()));
            let shelf = files.clone();
            let docs: crate::docs::Shelf = Arc::new(move |op, args| {
                let at = format!("{}/{}", args["collection"].as_str().unwrap_or(""), args["key"].as_str().unwrap_or(""));
                let mut files = shelf.lock().unwrap();
                Some(match op { "doc-get" | "doc-get-strict" => files.get(&at).cloned().unwrap_or_default(), "doc-put" => { files.insert(at, args["value"].clone()); json!(true) } "trade-history" => json!({ "sales": [] }), _ => json!({ "off": true }) })
            });
            let mut o = open(game, &text, sells().0, move |p, _| p.with_docs(docs, true), cx);
            o.until("your two", |p, _| p.listed_copies() == 2);
            o.step("search");
            o.until("twenty listings", |p, _| p.settled() && p.loaded() == 20);
            go(&mut o, game, ELSEWHERE);
            o.until("your one there", |p, _| p.listed_copies() == 1);
            o.step("listed-pick=0");
            o.cx.executor().advance_clock(Duration::from_secs(5));
            o.cx.run_until_parked();
            assert!(!files.lock().unwrap().contains_key(&format!("{dir}/{ELSEWHERE}-cheapest")), "no rank among another league's listings");
            // Back again: both copies, the one picked before, the typed price, and no rank of old listings saved anew.
            let file = format!("{dir}/Standard-cheapest");
            go(&mut o, game, "Standard");
            o.until("your two again", |p, _| p.listed_copies() == 2);
            o.until("the prices", |p, _| !p.market.as_ref().unwrap().prices.book().is_empty());
            o.panel.update(o.cx, |p, cx| p.prices_changed(cx));
            o.step("listed-pick=1");
            o.step("listed-type=33");
            let all = files.clone();
            o.until("its rank", |_, _| all.lock().unwrap().get(&file).is_some_and(|d| !d["checks"]["b"].is_null()));
            let kept = files.lock().unwrap()[&file].clone();
            go(&mut o, game, ELSEWHERE);
            o.until("your one there again", |p, _| p.listed_copies() == 1);
            go(&mut o, game, "Standard");
            o.until("your two once more", |p, _| p.listed_copies() == 2);
            o.until("the prices once more", |p, _| !p.market.as_ref().unwrap().prices.book().is_empty());
            o.panel.update(o.cx, |p, cx| p.prices_changed(cx));
            o.cx.executor().advance_clock(Duration::from_secs(5));
            o.cx.run_until_parked();
            assert_eq!((o.panel.read_with(o.cx, |p, cx| p.listed_picked(cx)), &files.lock().unwrap()[&file]), ((Some("b".into()), Some(33.)), &kept));
        }
    }
}

/// Every menu of the check over the empty screen.
mod beside {
    use super::*;
    /// A menu that is open, and the empty screen behind the check: the first press there shuts the menu, the next one leaves.
    struct Beside { panel: Entity<Panel>, focus: gpui::FocusHandle, leaves: usize }
    impl gpui::Render for Beside {
        fn render(&mut self, _: &mut gpui::Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
            use gpui::prelude::*;
            gpui::div().track_focus(&self.focus).size_full().relative().child(woke_ui::beside::starts())
                .child(gpui::div().id("ground").absolute().size_full().on_mouse_down(gpui::MouseButton::Left, cx.listener(|s, _, _, cx| if !woke_ui::beside::shut_one(cx) { s.leaves += 1 })))
                .child(gpui::div().absolute().top_0().left_0().w(gpui::px(520.)).h(gpui::px(900.)).occlude().child(self.panel.clone()))
        }
    }
    impl Open<'_> {
        pub(crate) fn shuts_beside(self, what: &str, is_open: impl Fn(&Panel) -> bool) {
            self.shuts(what, |o| o.panel.read_with(o.cx, |p, _| is_open(p)))
        }
        fn shuts(mut self, what: &str, is_open: impl Fn(&mut Self) -> bool) {
            let empty = gpui::point(gpui::px(1900.), gpui::px(850.));
            let panel = self.panel.clone();
            self.cx.simulate_resize(gpui::size(gpui::px(2000.), gpui::px(900.)));
            // Else no box hears that it lost the keyboard.
            self.cx.update(|w, _| w.activate_window());
            let screen = self.cx.update(|w, cx| w.replace_root(cx, |_, cx| Beside { panel: panel.clone(), focus: cx.focus_handle(), leaves: 0 }));
            self.cx.run_until_parked();
            assert!(is_open(&mut self), "{what} is open");
            for leaves in [0, 1] {
                self.cx.simulate_mouse_move(empty, None, gpui::Modifiers::none());
                self.cx.simulate_click(empty, gpui::Modifiers::none());
                self.cx.run_until_parked();
                let open = is_open(&mut self);
                assert_eq!((open, screen.read_with(self.cx, |s, _| s.leaves)), (false, leaves), "{what}, press {}", leaves + 1);
            }
        }
    }
    fn every_menu_shuts_alone(game: Game, cx: &mut TestAppContext) {
        let poe2 = game == Game::Poe2;
        let (rare, magic, map) = if poe2 { ("RareItem", "MagicRingLifeCast", "RareWaystoneT15Corrupted") } else { ("rare-ring", "magic-ring", "map-rare-t16") };
        type Is = fn(&Panel) -> bool;
        let menus: [(&str, &str, Is); 10] = [
            ("menu=", rare, |p| p.menu.is_some()), ("group=", rare, |p| p.adding.menu.is_some()), ("online", rare, |p| p.online.is_some()),
            ("look", rare, |p| !p.frame_shut()), ("league", rare, |p| !p.frame_shut()), ("magic-menu", magic, |p| p.magic_menu.is_some()),
            ("map=kinds", map, |p| p.maps.kinds_open), ("map=list", map, |p| p.maps.picking.is_some()), (if poe2 { "map=save=Mine" } else { "map=farm-menu=Any" }, map, |p| p.maps.menu.is_some()), ("unit", rare, |p| p.parts.as_ref().is_some_and(|p| p.unit_menu.is_some())),
        ];
        for (step, name, is) in menus {
            // Only PoE 1's maps are of a kind.
            if poe2 && step == "map=kinds" { continue }
            let mut o = open(game, &item(game, name), empty(), |p, _| p, cx);
            o.step(step);
            // PoE 2's farming buttons are the saved ones alone.
            if step == "map=save=Mine" { o.step("map=farm-menu=Mine") }
            o.shuts_beside(&format!("{game:?} {step}"), is);
        }
        let o = open(game, &item(game, rare), empty(), |p, _| p, cx);
        let at = gpui::point(gpui::px(40.), gpui::px(40.));
        o.panel.update(o.cx, |p, cx| p.open_name_menu(&crate::item_menu::Named::Item("Mageblood".into()), at, cx));
        o.shuts_beside("an item's own menu", |p| p.item_menu.is_some());
        let o = open(game, &item(game, map), empty(), |p, _| p, cx);
        o.panel.update(o.cx, |p, cx| { p.maps.menu = Some(crate::maps::MapMenu::Profiles(at)); cx.notify() });
        o.shuts_beside("a map's menu", |p| p.maps.menu.is_some());
    }
    #[gpui::test]
    fn every_menu_shuts_alone_poe1(cx: &mut TestAppContext) {
        every_menu_shuts_alone(Game::Poe1, cx);
        let mut o = open(Game::Poe1, &item(Game::Poe1, "unique-forbidden-flame-unnatural-strength"), empty(), |p, _| p, cx);
        o.until("the classes", |p, _| p.has_classes());
        o.panel.update(o.cx, |p, cx| { p.picking.class_open = true; cx.notify() });
        o.shuts_beside("the list of classes", |p| p.picking.class_open);
    }
    /// A list under a box: it shuts as the box loses the keyboard, a draw after the press.
    #[gpui::test]
    fn the_lists_under_a_box_shut_alone(cx: &mut TestAppContext) {
        for (game, name) in [(Game::Poe1, "rare-ring"), (Game::Poe2, "RareItem")] {
            let mut o = open(game, &item(game, name), empty(), |p, _| p, cx);
            o.step("type=life");
            o.shuts(&format!("{game:?}: the mods found"), |o| o.panel.update_in(o.cx, |p, w, cx| p.finds_mods(w, cx)));
        }
        let text = std::fs::read_to_string(fixtures().join("pickers/poe1/cluster-large-fire.txt")).unwrap();
        let mut o = open(Game::Poe1, &text, empty(), |p, _| p, cx);
        o.step("cluster");
        o.shuts_beside("the kinds of cluster jewel", |p| p.cluster.is_some());
    }
    #[gpui::test]
    fn every_menu_shuts_alone_poe2(cx: &mut TestAppContext) { every_menu_shuts_alone(Game::Poe2, cx) }
}

mod map_search {
    use super::*;
    use woke_price::maps::board::Facts;
    use woke_price::{AddedModKind, CorruptedSearch};

    fn blank<'a>(game: Game, cx: &'a mut TestAppContext) -> Open<'a> {
        let name = if game == Game::Poe2 { "Waystone (Tier 15)" } else { "Map" };
        let sent = serde_json::json!({ "rawText": "VIRTUAL_ITEM", "info": { "refName": name, "namespace": "ITEM", "unique": null } });
        open_made(game, |data| crate::by_name::asked(data, "VIRTUAL_ITEM", &sent).unwrap(), empty(), |p, _| p, cx)
    }
    fn board(o: &Open) -> std::rc::Rc<Facts> { o.panel.read_with(o.cx, |p, _| p.maps.board.clone().expect("the box")) }
    fn press(o: &mut Open, what: &'static str) {
        let at = o.cx.debug_bounds(what).unwrap_or_else(|| panic!("no {what}")).center();
        o.cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
        o.cx.simulate_click(at, gpui::Modifiers::none());
        o.cx.run_until_parked();
    }
    /// Picked in Ctrl search it opens on the box, and every part of it does its work.
    fn a_blank_one_can_be_filled(game: Game, cx: &mut TestAppContext) {
        let mut o = blank(game, cx);
        o.cx.simulate_resize(gpui::size(gpui::px(520.), gpui::px(1400.)));
        o.cx.run_until_parked();
        let poe2 = game == Game::Poe2;
        // PoE 2 starts with no farming button.
        if poe2 { assert!(o.cx.debug_bounds("farm-0").is_none()); o.step("map=tile=Rarity"); o.step("map=save=Rare"); o.step("map=goal=Rare") }
        for part in ["map-board", "farm-0", "save-template", "add-map-mod", "my-unwanted", "many-mods"] { assert!(o.cx.debug_bounds(part).is_some(), "{part}") }
        assert!(o.cx.debug_bounds("map-head").is_none() && o.cx.debug_bounds("mod-list").is_none());
        press(&mut o, "farm-0");
        assert!(board(&o).farms[0].on && board(&o).tiles.iter().any(|t| t.on));
        // The buttons are one joined bar, and a number is one line, asked for or not.
        let mut at = |what: &'static str| o.cx.debug_bounds(what).unwrap_or_else(|| panic!("no {what}"));
        let (bar, first, save) = (at(if poe2 { "farm-bar-1" } else { "farm-bar-0" }), at("farm-0"), at("save-template"));
        assert!(first.origin.y == save.origin.y && bar.contains(&first.center()) && bar.contains(&save.center()));
        for label in ["Rarity", "Pack"] { assert!(at(label).size.height <= gpui::px(27.), "{label}: {:?}", at(label)) }
        // The list stays open while mods are put on both sides, with the numbers in sight.
        press(&mut o, "add-map-mod");
        assert!(o.cx.debug_bounds("mod-list").is_some() && o.cx.debug_bounds("farm-0").is_none() && o.cx.debug_bounds("Rarity").is_some());
        // It goes by the number searched for; in PoE 1 by name.
        assert_eq!(o.cx.debug_bounds("listed-adds-0").is_some(), poe2);
        press(&mut o, "mod-sort-1");
        assert_eq!(o.panel.read_with(o.cx, |p, _| p.maps.picking.as_ref().map(|p| p.sort())), Some(woke_price::maps::catalog::Sort::of(poe2)[1]));
        press(&mut o, "listed-set-0");
        press(&mut o, "listed-set-3");
        assert_eq!((board(&o).must.len(), board(&o).never.len()), (1, 1));
        assert!(o.cx.debug_bounds("mod-list").is_some());
        // The other button moves it, the cross takes it out.
        press(&mut o, "must-set-1");
        assert_eq!((board(&o).must.len(), board(&o).never.len()), (0, 2));
        press(&mut o, "never-drop-0");
        assert_eq!(board(&o).never.len(), 1);
        press(&mut o, "shut-list");
        press(&mut o, "many-mods");
        assert_eq!((board(&o).many, o.panel.read_with(o.cx, |p, _| p.preset().filters.corrupted.unwrap().search)), (Some(true), CorruptedSearch::Any));
        o.step("map=save=Mine");
        let b = board(&o);
        assert!(b.farms.last().unwrap().on && b.farms.last().unwrap().name == "Mine");
        if poe2 { press(&mut o, "farm-1") } else { o.step("map=goal=Any") }
        assert!(poe2 || board(&o).farms.iter().any(|f| f.on));
        assert_eq!((board(&o).never.len(), board(&o).many), (1, Some(true)), "what you put in by hand stays");
        o.step("map=goal=Mine");
        assert_eq!((board(&o).never.len(), board(&o).many), (1, Some(true)));
    }
    #[gpui::test]
    fn a_blank_one_can_be_filled_poe1(cx: &mut TestAppContext) { a_blank_one_can_be_filled(Game::Poe1, cx) }
    #[gpui::test]
    fn a_blank_one_can_be_filled_poe2(cx: &mut TestAppContext) { a_blank_one_can_be_filled(Game::Poe2, cx) }

    fn drag(o: &mut Open, from: gpui::Point<gpui::Pixels>, by: f32) {
        let (left, none) = (gpui::MouseButton::Left, gpui::Modifiers::none());
        o.cx.simulate_mouse_move(from, None, none);
        o.cx.simulate_mouse_down(from, left, none);
        for part in [0.5, 1.] { o.cx.simulate_mouse_move(from + gpui::point(gpui::px(by * part), gpui::px(0.)), left, none) }
        o.cx.simulate_mouse_up(from + gpui::point(gpui::px(by), gpui::px(0.)), left, none);
        o.cx.run_until_parked();
    }
    /// A number drags past the map's own, on from off too; few values go slower. A press on Search bulk's number searches, a drag changes it.
    fn numbers_drag(game: Game, name: &str, label: &'static str, cx: &mut TestAppContext) {
        let mut o = open(game, &item(game, name), empty(), |p, _| p, cx);
        o.cx.simulate_resize(gpui::size(gpui::px(crate::WIDTH), gpui::px(1400.)));
        o.cx.run_until_parked();
        assert!(o.panel.read_with(o.cx, |p, _| p.searches().len() == 1), "no Pseudo and Bulk");
        let tile = |o: &Open, l: &str| board(o).tiles.iter().find(|t| t.label == l).cloned().unwrap();
        let end = |o: &mut Open, l: &'static str| { let b = o.cx.debug_bounds(l).unwrap(); b.bottom_right() - gpui::point(gpui::px(22.), gpui::px(11.)) };
        let was = tile(&o, label);
        let from = if was.on { was.min.unwrap() } else { was.value.unwrap() };
        let at = end(&mut o, label);
        drag(&mut o, at, 160.);
        assert_eq!((tile(&o, label).on, tile(&o, label).min), (true, Some(from + 40.)), "{game:?}");
        if game == Game::Poe2 {
            let at = end(&mut o, "Revives");
            drag(&mut o, at, 60.);
            assert_eq!(tile(&o, "Revives").min, Some(3.));
            drag(&mut o, at, 400.);
            assert_eq!(tile(&o, "Revives").min, Some(6.));
        }
        let at = o.cx.debug_bounds("bulk-least").unwrap().center();
        drag(&mut o, at, 36.);
        assert_eq!(o.panel.read_with(o.cx, |p, _| (p.kit.maps.bulk_least(), p.listings.is_some())), (8, false), "{game:?}");
        o.cx.simulate_click(at, gpui::Modifiers::none());
        o.until("the search", |p, _| p.settled() && p.is_bulk());
        // Nothing was found: it says what to lower.
        o.cx.run_until_parked();
        assert!(o.cx.debug_bounds("lower-first").is_some(), "{game:?}");
    }
    #[gpui::test]
    fn numbers_drag_poe1(cx: &mut TestAppContext) { numbers_drag(Game::Poe1, "map-rare-t16-330", "Drops", cx) }
    #[gpui::test]
    fn numbers_drag_poe2(cx: &mut TestAppContext) { numbers_drag(Game::Poe2, "RareWaystoneT15Corrupted", "Waystones", cx) }

    /// A white one opened on Bulk, the switch that's gone: it asks for nothing but the map.
    fn a_white_one_opens_plain(game: Game, text: &str, cx: &mut TestAppContext) {
        let o = open(game, text, empty(), |p, _| p, cx);
        assert_eq!(o.panel.read_with(o.cx, |p, _| (p.searches(), p.maps.plain)), (vec!["filters.preset_pseudo"], false), "{game:?}");
        assert!(board(&o).tiles.iter().all(|t| !t.on), "{game:?}");
        assert_eq!(board(&o).must.len() + board(&o).never.len(), 0, "{game:?}");
    }
    #[gpui::test]
    fn a_white_one_opens_plain_poe1(cx: &mut TestAppContext) { a_white_one_opens_plain(Game::Poe1, "Item Class: Maps\nRarity: Normal\nMap (Tier 16)\n--------\nMap Tier: 16\n--------\nItem Level: 84\n", cx) }
    #[gpui::test]
    fn a_white_one_opens_plain_poe2(cx: &mut TestAppContext) { a_white_one_opens_plain(Game::Poe2, "Item Class: Waystones\nRarity: Normal\nWaystone (Tier 15)\n--------\nWaystone Tier: 15\n--------\nItem Level: 79\n", cx) }

    /// A Tier 16 can't have eight mods: not offered there.
    #[gpui::test]
    fn eight_mods_is_not_offered_on_a_tier_16(cx: &mut TestAppContext) {
        let mut o = blank(Game::Poe2, cx);
        assert!(o.cx.debug_bounds("many-mods").is_some());
        o.panel.update(o.cx, |p, cx| p.set_number(crate::numbers::NumberBox::Head(crate::numbers::Num::MapTier, false), Some(16.), cx));
        o.cx.run_until_parked();
        assert!(o.cx.debug_bounds("many-mods").is_none());
    }

    /// A mod rated while the list shows the unwanted ones joins it, and one click puts it in Never.
    fn rating_reaches_the_list(game: Game, cx: &mut TestAppContext) {
        let mut o = blank(game, cx);
        o.step("map=list=Rated bad");
        let before = board(&o).unwanted.0;
        o.step("map=bad=Chilled Ground");
        assert_eq!(board(&o).unwanted, (before + 1, before + 1));
        o.step("map=unwanted");
        let b = board(&o);
        assert!(b.unwanted.1 == 0 && b.never.iter().any(|r| r.text.contains("Chilled Ground")));
        let all = o.panel.read_with(o.cx, |p, _| p.preset().filters.added_mods.iter().all(|m| m.kind == AddedModKind::Explicit && !m.trade_id.is_empty()));
        assert!(all && b.must.is_empty());
    }
    #[gpui::test]
    fn rating_reaches_the_list_poe1(cx: &mut TestAppContext) { rating_reaches_the_list(Game::Poe1, cx) }
    #[gpui::test]
    fn rating_reaches_the_list_poe2(cx: &mut TestAppContext) { rating_reaches_the_list(Game::Poe2, cx) }
}
mod waystones {
    use super::super::numbers::{Num, NumberBox};
    use super::*;
    use woke_price::CorruptedSearch;

    /// A clean Tier 15 raised to 16 looks for Tier 16s, which are all corrupted.
    #[gpui::test]
    fn the_name_and_the_corrupted_chip_follow_the_tier(cx: &mut TestAppContext) {
        let text = item(Game::Poe2, "RareWaystoneT15Corrupted").replace('\r', "");
        let clean = text.trim_end().trim_end_matches("--------\nCorrupted").to_owned();
        for (text, below) in [(clean, CorruptedSearch::NotCorrupted), (text, CorruptedSearch::Any)] {
            let o = open(Game::Poe2, &text, empty(), |p, _| p, cx);
            let says = |o: &Open| o.panel.read_with(o.cx, |p, _| (p.heading().to_string(), p.preset().filters.corrupted.unwrap().search));
            assert_eq!(says(&o), ("Waystone (Tier 15)".into(), below));
            let tier = NumberBox::Head(Num::MapTier, false);
            // 17 is over the highest there is.
            for (typed, name, corrupted) in [(17., "Waystone (Tier 16)", CorruptedSearch::Any), (3., "Waystone (Tier 3)", below)] {
                o.panel.update(o.cx, |p, cx| p.set_number(tier, Some(typed), cx));
                assert_eq!(says(&o), (name.into(), corrupted));
            }
            o.panel.update(o.cx, |p, cx| p.switch_num(Num::MapTier, cx));
            assert_eq!(says(&o), ("Waystone".into(), below));
        }
    }
}
