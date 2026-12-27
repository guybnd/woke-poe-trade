//! Against what today's app makes of the same pages, names and leagues (goldens/challenges).
use serde_json::{Value, json};
use std::io::Read;
use woke_challenges::pages::{self, Reached};
use woke_challenges::progress::{self, Row};

fn answers(kind: &str) -> Vec<Value> {
    let mut text = String::new();
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../goldens/challenges/challenges.ndjson.gz");
    flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap()).read_to_string(&mut text).unwrap();
    let all: Vec<Value> = text.lines().map(|l| serde_json::from_str::<Value>(l).unwrap()).filter(|v| v["kind"] == kind).collect();
    assert!(!all.is_empty());
    all
}
fn s(v: &Value) -> &str { v.as_str().unwrap() }
fn row(r: &Row) -> Value { json!({ "n": r.n, "name": r.name, "anchor": r.anchor, "done": r.done, "have": r.have, "need": r.need }) }

#[test]
fn what_the_profile_adds() {
    for v in answers("merge") {
        let guide = pages::told(&v["guide"]).unwrap();
        let profile: Option<Vec<Reached>> = serde_json::from_value(v["profile"].clone()).unwrap();
        let m = progress::merge(&guide, profile.as_deref());
        assert_eq!((Value::from_iter(m.rows.iter().map(row)), json!(m.to_tick), json!(m.matched)), (v["rows"].clone(), v["toTick"].clone(), v["matched"].clone()));
        assert_eq!(progress::summary(&m.rows), v["summary"]);
        let parts: Vec<Option<f64>> = v["part"].as_array().unwrap().iter().map(Value::as_f64).collect();
        assert_eq!(m.rows.iter().map(Row::part).collect::<Vec<_>>(), parts);
    }
}
#[test]
fn rewards_filter_and_league() {
    for v in answers("rewards") {
        assert_eq!(json!(progress::rewards(v["total"].as_u64().unwrap() as usize)), v["at"], "{v}");
        assert_eq!(json!([0, 11, 24, 60].map(|d| progress::reward_tip(24, d))), v["says"]);
    }
    let names = ["Beginner's Basics", "Beginners basics", "Deep Dive", "Peddler's Produce I", "Peddler's Produce II", "Vanquished Villains", "Élan Vital", "Lan-Vital", "…", ""];
    for v in answers("filter") {
        let is: Vec<bool> = (0..).zip(names).map(|(n, name)| Row { n, name: name.into(), anchor: String::new(), done: false, have: None, need: None }.found(s(&v["filter"]))).collect();
        assert_eq!(json!(is), v["is"], "{v}");
    }
    for v in answers("league") { assert_eq!(json!(progress::league(v["id"].as_str().unwrap_or(""))), v["is"], "{v}") }
}
/// The app brings the guide's own ticks along from the app before, by its name (woke-setup's `poe_re`).
#[test]
fn the_guide_is_the_one_brought_over() {
    let from = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../setup/src/poe_re.rs")).unwrap();
    assert!(from.contains(&format!("(\"{}\", ", pages::GUIDE.trim_start_matches("https://").trim_end_matches('/'))));
}
