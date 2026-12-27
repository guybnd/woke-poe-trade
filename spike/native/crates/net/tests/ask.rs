//! The trade site saying nothing: Try again, whichever answer is first, and
//! giving up. The waits are short here; the app's are five and ten seconds.
use serde_json::json;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_net::client::{Clock, Search};
use woke_net::http::{Headers, Request, Response, Transport};
use woke_net::trade::ask::{AskAgain, NO_ANSWER, Patience, Stage};
use woke_net::trade::bulk::BulkQuery;
use woke_net::trade::search::{ListingQuery, ListingSearch, View};
use woke_net::{Client, ClientOptions};

/// Two hundred times as quick, so the site's rules don't hold the tests up.
struct Fast(Instant);
impl Clock for Fast {
    fn now(&self) -> f64 { self.0.elapsed().as_secs_f64() * 200_000. }
    fn wall(&self) -> f64 { 1_797_854_400_000. + self.now() }
    fn sleep(&self, ms: f64) { std::thread::sleep(Duration::from_secs_f64(ms / 200_000.)) }
}
/// Every request waits here for the test's answer.
#[derive(Clone, Default)]
struct Site(Arc<Mutex<Vec<(String, Sender<Response>)>>>);
impl Transport for Site {
    fn send(&self, req: &Request) -> Result<Response, String> {
        let (tell, wait) = channel();
        self.0.lock().unwrap().push((req.path.clone(), tell));
        wait.recv().map_err(|_| "The request failed".into())
    }
}
impl Site {
    fn count(&self) -> usize { self.0.lock().unwrap().len() }
    fn at(&self, i: usize) -> Sender<Response> {
        until("a request", || (self.count() > i).then_some(()));
        self.0.lock().unwrap()[i].1.clone()
    }
    fn answer(&self, i: usize, r: Response) { self.at(i).send(r).unwrap() }
    /// The connection breaks.
    fn fail(&self, i: usize) { self.at(i); let dead = channel().0; self.0.lock().unwrap()[i].1 = dead; }
}
fn until<T>(what: &str, mut get: impl FnMut() -> Option<T>) -> T {
    let end = Instant::now() + Duration::from_secs(10);
    while Instant::now() < end {
        if let Some(v) = get() { return v }
        std::thread::sleep(Duration::from_millis(2));
    }
    panic!("never: {what}");
}
fn ok(body: serde_json::Value) -> Response {
    Response { status: 200, headers: Headers::new([("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", "100:10:60"), ("X-Rate-Limit-Ip-State", "1:10:0")]), body: body.to_string().into_bytes() }
}
fn found(ids: usize) -> Response { ok(json!({ "id": "Q", "total": ids, "result": (0..ids).map(|i| format!("i{i}")).collect::<Vec<_>>() })) }
fn page(from: usize, n: usize) -> Response {
    ok(json!({ "result": (from..from + n).map(|i| json!({ "id": format!("i{i}"), "item": { "ilvl": 80 }, "listing": {
        "indexed": "2026-12-21T11:00:00Z", "price": { "amount": i + 1, "currency": "chaos" }, "account": { "name": format!("s{i}"), "lastCharacterName": "c", "online": {} } } })).collect::<Vec<_>>() }))
}
const AGAIN: Duration = Duration::from_millis(80);
const LIMIT: Duration = Duration::from_millis(500);
fn rig(poe2: bool) -> (Client, Site) {
    let site = Site::default();
    let client = Client::with(ClientOptions { poe2, ..Default::default() }, Box::new(site.clone()), Box::new(Fast(Instant::now())));
    client.set_patience(Patience { again: AGAIN, limit: LIMIT });
    (client, site)
}
fn query(name: &str) -> ListingQuery {
    ListingQuery { search: Search { body: json!({ "query": { "name": name } }), league: "Covens".into(), ..Default::default() }, item: 1, currency: None, collapse_merchant: true, sellers_once: false, same: Arc::new(|_, _| true) }
}
fn settled(s: &ListingSearch) -> View { until("the search ends", || Some(s.view()).filter(|v| !v.fetching)) }

#[test]
fn the_apps_own_waits() {
    let p = Patience::default();
    assert_eq!((p.again, p.limit), (Duration::from_secs(5), Duration::from_secs(10)));
}

#[test]
fn asked_again_the_first_answer_counts() {
    for poe2 in [false, true] {
        let (client, site) = rig(poe2);
        let s = ListingSearch::new(&client, || {});
        s.search(query("a"));
        site.at(0);
        assert_eq!(s.stage(), Stage::Early);
        assert_eq!(s.ask_again(), Ok(()), "too early: a press does nothing");
        assert_eq!(site.count(), 1);
        until("Try again", || (s.stage() == Stage::Ready).then_some(()));
        s.ask_again().unwrap();
        assert_eq!(s.stage(), Stage::AskedAgain);
        site.at(1);
        // A second press sends nothing.
        s.ask_again().unwrap();
        site.answer(1, found(0));
        let v = settled(&s);
        assert_eq!((v.result.unwrap().total, v.no_answer, site.count()), (0., false, 2));
        // What the first one says now is about a question nobody waits for.
        let _ = site.at(0).send(found(9));
        std::thread::sleep(Duration::from_millis(30));
        assert_eq!(s.view().result.unwrap().total, 0.);
    }
}

#[test]
fn a_failure_waits_for_the_other_request() {
    let (client, site) = rig(false);
    let s = ListingSearch::new(&client, || {});
    s.search(query("a"));
    site.at(0);
    until("Try again", || (s.stage() == Stage::Ready).then_some(()));
    s.ask_again().unwrap();
    site.at(1);
    site.fail(1);
    std::thread::sleep(Duration::from_millis(30));
    assert!(s.view().fetching, "the first can still answer");
    site.answer(0, found(0));
    let v = settled(&s);
    assert_eq!((v.result.unwrap().total, v.error, v.no_answer), (0., None, false));
}

#[test]
fn nothing_at_all_is_said_and_never_asked_again_by_itself() {
    for poe2 in [false, true] {
        let (client, site) = rig(poe2);
        let s = ListingSearch::new(&client, || {});
        let began = Instant::now();
        s.search(query("a"));
        let v = settled(&s);
        assert!(began.elapsed() >= LIMIT, "{:?}", began.elapsed());
        assert!(v.no_answer && v.result.is_none());
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(site.count(), 1);
        // Trying again is a new search.
        s.try_again(query("a"));
        site.answer(1, found(0));
        let v = settled(&s);
        assert!(!v.no_answer && v.result.is_some());
    }
}

#[test]
fn asking_again_starts_the_ten_seconds_over() {
    let (client, site) = rig(false);
    let s = ListingSearch::new(&client, || {});
    let began = Instant::now();
    s.search(query("a"));
    site.at(0);
    until("late", || (began.elapsed() > LIMIT * 3 / 5).then_some(()));
    s.ask_again().unwrap();
    assert!(settled(&s).no_answer);
    assert!(began.elapsed() >= LIMIT * 8 / 5, "{:?}", began.elapsed());
}

#[test]
fn a_page_that_never_came_leaves_the_rows_and_can_be_asked_for() {
    let (client, site) = rig(false);
    let s = ListingSearch::new(&client, || {});
    s.search(query("a"));
    site.answer(0, found(60));
    site.answer(1, page(0, 10));
    let v = settled(&s);
    assert!(v.page_no_answer && !v.no_answer, "{:?}", (v.page_no_answer, v.no_answer));
    assert_eq!(v.listings.len(), 10);
    let asked = site.count();
    let _more = s.load_more(1, |_: &View| false);
    site.answer(asked, page(10, 10));
    until("the page", || (s.view().listings.len() == 20).then_some(()));
    assert!(!s.view().page_no_answer);
}

#[test]
fn the_bulk_exchange_waits_the_same() {
    for poe2 in [false, true] {
        let (client, site) = rig(poe2);
        let q = |have: &str| BulkQuery { want: "divine".into(), have: vec![have.into()], league: "Covens".into(), ..Default::default() };
        let again = AskAgain::default();
        let job = client.bulk_asked(q("chaos"), again.clone());
        site.at(0);
        until("Try again", || (again.stage() == Stage::Ready).then_some(()));
        again.press().unwrap();
        site.answer(1, ok(json!({ "id": "Q", "total": 0, "result": {} })));
        assert!(job.wait().is_ok());
        assert_eq!(again.stage(), Stage::Early);
        let silent = client.bulk_asked(q("exalted"), AskAgain::default());
        assert_eq!(silent.wait().map(|_| ()).unwrap_err(), NO_ANSWER);
    }
}

#[test]
fn no_place_under_the_sites_rules_sends_nothing() {
    let (client, site) = rig(false);
    // One request in fifteen minutes from now on.
    let tight = || Response { headers: Headers::new([("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", "2:900:60"), ("X-Rate-Limit-Ip-State", "1:900:0")]), ..found(0) };
    let s = ListingSearch::new(&client, || {});
    s.search(query("a"));
    site.answer(0, tight());
    settled(&s);
    s.search(query("b"));
    site.at(1);
    until("Try again", || (s.stage() == Stage::Ready).then_some(()));
    let refused = s.ask_again().unwrap_err();
    assert!(refused.starts_with("Retry after "), "{refused}");
    assert_eq!((site.count(), s.stage()), (2, Stage::Ready));
}
