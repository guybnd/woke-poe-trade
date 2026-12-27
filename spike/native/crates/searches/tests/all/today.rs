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
