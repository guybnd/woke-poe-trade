//! Which tools are on, and the ready-made sets of them.
use crate::data::{Data, Module, Preset};
use serde_json::{Value, json};

fn off(settings: &Value) -> impl Iterator<Item = &str> { settings["woke"]["off"].as_array().into_iter().flatten().filter_map(Value::as_str) }
/// False for one this game doesn't have. An opt-in one has a switch of its own.
pub fn on(settings: &Value, poe2: bool, id: &str) -> bool {
    Data::of(poe2).modules.iter().find(|m| m.id == id).is_some_and(|m| m.opt || !off(settings).any(|o| o == id))
}
/// A tool of one game alone, and not of this one.
pub fn other_games(kind: &str, poe2: bool) -> bool {
    let has = |p2: bool| Data::of(p2).modules.iter().any(|m| m.kinds.iter().any(|k| k == kind));
    !has(poe2) && has(!poe2)
}
/// All of the settings there are before a choice of tools.
fn woke(settings: &mut Value) -> &mut Value {
    if !settings["woke"].is_object() { settings["woke"] = json!({ "setupDone": false, "version": 5, "off": [] }) }
    &mut settings["woke"]
}
pub fn set(settings: &mut Value, id: &str, on: bool) {
    let mut now: Vec<String> = off(settings).filter(|o| *o != id).map(String::from).collect();
    if !on { now.push(id.into()) }
    woke(settings)["off"] = json!(now);
}
/// Those a set switches: not the price check's own, and none that asks first.
fn listed(poe2: bool) -> impl Iterator<Item = &'static Module> { Data::of(poe2).modules.iter().filter(|m| m.group != "apt" && !m.opt) }
fn has(p: &Preset, id: &str) -> bool { p.all || p.on.iter().any(|o| o == id) }
/// The price check's own switches, and the other game's tools, stay as they are.
pub fn apply(settings: &mut Value, poe2: bool, p: &Preset) {
    let kept = off(settings).filter(|o| o.starts_with("apt-") || !Data::of(poe2).modules.iter().any(|m| m.id == *o)).map(String::from);
    let now: Vec<String> = kept.chain(listed(poe2).filter(|m| !has(p, &m.id)).map(|m| m.id.clone())).collect();
    woke(settings)["off"] = json!(now);
}
pub fn active(settings: &Value, poe2: bool) -> Option<&'static Preset> {
    let off: Vec<&str> = off(settings).collect();
    Data::of(poe2).presets.iter().find(|p| listed(poe2).all(|m| has(p, &m.id) != off.contains(&m.id.as_str())))
}
/// How many of its windows are placed.
pub fn placed(settings: &Value, m: &Module) -> usize { settings["widgets"].as_array().into_iter().flatten().filter(|w| m.kinds.iter().any(|k| w["wmType"] == *k)).count() }
pub fn runs(settings: &Value, poe2: bool, m: &Module) -> bool { on(settings, poe2, &m.id) && (m.bare || m.kinds.is_empty() || placed(settings, m) > 0) }
pub fn needing(settings: &Value, poe2: bool, need: &str) -> Vec<&'static Module> {
    Data::of(poe2).modules.iter().filter(|m| m.needs.iter().any(|n| n == need) && runs(settings, poe2, m)).collect()
}
