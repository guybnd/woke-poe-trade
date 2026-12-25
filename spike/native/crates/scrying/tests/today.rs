//! Against what today's app makes of the same maps, cards and prices (goldens/scrying).
use serde_json::{Value, json};
use std::io::Read;
use woke_net::prices::cards::CardDrops;
use woke_scrying::scry::{self, Quote, Sort};

fn answers(kind: &str) -> Vec<Value> {
    let mut text = String::new();
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../goldens/scrying/scrying.ndjson.gz");
    flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap()).read_to_string(&mut text).unwrap();
    let all: Vec<Value> = text.lines().map(|l| serde_json::from_str::<Value>(l).unwrap()).filter(|v| v["kind"] == kind).collect();
    assert!(!all.is_empty());
    all
}
fn drops() -> CardDrops { serde_json::from_slice(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../renderer/public/data/card-drops.json")).unwrap()).unwrap() }
/// 3.0 and 3 are one number.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        _ => a == b,
    }
}

#[test]
fn the_maps_by_name() {
    let v = &answers("maps")[0];
    assert_eq!(json!(scry::scryable(&drops(), |_| true)), v["all"]);
    assert_eq!(json!(scry::scryable(&drops(), |m| m.len() % 2 == 0)), v["some"]);
}
#[test]
fn what_each_adds_and_their_order() {
    let drops = drops();
    let all = scry::scryable(&drops, |_| true);
    for v in answers("rows") {
        let price = |n: &str| v["prices"][n].as_f64();
        let orb = |m: &str| { let o = &v["orbs"][m]; scry::quote(o["ninja"].as_f64(), || Some(Quote { chaos: o["trade"]["chaos"].as_f64()?, listings: o["trade"]["listings"].as_f64()?, ninja: false, at: 1. })) };
        let (from, per_map) = (v["from"].as_str(), v["cardsPerMap"].as_f64().unwrap());
        let rows = scry::rows(&drops, &all, price, per_map, from, orb);
        assert!(same(&json!(scry::baseline(&drops, from, price, per_map)), &v["baseline"]));
        let theirs = v["rows"].as_array().unwrap();
        assert_eq!(rows.len(), theirs.len());
        for (r, t) in rows.iter().zip(theirs) {
            let cards = (!t[11].is_null()).then(|| r.cards.iter().map(|c| json!([c.name, c.one_in, c.price, c.adds])).collect::<Vec<_>>());
            let is = json!([r.map, scry::label(&r.map), r.tier, r.value, r.gain, r.orb.map(|o| o.chaos), r.orb.map(|o| o.listings), r.orb.is_some_and(|o| o.ninja), r.payback, r.top().map(|c| &c.name), r.pays_back(), cards]);
            assert!(same(&is, t), "{is}\n{t}");
        }
        for (sort, key) in [(Sort::Gain, "gain"), (Sort::Payback, "payback")] {
            let r = scry::rank(&rows, sort);
            let names = |l: &[usize]| l.iter().map(|i| rows[*i].map.clone()).collect::<Vec<_>>();
            assert_eq!(json!([names(&r.good), names(&r.losing), names(&r.no_data)]), v[key]);
        }
    }
}
#[test]
fn steps_and_the_search() {
    for v in answers("steps") { assert!(same(&json!(scry::steps(v["n"].as_f64().unwrap()).into_iter().map(|n| json!([n, scry::cards_label(n)])).collect::<Vec<_>>()), &v["all"]), "{v}") }
    assert_eq!(scry::trade_query("some-area"), answers("query")[0]["is"]);
}
