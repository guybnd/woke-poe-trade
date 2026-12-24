//! What the filter does with real drops, and the files a new profile saves
//! (goldens/loot/fresh.ts).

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
fn drops_poe1() {
    drops(Game::Poe1, "poe1");
}
#[test]
fn drops_poe2() {
    drops(Game::Poe2, "poe2");
}

/// The whole file, first lines too, as the app's store saves it.
/// `own`: from this app's own settings for a new player, not from today's.
fn fresh(game: Game, name: &str, own: bool) {
    #[derive(Deserialize)]
    struct In {
        level: usize,
        config: Value,
    }
    let t = tables(game);
    let affixes: id_mods::AffixTable = woke_loot::ranks::json(&renderer().join("public/data/affix-tiers.json")).unwrap();
    let set = prices::live();
    let snap = if game == Game::Poe2 {
        Snapshot { divine: Some(prices::divine2()), two: set.two, ..Snapshot::default() }
    } else {
        Snapshot { items: set.items, clusters: set.clusters, ..Snapshot::default() }
    };
    check(
        &format!("{}-{name}", if own { "new-player" } else { "fresh" }),
        each(&format!("compose-fresh-{name}")).filter(|c| !own || c.id.starts_with("std")).map(|c| {
            let i: In = serde_json::from_value(c.input).unwrap();
            let mut raw = i.config;
            raw["neversink"] = json!({ "level": i.level });
            let cfg = if own {
                // Settled on the first level, as at a start, and moved to this one then.
                let mut cfg = Config::fresh(game);
                cfg.settle(&t);
                cfg.level = i.level;
                cfg
            } else {
                Config::read(&raw, game)
            };
            let x = Input { prices: Some(&snap), mods: Some(Mods { table: &affixes, seed: None }), ..Input::default() };
            (c.id, compose::build(&t, &cfg, &x).text(), c.text)
        }),
    );
}
#[test]
fn fresh_poe1() {
    fresh(Game::Poe1, "poe1", false);
}
#[test]
fn fresh_poe2() {
    fresh(Game::Poe2, "poe2", false);
}
/// A new player's settings aren't an old save's: the file is today's, byte for byte, at every Strictness.
#[test]
fn new_player_poe1() {
    fresh(Game::Poe1, "poe1", true);
}
#[test]
fn new_player_poe2() {
    fresh(Game::Poe2, "poe2", true);
}

/// Settings a native build from before the fix made come out as a new player's; today's app's stay as they are.
#[test]
fn a_line_set_too_high_is_mended_once() {
    use woke_loot::profiles::Profiles;
    for (game, name) in [(Game::Poe1, "poe1"), (Game::Poe2, "poe2")] {
        let tables = tables(game);
        let mut right = Config::fresh(game);
        right.settle(&tables);
        let right = right.save();
        for level in 0..7 {
            // As those builds had it: read as an old save, then moved.
            let mut c = Config::read(&json!({ "ownBase": true, "neversink": { "level": level }, "presets": { "currency": { "on": true }, "weights": { "on": true } } }), game);
            let unopened = c.save();
            c.settle(&tables);
            let mut old = c.save();
            old["savedSettings"] = json!({ "presets": old["presets"] });
            old["profiles"] = json!([{ "id": 1, "name": "One" }, { "id": 2, "name": "Two", "data": unopened }]);
            old["activeProfile"] = json!(1);
            let mended = Profiles::read(old.clone(), game);
            assert_eq!(mended.config["presets"], right["presets"], "{name} level {level}");
            assert_eq!(mended.config["savedSettings"]["presets"], right["presets"], "{name} level {level}: the last save");
            let mut two = mended.clone();
            assert!(two.switch(2));
            let mut two = two.settings();
            two.settle(&tables);
            assert_eq!(two.save()["presets"], right["presets"], "{name} level {level}: another profile");
            // Set there by you afterwards, it stays.
            let mut again = mended.config.clone();
            again["presets"]["weights"]["need"] = old["presets"]["weights"]["need"].clone();
            assert_eq!(Profiles::read(again.clone(), game).config["presets"], again["presets"]);
            // Brought over from today's app.
            old["sourceName"] = json!("");
            assert_eq!(Profiles::read(old.clone(), game).config["presets"], old["presets"]);
        }
    }
}
