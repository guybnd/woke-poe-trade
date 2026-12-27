//! The tier table each mod row shows on hover, against today's app
//! (goldens/price/tier-golden.ts).
use flate2::read::GzDecoder;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};
use std::path::Path;
use woke_core::{Game, GameData, parse};
use woke_price::actions::tiers::{TierTable, Tiers, may_have_tiers};
use woke_price::tables::Tables;
use woke_price::*;

fn number(v: &Value) -> String { v.as_f64().expect("a number").to_string() }
/// Today's tooltip as ours is written: each range as its line shows it.
fn plain(t: &Value) -> Value {
    let steps: Vec<Value> = t["steps"].as_array().unwrap().iter().map(|s| {
        let range = match s["text"].as_str() { Some(t) => t.to_owned(), None if s["min"] == s["max"] => number(&s["min"]), None => format!("{}–{}", number(&s["min"]), number(&s["max"])) };
        json!([s["tier"].as_f64(), range, s["level"].as_f64(), s["label"]])
    }).collect();
    json!([t["title"], t["sub"], steps, t["mine"].as_f64(), t["itemLevel"].as_f64(), t["raised"], t["note"], t["bench"]["text"], t["bench"]["cost"], t["bench"]["where"]])
}
fn ours(t: &TierTable) -> Value {
    let steps: Vec<Value> = t.steps.iter().map(|s| json!([s.tier as f64, s.range, s.level, s.label])).collect();
    let b = t.bench.as_ref();
    json!([t.title, t.sub, steps, t.mine as f64, t.item_level, t.raised, t.note(), b.map(|b| &b.text), b.map(|b| &b.cost), b.map(|b| &b.place)])
}

fn run(game: Game, name: &str, least: usize) {
    let native = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder");
    let public = native.join("../../renderer/public");
    let data = GameData::load(&public, game).expect("game data");
    let tables = Tables::load(&public.join("data"), game).expect("tables");
    let tiers = Tiers::load(&public.join("data"), game).expect("tiers");
    let file = std::fs::File::open(native.join("goldens/price").join(name)).expect("the goldens");
    let (mut rows, mut shown, mut wrong) = (0, 0, Vec::new());
    for line in BufReader::new(GzDecoder::new(file)).lines() {
        let g: Value = serde_json::from_str(&line.expect("a line")).expect("json");
        let item = parse(&data, g["text"].as_str().unwrap()).expect("the item reads");
        let made = create_presets(&data, &tables, &item, &Options::new("Standard")).expect("presets");
        for (p, t) in made.presets.iter().zip(g["presets"].as_array().unwrap()) {
            assert_eq!(p.id, t[0]);
            let all: Vec<&StatFilter> = p.stats.iter().flat_map(|s| match s { FilterOrGroup::Row(r) => vec![r], FilterOrGroup::Group(g) => std::iter::once(&g.meta).chain(&g.stats).collect() }).collect();
            let mine: Vec<Value> = all.iter().enumerate().filter(|(_, f)| may_have_tiers(f)).map(|(i, f)| json!([i, tiers.table(&tables, &item, f).as_ref().map(ours)])).collect();
            let today: Vec<Value> = t[1].as_array().unwrap().iter().map(|r| json!([r[0], if r[1].is_null() { Value::Null } else { plain(&r[1]) }])).collect();
            rows += today.len();
            shown += today.iter().filter(|r| !r[1].is_null()).count();
            if mine.len() != today.len() { wrong.push(format!("{} {}: {} rows, today {}", g["id"], p.id, mine.len(), today.len())) }
            for (m, t) in mine.iter().zip(&today) { if m != t { wrong.push(format!("{} {}\n  mine  {m}\n  today {t}", g["id"], p.id)) } }
        }
    }
    println!("{game:?}: {rows} rows, {shown} with a table, {} different", wrong.len());
    for w in wrong.iter().take(20) { println!("{}", w.chars().take(900).collect::<String>()) }
    assert!(wrong.is_empty());
    assert!(shown > least, "{shown}");
}

#[test]
fn poe1() { run(Game::Poe1, "tiers-poe1.ndjson.gz", 60) }
#[test]
fn poe2() { run(Game::Poe2, "tiers-poe2.ndjson.gz", 100) }
