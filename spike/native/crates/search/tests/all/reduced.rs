//! An affix of "30% reduced" asks for that much or more. The trade site counts
//! most of them below zero, and a few as they are said.
use crate::common::App;
use serde_json::{Value, json};

#[test]
fn a_reduced_affix_is_searched() {
    let less = [("poe1", "neutralisation", json!({ "max": -30 })), ("poe2", "antitoxin", json!({ "max": -36 }))];
    let as_said = [("poe1", "belt of sipping", json!({ "min": 10 })), ("poe2", "belt of sipping", json!({ "min": 8 }))];
    for (game, typed, want) in less.into_iter().chain(as_said) {
        let cards: Vec<Value> = App::new(game).cards(typed).iter().map(|c| serde_json::to_value(c).unwrap()).filter(|c| c["id"].as_str().unwrap().starts_with("affix:")).collect();
        assert!(!cards.is_empty(), "{game} {typed}");
        let url = cards[0]["actions"][0]["url"].as_str().unwrap();
        let want = [("{", "%7B"), ("}", "%7D"), ("\"", "%22"), (":", "%3A")].iter().fold(format!("\"value\":{want}"), |s, (c, code)| s.replace(c, code));
        assert!(url.contains(&want), "{game} {typed}: {url}");
    }
}
