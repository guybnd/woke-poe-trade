//! Harvest swaps and a Chronicle's rooms against today's app. The answers come from
//! `goldens/price/run.sh chips-poe1` (and `chips-poe2`), which has not been run yet.
use woke_price as price;
#[allow(dead_code)]
mod saved;

use price::swap::{self, Mode};
use price::temple::{self, Mine};
use price::trade::search_body;
use price::*;
use serde_json::{Value, json};
use std::path::Path;
use woke_core::{Game, GameData};
use woke_price::tables::Tables;

/// 9 and 9.0 are one number.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().all(|(k, a)| b.get(k).is_some_and(|b| same(a, b))),
        _ => a == b,
    }
}

fn compare(game: Game, name: &str) {
    let native = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder").to_path_buf();
    let public = native.join("../../renderer/public");
    let data = GameData::load(&public, game).expect("game data");
    let tables = Tables::load(&public.join("data"), game).expect("tables");
    let config: swap::Config = serde_json::from_value(json!({ "on": { "res": true, "maxRes": true, "eleDamage": true, "flatDamage": true, "attribute": true } })).expect("config");
    let (mut seen, mut wrong) = (0, 0);
    for g in saved::lines(&native.join(format!("goldens/price/{name}.ndjson.gz"))) {
        let item = saved::read(&data, &g).expect("item");
        let mut check = |what: &str, mine: Value, today: &Value| {
            seen += 1;
            if same(&mine, today) { return }
            wrong += 1;
            if wrong <= 6 { println!("{} {what}\n  mine  {mine}\n  today {today}", g["id"]) }
        };
        let mut all = create_presets(&data, &tables, &item, &Options::new("Mirage")).expect("presets");
        let at = all.presets.iter().position(|p| p.id == all.active).expect("active");
        if !g["rooms"].is_null() {
            let mut p = all.presets[at].clone();
            let cost = |n: &str| { let n = n.encode_utf16().count(); (n % 3 != 0).then_some((n * 7 % 90 + 1) as f64) };
            let rooms = temple::rooms(&item, &p.stats, cost, vec![5., 8., 12., 9., 60., 7.]);
            let word = |m: Option<Mine>| m.map(|m| match m { Mine::On => "on", Mine::Off => "off", Mine::Mixed => "mixed" });
            check("rooms", rooms.iter().map(|r| json!([r.name, r.chaos, r.important, r.row.is_some()])).collect(), &g["rooms"]["list"]);
            let before = temple::my_temple(&p.stats, &rooms);
            check("my temple before", json!(word(before)), &g["rooms"]["before"]);
            temple::tick_mine(&mut p.stats, &rooms, before != Some(Mine::On));
            check("my temple after", json!(word(temple::my_temple(&p.stats, &rooms))), &g["rooms"]["after"]);
            let ticked = temple::ticked(&p.stats, &rooms);
            check("ticked", ticked.iter().map(|r| json!(r.name)).collect(), &g["rooms"]["ticked"]);
            check("their search", search_body(&data, &p.filters, &temple::room_stats(&ticked)).expect("body"), &g["rooms"]["search"]);
        }
        let p = &mut all.presets[at];
        for s in &mut p.stats { if let FilterOrGroup::Row(f) = s && f.hidden.is_none() { f.disabled = false } }
        let found = swap::detect(&item, &p.stats, &config);
        let swaps: Value = found.iter().map(|c| json!({
            "row": p.stats.iter().position(|s| s.head().id == c.row), "from": c.word(c.from), "to": c.targets.iter().map(|k| c.word(*k)).collect::<Vec<_>>(), "both": c.random_target,
            "any": c.body(&data, &p.filters, &p.stats, Mode::Any), "one": c.body(&data, &p.filters, &p.stats, Mode::Key(c.targets[0])),
        })).collect();
        check("swaps", swaps, &g["swaps"]);
    }
    println!("{name}: {seen} compared, {wrong} differ");
    assert!(wrong == 0 && seen > 20);
}

#[test]
#[ignore = "goldens/price/chips-poe1.ndjson.gz is not written yet"]
fn poe1() { compare(Game::Poe1, "chips-poe1") }
#[test]
#[ignore = "goldens/price/chips-poe2.ndjson.gz is not written yet"]
fn poe2() { compare(Game::Poe2, "chips-poe2") }
