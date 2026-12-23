//! Every preset createPresets makes, and every body it is searched with,
//! against today's app.
#![recursion_limit = "256"]
mod bend;
mod print;
#[allow(dead_code)]
mod saved;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use woke_core::{Game, GameData};
use serde_json::Value;
use woke_price::tables::Tables;
use woke_price::trade::{bulk, exchange_body, map_exchange, search_body};
use woke_price::*;

fn native() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder").to_path_buf()
}

#[derive(Default)]
struct Tally {
    equal: usize,
    not: usize,
    wrong: BTreeMap<String, (usize, Vec<String>)>,
}
impl Tally {
    fn check(&mut self, at: &str, found: Vec<(String, String)>) {
        if found.is_empty() {
            self.equal += 1;
            return;
        }
        self.not += 1;
        for (path, text) in found {
            let w = self.wrong.entry(path).or_default();
            w.0 += 1;
            if w.1.len() < 3 { w.1.push(format!("{at}\n      {text}")) }
        }
    }
    fn show(&self, what: &str) {
        println!("{what}: {} equal, {} not", self.equal, self.not);
        let mut wrong: Vec<_> = self.wrong.iter().collect();
        wrong.sort_by_key(|(_, w)| std::cmp::Reverse(w.0));
        for (path, (count, some)) in wrong {
            println!("  {path}: {count}");
            for s in some { println!("    {s}") }
        }
    }
}

fn body(data: &GameData, filters: &ItemFilters, stats: &[FilterOrGroup], today: &Value) -> Vec<(String, String)> {
    let mut found = Vec::new();
    match search_body(data, filters, stats) {
        Ok(mine) => print::differ("body", &mine, today, &mut found),
        Err(_) if today["throws"] == true => {}
        Err(e) => found.push(("throws".into(), e.to_string())),
    }
    found
}

fn bulk_body(t: &mut Tally, at: &str, data: &GameData, item: &woke_core::ParsedItem, mine: &Presets, today: &Value) {
    let poe2 = data.is_poe2();
    let map = map_exchange(item, poe2);
    let Some(tag) = map.as_ref().map(|m| &m.tag).or(item.info.trade_tag.as_ref()) else {
        if !today.is_null() { t.check(at, vec![("missing".into(), today.to_string())]) }
        return;
    };
    let mut found = Vec::new();
    let map_seen = map.as_ref().map_or(Value::Null, |m| serde_json::json!([m.tag, m.label]));
    print::differ("map", &map_seen, &today["map"], &mut found);
    let have = bulk::have(&item.info.ref_name, poe2);
    print::differ("body", &exchange_body(&mine.presets[0].filters, tag, &have), &today["body"], &mut found);
    t.check(at, found);
}

fn compare(game: Game, name: &str) {
    let native = native();
    let public = native.join("../../renderer/public");
    let data = GameData::load(&public, game).expect("game data");
    let tables = Tables::load(&public.join("data"), game).expect("tables");
    let only = std::env::var("WOKE_ONLY").ok();
    let (mut items, mut presets) = (Tally::default(), Tally::default());
    let (mut bodies, mut bulks, mut bent) = (Tally::default(), Tally::default(), Tally::default());
    for g in saved::lines(&native.join(format!("goldens/price/{name}.ndjson.gz"))) {
        let id = g["id"].as_str().unwrap_or("?");
        if only.as_ref().is_some_and(|o| !id.contains(o.as_str())) { continue }
        let item = saved::read(&data, &g).expect("today's app reads this item");
        let mut item_wrong = Vec::new();
        for (league, golden) in ["Standard", "Mirage"].into_iter().zip(g["leagues"].as_array().expect("leagues")) {
            let mine = create_presets(&data, &tables, &item, &Options::new(league));
            let (mine, today) = match (mine, golden["presets"].as_array()) {
                (Ok(mine), Some(today_presets)) => (mine, (today_presets, &golden["active"])),
                (Err(_), None) => continue,
                (mine, today) => {
                    item_wrong.push(("throws".into(), format!("mine  {:?}\n      today {}", mine.err(), today.is_none())));
                    continue;
                }
            };
            let ids = |a: Vec<&str>, active: &str| format!("{} opens {active}", a.join(" "));
            let mine_ids = ids(mine.presets.iter().map(|p| p.id).collect(), mine.active);
            let today_ids = ids(today.0.iter().filter_map(|p| p["id"].as_str()).collect(), today.1.as_str().unwrap_or("?"));
            if mine_ids != today_ids {
                item_wrong.push(("presets".into(), format!("mine  {mine_ids}\n      today {today_ids}")));
            }
            bulk_body(&mut bulks, &format!("{id} {league}"), &data, &item, &mine, &golden["bulk"]);
            for t in today.0 {
                let mut found = Vec::new();
                match mine.presets.iter().find(|p| p.id == t["id"]) {
                    None => found.push(("missing preset".into(), t["id"].to_string())),
                    Some(p) => {
                        print::differ("filters", &print::filters(&p.filters), &t["filters"], &mut found);
                        print::differ("stats", &print::rows(&p.stats), &t["stats"], &mut found);
                    }
                }
                if let Some(p) = mine.presets.iter().find(|p| p.id == t["id"]) {
                    bodies.check(&format!("{id} {league} {}", t["id"]), body(&data, &p.filters, &p.stats, &t["body"]));
                }
                presets.check(&format!("{id} {league} {}", t["id"]), found);
            }
        }
        items.check(id, item_wrong);
        for (how, t) in g["bent"].as_array().into_iter().flatten().enumerate() {
            let made = create_presets(&data, &tables, &item, &Options::new("Mirage")).expect("presets");
            let mut p = made.presets.into_iter().last().expect("a preset");
            bend::bend(&mut p.filters, &mut p.stats, how + 1);
            bent.check(&format!("{id} bent {}", how + 1), body(&data, &p.filters, &p.stats, t));
        }
    }
    items.show(&format!("{name} items' preset lists"));
    presets.show(&format!("{name} presets"));
    bodies.show(&format!("{name} search bodies"));
    bent.show(&format!("{name} bent search bodies"));
    bulks.show(&format!("{name} exchange bodies"));
    let all = [&items, &presets, &bodies, &bent, &bulks];
    assert!(all.iter().all(|t| t.not == 0), "{name} differs from today's app");
    assert!(only.is_some() || presets.equal > 500, "too few presets compared");
}

#[test]
fn poe1_presets_as_today() { compare(Game::Poe1, "price-poe1") }
#[test]
fn poe2_presets_as_today() { compare(Game::Poe2, "price-poe2") }

