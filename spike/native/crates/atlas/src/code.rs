//! Strategies as text, to share or keep a copy of, with their regexes (strategy-code.ts).
use crate::strategies::Strategy;
use serde_json::{Value, json};
use woke_base::text::{base64, from_base64, trim};
use woke_tree::paths::{clean, is_under};

const START: &str = "woke-atlas:";
pub type Regexes = Vec<(String, String)>;
pub fn is_code(text: &str) -> bool { trim(text).starts_with(START) }
/// `base`: the folder all of it is in; what is in it keeps its own below that.
pub fn write(all: &[(&Strategy, Regexes)], base: &str) -> String {
    let rows: Vec<Value> = all.iter().map(|(s, regexes)| {
        let mut v = s.json();
        let folder = clean(&s.folder);
        v["folder"] = if !base.is_empty() && is_under(&folder, base) { folder.get(base.len() + 1..).unwrap_or("").into() } else { "".into() };
        v["regexes"] = regexes.iter().map(|(name, text)| json!({ "name": name, "text": text })).collect();
        v
    }).collect();
    format!("{START}{}", base64(json!({ "v": 1, "strategies": rows }).to_string().as_bytes()))
}
fn one(v: &Value) -> Strategy {
    let s = Strategy::read(v);
    Strategy { id: 0, name: if s.name.is_empty() { "Imported strategy".into() } else { s.name }, folder: clean(&s.folder), regexes: String::new(), changed: 0., ..s }
}
pub fn read(text: &str) -> Result<Vec<(Strategy, Regexes)>, String> {
    let code: String = trim(text).trim_start_matches(START).split_whitespace().collect();
    let v: Value = serde_json::from_slice(&from_base64(&code)).map_err(|_| "That strategy code can't be read. Copy it again.")?;
    let string = |v: &Value| v.as_str().unwrap_or("").to_string();
    let out: Vec<_> = v["strategies"].as_array().into_iter().flatten().filter(|v| v.is_object()).map(|v| (one(v), v["regexes"].as_array().into_iter().flatten().map(|r| (string(&r["name"]), string(&r["text"]))).filter(|r| !r.1.is_empty()).collect())).collect();
    if out.is_empty() { Err("That strategy code has no strategies in it.".into()) } else { Ok(out) }
}
