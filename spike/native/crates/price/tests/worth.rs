//! What each mod is worth and what "By value" does, against today's app. The
//! answers come from `goldens/price/run.sh worth-poe1` (and `worth-poe2`).
use woke_price as price;
#[allow(dead_code)]
mod saved;

use price::actions::worth::{DEFAULT_SEED, WorthBand, WorthInput, WorthSource, apply, estimate};
use price::*;
use serde_json::{Value, json};
use std::path::Path;
use woke_core::{Game, GameData};
use woke_price::tables::Tables;

/// Sums of shares may differ in their last digit.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            (a - b).abs() <= 1e-9 * a.abs().max(1.0)
        }
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        _ => a == b,
    }
}

fn compare(game: Game, name: &str) {
    let native = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder").to_path_buf();
    let public = native.join("../../renderer/public");
    let data = GameData::load(&public, game).expect("game data");
    let tables = Tables::load(&public.join("data"), game).expect("tables");
    let (mut seen, mut wrong) = (0, 0);
    for g in saved::lines(&native.join(format!("goldens/price/{name}.ndjson.gz"))) {
        let item = saved::read(&data, &g).expect("item");
        let mut all = create_presets(&data, &tables, &item, &Options::new("Mirage")).expect("presets");
        let at = all.presets.iter().position(|p| p.id == all.active).expect("active");
        let mut made = std::mem::take(&mut all.presets[at].stats);
        for s in &mut made { if let FilterOrGroup::Row(f) = s && f.hidden.is_none() { f.disabled = false } }
        for (i, case) in g["cases"].as_array().expect("cases").iter().enumerate() {
            let list = |key: &str| case["input"][key].as_array().cloned().unwrap_or_default();
            let word = |v: &Value| v.as_str().unwrap_or_default().to_string();
            let input = WorthInput {
                measured: list("measured").iter().map(|m| (word(&m["statRef"]), m["share"].as_f64())).collect(),
                explanation: list("explanation").iter().map(|e| (word(&e["name"]), e["contrib"].as_f64().expect("share"))).collect(),
                seed: &DEFAULT_SEED, fair: case["input"]["fair"].as_f64(),
            };
            let mut stats = made.clone();
            let worth = estimate(&stats, &input);
            apply(&mut stats, &worth);
            let mine: Value = worth.iter().map(|w| json!([
                w.stat_ref, w.share, w.chaos,
                match w.source { WorthSource::Measured => "measured", WorthSource::PoePrices => "poeprices", WorthSource::Guess => "guess" },
                match w.band() { WorthBand::Carry => "carry", WorthBand::Adds => "adds", WorthBand::Nothing => "nothing" },
            ])).collect();
            let rows: Value = stats.iter().map(|s| match s {
                FilterOrGroup::Row(f) => json!([f.disabled, f.roll.as_ref().and_then(|r| r.min), f.roll.as_ref().and_then(|r| r.max)]),
                FilterOrGroup::Group(_) => Value::Null,
            }).collect();
            for (what, mine, today) in [("worth", mine, &case["worth"]), ("rows", rows, &case["rows"])] {
                seen += 1;
                if same(&mine, today) { continue }
                wrong += 1;
                if wrong <= 6 { println!("{} case {i} {what}\n  mine  {mine}\n  today {today}", g["id"]) }
            }
        }
    }
    println!("{name}: {seen} compared, {wrong} differ");
    assert!(wrong == 0 && seen > 0);
}

#[test]
fn poe1() { compare(Game::Poe1, "worth-poe1") }
#[test]
fn poe2() { compare(Game::Poe2, "worth-poe2") }
