//! The client against a stand-in site and a clock the tests move.

use woke_settings::played::Played;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_net::client::{Clock, Search};
use woke_net::http::{Headers, Request, Response, Transport};
use woke_net::prices::book::Query;
use woke_net::prices::history::{History, NinjaItem};
use woke_net::prices::store::Prices;
use woke_net::prices::unid::{Next, Quote, Quotes};
use woke_net::prices::units::Rates;
use woke_net::prices::worth::Worth;
use woke_net::trade::bulk::BulkQuery;
use woke_net::trade::search::{ListingQuery, ListingSearch, View};
use woke_net::{Client, ClientOptions};

const START: f64 = 1_797_854_400_000.0;

/// Sleeping moves it; nothing really waits.
#[derive(Clone, Default)]
struct FakeClock(Arc<AtomicU64>);
impl FakeClock {
    fn forward(&self, ms: u64) {
        self.0.fetch_add(ms, Ordering::SeqCst);
    }
}
impl Clock for FakeClock {
    fn now(&self) -> f64 {
        self.0.load(Ordering::SeqCst) as f64
    }
    fn wall(&self) -> f64 {
        START + self.now()
    }
    fn sleep(&self, ms: f64) {
        self.forward(ms.ceil() as u64);
        std::thread::yield_now();
    }
}

type Answer = Box<dyn Fn(&Request) -> Response + Send + Sync>;

#[derive(Clone)]
struct Site {
    asked: Arc<Mutex<Vec<String>>>,
    answer: Arc<Mutex<Answer>>,
}
impl Site {
    fn answers(&self, f: impl Fn(&Request) -> Response + Send + Sync + 'static) {
        *self.answer.lock().unwrap() = Box::new(f);
    }
    fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
    fn count(&self, part: &str) -> usize {
        self.asked().iter().filter(|p| p.contains(part)).count()
    }
}
impl Transport for Site {
    fn send(&self, req: &Request) -> Result<Response, String> {
        self.asked.lock().unwrap().push(format!("{}{}", req.host, req.path));
        Ok(self.answer.lock().unwrap()(req))
    }
}

fn ok(body: Value) -> Response {
    // Loose limits, so only the first request is held to one in five seconds.
    let headers = [("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", "100:10:60"), ("X-Rate-Limit-Ip-State", "1:10:0")];
    Response { status: 200, headers: Headers::new(headers), body: body.to_string().into_bytes() }
}
fn refused(seconds: &str) -> Response {
    Response { status: 429, headers: Headers::new([("Retry-After", seconds)]), body: b"{}".to_vec() }
}

fn rig(poe2: bool) -> (Client, Site, FakeClock) {
    let site = Site { asked: Arc::default(), answer: Arc::new(Mutex::new(Box::new(|_| ok(json!({}))))) };
    let clock = FakeClock::default();
    let options = ClientOptions { poe2, ..Default::default() };
    (Client::with(options, Box::new(site.clone()), Box::new(clock.clone())), site, clock)
}

/// A search of `ids` listings, each from its own seller unless `sellers` caps them.
fn trade_site(ids: usize, sellers: usize) -> impl Fn(&Request) -> Response + Send + Sync {
    move |req| {
        if req.body.is_some() {
            return ok(json!({ "id": "Q", "total": ids + 5, "result": (0..ids).map(|i| format!("i{i}")).collect::<Vec<_>>() }));
        }
        let list = req.path.split("/fetch/").nth(1).and_then(|p| p.split('?').next()).unwrap_or("");
        let result: Vec<Value> = list
            .split(',')
            .map(|id| {
                let n: usize = id[1..].parse().unwrap();
                json!({ "id": id, "item": { "ilvl": 80 }, "listing": {
                    "indexed": "2026-12-21T11:00:00Z",
                    "price": { "amount": n + 1, "currency": "chaos" },
                    "account": { "name": format!("s{}", n % sellers), "lastCharacterName": "c", "online": {} }
                } })
            })
            .collect();
        ok(json!({ "result": result }))
    }
}

fn query(item: u64, name: &str) -> ListingQuery {
    ListingQuery {
        search: Search { body: json!({ "query": { "name": name } }), league: "Covens".into(), ..Default::default() },
        item,
        currency: None,
        collapse_merchant: true,
        sellers_once: false,
        same: Arc::new(|_, _| true),
    }
}

fn until<T>(what: &str, mut get: impl FnMut() -> Option<T>) -> T {
    let end = Instant::now() + Duration::from_secs(10);
    while Instant::now() < end {
        if let Some(v) = get() {
            return v;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    panic!("never: {what}");
}
fn settled(s: &ListingSearch) -> View {
    until("the search ends", || Some(s.view()).filter(|v| !v.fetching))
}

struct Folder(PathBuf);
impl Folder {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("woke-net-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Folder(dir)
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn opens_with_two_pages_and_loads_more_on_a_click() {
    let (client, site, _) = rig(false);
    site.answers(trade_site(45, 1000));
    let s = ListingSearch::new(&client, || {});
    s.search(query(1, "a"));
    let v = settled(&s);
    assert_eq!((v.listings.len(), v.more_pages, v.left_to_load, v.source_capped), (20, true, 25, true), "{:?}", v.error);
    assert_eq!(v.listings.iter().map(|l| l.price_amount).collect::<Vec<_>>(), (1..=20).map(f64::from).collect::<Vec<_>>());

    assert_eq!(s.load_more(2, |_| false).wait(), Ok(None));
    let v = settled(&s);
    assert_eq!((v.listings.len(), v.left_to_load), (40, 5));
    assert_eq!(s.load_more(2, |_| false).wait(), Ok(None));
    assert_eq!((settled(&s).listings.len(), settled(&s).more_pages), (45, false));
    assert_eq!((site.count("/search/"), site.count("/fetch/")), (1, 5));

    // The same search again: kept answers, nothing sent.
    s.search(query(1, "a"));
    assert_eq!(settled(&s).listings.len(), 20);
    assert_eq!(site.asked().len(), 6);
}

#[test]
fn keeps_loading_while_few_rows_show() {
    let (client, site, _) = rig(false);
    // One seller, listing the same thing at a price each: a row each, but one seller.
    site.answers(trade_site(60, 1));
    let s = ListingSearch::new(&client, || {});
    s.search(query(1, "a"));
    assert_eq!(settled(&s).listings.len(), 60);
    assert_eq!(s.grouped().len(), 60);
}

#[test]
fn a_wait_keeps_this_items_listings() {
    let (client, site, clock) = rig(false);
    site.answers(trade_site(20, 1000));
    let s = ListingSearch::new(&client, || {});
    s.search(query(1, "a"));
    assert_eq!(settled(&s).listings.len(), 20);
    clock.forward(60_000);

    site.answers(|_| refused("30"));
    s.search(query(1, "b"));
    let v = settled(&s);
    assert_eq!(v.limit_wait.as_deref(), Some("Retry after 30 seconds"));
    assert_eq!((v.listings.len(), v.limit_old, v.error), (20, true, None));
    let sent = site.asked().len();

    // Another item: nothing of the first one's comes back, and nothing is sent.
    s.search(query(2, "c"));
    let v = settled(&s);
    assert!(v.limit_wait.is_some() && v.listings.is_empty());
    assert_eq!(site.asked().len(), sent);

    clock.forward(31_000);
    site.answers(trade_site(20, 1000));
    s.search(query(2, "c"));
    let v = settled(&s);
    assert_eq!((v.listings.len(), v.limit_wait, v.limit_old), (20, None, false));
}

#[test]
fn the_sites_own_error_shows() {
    let (client, site, _) = rig(false);
    site.answers(|_| ok(json!({ "error": { "code": 2, "message": "Invalid query" } })));
    let s = ListingSearch::new(&client, || {});
    s.search(query(1, "a"));
    assert_eq!(settled(&s).error.as_deref(), Some("Invalid query"));
}

#[test]
fn pricier_adds_what_is_new() {
    let (client, site, _) = rig(true);
    site.answers(trade_site(10, 1000));
    let s = ListingSearch::new(&client, || {});
    s.search(query(1, "a"));
    assert_eq!(settled(&s).listings.len(), 10);
    assert_eq!(s.load_pricier(query(1, "a"), 10.0).wait(), Ok(Some("none".into())));
    site.answers(trade_site(16, 1000));
    assert_eq!(s.load_pricier(query(1, "a"), 11.0).wait(), Ok(None));
    assert_eq!(settled(&s).listings.len(), 16);
    assert!(site.asked().iter().all(|p| p.starts_with("www.pathofexile.com/api/trade2/")));
}

#[test]
fn a_replaced_bulk_search_is_not_sent() {
    let (client, site, _) = rig(false);
    // Tight limits: the second waits its turn behind the first.
    site.answers(|_| {
        let headers = Headers::new([("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", "1:5:60"), ("X-Rate-Limit-Ip-State", "1:5:0")]);
        Response { status: 200, headers, body: json!({ "id": "Q", "total": 0, "result": {} }).to_string().into_bytes() }
    });
    let q = |want: &str| BulkQuery { want: want.into(), have: vec!["chaos".into()], league: "Covens".into(), ..Default::default() };
    assert!(client.bulk(q("a"), false).wait().is_ok());
    let now = client.bulk(q("b"), false).wait().unwrap_err();
    assert!(now.starts_with("Retry after "), "{now}");
    let held = client.bulk(q("c"), true);
    held.cancel();
    let _ = held.wait();
    assert!(site.count("/exchange/") <= 2);
    // An app's own search waits instead of failing.
    assert!(client.bulk(q("d"), true).wait().is_ok());
}

const BLOB: &str = r#"{"currencyOverviews":[{"type":"Currency","lines":[{"name":"Divine Orb","chaos":180,"graph":[0,1,2,2,3,4,5]}]}],"itemOverviews":[]}"#;

#[test]
fn prices_load_and_outlive_a_failure() {
    let (client, site, clock) = rig(false);
    let dir = Folder::new("prices");
    let text = |_: &Request| Response { status: 200, headers: Headers::default(), body: BLOB.as_bytes().to_vec() };
    site.answers(text);
    let p = Prices::new(&client, dir.0.clone(), dir.0.clone(), || {});
    p.want();
    p.play(&Played::new(woke_settings::Game::Poe1, "Covens"));
    until("prices", || p.book().divine);
    until("loaded", || (!p.is_loading()).then_some(()));
    assert_eq!(p.book().find(&Query::item("Divine Orb")).map(|f| f.row.chaos), Some(180.0));
    p.want();
    assert_eq!(site.asked().len(), 1, "fresh prices are not asked for again");

    clock.forward(32 * 60_000);
    site.answers(|_| Response { status: 503, ..Default::default() });
    p.want();
    until("the second download", || (site.asked().len() == 2 && !p.is_loading()).then_some(()));
    assert_eq!(p.book().divine, Some(180.0));
    p.want();
    assert_eq!(site.asked().len(), 2, "a failure waits a minute");

    p.play(&Played::new(woke_settings::Game::Poe1, "Standard"));
    assert_eq!(p.book().divine, None, "another league's prices go at once");
    p.play(&Played::new(woke_settings::Game::Poe1, ""));
    until("idle", || p.book().is_empty().then_some(()));
}

#[test]
fn daily_history_is_asked_for_once_a_day() {
    let (client, site, clock) = rig(false);
    let dir = Folder::new("history");
    let h = History::new(&client, &dir.0);
    let item = |id: &str| NinjaItem { league: "Covens".into(), kind: "UniqueArmour".into(), id: id.into(), poe2: false };
    site.answers(|_| refused("1"));
    assert_eq!(h.league_prices(item("a")).wait(), Err("poe.ninja answered 429".into()));
    assert_eq!(h.league_prices(item("b")).wait(), Err("poe.ninja paused for 60 s".into()));
    assert_eq!(site.asked().len(), 1);
    clock.forward(61_000);

    // Neither endpoint knows it: no prices, and that is kept too.
    site.answers(|_| Response { status: 404, ..Default::default() });
    assert_eq!(h.league_prices(item("a")).wait(), Ok(vec![]));
    assert_eq!(site.asked().len(), 3);
    let again = History::new(&client, &dir.0);
    assert_eq!(again.league_prices(item("a")).wait(), Ok(vec![]));
    assert_eq!(site.asked().len(), 3);
    clock.forward(24 * 3_600_000);
    assert_eq!(again.league_prices(item("a")).wait(), Ok(vec![]));
    assert_eq!(site.asked().len(), 5);
}

/// A divine at 200 chaos, with these beside it.
fn worth(others: &[(&str, f64)]) -> Worth { Worth { rates: Rates { divine: Some(200.0), ..Default::default() }, other: others.iter().map(|o| (o.0.into(), o.1)).collect() } }
#[test]
fn unid_quotes_take_turns() {
    let mut q = Quotes::new(Default::default(), START);
    q.request("Covens", worth(&[]), &["A", "B"], START);
    q.ask("Covens", worth(&[]), "C", START);
    let look = |n: &str| Next::LookUp { league: "Covens".into(), name: n.into(), worth: worth(&[]) };
    assert_eq!(q.next(START), look("C"));
    assert_eq!(q.next(START), Next::Nothing, "one at a time");
    let quote = |chaos| Quote { chaos, listings: 3.0, ts: START };
    q.done("Covens", "C", Ok(quote(Some(50.0))), START);
    assert_eq!(q.next(START + 4000.0), Next::Wait(6000.0));
    assert_eq!(q.next(START + 10_000.0), look("A"));
    q.done("Covens", "A", Err("Retry after 60 seconds".into()), START + 10_000.0);
    assert_eq!(q.next(START + 11_000.0), Next::Wait(59_000.0));
    assert_eq!(q.next(START + 70_000.0), look("B"));
    q.done("Covens", "B", Ok(quote(None)), START + 70_000.0);
    assert_eq!(q.get("Covens", None, "C", START).and_then(|q| q.chaos), Some(50.0));
    assert!(q.none_listed("Covens", "B", START + 1000.0) && q.get("Covens", None, "B", START).is_none());
    // Just failed, or just answered: not asked again yet.
    q.request("Covens", worth(&[]), &["A", "B", "C"], START + 80_000.0);
    assert_eq!(q.next(START + 90_000.0), Next::Nothing);
    q.request("Covens", worth(&[]), &["A"], START + 320_000.0);
    assert!(q.is_pending("A"));
    q.ask("Standard", worth(&[]), "D", START + 320_000.0);
    assert!(!q.is_pending("A") && q.is_pending("D"), "another league's questions go");
}

#[test]
fn leagues_of_both_games() {
    let (client, site, _) = rig(false);
    site.answers(|_| ok(json!([{ "id": "Standard", "realm": "pc", "rules": [] }, { "id": "Covens", "realm": "pc", "rules": [], "startAt": "2026-11-13T19:00:00Z" }])));
    let list = client.leagues().wait().expect("leagues");
    assert!(list.iter().any(|l| l.id == "Covens" && l.start_at.is_some()));
    assert_eq!(site.asked(), ["www.pathofexile.com/api/leagues?type=main&realm=pc"]);
    site.answers(|_| ok(json!([])));
    assert!(client.leagues().wait().is_err());
}

#[test]
fn cluster_prices_at_most_hourly() {
    let (client, site, clock) = rig(false);
    site.answers(|_| ok(json!({ "lines": [] })));
    let told = Arc::new(AtomicU64::new(0));
    let heard = told.clone();
    let c = woke_net::prices::clusters::Clusters::new(&client, move || { heard.fetch_add(1, Ordering::SeqCst); });
    assert!(c.page("Covens").is_none());
    let page = until("the page", || c.page("Covens"));
    assert_eq!(&*page, r#"{"lines":[]}"#);
    until("word of it", || (told.load(Ordering::SeqCst) == 1).then_some(()));
    clock.forward(30 * 60 * 1000);
    assert!(c.page("Covens").is_some());
    assert_eq!(site.asked(), ["poe.ninja/poe1/api/economy/stash/current/item/overview?league=Covens&type=ClusterJewel"]);
    // An hour on it's asked for again, the old page staying meanwhile.
    clock.forward(31 * 60 * 1000);
    assert!(c.page("Covens").is_some());
    until("a second page", || (told.load(Ordering::SeqCst) == 2).then_some(()));
    // Another league never shows this one's.
    site.answers(|_| refused("60"));
    assert!(c.page("Standard").is_none());
    until("a third request", || (site.count("Standard") == 1).then_some(()));
    std::thread::sleep(Duration::from_millis(20));
    assert!(c.page("Standard").is_none());
    assert_eq!(site.count("Standard"), 1, "a failed try waits");
}

// ---- a page's own trade calls ----

use woke_net::client::{Asker, Trade, Watch};
#[derive(Default)]
struct Seen(Mutex<Vec<String>>);
impl Watch for Seen {
    fn started(&self) -> u64 {
        self.0.lock().unwrap().push("start".into());
        7
    }
    fn ended(&self, token: u64, reply: Option<(Trade, u16, &Headers)>, price_check: bool, item: Option<&str>) {
        self.0.lock().unwrap().push(format!("{token} {:?} {price_check} {item:?}", reply.map(|r| (r.0, r.1))));
    }
}

#[test]
fn a_pages_trade_calls_share_the_price_checks_count() {
    for poe2 in [false, true] {
        let (client, site, clock) = rig(poe2);
        let seen = Arc::new(Seen::default());
        client.watch(seen.clone());
        let path = if poe2 { "/api/trade2/search/poe2/X" } else { "/api/trade/search/X" };
        assert_eq!(Trade::of(path), Some(Trade::Search));
        let tight = |n: u32| {
            let state = format!("{n}:300:0");
            Response { status: 200, headers: Headers::new([("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", "3:300:60"), ("X-Rate-Limit-Ip-State", &state)]), body: b"{\"id\":\"a\",\"result\":[],\"total\":0}".to_vec() }
        };
        let count = AtomicU64::new(0);
        site.answers(move |_| tight(count.fetch_add(1, Ordering::SeqCst) as u32 + 1));
        let page = |who: &Asker| client.pass(Trade::Search, &Request::post("www.pathofexile.com", path, "{}".into()), who).unwrap();
        assert_eq!(page(&Asker { price_check: false, item: Some("Rare belts".into()) }).status, 200);
        clock.forward(5000);
        // The price check's own is the second of three.
        client.search(Search { body: json!({ "query": {} }), league: "X".into(), ..Default::default() }).wait().unwrap();
        assert_eq!(page(&Asker::default()).status, 200);
        // The fourth would be refused: it isn't sent, and says how long.
        let no = page(&Asker::default());
        assert_eq!((no.status, site.asked().len()), (429, 3));
        assert!(no.headers.get("retry-after").unwrap().parse::<f64>().unwrap() > 200.0);
        // And the price check waits for the page's too.
        assert!(client.search(Search { body: json!({ "query": {} }), league: "Y".into(), ..Default::default() }).wait().unwrap_err().starts_with("Retry after"));
        let card = client.traffic().card(woke_net::trade::allowance::Kind::Search).unwrap();
        assert_eq!(card.types.iter().map(|t| (t.label.as_str(), t.n)).collect::<Vec<_>>(), [("Rare belts", 1)]);
        assert_eq!(*seen.0.lock().unwrap(), ["start", "7 Some((Search, 200)) false Some(\"Rare belts\")", "start", "7 Some((Search, 200)) true None", "start", "7 Some((Search, 200)) false None"]);
    }
}

#[test]
fn a_refusal_reaches_the_page_as_the_site_sent_it() {
    let (client, site, _) = rig(false);
    site.answers(|_| refused("30"));
    let got = client.pass(Trade::Exchange, &Request::post("www.pathofexile.com", "/api/trade/exchange/X", "{}".into()), &Asker::default()).unwrap();
    assert_eq!((got.status, got.headers.get("retry-after").as_deref()), (429, Some("30")));
    let next = client.pass(Trade::Exchange, &Request::post("www.pathofexile.com", "/api/trade/exchange/X", "{}".into()), &Asker::default()).unwrap();
    assert_eq!((next.status, next.headers.get("retry-after").as_deref(), site.asked().len()), (429, Some("30"), 1));
    for not in ["/api/trade/data/leagues", "/api/trade/whisper", "/api/leagues", "/api/trade2x/search/a"] { assert_eq!(Trade::of(not), None, "{not}") }
}

#[test]
fn a_game_started_again_still_owes_the_site_its_wait() {
    for (before, after) in [(false, false), (true, true), (false, true), (true, false)] {
        let (_, site, clock) = rig(before);
        let owed = woke_net::Owed::default();
        let client = |poe2| Client::owing(ClientOptions { poe2, ..Default::default() }, Box::new(site.clone()), Box::new(clock.clone()), owed.clone());
        let ask = |c: &Client| c.search(Search { body: json!({ "query": {} }), league: "X".into(), ..Default::default() }).wait();
        site.answers(|_| refused("30"));
        assert!(ask(&client(before)).is_err());
        site.answers(|_| ok(json!({ "id": "Q", "total": 0, "result": [] })));
        let again = client(after);
        clock.forward(10_000);
        assert!(ask(&again).unwrap_err().starts_with("Retry after"));
        assert_eq!(site.asked().len(), 1);
        clock.forward(25_000);
        assert!(ask(&again).is_ok());
    }
}

/// PoE 2 asks mostly in exalts; an orb with no price known counts for nothing.
#[test]
fn unid_listings_in_chaos_divines_and_exalts() {
    let at = |amount: f64, currency: &str| woke_net::trade::listing::Listing { price_amount: amount, price_currency: currency.into(), ..Default::default() };
    let all = [at(90.0, "chaos"), at(2.0, "exalted"), at(1.0, "divine"), at(5.0, "regal")];
    let quote = |exalt, min| woke_net::prices::unid::quote(&all, &Worth { rates: Rates { exalt, ..worth(&[]).rates }, ..worth(&[("exalted", 8.0), ("regal", 1.0)]) }, min);
    // PoE 1 has no rate for exalts there, though they have a price.
    assert_eq!([quote(Some(50.0), 3), quote(None, 2), quote(None, 3)], [Some(100.0), Some(145.0), None]);
    assert_eq!(woke_net::prices::unid::quote(&all, &Worth::default(), 2), None);
}

#[test]
fn every_reader_of_poe_ninja_shares_its_pages_and_its_pause() {
    let (client, site, clock) = rig(false);
    let dir = Folder::new("overview");
    let ask = |of: &str, kind: &str| client.overview_text(&json!({ "of": of, "league": "Hardcore Covens", "type": kind })).map(|t| serde_json::from_str::<Value>(&t).unwrap());
    site.answers(|_| ok(json!({ "lines": [{ "id": 1 }] })));
    assert_eq!(ask("exchange", "Currency"), Ok(json!({ "page": { "lines": [{ "id": 1 }] } })));
    assert_eq!(site.asked(), ["poe.ninja/poe1/api/economy/exchange/current/overview?league=Hardcore%20Covens&type=Currency"]);
    ask("exchange", "Currency").unwrap();
    assert_eq!(site.asked().len(), 1, "the next tool has the same page");
    site.answers(|_| Response { status: 404, ..Default::default() });
    assert_eq!(ask("stash", "Scarab"), Ok(json!({ "none": true })));
    site.answers(|_| Response { status: 500, ..Default::default() });
    assert_eq!(ask("stash", "Scarab"), Err("poe.ninja answered 500".into()));

    site.answers(|_| refused("1"));
    assert_eq!(ask("stash", "UniqueArmour"), Ok(json!({ "wait": 60_000.0 })));
    // Nobody asks now, whatever it is about; what is kept is still there.
    let n = site.asked().len();
    let h = History::new(&client, &dir.0);
    assert_eq!(h.paused_for(), 60_000.0);
    let item = NinjaItem { league: "Covens".into(), kind: "UniqueArmour".into(), id: "a".into(), poe2: false };
    assert!(h.league_prices(item.clone()).wait().is_err() && ask("stash", "UniqueFlask").unwrap()["wait"].is_number());
    assert!(ask("exchange", "Currency").unwrap()["page"].is_object());
    assert_eq!(site.asked().len(), n);
    // Said again: twice as long. An answer ends it.
    clock.forward(61_000);
    assert_eq!(h.league_prices(item).wait(), Err("poe.ninja answered 429".into()));
    assert_eq!(h.paused_for(), 120_000.0);
    clock.forward(121_000);
    site.answers(|_| ok(json!({ "lines": [] })));
    ask("stash", "UniqueFlask").unwrap();
    site.answers(|_| refused("1"));
    assert_eq!(ask("stash", "UniqueMap"), Ok(json!({ "wait": 60_000.0 })));
}
