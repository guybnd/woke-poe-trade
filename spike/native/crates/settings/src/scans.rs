//! The screen scans' own entries. A scan only starts from its key or its panel,
//! so it has both from the moment it's switched on, wherever that was: Setup, an
//! import, All tools (today's Config.ts and OverlayWindow.vue, which do it only
//! while the page runs).
use crate::upgrade::OLD_CARRY_KEY;
use crate::{Settings, text, truthy};
use serde_json::{Map, Value};
use std::collections::BTreeSet;

/// Each scan's kind, its module, and where it says that it had its entry once:
/// one taken off the overlay since stays off.
const SCANS: [(&str, &str, &str); 2] = [("woke-essence-scan", "essence-scan", "essenceScanSeeded"), ("woke-runeshape-scan", "runeshape-scan", "runeshapeScanSeeded")];

/// "Alt + V" and "V + Alt" are one.
fn parts(key: &str) -> BTreeSet<&str> { key.split(" + ").collect() }
/// Looks like a key: "Ctrl + Alt + G".
fn is_key(s: &str) -> bool {
    let Some((held, last)) = s.rsplit_once(" + ") else { return false };
    let name = |p: &str| { let mut c = p.chars(); c.next().is_some_and(|c| c.is_ascii_uppercase()) && c.as_str().len() > 0 && c.all(|c| c.is_ascii_lowercase()) };
    held.split(" + ").all(name) && !last.is_empty() && last.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
fn keys_in<'a>(v: &'a Value, out: &mut Vec<BTreeSet<&'a str>>) {
    match v {
        Value::String(s) if is_key(s) => out.push(parts(s)),
        Value::Array(l) => l.iter().for_each(|v| keys_in(v, out)),
        Value::Object(o) => o.iter().filter(|(k, _)| *k != "widgets").for_each(|(_, v)| keys_in(v, out)),
        _ => {}
    }
}

impl Settings {
    /// Which scans are on, for the next `add_scans`.
    pub fn scans_on(&self) -> [bool; 2] { SCANS.map(|(_, module, _)| self.module_on(module)) }
    /// Gives a scan that was just switched on its entry, hidden and with its
    /// keys but for those in use. `was`: what `scans_on` said before; none when
    /// these settings are the first of their game. `first`: what a tool's entry
    /// starts with. True: the settings changed.
    pub fn add_scans(&mut self, was: Option<[bool; 2]>, first: impl Fn(&str) -> Option<Value>) -> bool {
        // Never set up: which tools are on isn't chosen yet.
        if !self.value["woke"].is_object() { return false }
        let mut changed = false;
        for (i, (kind, module, once)) in SCANS.into_iter().enumerate() {
            if !self.module_on(module) { continue }
            let had = truthy(&self.value["woke"][once]);
            if had && was.is_none_or(|w| w[i]) { continue }
            if self.widget(kind).is_null() {
                let Some(Value::Object(entry)) = first(kind) else { continue };
                self.add_scan(kind, entry);
                changed = true;
            }
            if !had { self.value["woke"][once] = true.into(); changed = true }
        }
        changed
    }
    /// Takes out of a scan's first settings the keys that something else has.
    fn spare_keys(&self, entry: &mut Map<String, Value>) {
        let price = self.widget("price-check");
        let check = format!("{} + {}", text(&price["hotkeyHold"]), text(&price["hotkey"]));
        let mut used = vec![parts(&check)];
        keys_in(&self.value, &mut used);
        // The two scans share a key: they are never in one game.
        for w in self.widgets().iter().filter(|w| !SCANS.iter().any(|s| w["wmType"] == s.0)) { keys_in(w, &mut used) }
        let taken = |k: &str| is_key(k) && used.contains(&parts(k));
        // The old one does as well as none.
        if entry.get("carryHotkey").and_then(Value::as_str).is_some_and(taken) { entry["carryHotkey"] = OLD_CARRY_KEY.into() }
        for v in entry.values_mut() { if v.as_str().is_some_and(taken) { *v = Value::Null } }
    }
    /// What a bare entry of a scan, put there from All tools, is filled in with. None: it's no scan, or has its keys.
    pub fn first_of_scan(&self, i: usize, first: &Map<String, Value>) -> Option<Map<String, Value>> {
        let w = self.widgets().get(i)?;
        if !SCANS.iter().any(|s| w["wmType"] == s.0) || w.get("hotkey").is_some() { return None }
        let mut first = first.clone();
        self.spare_keys(&mut first);
        Some(first)
    }
    fn add_scan(&mut self, kind: &str, mut entry: Map<String, Value>) {
        self.spare_keys(&mut entry);
        let id = self.widgets().iter().filter_map(|w| w["wmId"].as_i64()).max().unwrap_or(0) + 1;
        entry.extend([("wmId".into(), id.into()), ("wmType".into(), kind.into()), ("wmWants".into(), "hide".into()), ("wmZorder".into(), Value::Null)]);
        if let Some(list) = self.value["widgets"].as_array_mut() { list.push(entry.into()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Game;
    use serde_json::json;

    fn first(kind: &str) -> Option<Value> {
        Some(match kind {
            "woke-essence-scan" => json!({ "wmFlags": ["invisible-on-blur"], "wmTitle": "Essence scan", "hotkey": "Alt + V", "onceHotkey": null }),
            _ => json!({ "wmFlags": ["invisible-on-blur"], "wmTitle": "Expedition Solver", "hotkey": "Alt + J", "scanHotkey": "Alt + Q", "carryHotkey": "Alt + X" }),
        })
    }
    fn with(game: Game, off: &[&str], more: Value) -> Settings {
        let mut widgets = vec![json!({ "wmId": 1, "wmType": "price-check", "hotkeyHold": "Ctrl", "hotkey": "D" })];
        widgets.extend(more.as_array().unwrap().iter().cloned());
        Settings::new(game, json!({ "widgets": widgets, "woke": { "off": off, "essenceScanSeeded": true, "runeshapeScanSeeded": true } }))
    }

    #[test]
    fn switched_on_it_has_its_panel_and_keys_in_both_games() {
        for (game, module, kind, key) in [(Game::Poe1, "essence-scan", "woke-essence-scan", "hotkey"), (Game::Poe2, "runeshape-scan", "woke-runeshape-scan", "scanHotkey")] {
            let mut s = with(game, &[module], json!([]));
            let was = s.scans_on();
            assert!(!s.add_scans(None, first) && !s.add_scans(Some(was), first), "off");
            s.set_module(module, true);
            assert!(s.add_scans(Some(was), first));
            let w = s.widget(kind);
            assert_eq!((&w["wmId"], &w["wmWants"], w[key].is_string()), (&json!(2), &json!("hide"), true));
            // The game's own tool only, and once.
            assert_eq!(s.widgets().len(), 2);
            assert!(!s.add_scans(Some(was), first) && !s.add_scans(Some(s.scans_on()), first));
            // Taken off the overlay it stays off, after a restart too.
            s.remove(&[2]);
            assert!(!s.add_scans(Some(s.scans_on()), first) && !s.add_scans(None, first));
        }
    }
    #[test]
    fn on_from_the_start_it_gets_them_once() {
        let mut s = with(Game::Poe1, &[], json!([]));
        s.value["woke"].as_object_mut().unwrap().remove("essenceScanSeeded");
        assert!(s.add_scans(None, first));
        assert_eq!((s.widgets().len(), &s.value["woke"]["essenceScanSeeded"]), (2, &json!(true)));
        assert!(!s.add_scans(None, first));
        // Never set up.
        assert!(!Settings::new(Game::Poe1, json!({ "widgets": [] })).add_scans(None, first));
    }
    #[test]
    fn a_key_in_use_is_left_out() {
        let mut s = with(Game::Poe2, &[], json!([{ "wmId": 7, "wmType": "woke-trade", "keys": [{ "key": "X + Alt" }] }, { "wmId": 8, "wmType": "woke-essence-scan", "hotkey": "Alt + Q" }]));
        assert!(s.add_scans(Some([false; 2]), first));
        let w = s.widget("woke-runeshape-scan");
        // The essence scan is never in the same game: its key doesn't count.
        assert_eq!((&w["wmId"], &w["scanHotkey"]), (&json!(9), &json!("Alt + Q")));
        assert_eq!(w["carryHotkey"], json!("Alt + X"), "no key as it's written");
        s = with(Game::Poe2, &[], json!([{ "wmId": 7, "wmType": "woke-trade", "keys": [{ "key": "Alt + X" }] }]));
        assert!(s.add_scans(Some([false; 2]), first));
        let w = s.widget("woke-runeshape-scan");
        assert_eq!((&w["hotkey"], &w["carryHotkey"]), (&json!("Alt + J"), &json!("Alt + U")));
        // Put there bare from All tools, with both in use.
        s = with(Game::Poe2, &[], json!([{ "wmId": 7, "wmType": "woke-trade", "keys": [{ "key": "Alt + J" }, { "key": "Alt + X" }, { "key": "Alt + U" }] }, { "wmId": 8, "wmType": "woke-runeshape-scan", "wmFlags": ["uninitialized"] }]));
        let new = s.first_of_scan(2, first("woke-runeshape-scan").unwrap().as_object().unwrap()).unwrap();
        assert_eq!((&new["hotkey"], &new["carryHotkey"], &new["scanHotkey"]), (&Value::Null, &Value::Null, &json!("Alt + Q")));
        assert!(s.first_of_scan(1, &new).is_none());
    }
}
