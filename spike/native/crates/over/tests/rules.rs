//! Against what today's rules make of the same readings (goldens/over).
use serde_json::{Value, json};
use std::io::Read;
use std::path::Path;
use woke_net::prices::units::{PriceUnit, Rates};
use woke_over::rules::essence::{Monolith, match_line, parse, rate};

fn golden() -> Value {
    let mut text = vec![];
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../goldens/over/rules.json.br");
    brotli_decompressor::Decompressor::new(std::fs::File::open(file).unwrap(), 1 << 16).read_to_end(&mut text).unwrap();
    serde_json::from_slice(&text).unwrap()
}
/// The same JSON, whole numbers written either way.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| same(v, w))),
        _ => a == b,
    }
}

#[test]
fn essences_as_today() {
    let g = &golden()["essence"];
    let lines = g["lines"].as_array().unwrap();
    let named = lines.iter().filter(|l| !l[1].is_null()).count();
    for l in lines { assert_eq!(match_line(l[0].as_str().unwrap()).map(|e| e.name.as_str()), l[1].as_str(), "{l}") }
    for s in g["short"].as_array().unwrap() { assert_eq!(match_line(s[0].as_str().unwrap()).unwrap().short(), s[1]) }
    let rated = g["rated"].as_array().unwrap();
    for r in rated {
        let label: Vec<&str> = r["label"].as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect();
        let flags: Vec<String> = serde_json::from_value(r["flags"].clone()).unwrap();
        let got = parse(&label).map(|m: Monolith| rate(&m, &flags, &|n| r["prices"][n].as_f64(), 1.3));
        assert!(same(&json!(got), &r["rated"]), "{label:?}\nours  {}\ntoday {}", json!(got), r["rated"]);
        let rates = Rates { divine: r["divine"].as_f64(), exalt: None, pick: PriceUnit::Exalt };
        let gain = got.and_then(|g| g.estimate).map(|e| woke_net::prices::gems::signed(e.best_gain, |c| rates.price(c)));
        assert_eq!(gain.as_deref(), r["gain"].as_str());
    }
    println!("{} lines, {named} of them essences; {} labels", lines.len(), rated.len());
}
