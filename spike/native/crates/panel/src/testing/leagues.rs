//! Another league is picked in the app while a check is there: it stays the check it was.
use super::*;
use crate::numbers::{End2, NumberBox};
use serde_json::{Value, json};
use std::sync::Mutex;
use woke_net::table::local::Results;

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
