//! Today's answers, and how they are compared.
#![allow(dead_code)]
pub mod fake;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use woke_core::{Game, GameData};
use woke_net_worth::value::{Line, Off};

pub fn lines(name: &str) -> Vec<Value> {
    let file = std::fs::File::open(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../goldens/net-worth/{name}.ndjson.gz"))).expect("goldens");
    BufReader::new(flate2::read::GzDecoder::new(file)).lines().map(|l| serde_json::from_str(&l.unwrap()).unwrap()).collect()
}
/// 1 and 1.0 are the same to today's app.
pub fn even(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().unwrap() + 0.),
        Value::Array(l) => l.iter().map(even).collect(),
        Value::Object(o) => o.iter().map(|(k, v)| (k.clone(), even(v))).collect(),
        v => v.clone(),
    }
}
pub fn same(what: &str, got: Value, want: &Value) {
    let (got, want) = (even(&got), even(want));
    if got == want { return }
    if let (Some(g), Some(w)) = (got.as_array(), want.as_array()) { for (i, (g, w)) in g.iter().zip(w).enumerate() { assert_eq!(g, w, "{what}[{i}]\n got {g}\nwant {w}") } }
    if let (Some(g), Some(w)) = (got.as_object(), want.as_object()) { for (k, w) in w { assert_eq!(g.get(k), Some(w), "{what}.{k:?}") } }
    panic!("{what}\n got {got}\nwant {want}")
}
/// Today's app takes the cheapest row of a PoE 2 unique that comes on several bases, and this one the row of its own base.
/// With the cheapest alone there, both take that.
pub fn one_base_each(prices: &str) -> String {
    let mut book: Value = serde_json::from_str(prices).unwrap();
    for o in book["overviews"].as_array_mut().unwrap().iter_mut().filter(|o| o["type"].as_str().unwrap().starts_with("Unique")) {
        let lines = o["lines"].as_array_mut().unwrap();
        let mut least: std::collections::HashMap<String, f64> = Default::default();
        let of = |l: &Value| Some((l["name"].as_str()?.to_string(), l["chaos"].as_f64()?)).filter(|_| l["variant"].as_str().is_some_and(|v| !v.starts_with("Runemastered")));
        for (name, chaos) in lines.iter().filter_map(of) { let least = least.entry(name).or_insert(chaos); *least = least.min(chaos) }
        lines.retain(|l| of(l).is_none_or(|(name, chaos)| chaos == least[&name]));
    }
    book.to_string()
}
pub fn read<T: DeserializeOwned>(v: &Value) -> T { serde_json::from_value(v.clone()).unwrap() }
pub fn public() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public") }
pub fn data(poe2: bool) -> GameData { GameData::load(&public(), if poe2 { Game::Poe2 } else { Game::Poe1 }).unwrap() }
pub fn js<T: serde::Serialize>(x: T) -> Value { serde_json::to_value(x).unwrap() }
pub fn line(l: &Line) -> Value {
    json!([l.key, l.name, l.icon, l.category, l.count, l.unit, l.chaos, l.tabs.iter().map(|t| format!("t{t}")).collect::<Vec<_>>(), l.frame, l.tip, l.variant, l.graph.as_deref(), l.mine, l.ninja,
        l.off.map(|o| if o == Off::Ignored { "ignored" } else { "unpriced" }), l.held.map(|h| h.0), l.held.map(|h| h.1), l.solid, l.released])
}
