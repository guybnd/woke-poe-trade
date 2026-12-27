//! The bar for an item you have for sale, and each search's own checks: both in the small files the app shares.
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
fn each_search_is_logged_once_it_settles_poe2(cx: &mut TestAppContext) { each_search_is_logged_once_it_settles(Game::Poe2, "RareItem", cx) }
