//! Prices set in exalts or divines: kept, read, shared, and what the file is made of.
use crate::common::*;
use serde_json::{Value, json};
use woke_loot::compose::{Config, Input, Snapshot, build};
use woke_loot::currency::{Currency, PerUnit, Typed, Unit};
use woke_loot::json::of;
use woke_loot::share::{self, Page, Shared};
use woke_loot::tuning::Game;

fn set(game: Game) -> Currency {
    let mut c = Currency { on: true, ..Currency::defaults(game) };
    c.rulers.insert("currency".into(), [0.05, 0.25, 1., 2.5, 10.]);
    c.starts_in.insert("currency".into(), [Some(Typed { unit: Unit::Exalt, n: 1., chaos: 0.05 }), None, None, None, Some(Typed { unit: Unit::Divine, n: 0.5, chaos: 10. })]);
    c
}
fn at(exalt: f64, divine: f64) -> PerUnit { PerUnit { exalt: Some(exalt), divine: Some(divine) } }
fn near(a: [f64; 5], b: [f64; 5]) { assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6), "{a:?} {b:?}") }

#[test]
fn kept_and_read_back() {
    for game in [Game::Poe1, Game::Poe2] {
        // Nothing of it in settings that don't use it, so older saves read as they were.
        assert!(of(&Currency::defaults(game)).get("startsIn").is_none());
        let c = set(game);
        let v = of(&c);
        assert_eq!(Currency::read(&v, game), Currency { slot_v: 1, ..c.clone() });
        near(c.at_rates(at(0.1, 40.)).rulers["currency"], [0.1, 0.25, 1., 2.5, 20.]);
        // No prices: as it was.
        assert_eq!(c.at_rates(PerUnit::default()), c);
        // The steps stay in order, and a price that gave way comes back.
        let up = c.at_rates(at(0.5, 40.));
        near(up.rulers["currency"], [0.5, 0.5, 1., 2.5, 20.]);
        near(c.at_rates(at(0.5, 2.)).rulers["currency"], [0.5, 0.5, 1., 2.5, 2.5]);
        // An older version writes another price and leaves the unit, or the ruler is gone.
        let mut old = v.clone();
        old["rulers"]["currency"][0] = json!(0.2);
        let read = Currency::read(&old, game);
        assert!(read.starts_in["currency"][0].is_none() && read.starts_in["currency"][4].is_some());
        old["rulers"] = json!({});
        assert!(Currency::read(&old, game).starts_in.is_empty());
        for bad in [json!([1]), json!("x"), json!([{ "in": "ex", "n": -1, "chaos": 0.05 }, null, null, null, { "in": "mirror", "n": 1, "chaos": 10 }]), Value::Null] {
            let mut odd = v.clone();
            odd["startsIn"]["currency"] = bad;
            assert!(Currency::read(&odd, game).starts_in.is_empty());
        }
    }
}

#[test]
fn a_shared_filter_brings_them() {
    for game in [Game::Poe1, Game::Poe2] {
        let t = tables(game);
        let mut theirs = Config::fresh(game);
        theirs.presets.currency = set(game);
        let code = share::encode(&Shared { edits: vec![], rules: vec![], presets: theirs.presets.clone(), parts: None, name: None, item_cats: None }, game);
        let got = share::decode(&code, game).unwrap().presets;
        assert_eq!(got.currency.starts_in, theirs.presets.currency.starts_in);
        let mine = Config::fresh(game).presets;
        let cx = t.ctx(mine.currency.tuning_id());
        for (pages, has) in [(vec![Page::Currency], true), (vec![Page::Loot], false)] {
            let c = share::merge(&cx, &mine, &got, &pages, &|_| None, 1).currency;
            assert_eq!(!c.starts_in.is_empty(), has, "{pages:?}");
        }
    }
}

/// The file's own rules go by today's rate, not only the window.
#[test]
fn the_file_follows_the_rate() {
    let t = tables(Game::Poe2);
    let mut cfg = Config::fresh(Game::Poe2);
    cfg.presets.currency = set(Game::Poe2);
    cfg.settle(&t);
    cfg.presets.currency = Currency { div_v: Some(2), ..set(Game::Poe2) };
    cfg.level = 4;
    for exalt in [0.03, 0.05, 0.08] {
        let mut two = prices::live().two;
        for (n, v) in [("Exalted Orb", exalt), ("Regal Orb", exalt * 0.9), ("Chaos Orb", 1.)] { two.item.insert(n.into(), v); }
        let s = Snapshot { divine: Some(20.), two, ..Snapshot::default() };
        let text = build(&t, &cfg, &Input { prices: Some(&s), ..Input::default() }).text();
        // One of it, whatever it costs: a rule for maps with no stack size names it, and it shows.
        let shows = |n: &str| text.split("\n\n").any(|b| b.lines().any(|l| l.starts_with("Show")) && b.contains(&format!("\"{n}\"")) && !b.contains("StackSize") && !b.contains("AreaLevel"));
        assert!(shows("Exalted Orb") && !shows("Regal Orb"), "{exalt}");
    }
}
