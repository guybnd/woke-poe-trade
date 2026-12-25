//! Watcher's Eye's mods and what is asked for them, against today's app (goldens/jewels/eye.golden.ts).
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};
use std::path::Path;
use woke_core::{Game, GameData};
use woke_jewels::eye::*;
use woke_jewels::megalo::num;

#[test]
fn as_today() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let public = here.join("../../../../renderer/public");
    let data = GameData::load(&public, Game::Poe1).unwrap();
    let mods = read(&std::fs::read(public.join("data/tips/uniques.json")).unwrap(), &data).unwrap();
    let or_null = |v: Option<f64>| v.map_or(Value::Null, num);
    let mut n = 0;
    for l in BufReader::new(flate2::read::GzDecoder::new(std::fs::File::open(here.join("../../goldens/jewels/eye.ndjson.gz")).unwrap())).lines() {
        let [what, asked, want]: [Value; 3] = serde_json::from_str(&l.unwrap()).unwrap();
        let got = match what.as_str().unwrap() {
            "mods" => mods.iter().map(|m| json!({ "id": m.id, "aura": m.aura, "line": m.line, "ranges": m.ranges.iter().map(|r| [num(r.0), num(r.1)]).collect::<Vec<_>>(), "tunable": m.tunable, "stat": m.stat, "parts": m.parts() })).collect(),
            "gems" => asked.as_array().unwrap().iter().map(|g| json!(aura_of(g.as_str().unwrap()))).collect(),
            _ => {
                let picks: Vec<Pick> = asked["picks"].as_array().unwrap().iter().map(|p| { let m = mods.iter().find(|m| p["id"] == *m.id).unwrap(); (m, m.least(p["min"].as_f64())) }).collect();
                let mut q = query(&picks, asked["atLeast"].as_u64().map(|n| n as usize));
                q["status"] = json!({ "option": "securable" });
                json!({ "least": picks.iter().map(|p| or_null(p.1)).collect::<Vec<_>>(), "text": text(&picks), "query": q })
            }
        };
        assert_eq!(got, want, "{what} {asked}");
        n += 1;
    }
    assert!(n > 400);
}
