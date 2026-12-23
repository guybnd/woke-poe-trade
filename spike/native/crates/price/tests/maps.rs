//! The map strips against today's app, on every saved map, waystone and tablet.
//! The goldens aren't made yet: `goldens/price/run.sh maps-poe1` and `maps-poe2`.
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use woke_core::{Game, GameData};
use woke_price::maps::check;
use woke_price::maps::poe2::{self, Side, WaystoneMods};
use woke_price::maps::settings::{MapMods, Rating, Ratings};
#[allow(dead_code)]
mod saved;

fn native() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder").to_path_buf() }
/// 9 and 9.0 are one number.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| same(v, w))),
        _ => a == b,
    }
}
fn verdict(v: check::Verdict) -> &'static str { match v { check::Verdict::Skip => "skip", check::Verdict::Careful => "careful", check::Verdict::Run => "run" } }

#[test]
#[ignore = "needs goldens/price/maps-poe1.ndjson.gz"]
fn poe1_maps() {
    let data = GameData::load(&native().join("../../renderer/public"), Game::Poe1).expect("game data");
    let mut wrong = 0;
    for g in saved::lines(&native().join("goldens/price/maps-poe1.ndjson.gz")).filter(|g| g["text"].is_string()) {
        let item = saved::read(&data, &g).expect("item");
        let mut set = MapMods::default();
        for round in ["fresh", "rated"] {
            if round == "rated" {
                let all: Vec<(String, Rating)> = serde_json::from_value(g["ratings"].clone()).expect("ratings");
                *set.profile_mut().ratings_mut(check::mode_of(&item)) = Ratings(all);
            }
            let r = check::check(&data, &item, &set);
            let mine = json!({
                "verdict": verdict(r.verdict), "unsure": r.unsure(), "mods": r.mods.iter().map(|m| json!([m.matcher, m.text, m.rating])).collect::<Vec<_>>(),
                "juice": r.juice, "props": r.props, "unknown": r.unknown,
            });
            if !same(&mine, &g[round]) { wrong += 1; println!("{} {round}\n  mine  {mine}\n  today {}", g["id"], g[round]) }
        }
    }
    assert_eq!(wrong, 0);
}

#[test]
#[ignore = "needs goldens/price/maps-poe2.ndjson.gz"]
fn poe2_waystones_and_tablets() {
    let data = WaystoneMods::read(&std::fs::read(native().join("../../renderer/public/data/poe2/waystone-mods.json")).unwrap()).unwrap();
    for g in saved::lines(&native().join("goldens/price/maps-poe2.ndjson.gz")) {
        let f = poe2::waystone(g["text"].as_str().unwrap(), &data, &MapMods::default()).expect("a waystone or tablet");
        let (numbers, uses) = match f.side { Side::Numbers(n) => (json!(n), Value::Null), Side::Uses(n) => (Value::Null, json!(n)), Side::None => (Value::Null, Value::Null) };
        let mine = json!([f.verdict.map(verdict), f.headline, numbers, uses, f.rows.iter().map(|r| json!([r.key, r.rating])).collect::<Vec<_>>()]);
        assert!(same(&mine, &json!([g["verdict"], g["headline"], g["numbers"], g["uses"], g["rated"]])), "{}: {mine}\n{g}", g["id"]);
    }
}
