//! Settings an older version saved, read by this one: every value stays, in both games.
use crate::common::*;
use serde_json::{Value, json};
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

/// 1.330.10 knew no `chancing`, `currency` or `weights`, nor `weapons.offHands`: it wrote the rest, and left the last save alone.
#[test]
fn what_an_older_version_dropped_comes_back() {
    use woke_loot::{compose::Config, profiles::Profiles};
    for (game, name) in GAMES {
        let mut c = Config::fresh(game);
        c.presets.currency.line = 0.5;
        c.presets.weights.need = 21.0;
        c.presets.chancing.div = 7.0;
        let whole = c.save();
        let mut v = whole.clone();
        (v["presets"]["weapons"]["offHands"], v["presets"]["gear"]["moves"]) = (json!(["Foci"]), json!({ "Gold Ring": "r1", "Ruby Ring": "r2" }));
        v["savedSettings"] = json!({ "edits": [], "rules": [], "presets": v["presets"] });
        // It also changed what it knows: that stays.
        (v["presets"]["bigger"]["on"], v["presets"]["gear"]["moves"]) = (true.into(), json!({ "Gold Ring": "r1" }));
        let kept = v.clone();
        let drop = |v: &mut Value| {
            for k in ["chancing", "currency", "weights"] { v["presets"].as_object_mut().unwrap().remove(k); }
            v["presets"]["weapons"].as_object_mut().unwrap().remove("offHands");
        };
        drop(&mut v);
        // The same for a filter that isn't in use.
        let stored = v.clone();
        v["profiles"] = json!([{ "id": 1, "name": "One" }, { "id": 2, "name": "Two", "data": stored }]);
        v["activeProfile"] = 1.into();
        let mut p = Profiles::read(v.clone(), game);
        for at in ["in use", "stored"] {
            if at == "stored" { assert!(p.switch(2)) }
            let s = p.settings().presets;
            assert!(s.currency.on && s.weights.on && s.chancing.on, "{name}, {at}");
            assert_eq!((s.currency.line, s.weights.need, s.chancing.div), (0.5, 21.0, 7.0), "{name}, {at}");
            assert_eq!(p.config["presets"]["weapons"]["offHands"], json!(["Foci"]), "{name}, {at}");
            assert_eq!((&p.config["presets"]["bigger"]["on"], &p.config["presets"]["gear"]["moves"]), (&json!(true), &json!({ "Gold Ring": "r1" })), "{name}, {at}");
        }
        // Off when it was saved: it stays off.
        v["savedSettings"]["presets"]["currency"]["on"] = false.into();
        assert!(!Profiles::read(v, game).settings().presets.currency.on, "{name}");
        // Nothing dropped: turned off since, or cleared, isn't undone.
        let mut v = kept;
        v["presets"]["currency"]["on"] = false.into();
        v["presets"]["weapons"].as_object_mut().unwrap().remove("offHands");
        let p = Profiles::read(v, game);
        assert!(!p.settings().presets.currency.on && p.config["presets"]["weapons"].get("offHands").is_none(), "{name}");
    }
}
