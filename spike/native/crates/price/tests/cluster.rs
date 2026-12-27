//! The cluster jewel title's types, and the search after its picks, against
//! today's app (goldens/price/cluster-golden.ts).
#![recursion_limit = "256"]
#[allow(dead_code)]
mod print;
#[allow(dead_code)]
mod saved;

use print::{Tally, differ, plain};
use serde_json::{Value, json};
use std::path::Path;
use woke_core::{Game, GameData};
use woke_price::actions::cluster::*;
use woke_price::actions::{Edits, Panel};
use woke_price::tables::Tables;
use woke_price::trade::search_body;
use woke_price::*;

fn size(name: &Value) -> ClusterSize { ClusterSize::ALL.into_iter().find(|s| *name == s.name()).expect("a size") }
fn pick(p: &ClusterPick) -> Value { json!({ "name": p.name, "ref": p.stat_ref, "tradeId": p.trade_id, "text": p.text }) }

#[test]
fn cluster_title_as_today() {
    let native = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("goldens").is_dir()).expect("spike folder").to_path_buf();
    let public = native.join("../../renderer/public");
    let data = GameData::load(&public, Game::Poe1).expect("game data");
    let tables = Tables::load(&public.join("data"), Game::Poe1).expect("tables");
    let mut lines = saved::lines(&native.join("goldens/price/cluster-poe1.ndjson.gz"));
    let lists = lines.next().expect("the lists");
    for s in ClusterSize::ALL {
        let (mine, today) = (cluster_types(&data, s), &lists["lists"][s.name()]);
        assert_eq!(json!(mine.iter().map(pick).collect::<Vec<_>>()), today["types"], "{}", s.name());
        for q in today["asked"].as_array().unwrap() {
            assert_eq!(json!(match_types(&mine, q[0].as_str().unwrap()).iter().map(|t| &t.name).collect::<Vec<_>>()), q[1], "{} {}", s.name(), q[0]);
        }
    }
    let mut all = Tally::default();
    for g in lines {
        let id = format!("{} {}", g["id"].as_str().unwrap(), g["preset"].as_str().unwrap());
        let item = woke_core::parse(&data, g["text"].as_str().unwrap()).expect("the item reads");
        let own = ClusterSize::of(&item).expect("a cluster jewel");
        let mut presets = create_presets(&data, &tables, &item, &Options::new("Standard")).expect("presets");
        let preset = presets.presets.iter_mut().find(|p| g["preset"] == p.id).expect("preset");
        let mut edits = Edits::default();
        let copied = own_type(&data, &edits, preset.id, &preset.stats, own);
        for (i, step) in std::iter::once(&g["start"]).chain(g["steps"].as_array().unwrap()).enumerate() {
            if !step["do"].is_null() {
                let to = size(&step["do"][0]);
                let kind = if step["do"][1] == "own" { copied.clone().expect("its own type") } else { cluster_types(&data, to).into_iter().find(|t| step["do"][1] == t.name).expect("a type") };
                Panel::open(&data, &tables, None, &item, preset, &mut edits).pick_cluster(own, to, &kind);
            }
            let mut found = Vec::new();
            let now = current_type(&data, &edits, preset.id, &preset.stats, own);
            let mine = own_type(&data, &edits, preset.id, &preset.stats, own);
            // The title reads no game data; it says the same.
            differ("title", &json!(type_name(&edits, preset.id, &preset.stats, own)), &json!(now.as_ref().map(|t| &t.name)), &mut found);
            let listed = now.filter(|n| cluster_types(&data, picked_size(&edits, preset.id, own)).contains(n));
            differ("now", &json!(listed.map(|t| t.name)), &step["now"], &mut found);
            differ("own", &json!(mine.as_ref().map(pick)), &step["own"], &mut found);
            differ("size", &json!(picked_size(&edits, preset.id, own).name()), &step["size"], &mut found);
            differ("rows", &print::rows(&preset.stats), &step["stats"], &mut found);
            differ("filters", &print::filters(&preset.filters), &step["filters"], &mut found);
            match search_body(&data, &preset.filters, &preset.stats) {
                Ok(body) => differ("body", &plain(serde_json::to_value(body).unwrap()), &step["body"], &mut found),
                Err(e) => found.push(("body".into(), e.to_string())),
            }
            all.check(&format!("{id} step {i} {}", step["do"]), found);
        }
    }
    all.show("cluster titles");
    assert!(all.not == 0 && all.equal > 50, "differs from today's app");
}
