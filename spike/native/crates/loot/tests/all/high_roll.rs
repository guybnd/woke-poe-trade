//! High variance: a unique worth far more with a top roll shows whatever its base sells for, in a look of its own.
use crate::common::*;
use woke_loot::cats::{Cat, Mode};
use woke_loot::compose::{self, Config, Input, Snapshot};
use woke_loot::doc::{Block, Visibility};
use woke_loot::matcher::{Facts, Matcher};
use woke_loot::style;
use woke_loot::tuning::Game;
use woke_loot::Str;

#[test]
fn a_cheap_base_shows_for_its_top_roll() {
    for (game, bases) in [(Game::Poe1, ["Crude Bow", "Moonstone Ring", "Gold Ring"]), (Game::Poe2, ["Crude Bow", "Gold Ring", "Torment Club"])] {
        let t = tables(game);
        let mut cfg = Config::fresh(game);
        cfg.level = 6;
        // Everything next to worthless.
        let mut set = prices::shaken(&[0.0001]);
        for name in ["Widowhail", "Ventor's Gamble", "Mjölner"] {
            set.two.unique.insert(name.into(), vec![(Str::new(), 0.0001)]);
        }
        let snap = if game == Game::Poe2 { Snapshot { divine: Some(prices::divine2()), two: set.two, ..Snapshot::default() } } else { Snapshot { divine: Some(174.0), items: set.items, ..Snapshot::default() } };
        for (mode, always) in [(Mode::Always, true), (Mode::Auto, false)] {
            if !always {
                cfg.presets.currency.cat_mode.insert("uniqvar".into(), mode.as_str().into());
            }
            let b = compose::build(&t, &cfg, &Input { prices: Some(&snap), build: None, mods: None, hold: None, start: None, dust: None });
            let m = Matcher::new(game, &b.doc);
            for base in bases {
                let at = format!("{game:?}, {base}, always {always}");
                assert_eq!(b.rows.iter().find(|r| r.name == base).map(|r| r.cat), Some(Cat::Uniqvar), "{at}");
                let facts: Facts = serde_json::from_value(serde_json::json!({ "name": base, "baseType": base, "rarity": "Unique", "areaLevel": 83, "itemLevel": 83, "identified": false, "replica": false, "foulborn": false, "corrupted": false, "vestigial": false, "mirrored": false, "synthesised": false, "fated": false, "socketGroups": [], "quality": 0, "width": 1, "height": 1 })).unwrap();
                let hit = m.find(&facts);
                let cream = |r: &Block| style::read(&r.actions).background.is_some_and(|b| b.rgb() == [255., 233., 166.]);
                assert_eq!((hit.visibility == Visibility::Show, hit.rule.is_some_and(cream)), (always, always), "{at}: {:?}", hit.rule.map(|r| (&r.kind, &r.tier)));
            }
        }
        // Before there are prices they are listed too.
        cfg.presets.currency.cat_mode.clear();
        let b = compose::build(&t, &cfg, &Input { prices: None, build: None, mods: None, hold: None, start: None, dust: None });
        for base in bases {
            assert_eq!(b.rows.iter().find(|r| r.name == base).map(|r| r.cat), Some(Cat::Uniqvar), "{game:?}, {base}, no prices");
        }
    }
}
