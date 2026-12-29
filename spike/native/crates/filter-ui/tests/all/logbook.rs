//! A PoE 2 logbook as the game copies it: its class is "Expedition Logbook", beside an older "Expedition Logbooks".
use crate::common::*;
use woke_core::GameData;
use woke_filter_ui::altf;
use woke_filter_ui::item_facts::item_facts;
use woke_loot::cats::Cat;
use woke_loot::compose::{self, Config, Input, Snapshot};
use woke_loot::tuning::*;

const COPY: &str = "Item Class: Expedition Logbook\nRarity: Currency\nExpedition Logbook\n--------\nStack Size: 1/10\n--------\nReveals an Ocean Biome on the Atlas\n--------\nConsumed via the Atlas at a Logbook Expedition node.";

#[test]
fn a_rule_covers_it() {
    let t = tables(Game::Poe2);
    let data = GameData::load(&renderer().join("public"), woke_core::Game::Poe2).unwrap();
    for (level, priced) in [0, 3, 6].into_iter().flat_map(|l| [(l, false), (l, true)]) {
        // A new player's settings.
        let mut cfg = Config::fresh(Game::Poe2);
        cfg.level = level;
        let set = if priced { prices::live() } else { prices::none() };
        let snap = Snapshot { divine: priced.then(prices::divine2), two: set.two, ..Snapshot::default() };
        let b = compose::build(&t, &cfg, &Input { prices: Some(&snap), build: None, mods: None, hold: None, start: None, dust: None });
        let cx = t.ctx(cfg.presets.currency.tuning_id());
        for copy in [COPY.to_string(), COPY.replace("Class: Expedition Logbook", "Class: Expedition Logbooks")] {
            let mut f = item_facts(&cx, &copy, woke_core::parse(&data, &copy).ok().as_ref());
            f.area_level = Some(80.);
            let x = altf::find(&b, &f, cfg.presets.currency.on);
            let rule = x.rule.expect("a rule");
            let at = format!("level {level}, prices {priced}, {:?}: {} {}", f.item_class, rule.kind, rule.tier);
            assert_ne!(rule.tier, "unknown", "{at}");
            assert!(!x.hidden, "{at}");
            if priced {
                assert!(altf::has_row(&rule), "{at}");
                assert_eq!(x.row.map(|r| r.cat), Some(Cat::Logbook2), "{at}");
            }
        }
    }
}
