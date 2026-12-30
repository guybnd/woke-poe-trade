//! Tink is for what is sure to be worth it: a base that can also be a cheap unique stops at Big, in the High variance look.
use crate::common::*;
use woke_loot::Str;
use woke_loot::compose::{self, Config, Input, Snapshot};
use woke_loot::currency::ItemEdit;
use woke_loot::economy::Price;
use woke_loot::matcher::{Facts, Matcher};
use woke_loot::style;
use woke_loot::tuning::Game;

/// The step a base drops at and whether it wears the High variance look.
fn drop(game: Game, cfg: &Config, base: &str, uniques: &[(&str, f64)]) -> (Str, bool) {
    let t = tables(game);
    let mut two = prices::none().two;
    let snap = if game == Game::Poe2 {
        for (n, v) in uniques { two.unique.insert((*n).into(), vec![(Str::new(), *v)]); }
        Snapshot { divine: Some(20.0), two, ..Snapshot::default() }
    } else {
        let items = uniques.iter().map(|(n, v)| Price { kind: "UniqueArmour".into(), name: (*n).into(), variant: base.into(), chaos: *v, gaps: Some(0.0), ..Price::default() }).collect();
        Snapshot { divine: Some(174.0), items, ..Snapshot::default() }
    };
    let b = compose::build(&t, cfg, &Input { prices: Some(&snap), build: None, mods: None, hold: None, start: None, dust: None });
    let facts: Facts = serde_json::from_value(serde_json::json!({ "name": base, "baseType": base, "itemClass": if base.ends_with(" Tablet") { "Tablet" } else { "Body Armours" }, "rarity": "Unique", "areaLevel": 83, "itemLevel": 83, "identified": false, "replica": false, "foulborn": false, "corrupted": false, "vestigial": false, "mirrored": false, "synthesised": false, "fated": false, "socketGroups": [], "quality": 0, "width": 2, "height": 3 })).unwrap();
    let hit = Matcher::new(game, &b.doc);
    let rule = hit.find(&facts).rule.unwrap();
    (rule.tier.clone(), style::read(&rule.actions).background.is_some_and(|b| b.rgb() == [255., 233., 166.]))
}

#[test]
fn a_base_that_can_be_junk_never_tinks() {
    for (game, base, junk, dear, other) in [(Game::Poe2, "Leather Vest", "Bristleboar", "The Wanderer", "The Wanderer"), (Game::Poe2, "Irradiated Tablet", "Mastered Domain", "The Grand Project", "Visions of Paradise"), (Game::Poe1, "Spidersilk Robe", "Soul Mantle", "The Covenant", "The Covenant")] {
        let mut cfg = Config::fresh(game);
        let at = |cfg: &Config, a: f64, b: f64| drop(game, cfg, base, &[(junk, a), (dear, b), (other, b)]);
        assert_eq!(at(&cfg, 0.01, 2000.0), ("s4".into(), true), "{base}, one of them junk");
        assert_eq!(at(&cfg, 1500.0, 2000.0), ("s5".into(), false), "{base}, both dear");
        assert_eq!(drop(game, &cfg, base, &[(dear, 2000.0)]), ("s4".into(), true), "{base}, one without a price");
        let row: Str = if base.ends_with(" Tablet") { format!("Unique {base}").into() } else { base.into() };
        cfg.presets.currency.items.insert(row, ItemEdit { step: Some(5), ..ItemEdit::default() });
        assert_eq!(at(&cfg, 0.01, 2000.0), ("s5".into(), false), "{base}, set to Tink by hand");
    }
}
