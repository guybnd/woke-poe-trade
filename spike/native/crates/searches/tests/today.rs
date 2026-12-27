//! Against what today's app makes of the same lists and links (goldens/searches).
use serde_json::{Value, json};
use std::{io::Read, sync::LazyLock};
use woke_core::{Game, GameData};
use woke_searches::{art, change, levelling, link, saved::{Saved, Sort, View}};

fn answers(kind: &str) -> Vec<&'static Value> {
    static ALL: LazyLock<Vec<Value>> = LazyLock::new(|| {
        let mut text = String::new();
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../goldens/searches/searches.ndjson.gz");
        flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap()).read_to_string(&mut text).unwrap();
        text.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    });
    let all: Vec<&Value> = ALL.iter().filter(|v| v["kind"] == kind).collect();
    assert!(!all.is_empty());
    all
}
fn s(v: &Value) -> &str { v.as_str().unwrap_or_else(|| panic!("no text: {v}")) }
fn list(v: &Value, poe2: bool) -> Value { if poe2 { json!({ "poe2": v }) } else { v.clone() } }

#[test]
fn links() {
    for v in answers("link") {
        let (url, poe2) = (s(&v["url"]), v["game"] == "poe2");
        assert_eq!((json!(link::valid(url)), json!(link::is_live(url)), json!(link::league(url, poe2))), (v["valid"].clone(), v["live"].clone(), v["league"].clone()), "{url}");
        for to in v["to"].as_array().unwrap() { assert_eq!(link::in_league(url, s(&to[0]), poe2), s(&to[1]), "{url}") }
    }
}

#[test]
fn views_sorts_filter_and_icons() {
    for v in answers("list") {
        for poe2 in [false, true] {
            let tool = list(&v["list"], poe2);
            let saved = Saved::read(&tool, poe2);
            let now = v["now"].as_i64().unwrap();
            for view in View::ALL {
                let ids: Vec<i64> = saved.searches.iter().filter(|e| saved.in_view(e, view, now)).map(|e| e.id).collect();
                assert_eq!((json!(ids), ids.len()), (v["views"][view.key()].clone(), saved.count(view, now)), "{view:?} {tool}");
            }
            for (sort, _) in Sort::ALL.into_iter().filter(|s| s.0 != Sort::Manual) { assert_eq!(json!(saved.sorted(sort)), v["sorts"][sort.key()], "{sort:?} {tool}") }
            for f in v["found"].as_array().unwrap() { assert_eq!(json!(saved.found(s(&f[0]))), f[1], "{f} {tool}") }
            let mut tool = tool;
            let l = change::list_mut(&mut tool, poe2);
            change::set_icon(l, s(&v["icon"][0]), Some("item:Vaal Orb"));
            assert_eq!(l["folders"], v["icon"][1], "{v}");
        }
    }
}

#[test]
fn builds_follow_a_folder() {
    for v in answers("builds") {
        let (from, to) = (s(&v["from"]), s(&v["to"]));
        for poe2 in [false, true] {
            let here = if poe2 { "poe2" } else { "poe1" };
            let there = if poe2 { "poe1" } else { "poe2" };
            // Whichever game's are on top.
            let top = |g: &str, own: &Value, other: &Value| json!({ "widgets": [{ "wmType": "woke-trade-searches" }, if g == here { json!({ "wmType": "woke-pob-builds", "fieldsGame": here, "tradeFolders": own, "byGame": { there: { "tradeFolders": other } } }) }
                else { json!({ "wmType": "woke-pob-builds", "fieldsGame": there, "tradeFolders": other, "byGame": { here: { "tradeFolders": own } } }) }] });
            for g in ["poe1", "poe2"] {
                let mut settings = top(g, &v["was"], &v["was"]);
                change::move_build_links(&mut settings, poe2, from, to);
                assert_eq!(settings, top(g, &v["now"], &v["was"]), "{from} {to}");
            }
            for none in [json!({}), json!({ "widgets": [{ "wmType": "woke-pob-builds", "fieldsGame": there }] })] {
                let mut settings = none.clone();
                change::move_build_links(&mut settings, poe2, from, to);
                assert_eq!(settings["widgets"], none["widgets"]);
            }
        }
    }
}

#[test]
fn the_ready_made_folder() {
    for v in answers("levelling") {
        let mut was = v["was"].clone();
        levelling::add(&mut was, v["game"] == "poe2", s(&v["league"]));
        assert_eq!(was, v["now"], "{}", v["was"]);
        // Once: what the player removed stays away.
        was["entries"] = json!([]);
        let left = was.clone();
        levelling::add(&mut was, v["game"] == "poe2", "Mirage");
        assert_eq!(was, left);
    }
}

#[test]
fn pictures() {
    let public = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
    for (game, name) in [(Game::Poe1, "poe1"), (Game::Poe2, "poe2")] {
        let data = GameData::load(&public, game).unwrap();
        let mut found = 0;
        for v in answers("art").iter().filter(|v| v["game"] == name) {
            let art = art::of(s(&v["name"]), s(&v["url"]), &data);
            assert_eq!((json!(art), json!(art::item(s(&v["url"])))), (v["art"].clone(), v["item"].clone()), "{name} {} {}", v["name"], v["url"]);
            found += art.is_some() as usize;
        }
        assert!(found > 5);
        assert!(art::FOLDER_ICONS.iter().filter(|i| art::of_folder(i, &data).is_some()).count() > 10);
    }
}

#[test]
fn the_search_finds_them() {
    for v in answers("box") {
        for poe2 in [false, true] {
            let saved = Saved::read(&list(&v["list"], poe2), poe2);
            for f in v["found"].as_array().unwrap() {
                let (typed, want) = (s(&f[0]), &f[1]);
                let got = if typed.trim().encode_utf16().count() < 3 { vec![] } else { woke_search_rows::saved::find(woke_searches::search_box::kept(&saved), typed) };
                assert_eq!(json!(got), *want, "{typed:?} {}", v["list"]);
            }
        }
    }
}
