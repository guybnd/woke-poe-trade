//! Alerts and saved prices inside a made-up app, with no window: new prices,
//! the other game, another league, a file that can't be written, a restart.
use crate::common;
use common::*;
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::time::Duration;
use woke_feature::{Features, Played};
use woke_market::feature::{Do, Market, Tab};
use woke_market::{KIND, Recorder};
use woke_net::prices::book::PriceBook;

fn prices(annul: f64, poe2: bool, league: &str, at: f64) -> Arc<PriceBook> {
    let divine = if poe2 { 30. } else { 200. };
    let text = json!([{ "type": "Currency", "lines": [{ "name": "Divine Orb", "chaos": divine, "graph": [0, 0, 0, 0, 0, 0, 5] }, { "name": "Exalted Orb", "chaos": 0.1 }, { "name": "Orb of Annulment", "chaos": annul }] }]).to_string();
    book(&text, league, poe2, at)
}
fn tool(poe2: bool, above: f64) -> Value {
    let list = json!([{ "type": "Currency", "name": "Orb of Annulment", "variant": "", "aboveDiv": above }]);
    if poe2 { json!({ "wmId": 3, "wmType": KIND, "watchlist": [], "poe2": { "watchlist": list } }) } else { json!({ "wmId": 3, "wmType": KIND, "watchlist": list }) }
}
fn none(_: Option<woke_settings::Game>, op: &str, _: &Value) -> Result<String, String> { Ok(if op == "market-at" { "null" } else { "[]" }.into()) }
fn quiet() { std::thread::sleep(Duration::from_millis(30)) }

#[test]
fn an_alert_is_told_once_each_time_it_is_crossed() {
    for poe2 in [false, true] {
        let app = Fake::new(tool(poe2, 0.5), json!({}), none);
        let all = Features::new(app.clone(), Played::new(game(poe2), "L"));
        all.add(Market::default);
        all.settings(&on(KIND));
        let d = if poe2 { 30. } else { 200. };
        let told = |n: usize| until("told", || Some(app.told.lock().unwrap().clone()).filter(|t| t.len() >= n));
        all.prices(prices(0.4 * d, poe2, "L", 1.));
        quiet();
        assert!(app.told.lock().unwrap().is_empty() && *app.saves.lock().unwrap() == 0, "nothing to say, nothing to save");
        all.prices(prices(0.6 * d, poe2, "L", 2.));
        let body = if poe2 { "180 ex is at or above your 150 ex alert" } else { "120c is at or above your 100c alert" };
        assert_eq!(told(1), [("Orb of Annulment".to_string(), body.to_string())]);
        all.prices(prices(0.7 * d, poe2, "L", 3.));
        all.prices(prices(0.3 * d, poe2, "L", 4.));
        all.prices(prices(0.6 * d, poe2, "L", 5.));
        assert_eq!(told(2).len(), 2);
        quiet();
        assert_eq!((app.told.lock().unwrap().len(), *app.saves.lock().unwrap()), (2, 3));
        end(&all, &app);

        // The app starts again on the same prices: it was told.
        let all = Features::new(app.clone(), Played::new(game(poe2), "L"));
        let h = all.add(Market::default);
        all.settings(&on(KIND));
        all.prices(prices(0.6 * d, poe2, "L", 5.));
        until("priced", || h.state().filter(|s| s.watched[0].now.is_some()));
        assert_eq!((app.told.lock().unwrap().len(), h.state().unwrap().unseen), (2, 1));
        h.act(Do::Seen);
        until("seen", || h.state().filter(|s| s.unseen == 0 && s.past().count() == 1));
        end(&all, &app);
    }
}

#[test]
fn each_game_has_its_own_list_and_a_league_its_own_prices() {
    let mut t = tool(false, 0.5);
    t["poe2"] = tool(true, 0.5)["poe2"].clone();
    let app = Fake::new(t, json!({}), none);
    let all = Features::new(app.clone(), Played::new(game(false), "L"));
    let h = all.add(Market::default);
    all.settings(&on(KIND));
    h.act(Do::Look(true));
    all.prices(prices(10., false, "L", 1.));
    until("one", || h.state().filter(|s| s.now.as_ref().is_some_and(|n| n.live)));
    all.played(Played::new(game(true), "M"));
    let s = until("two", || h.state().filter(|s| s.poe2));
    assert!(s.now.is_none() && s.watched[0].now.is_none() && s.movers.is_empty() && *s.league == *"M");
    all.prices(prices(29., true, "M", 2.));
    until("fired", || app.told.lock().unwrap().first().cloned());
    assert_eq!((app.tool()["poe2"]["watchlist"][0]["alertState"].clone(), app.tool()["watchlist"][0]["alertState"].clone()), (json!("above"), Value::Null));
    all.played(Played::new(game(true), "N"));
    until("three", || h.state().filter(|s| *s.league == *"N" && s.now.is_none()));
    assert!(app.asked.lock().unwrap().iter().filter(|a| a.2["league"] != "L").all(|a| a.0 == game(true)));
    end(&all, &app);
}

#[test]
fn stopping_to_watch_can_be_undone_with_its_alert() {
    for poe2 in [false, true] {
        let app = Fake::new(tool(poe2, 0.5), json!({}), none);
        let all = Features::new(app.clone(), Played::new(game(poe2), "L"));
        let h = all.add(Market::default);
        all.settings(&on(KIND));
        let id = ("Currency".to_string(), "Orb of Annulment".to_string(), String::new());
        let was = app.tool();
        let watch = |name: &str| h.act(Do::Watch(("Currency".into(), name.into(), String::new())));
        h.act(Do::Watch(id.clone()));
        let s = until("gone", || h.state().filter(|s| s.stopped.len() == 1));
        assert!(s.watched.is_empty() && s.stopped[0].of == id);
        // Another is starred meanwhile and stays, and one that is taken off has an Undo of its own.
        watch("Divine Orb");
        watch("Exalted Orb");
        watch("Exalted Orb");
        until("both gone", || h.state().filter(|s| s.watched.len() == 1 && s.stopped.len() == 2));
        h.act(Do::Undo(s.stopped[0].n));
        until("back", || h.state().filter(|s| s.watched.len() == 2 && s.stopped.len() == 1 && s.watched.iter().any(|r| r.watched.name == "Orb of Annulment")));
        assert!(app.tool().to_string().contains("0.5"), "with its alert");
        // Once is enough.
        h.act(Do::Undo(s.stopped[0].n));
        assert_ne!(app.tool(), was);
        end(&all, &app);
    }
}

#[test]
fn what_an_items_menu_watches_is_watched_here() {
    for poe2 in [false, true] {
        let app = Fake::new(tool(poe2, 0.5), json!({}), none);
        let all = Features::new(app.clone(), Played::new(game(poe2), "L"));
        let h = all.add(Market::default);
        all.settings(&on(KIND));
        all.prices(prices(10., poe2, "L", 1.));
        until("one", || h.state().filter(|s| s.watched.len() == 1 && s.watched[0].now.is_some()));
        // It writes to the settings by itself (app/src/overlay/item_ties.rs).
        let list = |v: &mut Value, f: &dyn Fn(&mut Vec<Value>)| { let w = &mut v["widgets"][0]; f((if poe2 { &mut w["poe2"]["watchlist"] } else { &mut w["watchlist"] }).as_array_mut().unwrap()) };
        woke_feature::App::change(&*app, &mut |v| list(v, &|l| l.push(json!({ "type": "Currency", "name": "Divine Orb", "variant": "" }))));
        all.settings(&on(KIND));
        let s = until("two", || h.state().filter(|s| s.watched.len() == 2));
        assert!(s.watched[1].now.is_some());
        // Its alert is set in the window, and Undo in the menu takes it out again.
        woke_feature::App::change(&*app, &mut |v| list(v, &|l| { l.pop(); }));
        all.settings(&on(KIND));
        until("one again", || h.state().filter(|s| s.watched.len() == 1));
        end(&all, &app);
    }
}

#[test]
fn before_poe_ninja_answers_the_last_saved_prices_show() {
    for poe2 in [false, true] {
        let app = Fake::new(tool(poe2, 0.5), json!({}), |_, op, _| Ok(if op == "market-latest" { json!([{ "league": "L", "ts": 7, "divine": 100, "items": [{ "type": "Currency", "name": "Divine Orb", "variant": "", "chaos": 100 }, { "type": "Currency", "name": "Divine Orb", "variant": "", "chaos": 100 }, { "type": "Currency", "name": "Orb of Annulment", "variant": "", "chaos": 90 }] }]).to_string() } else { "null".into() }));
        let all = Features::new(app.clone(), Played::new(game(poe2), "L"));
        let h = all.add(Market::default);
        all.settings(&on(KIND));
        h.act(Do::Look(true));
        h.act(Do::Tab(Tab::Movers));
        let s = until("saved", || h.state().filter(|s| s.now.is_some()));
        let now = s.now.as_ref().unwrap();
        assert_eq!((now.live, now.at, now.list.items.len(), s.watched[0].now), (false, 7., 2, Some(90.)));
        assert!(app.told.lock().unwrap().is_empty(), "old prices ring nothing");
        all.prices(prices(10., poe2, "L", 9.));
        until("live", || h.state().filter(|s| s.now.as_ref().is_some_and(|n| n.live)));
        end(&all, &app);
    }
}

/// As today: every price tool holds the prices, and with all of them off none are saved.
#[test]
fn prices_are_saved_as_long_as_one_tool_wants_them() {
    use woke_feature::Feature as _;
    use woke_settings::{Settings, is_on};
    // Net worth goes by its reader.
    let kinds = || Recorder::KINDS.iter().filter(|k| **k != "woke-net-worth");
    for poe2 in [false, true] {
        let set = Settings::new(game(poe2), json!({}));
        let modules = &set.book().modules;
        let off = |but: &str| json!({ "woke": { "off": modules.iter().map(|m| m.id.to_string()).filter(|m| m != but).collect::<Vec<_>>() } });
        let on = |but: &str| kinds().any(|k| is_on(game(poe2), &off(but), k));
        assert!(!on(""), "PoE 2 {poe2}: nothing is on");
        for m in ["market", "megalo", "boss-runs", "trade", "loot-filter", "mechanics"] {
            assert_eq!(on(m), modules.iter().any(|x| x.id == m), "PoE 2 {poe2}: {m}");
        }
        assert!(!on("run-timer") && !on("regex-library"));
    }
}

#[test]
fn every_price_is_saved_once_whichever_tool_is_on() {
    for poe2 in [false, true] {
        let full = Arc::new(AtomicBool::new(true));
        let f = full.clone();
        let app = Fake::new(json!({}), json!({}), move |_, _, _| if f.load(SeqCst) { Err("the disk is full".into()) } else { Ok("true".into()) });
        let all = Features::new(app.clone(), Played::new(game(poe2), "L"));
        let h = all.add(Recorder::default);
        all.settings(&on("woke-lab-gems"));
        all.prices(prices(10., poe2, "L", 5.));
        let s = until("failed", || h.state().filter(|s| s.count == 1));
        assert_eq!(s.error.as_deref(), Some("the disk is full"));
        full.store(false, SeqCst);
        all.prices(prices(10., poe2, "L", 5.));
        all.prices(prices(11., poe2, "L", 6.));
        let s = until("saved", || h.state().filter(|s| s.error.is_none()));
        assert_eq!((s.count, s.at), (2, 6.));
        assert_eq!(*app.shown.lock().unwrap(), [json!(["market-saved", { "league": "L", "ts": 6. }])], "the pages hear of what was saved, and only of that");
        let asked = app.asked.lock().unwrap().clone();
        assert_eq!(asked.len(), 2);
        let snap = &asked[1].2["snapshot"];
        assert_eq!((asked[1].0, snap["league"].as_str(), snap["ts"].as_f64(), snap["divine"].as_f64()), (game(poe2), Some("L"), Some(6.), Some(if poe2 { 30. } else { 200. })));
        assert_eq!(snap["items"][0].as_object().unwrap().keys().collect::<Vec<_>>(), ["type", "name", "variant", "chaos", "gaps", "d7", "d1"]);
        // A new league's stand-ins from the last one are no prices of it.
        let stand_in = r#"{"live":false,"x":[{"type":"Currency","est":1,"lines":[{"name":"Divine Orb","chaos":9}]}]}"#;
        all.prices(book(stand_in, "L", poe2, 8.));
        quiet();
        assert_eq!(h.state().unwrap().count, 2);
        end(&all, &app);
    }
}
