//! Every kind of answer, card for card and line for line as today's.
use crate::common;
use common::*;
use serde_json::Value;
use std::collections::BTreeMap;

/// Cards other ports bring, by the start of their id.
fn others(poe2: bool) -> &'static [&'static str] {
    if poe2 { &["saved:trade:", "poe2-market", "answer:map-history", "answer:session-story", "answer:sales", "sales", "poe2-zone", "poe2-boss", "poe2-drop"] }
    else { &["saved:trade:", "boss:", "nightmare", "answer:listed", "listed", "answer:sales", "sales", "zone:", "drop:", "answer:session", "answer:map-history", "answer:net-worth", "answer:strategy-run", "net-worth", "worth-selling", "runs"] }
}
/// Today's card in our words: what says nothing goes, "with" functions are texts.
fn today(v: &Value) -> Value {
    match v {
        // A quest item's own tooltip.
        Value::Object(o) if v["content"]["model"]["frame"] == "quest" => today(&o["content"]["model"]),
        Value::Object(o) if v["frame"] == "quest" => {
            let lines: Vec<Vec<Value>> = o["sections"].as_array().unwrap().iter().map(|s| s.as_array().unwrap().iter().map(|l| l[0]["text"].clone()).collect()).collect();
            today(&serde_json::json!({ "name": o["name"], "own": { "quest": true, "art": o.get("art"), "sections": lines } }))
        }
        // A gem's tooltip is drawn from its name.
        Value::Object(o) if v["frame"].as_str().is_some_and(|f| f.starts_with("gem-")) => serde_json::json!({ "name": o["name"], "type": "SkillGem" }),
        Value::Object(o) => o.iter().filter(|(k, v)| !v.is_null() && **v != false && *k != "tipAt" && *k != "content" && !(v.as_array().is_some_and(Vec::is_empty) && *k != "sections" && *k != "actions" && *k != "cells")).map(|(k, v)| (k.clone(), today(v))).collect(),
        Value::Array(l) => l.iter().map(today).collect(),
        // Today's in the PC's own style; here the same words everywhere.
        Value::String(s) if s == "11/14/2026" => "14 November 2026".into(),
        Value::String(s) if s.contains("your time") => {
            let r = regex::Regex::new(r"(\w{3}), (\w{3}) (\d+), ").unwrap().replace(s, "$1 $3 $2, ");
            regex::Regex::new(r"(\w{3}),? (\d+) (\w+) at ").unwrap().replace(&r, "$1 $2 $3, ").into_owned().into()
        }
        // The game's mark on a text that isn't finished: today's app shows it.
        Value::String(s) if s.starts_with("DNT ") => woke_base::text::finished(s).unwrap_or("").into(),
        v => v.clone(),
    }
}
/// Since 2.0.9 the price check has two keys of its own that are set from the start; today's app has neither.
fn with_tick_keys(card: &Value) -> Value {
    let mut card = card.clone();
    if card["id"] != "keys" { return card }
    let rows = card["sections"][0]["rows"].as_array_mut().unwrap();
    let was = rows.len();
    rows.splice(1..1, [("Price Check: Deselect All", "Alt + N"), ("Price Check: Select Best", "Alt + B")].map(|(label, value)| serde_json::json!({ "label": label, "value": value })));
    card["sub"] = card["sub"].as_str().unwrap().replace(&format!("{was} hotkeys"), &format!("{} hotkeys", was + 2)).into();
    card
}
fn cards_as_today(game: &str) {
    let app = App::new(game);
    let only = std::env::var("KIND").unwrap_or_default();
    let kind = |id: &str| id.split([':', '|']).next().unwrap_or("").to_string();
    let (mut wrong, mut checked) = (BTreeMap::<String, (usize, Vec<String>)>::new(), 0);
    let mut missing: BTreeMap<String, usize> = Default::default();
    for l in &app.searches.of(one_of_each(app.poe2)) {
        let q = l["q"].as_str().unwrap();
        let mut got: BTreeMap<String, Value> = Default::default();
        let mut order: BTreeMap<String, Vec<String>> = Default::default();
        for s in app.ask(|a| app.search.find(q, a)) {
            for e in s.entries { if let woke_search::found::What::Card(c) = &e.what {
                order.entry(s.label.to_lowercase()).or_default().push(c.id.to_lowercase());
                got.insert(c.id.to_lowercase(), today(&serde_json::to_value(&**c).unwrap()));
            } }
        }
        let mut want_order: BTreeMap<String, Vec<String>> = Default::default();
        for s in l["found"].as_array().unwrap() {
            for e in s["entries"].as_array().unwrap().iter().filter(|e| e["kind"] == "lookup") {
                let id = e["card"]["id"].as_str().unwrap();
                if others(app.poe2).iter().any(|o| id.starts_with(o)) { continue }
                // Some ids hold a name, and names have the game's capitals now.
                let id = &*id.to_lowercase();
                want_order.entry(s["label"].as_str().unwrap().to_lowercase()).or_default().push(id.into());
                if !id.starts_with(&only) { got.remove(id); continue }
                checked += 1;
                let mut one = vec![];
                match got.remove(id) {
                    None => { *missing.entry(kind(id)).or_default() += 1; if !only.is_empty() { one.push(format!("{q:?} {id} isn't found")) } }
                    Some(g) => check(&mut one, &format!("{q:?} {id}"), &g, &today(&with_tick_keys(&e["card"]))),
                }
                if let Some(o) = one.pop() { let k = wrong.entry(kind(id)).or_default(); k.0 += 1; k.1.push(o) }
            }
        }
        // "movers" is the Market's own answer, today's card for the item stood aside for it.
        for id in got.keys().filter(|id| id.starts_with(&only) && q != "movers") { let k = wrong.entry(kind(id)).or_default(); k.0 += 1; k.1.push(format!("{q:?} {id} isn't there today")) }
        for (label, ids) in order { if let Some(w) = want_order.get(&label) && *w != ids && { let (mut a, mut b) = (w.clone(), ids.clone()); a.sort(); b.sort(); a == b } { let k = wrong.entry("order".into()).or_default(); k.0 += 1; k.1.push(format!("{q:?} {label}: {ids:?} for {w:?}")) } }
    }
    let list: Vec<String> = wrong.iter().map(|(k, w)| format!("{k}: {} differ\n    {}", w.0, w.1.iter().take(if only.is_empty() { 1 } else { 6 }).cloned().collect::<Vec<_>>().join("\n    "))).collect();
    if !missing.is_empty() { println!("missing: {missing:?}") }
    done(list, checked);
    assert!(missing.is_empty(), "some kinds aren't found");
}
#[test]
fn poe1_cards() { cards_as_today("poe1") }
#[test]
fn poe2_cards() { cards_as_today("poe2") }

/// What the price check can't read goes to the trade site.
#[test]
fn poe2_enter_on_what_has_no_price_check() {
    let app = App::new("poe2");
    let first = |q: &str| app.cards(q).into_iter().find(|c| c.name.to_lowercase() == q && c.item.is_some()).expect(q).actions[0].label.clone();
    assert_eq!((first("timeless jewel"), first("headhunter")), ("Trade Site".into(), "Price Check".into()));
}
