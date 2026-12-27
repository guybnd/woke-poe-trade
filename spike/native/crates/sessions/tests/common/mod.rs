#![allow(dead_code)]
use serde_json::{Value, json};
use std::io::Read;

pub fn golden(name: &str) -> Vec<Value> {
    // Before any thread asks for the time.
    unsafe { std::env::set_var("TZ", "Australia/Melbourne") };
    let mut text = String::new();
    let file = format!("{}/../../goldens/sessions/{name}.ndjson.gz", env!("CARGO_MANIFEST_DIR"));
    flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap()).read_to_string(&mut text).unwrap();
    text.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}
/// Without what is said by leaving it out.
pub fn bare(v: &Value) -> Value {
    match v {
        Value::Object(m) => Value::Object(m.iter().filter(|(_, v)| !v.is_null() && **v != json!(false)).map(|(k, v)| (k.clone(), bare(v))).collect()),
        Value::Array(l) => l.iter().map(bare).collect(),
        Value::Number(n) => json!(n.as_f64()),
        v => v.clone(),
    }
}
#[track_caller]
pub fn same(what: &str, n: usize, got: Value, want: &Value) {
    let (got, want) = (bare(&got), bare(want));
    if got == want { return }
    let (g, w) = (serde_json::to_string_pretty(&got).unwrap(), serde_json::to_string_pretty(&want).unwrap());
    let at = g.lines().zip(w.lines()).position(|(a, b)| a != b).unwrap_or(0);
    let near = |s: &str| s.lines().skip(at.saturating_sub(12)).take(20).collect::<Vec<_>>().join("\n");
    panic!("{n}, {what}, line {at}:\n--- here\n{}\n--- today\n{}", near(&g), near(&w));
}
