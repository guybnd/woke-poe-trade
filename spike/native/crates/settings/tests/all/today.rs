//! Against what today's app does with the same settings (goldens/settings).
use serde_json::{Value, json};
use std::io::Read;
use woke_settings::{Game, Settings, Shortcut, dock, dock::{Edge, State, Tab}, keys};

/// The lists, then every twelfth of the settings and a new player's, each with its number.
fn lines(game: &str) -> Vec<(usize, Value)> {
    let mut text = String::new();
    let file = format!("{}/../../goldens/settings/settings-{game}.ndjson.gz", env!("CARGO_MANIFEST_DIR"));
    flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap()).read_to_string(&mut text).unwrap();
    text.lines().enumerate().filter(|(i, _)| *i < 2 || i % 12 == 0 || *i > 80).map(|(i, l)| (i, serde_json::from_str(l).unwrap())).collect()
}
fn tab(t: &Tab) -> Value {
    json!({ "id": t.id, "type": t.kind, "name": t.name, "icon": t.icon, "art": t.art, "open": t.open, "pinned": t.pinned, "copies": t.copies, "removable": t.removable(), "anchored": t.anchored, "iconOnly": t.icon_only, "hotkey": t.hotkey })
}
fn ids(v: &Value) -> Vec<i64> { v.as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect() }

fn check(name: &str, game: Game) {
    let all = lines(name);
    let lists = &all[0].1;
    for p in lists["pins"].as_array().unwrap() {
        assert_eq!(dock::move_pin(&ids(&p["pinned"]), &ids(&p["shown"]), p["id"].as_i64().unwrap(), p["at"].as_u64().unwrap() as usize), ids(&p["to"]), "{p}");
    }
    for d in lists["drops"].as_array().unwrap() {
        let edge = dock::drop_edge(d["x"].as_f64().unwrap(), d["y"].as_f64().unwrap(), 1920., 1080.).map(|e| match e { Edge::Top => "top", Edge::Bottom => "bottom", Edge::Left => "left", Edge::Right => "right" });
        assert_eq!(json!(edge), d["edge"], "{d}");
    }
    for s in lists["steps"].as_array().unwrap() { assert_eq!(json!(dock::step_size(s["size"].as_str(), s["dir"] == 1)), s["to"], "{s}") }

    let key = |e: &dock::Entry, reader: bool| if e.kind == "woke-net-worth" && !reader { "net-worth-off".into() } else { e.tab.as_ref().map_or(format!("t{}", e.kind), |t| format!("w{}", t.id)) };
    let mut searched = 0;
    for (i, search) in lists["searches"].as_array().unwrap().iter().enumerate() {
        let mut s = Settings::new(game, search["config"].clone());
        s.migrate_dock();
        for f in search["finds"].as_array().unwrap().iter().skip(i).step_by(36) {
            let q = f["q"].as_str().unwrap();
            let listed: Vec<String> = s.find_tools(q).listed().iter().flat_map(|g| &g.1).map(|e| key(e, false)).collect();
            assert_eq!(json!(listed), f["listed"], "{name} {i}: \"{q}\"");
            assert_eq!(json!(s.find_tools(q).first(false).map(|e| key(&e, false))), f["first"], "{name} {i}: Enter on \"{q}\"");
            searched += 1;
        }
    }
    assert!(searched > 40, "{searched}");
    println!("{name}: {searched} searches in All tools");

    let mut keys_seen = 0;
    for (i, line) in all.iter().skip(1) {
        let mut s = Settings::new(game, line["config"].clone());
        s.reader = line["reader"] == true;
        let want: Vec<Shortcut> = serde_json::from_value(line["host"]["shortcuts"].clone()).unwrap();
        keys_seen += want.len();
        // Today's stricter and looser keys wait for a filter of ours in PoE 1. This app's always is one.
        let step = |k: &Shortcut| matches!(&k.action, woke_settings::Action::TriggerEvent { target, .. } if target.starts_with("woke-loot-filter:") && (target.ends_with(":stricter") || target.ends_with(":looser")));
        let waits = game == Game::Poe1 && !want.iter().any(step);
        let mine: Vec<Shortcut> = s.shortcuts().into_iter().filter(|k| !waits || !step(k)).collect();
        assert_eq!(mine, want, "{name} {i}: hotkeys");
        let picked = keys::pick(want);
        assert_eq!(json!(picked.keep), line["kept"], "{name} {i}: what's registered");
        assert_eq!(json!(picked.clash), line["dropped"], "{name} {i}: clashes");

        s.migrate_dock();
        let dock = &line["dock"];
        assert_eq!(s.menu()["pinned"], dock["menu"]["pinned"], "{name} {i}: pins");
        assert_eq!(s.menu()["anchor"].to_string(), dock["menu"]["anchor"].to_string(), "{name} {i}: place");
        let rail = s.rail();
        assert_eq!(Value::from_iter(rail.fixed.iter().map(tab)), dock["fixed"], "{name} {i}: fixed");
        assert_eq!(Value::from_iter(rail.pins.iter().map(tab)), dock["pins"], "{name} {i}: pinned tools");
        assert_eq!(Value::from_iter(rail.open.iter().map(tab)), dock["open"], "{name} {i}: open tools");
        assert_eq!(json!(rail.starters), dock["starters"], "{name} {i}: first tools");
        let launcher: Vec<Value> = s.launcher().iter().map(|(label, items)| json!({ "label": label, "items": items.iter().map(|e| json!({
            "key": key(e, s.reader),
            "name": e.name, "state": match e.state { State::Placed => "placed", State::Available => "available", State::Off => "off", State::Dock => "dock" },
        })).collect::<Vec<_>>() })).collect();
        assert_eq!(json!(launcher), dock["launcher"], "{name} {i}: All tools");
    }
    assert!(keys_seen > 400, "{keys_seen} hotkeys");
    println!("{name}: {} settings, {keys_seen} hotkeys", all.len() - 1);
}

#[test] fn poe1() { check("poe1", Game::Poe1) }
#[test] fn poe2() { check("poe2", Game::Poe2) }

#[test]
fn undo_puts_a_removed_tool_back() {
    let mut s = Settings::new(Game::Poe1, woke_settings::Book::of(Game::Poe1).default.clone());
    s.migrate_dock();
    let (a, b) = (s.place("woke-map-mods"), s.place("woke-trade"));
    s.set_pinned(vec![2, a, 3, b]);
    s.set_label(a, "Maps");
    let before = s.value.clone();
    let gone = s.remove(&[a, b]);
    assert_eq!(s.pinned(), vec![2, 3]);
    assert!(s.widget("woke-trade").is_null());
    let mut same = Settings::new(Game::Poe1, s.value.clone());
    same.put_back(gone.clone());
    assert_eq!(same.pinned(), vec![2, a, 3, b]);
    assert_eq!(same.menu()["labels"], before["widgets"].as_array().unwrap().iter().find(|w| w["wmType"] == "menu").unwrap()["labels"]);
    // Another tool took the number: both stay.
    let new = s.place("woke-boss-runs");
    assert_eq!(new, a);
    s.put_back(gone);
    let ids: std::collections::HashSet<_> = s.widgets().iter().map(|w| w["wmId"].as_i64().unwrap()).collect();
    assert_eq!(ids.len(), s.widgets().len());
}

/// Every tool's key, both games: only the ones that take the overlay with them
/// show or hide a window. A scan's key starts it with the game in front.
#[test]
fn a_key_that_leaves_the_game_in_front_opens_no_window() {
    for game in [Game::Poe1, Game::Poe2] {
        let mut s = Settings::new(game, woke_settings::Book::of(game).default.clone());
        s.reader = true;
        s.value["woke"]["off"] = json!([]);
        for t in &woke_settings::Book::of(game).tools {
            s.place(&t.kind);
            let w = s.widget_mut(&t.kind).unwrap();
            for k in &t.keys { w[&k.prop] = "Alt + F9".into() }
        }
        let (mut windows, mut stay) = (vec![], vec![]);
        for k in s.shortcuts() {
            let woke_settings::Action::TriggerEvent { target, focus_overlay } = k.action else { continue };
            match keys::window_key(&target, focus_overlay == Some(true)) { Some((kind, _)) => windows.push(kind.to_owned()), None => stay.push((target, focus_overlay == Some(true))) }
        }
        println!("{game:?} windows {windows:?}\n  others {stay:?}");
        let want: &[&str] = if game == Game::Poe1 { &["woke-challenges", "woke-loot-filter", "woke-net-worth"] } else { &["woke-loot-filter", "woke-net-worth"] };
        windows.sort();
        assert_eq!(windows, want);
        let scan = if game == Game::Poe1 { "woke-essence" } else { "woke-runeshape" };
        assert!(stay.iter().any(|(t, focus)| t.starts_with(scan) && !focus), "{stay:?}");
    }
    assert_eq!(keys::window_key("woke-net-worth:7", true), Some(("woke-net-worth", 7)));
}

/// A new player's stricter and looser keys work before today's page ever made a filter.
#[test]
fn the_filter_steps_for_a_new_player() {
    for game in [Game::Poe1, Game::Poe2] {
        let mut s = Settings::new(game, woke_settings::Book::of(game).default.clone());
        let id = s.place("woke-loot-filter");
        let w = s.widget_by_id(id).unwrap();
        assert!(w["ownBase"].is_null());
        (w["stricterHotkey"], w["looserHotkey"]) = ("Alt + BracketRight".into(), "Alt + BracketLeft".into());
        let keys = s.shortcuts();
        for k in ["Alt + BracketRight", "Alt + BracketLeft"] { assert!(keys.iter().any(|x| x.shortcut == k), "{game:?} {k}") }
    }
}

/// What the overlay's own key and an item's key mean (woke-desktop, meaning.rs) names no game: these two are what it goes by.
#[test]
fn the_overlays_key_and_an_items_key_are_the_same_in_both_games() {
    let of = |game: Game| {
        let mut s = Settings::new(game, woke_settings::Book::of(game).default.clone());
        s.value["overlayKey"] = "Shift + Space".into();
        // On a tool's key as well: the overlay's wins, being the way back to the settings.
        s.value["woke"]["hideAllHotkey"] = "Shift + Space".into();
        let kept = keys::pick(s.shortcuts()).keep;
        let own: Vec<Shortcut> = kept.iter().filter(|k| k.action == woke_settings::Action::ToggleOverlay).cloned().collect();
        assert_eq!(own.iter().map(|k| k.shortcut.as_str()).collect::<Vec<_>>(), ["Shift + Space"], "{game:?}");
        assert_eq!(kept.iter().filter(|k| k.shortcut == "Shift + Space").count(), 1, "{game:?}");
        let check: Vec<Shortcut> = kept.into_iter().filter(|k| matches!(&k.action, woke_settings::Action::CopyItem { target, .. } if target == keys::PRICE_CHECK)).collect();
        assert!(!check.is_empty(), "{game:?}");
        (own, check)
    };
    assert_eq!(of(Game::Poe1), of(Game::Poe2));
}
