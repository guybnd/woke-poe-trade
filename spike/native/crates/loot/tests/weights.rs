mod common;
use common::*;
use serde_json::Value;
use woke_loot::{tuning::*, weight_settings as ws};

fn run(game: Game, name: &str) {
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
