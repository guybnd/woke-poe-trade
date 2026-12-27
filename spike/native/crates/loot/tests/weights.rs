mod common;
use common::*;
use serde::Deserialize;
use serde_json::Value;
use woke_loot::{doc, flask_weights, id_mods, own_base, tuning::*, weight_settings as ws, weights};

#[derive(Deserialize)]
struct In {
    tuning: TuningId,
    raw: Value,
    level: usize,
    ids: bool,
    classic: bool,
}
const HEADS: [&str; 7] = ["0-SOFT", "1-REGULAR", "2-SEMI-STRICT", "3-STRICT", "4-VERY-STRICT", "5-UBER-STRICT", "6-UBER-PLUS-STRICT"];

fn run(game: Game, name: &str) {
    let t = tables(game);
    let affixes: id_mods::AffixTable = woke_loot::ranks::json(&renderer().join("public/data/affix-tiers.json")).unwrap();
    check(name, texts(&format!("weights-{name}")).into_iter().map(|c| {
        let i: In = serde_json::from_value(c.input).unwrap();
        let cx = t.ctx(i.tuning);
        let w = ws::normalize(&i.raw, game, false);
        let mut d = doc::parse(&own_base::text(&cx, Some(HEADS[i.level]), None, 1.0));
        let ids = if i.ids { id_mods::groups(&affixes, &woke_loot::tables_gen::DEFAULT_SEED.iter().map(|s| s.as_str()).collect::<Vec<_>>(), &w.mult) } else { vec![] };
        weights::apply(&cx, &mut d, &ws::with_line(&cx, &w, i.level), &ids);
        flask_weights::apply(&cx, &mut d, &w, i.classic, i.level);
        (c.id, doc::serialize(&d, &[]), c.text)
    }));
    let g: Vec<(Value, Value, Value)> = golden(&format!("weights-settings-{name}"));
    for (i, (raw, want, restored)) in g.into_iter().enumerate() {
        for (want, again) in [(want, false), (restored, true)] {
            let got = serde_json::to_value(ws::normalize(&raw, game, again)).unwrap();
            for (k, v) in want.as_object().unwrap() {
                assert_eq!(&got[k], v, "{name} settings {i} restored {again}: {k} from {raw}");
            }
        }
    }
}
#[test]
fn poe1() {
    run(Game::Poe1, "poe1");
}
#[test]
fn poe2() {
    run(Game::Poe2, "poe2");
}
