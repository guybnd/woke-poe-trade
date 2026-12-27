//! The empty "Add a mod" box against today's app.
#[allow(dead_code)]
mod saved;

use serde_json::{Value, json};
use std::path::Path;
use woke_core::{Game, GameData};
use woke_price::actions::Tiers;
use woke_price::add::{Gear, Index};
use woke_price::suggest::{Known, build_stats, popular, rolls, suggest};
use woke_price::tables::Tables;

fn compare(game: Game, name: &str) {
    let native = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder").to_path_buf();
    let public = native.join("../../renderer/public");
    let files = public.join("data");
    let data = GameData::load(&public, game).expect("game data");
    let (tables, tiers) = (Tables::load(&files, game).unwrap(), Tiers::load(&files, game).unwrap());
    let index = Index::new(&data, false);
    let mut lines = saved::lines(&native.join(format!("goldens/price/{name}.ndjson.gz")));
    let gear: Vec<(String, String)> = serde_json::from_value(lines.next().unwrap()["build"].clone()).unwrap();
    let (mut lists, mut wrong) = (0, 0);
    for g in lines {
        let item = woke_core::parser::parse(&data, g["text"].as_str().unwrap()).expect("item");
        let own: Vec<&str> = g["own"].as_array().unwrap().iter().map(|r| r.as_str().unwrap()).collect();
        let build = build_stats(&data, &gear, &item);
        let mut check = |what: &str, mine: Value| {
            lists += 1;
            if mine != g[what] { wrong += 1; if wrong <= 6 { println!("{} {what}\n  mine  {mine}\n  today {}", g["id"], g[what]) } }
        };
        check("build", json!(build));
        check("typed", ["life", "speed", "res"].iter().map(|q| index.search(q, None, &Gear::default(), &build).iter().map(|h| json!([index.entry(h).stat_ref, format!("{:?}", h.kind).to_lowercase()])).collect::<Value>()).collect());
        let can = rolls(&files, game, &tiers, &item);
        let list = |build: &[String], have: &[&str], picked: &[&str]| can.clone().map_or(Value::Null, |rolls| {
            let k = Known { rolls, build: build.to_vec(), popular: popular(&tables, &item, game == Game::Poe2) };
            suggest(&index, &k, have, picked).iter().map(|(h, from)| json!([index.entry(h).stat_ref, format!("{from:?}").to_lowercase()])).collect()
        });
        check("empty", list(&[], &[], &[]));
        check("like", list(&[], &own, &own[..own.len().min(3)]));
        check("totals", list(&[], &["+#% total Elemental Resistance", "+# total maximum Life"], &["+# total maximum Life"]));
        check("mine", list(&build, &own, &own));
    }
    println!("{name}: {lists} compared, {wrong} differ");
    assert!(wrong == 0 && lists > 150);
}

#[test]
fn poe1() { compare(Game::Poe1, "suggest-poe1") }
#[test]
fn poe2() { compare(Game::Poe2, "suggest-poe2") }
