//! The listings: a row for each seller, who is asked, and pages the trade site refuses or breaks.
use super::*;
use crate::listings::Spot;
use serde_json::json;
use std::sync::atomic::{AtomicUsize, Ordering};
use woke_net::http::Headers;

/// Sixty for sale. `page` answers a page of listings in its own way, by which page it is.
fn sells(page: impl Fn(usize) -> Option<Result<Response, String>> + Send + Sync + 'static) -> (Trade, Arc<AtomicUsize>) { sold_by(|i| format!("row{i}"), page) }
/// `who`: whose each listing is.
fn sold_by(who: impl Fn(u32) -> String + Send + Sync + 'static, page: impl Fn(usize) -> Option<Result<Response, String>> + Send + Sync + 'static) -> (Trade, Arc<AtomicUsize>) {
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
                "account": { "name": format!("{}#1234", who(id[3..].parse().unwrap())), "lastCharacterName": id, "online": {} }, "whisper": "@x hi" }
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

/// The next item in the window, or another window: pages still waiting their turn aren't sent.
fn an_item_gone_asks_no_more_pages(game: Game, name: &str, cx: &mut TestAppContext) {
    // Nine of ten are one seller's: it loads on for more sellers, to the last page.
    let who = |i: u32| if i % 10 == 0 { format!("row{i}") } else { "one".into() };
    {
        let (site, pages) = sold_by(who, |_| None);
        let mut o = open(game, &item(game, name), site, |p, _| p, cx);
        o.step("search");
        o.until("all six pages", |_, _| pages.load(Ordering::Relaxed) == 6);
    }
    let (tell, wait) = std::sync::mpsc::channel::<()>();
    let wait = std::sync::Mutex::new(wait);
    let (site, pages) = sold_by(who, move |n| { if n == 0 { let _ = wait.lock().unwrap().recv(); } None });
    let mut o = open(game, &item(game, name), site, |p, _| p, cx);
    o.step("search");
    // These two go out together, and the second can be a while after the first on a busy machine.
    o.until("the first two pages asked for", |_, _| pages.load(Ordering::Relaxed) == 2);
    o.panel.update(o.cx, |p, _| p.listings = None);
    tell.send(()).unwrap();
    std::thread::sleep(Duration::from_millis(150));
    o.cx.run_until_parked();
    assert_eq!(pages.load(Ordering::Relaxed), 2);
}

#[gpui::test]
fn an_item_gone_asks_no_more_pages_poe1(cx: &mut TestAppContext) { an_item_gone_asks_no_more_pages(Game::Poe1, "rare-ring", cx) }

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
    o.until("Search Bulk", |p, _| p.settled() && p.is_bulk() && lines(p) == 4);
    assert_eq!(*asked.lock().unwrap(), [false, false], "{game:?}: offline sellers too");
}

#[gpui::test]
fn bulk_finds_who_has_more_poe1(cx: &mut TestAppContext) { bulk_finds_who_has_more(Game::Poe1, "map-rare-t16", cx) }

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

/// The currency chip: a search of its own once the clicks rest, kept by the arrow, Load More and the link. Going back to one just found asks nothing.
fn a_currency_is_searched_for(game: Game, name: &str, clicks: usize, coin: &'static str, cx: &mut TestAppContext) {
    let asked: Arc<std::sync::Mutex<Vec<String>>> = Arc::default();
    let log = asked.clone();
    let refuse = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let no = refuse.clone();
    let slow = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let holds = slow.clone();
    let site: Trade = Arc::new(move |req| {
        let mut answer = if req.path.contains("/search/") {
            let body: serde_json::Value = serde_json::from_str(req.body.as_deref().unwrap()).unwrap();
            let coin = body.pointer("/query/filters/trade_filters/filters/price/option").map_or("any", |o| o.as_str().unwrap()).to_owned();
            log.lock().unwrap().push(coin.clone());
            while holds.load(Ordering::Relaxed) { std::thread::sleep(Duration::from_millis(2)) }
            if no.load(Ordering::Relaxed) { return Ok(Response { status: 429, headers: Headers::new([("Retry-After", "60")]), body: vec![] }) }
            super::json(200, json!({ "id": format!("Q{coin}"), "total": 60, "result": (0..60).map(|i| format!("{coin}-{i}")).collect::<Vec<_>>() }))?
        } else {
            let Some(ids) = req.path.split("/fetch/").nth(1) else { return super::json(200, json!({})) };
            super::json(200, json!({ "result": ids.split('?').next().unwrap().split(',').map(|id| {
                let (coin, n) = id.split_once('-').unwrap();
                json!({ "id": id, "item": { "ilvl": 84, "identified": true }, "listing": { "indexed": "2026-12-24T01:00:00Z", "price": { "type": "~price", "amount": n.parse::<u32>().unwrap() + 20, "currency": if coin == "any" { "divine" } else { coin } },
                    "account": { "name": format!("{id}#1234"), "lastCharacterName": "x", "online": {} }, "whisper": "@x hi" } })
            }).collect::<Vec<_>>() }))?
        };
        answer.headers = Headers::new([("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", "100:60:60"), ("X-Rate-Limit-Ip-State", "1:60:0")]);
        Ok(answer)
    });
    let mut o = searched(game, name, site, cx);
    o.cx.simulate_resize(gpui::size(gpui::px(crate::WIDTH), gpui::px(1600.)));
    let click = |o: &mut Open, times: usize| {
        for _ in 0..times {
            o.cx.run_until_parked();
            let chip = o.cx.debug_bounds("coins").expect("the chip").center();
            o.cx.simulate_click(chip, gpui::Modifiers::none());
            o.cx.executor().advance_clock(Duration::from_millis(200));
        }
        o.cx.executor().advance_clock(Duration::from_secs(1));
        o.cx.run_until_parked();
    };
    let of = |p: &Panel, coin: &str, n: usize| p.settled() && p.loaded() == n && p.listings.as_ref().is_some_and(|l| !l.is_put_back() && l.loaded().iter().all(|x| x.price_currency == coin));
    let log = || asked.lock().unwrap().join(" ");
    let steps = if game == Game::Poe2 { 4 } else { 3 };
    std::thread::sleep(Duration::from_millis(100));
    o.panel.update(o.cx, |p, _| p.before_changes());
    click(&mut o, clicks);
    o.until("the currency's listings", |p, _| of(p, coin, 20));
    assert_eq!(log(), format!("any {coin}"), "{game:?}: one search for all the clicks");
    assert!(o.panel.read_with(o.cx, |p, _| p.trade_link()).unwrap().ends_with(&format!("/Q{coin}")), "{game:?}");
    // Ctrl + Z on a filter leaves it.
    o.panel.update(o.cx, |p, cx| {
        assert!(!p.is_changed());
        p.preset_mut().filters.trade.offline ^= true;
        p.changed(cx);
        assert!(p.undo_change(cx));
        let t = &p.preset().filters.trade;
        assert_eq!((t.offline, t.currency.as_deref()), (false, Some(coin)), "{game:?}");
    });
    // All the way round and back to the same: nothing to search for. On to Any and back: both are kept.
    click(&mut o, steps);
    click(&mut o, steps - clicks);
    o.until("any currency again", |p, _| of(p, "divine", 20));
    click(&mut o, clicks);
    o.until("the currency again", |p, _| of(p, coin, 20));
    assert_eq!(log(), format!("any {coin}"), "{game:?}: kept");
    more(&mut o);
    o.until("more in that currency", |p, _| of(p, coin, 40));
    std::thread::sleep(Duration::from_millis(100));
    o.panel.update(o.cx, |p, cx| p.refresh(cx));
    o.until("the arrow's listings", |p, _| of(p, coin, 20));
    assert_eq!(log(), format!("any {coin} {coin}"), "{game:?}: the arrow keeps it");
    // One more click before the answer, and told to wait: the listings from before both stay, and the link is of the new search.
    refuse.store(true, Ordering::Relaxed);
    slow.store(true, Ordering::Relaxed);
    std::thread::sleep(Duration::from_millis(100));
    for _ in 0..2 { click(&mut o, 1) }
    slow.store(false, Ordering::Relaxed);
    o.until("the wait", |p, _| p.settled() && p.listings.as_ref().is_some_and(|l| l.is_put_back()));
    assert!(o.panel.read_with(o.cx, |p, _| p.loaded()) == 20, "{game:?}");
    let (link, shown) = o.panel.read_with(o.cx, |p, _| (p.trade_link().unwrap(), p.coins().0));
    assert!(!link.contains(&format!("Q{coin}")) && shown == if game == Game::Poe2 { woke_net::table::currency::View::Exalted } else { woke_net::table::currency::View::All }, "{game:?}: {link}");
}

#[gpui::test]
fn a_currency_is_searched_for_poe1(cx: &mut TestAppContext) { a_currency_is_searched_for(Game::Poe1, "rare-ring", 1, "chaos", cx) }
#[gpui::test]
fn a_currency_is_searched_for_poe2(cx: &mut TestAppContext) { a_currency_is_searched_for(Game::Poe2, "MoriorInvictus", 3, "chaos", cx) }

/// A check that opens in one currency, as the same item's again does: Any is what the player's checks start with.
#[gpui::test]
fn any_currency_is_how_checks_start_poe2(cx: &mut TestAppContext) {
    let (site, _) = sells(|_| None);
    let mut o = open(Game::Poe2, &item(Game::Poe2, "MoriorInvictus"), site, |p, _| p, cx);
    o.panel.update(o.cx, |p, _| {
        let mut player = p.kit.player();
        player.currency = Some("exalted_divine".into());
        p.kit.set_player(player);
        p.preset_mut().filters.trade.currency = Some("divine".into());
    });
    o.step("search");
    o.until("the listings", |p, _| p.settled() && p.loaded() == 20);
    o.panel.update(o.cx, |p, cx| { p.step_coins(cx); assert_eq!(p.coins(), (woke_net::table::currency::View::All, Some("exalted_divine"))) });
}

/// Signed out, the trade site refuses every currency search: the window asks for a sign-in, and the offers come after it.
#[gpui::test]
fn currency_offers_ask_for_a_sign_in_and_come_after_it(cx: &mut TestAppContext) {
    use crate::travel::{SignIn, Web};
    for game in [Game::Poe1, Game::Poe2] {
        let asked = Arc::new(AtomicUsize::new(0));
        let count = asked.clone();
        let site: Trade = Arc::new(move |_| {
            let mut answer = if count.fetch_add(1, Ordering::Relaxed) == 0 { super::json(401, json!({ "error": { "code": 8, "message": "Unauthorized" } })) } else { super::json(200, json!({ "id": "Q", "total": 1, "result": { "a": { "id": "a", "item": null, "listing": {
                "indexed": "2026-12-24T01:00:00Z", "account": { "name": "seller#1234", "lastCharacterName": "Seller", "online": {} }, "whisper": "@Seller I'd like your {0} for my {1}.",
                "offers": [{ "exchange": { "currency": "divine", "amount": 1, "whisper": "{0} Divine Orb" }, "item": { "currency": "annul", "amount": 9, "stock": 90, "id": "a", "whisper": "{0} Orb of Annulment" } }] } } } })) }?;
            // As the real site: every answer says how much it allows.
            answer.headers = Headers::new([("X-Rate-Limit-Rules", "Ip"), ("X-Rate-Limit-Ip", "100:60:60"), ("X-Rate-Limit-Ip-State", "1:60:0")]);
            Ok(answer)
        });
        let mut o = open(game, "Item Class: Stackable Currency\nRarity: Currency\nOrb of Annulment\n--------\nStack Size: 1/20\n", site, |p, _| p.with_web(Web { signs_in: true, ..Default::default() }), cx);
        o.step("search");
        o.until("the sign-in", |p, cx| p.bulk_table().is_some_and(|b| b.read(cx).wants_sign_in()));
        o.panel.update(o.cx, |p, cx| p.signed_in(SignIn::No, cx));
        assert_eq!(asked.load(Ordering::Relaxed), 1, "{game:?}: not signed in, nothing is asked again");
        o.panel.update(o.cx, |p, cx| p.signed_in(SignIn::Done, cx));
        o.until("offers", |p, cx| p.bulk_table().is_some_and(|b| b.read(cx).has_offers()));
    }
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

/// One tag a line: corrupted goes before fractured and desecrated, those two share one, and no tag reaches into the next column, at any text size.
fn a_line_has_one_tag_in_its_own_column(game: Game, name: &str, cx: &mut TestAppContext) {
    let site: Trade = Arc::new(|req| {
        if req.path.contains("/search/") { return super::json(200, json!({ "id": "Q", "total": 9, "result": (0..9).map(|i| format!("row{i}")).collect::<Vec<_>>() })) }
        let Some(ids) = req.path.split("/fetch/").nth(1) else { return super::json(200, json!({})) };
        super::json(200, json!({ "result": ids.split('?').next().unwrap().split(',').map(|id| {
            let n = id[3..].parse::<u32>().unwrap();
            json!({ "id": id, "item": { "ilvl": 84, "identified": true, "corrupted": n < 2, "sanctified": n == 2, "fractured": n != 4 && n != 6, "desecrated": matches!(n, 1 | 2 | 6 | 7),
                "sockets": [{ "group": 0, "type": "rune" }, { "group": 1, "type": "rune" }], "socketedItems": [{ "socket": 0, "baseType": "Body Rune" }] },
                "listing": { "indexed": "2026-12-24T01:00:00Z", "price": { "type": "~price", "amount": n + 100, "currency": "chaos" }, "account": { "name": format!("seller{n}#1234"), "lastCharacterName": "x", "online": {} }, "whisper": "@x hi" } })
        }).collect::<Vec<_>>() }))
    });
    let mut o = open(game, &item(game, name), site, |p, _| p, cx);
    o.step("search");
    o.until("nine listings", |p, _| p.settled() && p.loaded() == 9);
    assert_eq!(o.panel.read_with(o.cx, |p, _| p.tags_shown()), [Some("Corrupted"), Some("Corrupted"), Some("Sanctified"), Some("Fractured"), None, Some("Fractured"), Some("Desecrated"), Some("Frac. Desec."), Some("Fractured")], "{name}");
    for seller in [woke_choices::Seller::No, woke_choices::Seller::Account] {
        for scale in [1., 1.25, 1.5, 2.] {
            gpui::set_text_scale(scale);
            o.panel.update(o.cx, |p, cx| { p.seller = seller; p.recount(cx); });
            o.cx.run_until_parked();
            let cell = o.cx.debug_bounds("tag-cell").unwrap();
            let shown = o.panel.read_with(o.cx, |p, _| p.tags_shown());
            assert!(scale > 1.5 || shown[0].is_some(), "{name} at {scale}: no room for its tags");
            for (i, tag) in shown.into_iter().enumerate() {
                let Some(tag) = tag else { continue };
                let at = o.cx.debug_bounds(format!("tag-{i}").leak()).unwrap();
                assert!(at.right() <= cell.right(), "{name} at {scale}: {tag} ends at {:?}, its column at {:?}", at.right(), cell.right());
            }
        }
    }
    gpui::set_text_scale(1.);
}
#[gpui::test]
fn a_line_has_one_tag_in_its_own_column_poe1(cx: &mut TestAppContext) { a_line_has_one_tag_in_its_own_column(Game::Poe1, "rare-body-fractured-fire-res", cx) }
#[gpui::test]
fn a_line_has_one_tag_in_its_own_column_poe2(cx: &mut TestAppContext) { a_line_has_one_tag_in_its_own_column(Game::Poe2, "FracturedFireResBody", cx) }
