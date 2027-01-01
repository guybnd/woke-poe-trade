//! What Ctrl + Space says of every PoE 2 item, as today's page says it
//! (goldens/loot/takes.golden.ts).
use crate::common::*;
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
    // A quarter of them each time, so every item has its turn.
    let mine = |k: usize| (0..real.len()).filter(|i| real[*i] && i % 4 == k % 4).collect::<Vec<_>>();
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
            if g["shown"] != *shown || g["where"].as_str().map(str::to_lowercase) != Some(place.to_lowercase()) { bad.push(format!("{k}: {} at {}\n  got  {g}\n  want {shown} {place}", all.items[i]["name"], c.area)) }
        }
    }
    assert!(bad.is_empty(), "{} of {n} differ\n{}", bad.len(), bad.iter().step_by((bad.len() / 25).max(1)).cloned().collect::<Vec<_>>().join("\n"));
    assert!(n > 1000, "only {n}");
}

#[test]
fn the_search_knows_the_same_items() {
    let ours = woke_filter_ui::takes::items(&tables(Game::Poe2));
    let key = |name: &str, unique: bool| (name.to_string(), unique);
    let today: Vec<Value> = golden::<All>("takes-poe2").items.into_iter().filter(|v| !v["name"].as_str().unwrap().starts_with("[DNT]")).collect();
    let mut seen = HashSet::new();
    for v in &today {
        let k = key(v["name"].as_str().unwrap(), v["rarity"] == "Unique");
        let Some((f, _)) = ours.iter().find(|(f, _)| k == key(&f.name, f.rarity.as_deref() == Some("Unique"))) else { panic!("{} is missing", v["name"]) };
        // A logbook is listed twice, with and without its class.
        if !seen.insert(k) { continue }
        assert_eq!(f.item_class.as_deref(), v["itemClass"].as_str(), "{}", v["name"]);
        assert_eq!((f.rarity.as_deref(), f.identified), (v["rarity"].as_str(), v["identified"].as_bool()), "{}", v["name"]);
        for (n, got) in [("stackSize", f.stack_size), ("gemLevel", f.gem_level), ("itemLevel", f.item_level), ("waystoneTier", f.waystone_tier), ("socketCount", f.socket_count)] { assert_eq!(got, v[n].as_f64(), "{} {n}", v["name"]) }
    }
    let more: Vec<_> = ours.iter().filter(|(f, _)| !f.name.starts_with("[DNT]") && !seen.contains(&key(&f.name, f.rarity.as_deref() == Some("Unique")))).map(|(f, _)| &f.name).collect();
    assert!(more.is_empty(), "today's app doesn't list {more:?}");
    let named = |typed: &str| woke_filter_ui::takes::named(&ours, typed).into_iter().map(|i| ours[i].0.name.to_string()).collect::<Vec<_>>();
    assert_eq!(named("waystone"), ["Waystone (Tier 1)", "Waystone (Tier 10)", "Waystone (Tier 11)"]);
    assert_eq!(named(" Exalted Orb ")[0], "Exalted Orb");
    assert_eq!(named("ex"), [""; 0]);
    // Three letters only find a name's start.
    assert!(named("orb").iter().all(|n| n.starts_with("Orb")));
}
