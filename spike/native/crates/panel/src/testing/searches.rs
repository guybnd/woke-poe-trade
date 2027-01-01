//! A search the trade site doesn't answer, refuses or puts off.
use super::*;
use serde_json::json;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Sender, channel};
use woke_net::http::Headers;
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
    o.until("Try Again", |p, _| p.can_ask_again());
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

fn searched<'a>(game: Game, name: &str, site: Trade, cx: &'a mut TestAppContext) -> Open<'a> {
    let mut o = open(game, &item(game, name), site, |p, _| p, cx);
    o.step("search");
    o.until("twenty listings", |p, _| p.settled() && p.loaded() == 20);
    o
}

fn a_refused_search_says_the_sites_words(game: Game, name: &str, cx: &mut TestAppContext) {
    let site: Trade = Arc::new(|_| super::json(400, json!({ "error": { "code": 2, "message": "Query is too complex." } })));
    let mut o = open(game, &item(game, name), site, |p, _| p, cx);
    o.step("search");
    o.until("the error", |p, _| p.failure().is_some());
    assert_eq!(o.panel.read_with(o.cx, |p, _| p.failure()), Some("Query is too complex.".into()));
}

#[gpui::test]
fn a_refused_search_says_the_sites_words_poe1(cx: &mut TestAppContext) { a_refused_search_says_the_sites_words(Game::Poe1, "rare-ring", cx) }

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

/// A search told to wait, or not answered, over older listings: the one after it is Bulk or not as it was asked for, not as the older ones are looked at.
#[gpui::test]
fn a_search_put_off_stays_as_asked_poe1(cx: &mut TestAppContext) {
    for (silent, bulk) in [(false, true), (true, false)] {
        let said = format!("silent {silent}, bulk {bulk}");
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
        let mut o = searched(Game::Poe1, "rare-ring", site, cx);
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
