//! What Ctrl + Space says of every PoE 2 item, as today's page says it
//! (goldens/loot/takes.golden.ts).
#[path = "../../loot/tests/common/mod.rs"]
mod common;
use common::*;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashSet;
use std::path::Path;
use woke_filter_ui::takes::takes;
use woke_loot::compose::{self, Config, Input, Mods, Snapshot};
use woke_loot::{dust, id_mods, tuning::*};

#[derive(Deserialize)]
struct In { config: Value, set: String, level: usize }
#[derive(Deserialize)]
struct Case { input: In, area: f64, rows: Vec<(bool, String)> }
#[derive(Deserialize)]
struct All { items: Vec<Value>, cases: Vec<Case> }

#[test]
fn as_today() {
    let game = Game::Poe2;
    let t = tables(game);
    let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
    let affixes: id_mods::AffixTable = woke_loot::ranks::json(&public.join("data/affix-tiers.json")).unwrap();
    let dust = dust::Table::load(&public).unwrap();
    let all = golden::<All>("takes-poe2");
    // The game's own leftovers, which no player sees, and a name listed twice: today's page answers for the first of them.
    let mut seen = HashSet::new();
    let real: Vec<bool> = all.items.iter().map(|v| !v["name"].as_str().unwrap().starts_with("[DNT]") && seen.insert((v["name"].clone(), v["rarity"].clone()))).collect();
    // A fifth of them each time, so every item has its turn.
    let mine = |k: usize| (0..real.len()).filter(|i| real[*i] && i % 5 == k % 5).collect::<Vec<_>>();
    let (mut n, mut bad) = (0, vec![]);
    for (k, c) in all.cases.into_iter().enumerate() {
        let mut raw = c.input.config;
        raw["neversink"] = serde_json::json!({ "level": c.input.level });
        let cfg = Config::read(&raw, game).own(game);
        let priced = c.input.set != "none";
        let snap = Snapshot { divine: priced.then(prices::divine2), two: if priced { prices::live() } else { prices::none() }.two, ..Snapshot::default() };
        let b = compose::build(&t, &cfg, &Input { prices: Some(&snap), build: None, mods: Some(Mods { table: &affixes, seed: None }), hold: None, start: None, dust: Some(&dust) });
        let mine = mine(k);
        let asked = Value::Object(mine.iter().map(|i| (i.to_string(), all.items[*i].clone())).collect());
        let got = takes(&b, &asked, c.area, cfg.presets.currency.on);
        for i in mine {
            let (shown, place) = &c.rows[i];
            let g = &got[i.to_string()];
            n += 1;
            if g["shown"] != *shown || g["where"] != **place { bad.push(format!("{k}: {} at {}\n  got  {g}\n  want {shown} {place}", all.items[i]["name"], c.area)) }
        }
    }
    assert!(bad.is_empty(), "{} of {n} differ\n{}", bad.len(), bad.iter().step_by((bad.len() / 25).max(1)).cloned().collect::<Vec<_>>().join("\n"));
    assert!(n > 5000, "only {n}");
}
