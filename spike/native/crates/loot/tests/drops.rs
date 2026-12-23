//! What the filter does with real drops, and the files a new profile saves.
//! The goldens aren't captured yet (goldens/loot/fresh-poe1.golden.ts and
//! drops-poe2.golden.ts), so these are off, and nothing here has been compared.

mod common;
use common::*;
use serde::Deserialize;
use serde_json::{Value, json};
use woke_loot::compose::{self, Config, Input, Mods, Snapshot};
use woke_loot::doc::Visibility;
use woke_loot::matcher::{Facts, Matcher};
use woke_loot::{doc, id_mods, tuning::Game};

#[derive(Deserialize)]
struct Drops {
    facts: Vec<Facts>,
    filters: Vec<Filter>,
}
#[derive(Deserialize)]
struct Filter {
    id: String,
    answers: Vec<(Visibility, u32, Vec<u32>)>,
}

/// Every item in the text today's app wrote: the same rule decides.
fn drops(game: Game, name: &str) {
    let d: Drops = golden(&format!("drops-{name}"));
    let file = format!("compose-fresh-{name}");
    let mut texts = each(&file);
    let (mut n, mut bad) = (0, Vec::new());
    for f in d.filters {
        let t = texts.next().expect("a text for every filter");
        assert_eq!(t.id, f.id);
        assert_eq!(d.facts.len(), f.answers.len());
        let doc = doc::parse(&t.text);
        let m = Matcher::new(game, &doc);
        for (i, want) in d.facts.iter().zip(&f.answers) {
            let got = m.find(i);
            let got = (got.visibility, got.rule.map_or(0, |b| b.line), got.uncertain.iter().map(|b| b.line).collect::<Vec<_>>());
            n += 1;
            if got != *want {
                bad.push(format!("{}: {} at area {:?}: got {got:?}, want {want:?}", f.id, i.name, i.area_level));
            }
        }
    }
    assert!(bad.is_empty(), "{name}: {} of {n} differ\n{}", bad.len(), bad[..bad.len().min(20)].join("\n"));
}
#[test]
#[ignore = "no golden yet: sh goldens/loot/run.sh fresh-poe1"]
fn drops_poe1() {
    drops(Game::Poe1, "poe1");
}
#[test]
#[ignore = "no golden yet: sh goldens/loot/run.sh drops-poe2"]
fn drops_poe2() {
    drops(Game::Poe2, "poe2");
}

/// The whole file, first lines too, as the app's store saves it.
#[test]
#[ignore = "no golden yet: sh goldens/loot/run.sh fresh-poe1"]
fn fresh_poe1() {
    #[derive(Deserialize)]
    struct In {
        level: usize,
        config: Value,
    }
    let t = tables(Game::Poe1);
    let affixes: id_mods::AffixTable = woke_loot::ranks::json(&renderer().join("public/data/affix-tiers.json")).unwrap();
    let set = prices::live();
    let snap = Snapshot { items: set.items, clusters: set.clusters, ..Snapshot::default() };
    check(
        "fresh-poe1",
        each("compose-fresh-poe1").map(|c| {
            let i: In = serde_json::from_value(c.input).unwrap();
            let mut raw = i.config;
            raw["neversink"] = json!({ "level": i.level });
            let cfg = Config::read(&raw, Game::Poe1);
            let x = Input { prices: Some(&snap), mods: Some(Mods { table: &affixes, seed: None }), ..Input::default() };
            (c.id, compose::build(&t, &cfg, &x).text(), c.text)
        }),
    );
}
