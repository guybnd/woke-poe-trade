//! Settings an older version saved, read by this one: every value stays, in both games.
use crate::common::*;
use serde_json::Value;
use woke_loot::currency::Currency;
use woke_loot::{tuning::Game, weight_settings as ws};

/// Numbers as JSON has them: 1 and 1.0 are the same.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| same(v, w))),
        _ => a == b,
    }
}
const GAMES: [(Game, &str); 2] = [(Game::Poe1, "poe1"), (Game::Poe2, "poe2")];

#[test]
fn currency_settings() {
    for (game, name) in GAMES {
        let all: Vec<(Value, Value)> = golden(&format!("currency-settings-{name}"));
        assert!(!all.is_empty());
        for (i, (raw, want)) in all.into_iter().enumerate() {
            let got = serde_json::to_value(Currency::read(&raw, game)).unwrap();
            for (k, v) in want.as_object().unwrap() {
                assert!(same(&got[k], v), "{name} settings {i}: {k} is {}, not {v}, from {}", got[k], raw[k]);
            }
        }
    }
}
#[test]
fn gear_settings() {
    for (game, name) in GAMES {
        let all: Vec<(Value, Value, Value)> = golden(&format!("weights-settings-{name}"));
        assert!(!all.is_empty());
        for (i, (raw, want, restored)) in all.into_iter().enumerate() {
            for (want, again) in [(want, false), (restored, true)] {
                let got = serde_json::to_value(ws::normalize(&raw, game, again)).unwrap();
                for (k, v) in want.as_object().unwrap() {
                    assert_eq!(&got[k], v, "{name} settings {i} restored {again}: {k} from {raw}");
                }
            }
        }
    }
}
