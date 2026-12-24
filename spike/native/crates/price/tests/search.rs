//! The search today's app sends for every item text in testing/fixtures, and
//! for the same items copied or typed another way and under other settings,
//! against ours (goldens/price/search-golden.ts).
#![recursion_limit = "256"]
#[allow(dead_code)]
mod print;

use flate2::read::GzDecoder;
use print::Tally;
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::path::Path;
use woke_core::{Game, GameData, parse};
use woke_price::tables::Tables;
use woke_price::trade::search_body;
use woke_price::*;

/// `how` names a setting where the text is as it was.
fn options(how: &str) -> Options {
    let mut o = Options::new("Standard");
    match how {
        "range 0" => o.search_stat_range = 0.,
        "range 25" => o.search_stat_range = 25.,
        "range 100" => o.search_stat_range = 100.,
        "everyone" => o.merchant_only = false,
        "divine only" => o.currency = Some("divine".into()),
        "app collapse" => o.collapse_listings = Collapse::App,
        "stock" => o.activate_stock_filter = true,
        _ => {}
    }
    o
}

fn compare(data: &GameData, tables: &Tables, g: &Value) -> Vec<(String, String)> {
    let how = g["how"].as_str().expect("how");
    let item = match (parse(data, g["text"].as_str().expect("text")), g["unread"].as_str()) {
        (Ok(item), None) => item,
        (Err(e), Some(today)) if e.as_str() == today => return vec![],
        (mine, today) => return vec![("read".into(), format!("mine  {:?}\n      today {today:?}", mine.map(|i| i.info.ref_name.clone()).map_err(|e| e.as_str())))],
    };
    let made = match (create_presets(data, tables, &item, &options(how)), g["throws"] == true) {
        (Ok(made), false) => made,
        (Err(_), true) => return vec![],
        (mine, today) => return vec![("throws".into(), format!("mine  {:?}\n      today {today}", mine.err()))],
    };
    let mut found = vec![];
    if made.active != g["active"] { found.push(("opens".into(), format!("mine  {}\n      today {}", made.active, g["active"]))) }
    let today = g["presets"].as_array().expect("presets");
    if made.presets.len() != today.len() { found.push(("presets".into(), format!("mine  {}\n      today {}", made.presets.len(), today.len()))) }
    for t in today {
        let (id, today) = (&t[0], &t[1]);
        let Some(p) = made.presets.iter().find(|p| p.id == *id) else {
            found.push(("missing preset".into(), id.to_string()));
            continue;
        };
        match search_body(data, &p.filters, &p.stats) {
            Ok(mine) => { print::differ("body", &mine, today, &mut found); print::order("body", &mine, today, &mut found) }
            Err(_) if today["throws"] == true => {}
            Err(e) => found.push(("throws".into(), e.to_string())),
        }
    }
    found
}

fn run(game: Game, name: &str) {
    let native = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder");
    let public = native.join("../../renderer/public");
    let data = GameData::load(&public, game).expect("game data");
    let tables = Tables::load(&public.join("data"), game).expect("tables");
    let only = std::env::var("WOKE_ONLY").ok();
    let file = std::fs::File::open(native.join(format!("goldens/price/{name}.ndjson.gz"))).expect("goldens");
    let mut by_how: BTreeMap<String, Tally> = BTreeMap::new();
    let mut unread = 0;
    for line in BufReader::new(GzDecoder::new(file)).lines() {
        let g: Value = serde_json::from_str(&line.expect("line")).expect("json");
        let id = g["id"].as_str().expect("id");
        if only.as_ref().is_some_and(|o| !id.contains(o.as_str())) { continue }
        unread += g["unread"].is_string() as usize;
        by_how.entry(g["how"].as_str().expect("how").into()).or_default().check(id, compare(&data, &tables, &g));
    }
    for (how, t) in &by_how { t.show(&format!("{name}, {how}")) }
    let (equal, not) = by_how.values().fold((0, 0), |n, t| (n.0 + t.equal, n.1 + t.not));
    println!("{name}: {equal} cases equal, {not} not; {unread} of them neither app reads");
    assert_eq!(not, 0, "{name} differs from today's app");
    assert!(only.is_some() || equal > 1000, "too few compared");
}

#[test]
fn poe1_searches_as_today() { run(Game::Poe1, "search-poe1") }
#[test]
fn poe2_searches_as_today() { run(Game::Poe2, "search-poe2") }
