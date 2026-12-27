//! What each mod is worth and what "By value" does, against today's app. The
//! answers come from `goldens/price/run.sh worth-poe1` (and `worth-poe2`).
use woke_price as price;
#[allow(dead_code)]
mod saved;

use price::actions::worth::{DEFAULT_SEED, WorthBand, apply, apply_wanted, estimate};
use price::filters::wanted::list_of;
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
            let mut stats = made.clone();
            let worth = estimate(&stats, &DEFAULT_SEED, case["input"]["fair"].as_f64());
            apply(&mut stats, &worth);
            let mine: Value = worth.iter().map(|w| json!([
                w.stat_ref, w.share, w.chaos,
                match w.band() { WorthBand::Carry => "carry", WorthBand::Adds => "adds" },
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

/// Each row of a PoE 2 item with everything ticked: its text, its roll, and its min after "By value".
fn by_wanted(name: &str) -> Vec<(String, f64, Option<f64>)> {
    let native = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder").to_path_buf();
    let (public, text) = (native.join("../../renderer/public"), native.join(format!("../../testing/fixtures/poe2/{name}.txt")));
    let data = GameData::load(&public, Game::Poe2).expect("game data");
    let tables = Tables::load(&public.join("data"), Game::Poe2).expect("tables");
    let item = woke_core::parser::parse(&data, &std::fs::read_to_string(text).expect("fixture")).expect("item");
    let mut all = create_presets(&data, &tables, &item, &Options::new("Standard")).expect("presets");
    let at = all.presets.iter().position(|p| p.id == all.active).expect("active");
    let stats = &mut all.presets[at].stats;
    for s in stats.iter_mut() { if let FilterOrGroup::Row(f) = s && f.hidden.is_none() && !f.in_total { f.disabled = false } }
    apply_wanted(stats, list_of(&tables, &item).expect("a list"));
    stats.iter().filter_map(|s| match s {
        FilterOrGroup::Row(f) if f.hidden.is_none() && !f.in_total => f.roll.as_ref().map(|r| {
            (f.stat_ref.clone(), r.value, r.min)
        }),
        _ => None,
    }).collect()
}

#[test]
fn poe2_goes_by_the_wanted_mods() {
    let min = |name: &str, text: &str| by_wanted(name).into_iter().find(|r| r.0 == text).unwrap_or_else(|| panic!("{name} has no {text}")).2;
    // Bought for: 30% of the way down its tier. A total counts by the mods in it.
    assert_eq!(min("RareRingResLife", "#% total Elemental Resistance"), Some(102.));
    assert_eq!(min("RareRingResLife", "+# total maximum Life"), Some(91.));
    // Nobody buys a ring for it, and an implicit rarity is on every one of its base.
    assert_eq!(min("RareRingResLife", "+# total maximum Mana"), Some(165.));
    assert_eq!(min("RareRingResLife", "#% increased Rarity of Items found"), Some(6.));
    // A weapon's DPS counts by the mods in it: 1420 of 1220 to 1541 on one that rolled 1507.
    assert_eq!(min("HighDamageRareItem", "Physical DPS: #"), Some(1420.));
    assert_eq!(min("HighDamageRareItem", "# to Level of all Projectile Skills"), Some(7.));
    assert_eq!(min("HighDamageRareItem", "# to Accuracy Rating"), Some(175.));
    // No good mods in its damage: any roll.
    assert_eq!(min("RareItem", "Total DPS: #"), Some(147.));
}
