//! What stood folded or open in today's app, and how big its Settings was: once, put where
//! this app's own windows keep the same (from `storage.rs`, which read them out of the page's
//! storage). What was already set here stays, and a file that is here is never written over.
use crate::files::{make_dir, parse, read_text, write_synced};
use crate::{Setup, import};
use serde_json::{Map, Value, json};
use std::path::Path;

/// Which copy of today's was brought, by its time: another import brings the rest.
const DONE: &str = "folds-brought.json";
/// Settings' pixels to one of the page's own units (rem).
const REM: f64 = 16.;

/// Before any window has read them.
pub fn once(setup: &Setup, kept: &Path) {
    let read = |at: &str| read_text(&kept.join(at)).ok().and_then(|t| parse(&t));
    let Some(came) = read(import::LOOKS) else { return };
    let at = came["at"].clone();
    if read(DONE).is_some_and(|d| d["at"] == at) { return }
    let had = Had(came["values"].as_object().cloned().unwrap_or_default());
    let mut whole = true;
    for (file, now) in had.files() {
        let to = kept.join(&file);
        if to.exists() { continue }
        whole &= to.parent().is_none_or(|d| make_dir(d).is_ok()) && write_synced(&to, now.to_string().as_bytes()).is_ok();
    }
    setup.edit(|settings| had.settings(settings));
    // Settings that couldn't be read just now took nothing: tried again at the next start.
    if whole && !matches!(setup.notice(), Some("unreadable" | "newer")) { let _ = write_synced(&kept.join(DONE), json!({ "at": at }).to_string().as_bytes()); }
}

struct Had(Map<String, Value>);
impl Had {
    fn text(&self, key: &str) -> Option<&str> { self.0.get(key)?.as_str() }
    /// A kept fold: open or not.
    fn fold(&self, key: &str) -> Option<bool> { self.text(&format!("{}{key}", crate::storage::PREFIX)).map(|v| v == "1") }
    fn files(&self) -> Vec<(String, Value)> {
        let mut out = vec![];
        // The price check's: the names of what is folded. poe.ninja's chart starts shut, so its name stands for open.
        let gems = self.fold("gem-versions").or_else(|| self.text("woke.gemVersionsFolded").map(|v| v != "1"));
        let shut: Vec<&str> = [(gems == Some(false), "gem-versions"), (self.text("woke.ninjaCardOpen") == Some("1"), "ninja-chart-open")].into_iter().filter(|x| x.0).map(|x| x.1).collect();
        let maps: Map<String, Value> = ["nightmare-strip", "nightmare-grid", "valdo-list"].into_iter().filter_map(|k| Some((k.into(), self.fold(k)?.into()))).collect();
        let loot: Vec<&str> = [("woke-loot-all-open", "all-loot"), ("woke-loot-ground-open", "ground")].into_iter().filter(|(k, _)| self.text(k) == Some("0")).map(|x| x.1).collect();
        for game in ["poe1", "poe2"] {
            if !shut.is_empty() { out.push((format!("{game}/folded.json"), json!(shut))) }
            if !maps.is_empty() { out.push((format!("{game}/folds.json"), json!(maps))) }
            if !loot.is_empty() { out.push((format!("loot/{game}/folds.json"), json!(loot))) }
        }
        // Beside a unique, both games' as one.
        let mut side: Map<String, Value> = self.text("woke.uniqueSideFolds").and_then(parse).and_then(|v| v.as_object().cloned()).unwrap_or_default();
        side.retain(|_, v| v.is_boolean());
        if self.text("woke.uniqueTierOpen") == Some("true") { side.insert("tier".into(), true.into()); }
        if !side.is_empty() { out.push(("side-folds.json".into(), side.into())) }
        if let Some(seen) = self.text("woke.seenVersions").and_then(parse).filter(|v| v.is_object()) { out.push(("seen-versions.json".into(), seen)) }
        out
    }
    /// Those a tool keeps in its own settings.
    fn settings(&self, settings: &mut Value) {
        let size = self.text("woke.settings.size").and_then(parse).and_then(|s| Some((s["w"].as_f64()?, s["h"].as_f64()?))).filter(|s| s.0 >= 40. && s.1 >= 28.);
        for w in settings["widgets"].as_array_mut().into_iter().flatten() {
            let name = match w["wmType"].as_str() {
                Some("settings") => {
                    if let Some((wide, high)) = size && w["wokeSizes"]["main"].is_null() && w.is_object() {
                        if !w["wokeSizes"].is_object() { w["wokeSizes"] = json!({}) }
                        w["wokeSizes"]["main"] = json!({ "w": (wide * REM).round(), "h": (high * REM).round() });
                    }
                    continue
                }
                Some("woke-stacked-decks") => ("decks.cheap", "cheapOpen"),
                Some("woke-mechanics") => ("mechanics-tips", "tipsOpen"),
                Some("woke-pob-builds") => ("pob.tree-notables", "notablesOpen"),
                _ => continue,
            };
            if let Some(open) = self.fold(name.0) && w[name.1].is_null() { w[name.1] = open.into() }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn had(v: Value) -> Had { Had(v.as_object().unwrap().clone()) }
    #[test]
    fn each_goes_where_its_window_keeps_it() {
        let h = had(json!({
            "woke.fold.gem-versions": "0", "woke.ninjaCardOpen": "1", "woke.fold.nightmare-grid": "1", "woke.fold.valdo-list": "0", "woke-loot-ground-open": "0", "woke-loot-all-open": "1",
            "woke.uniqueSideFolds": r#"{"versions":false,"x":3}"#, "woke.uniqueTierOpen": "true", "woke.seenVersions": r#"{"poe1":[{"v":"3.30.0e","at":5}]}"#,
        }));
        let files: std::collections::BTreeMap<String, Value> = h.files().into_iter().collect();
        for g in ["poe1", "poe2"] {
            assert_eq!(files[&format!("{g}/folded.json")], json!(["gem-versions", "ninja-chart-open"]));
            assert_eq!(files[&format!("{g}/folds.json")], json!({ "nightmare-grid": true, "valdo-list": false }));
            assert_eq!(files[&format!("loot/{g}/folds.json")], json!(["ground"]));
        }
        assert_eq!(files["side-folds.json"], json!({ "versions": false, "tier": true }));
        assert_eq!(files["seen-versions.json"]["poe1"][0]["v"], "3.30.0e");
        // Nothing kept there: nothing is written here.
        assert!(had(json!({ "woke.ninjaCardOpen": "0", "woke-loot-all-open": "1" })).files().is_empty());
        // The older name of the gems' fold.
        assert_eq!(had(json!({ "woke.gemVersionsFolded": "1" })).files()[0].1, json!(["gem-versions"]));
    }
    #[test]
    fn a_tools_own_setting_stays() {
        let h = had(json!({ "woke.settings.size": r#"{"w":70.5,"h":45}"#, "woke.fold.decks.cheap": "1", "woke.fold.mechanics-tips": "1", "woke.fold.pob.tree-notables": "0" }));
        let mut s = json!({ "widgets": [{ "wmType": "settings" }, { "wmType": "woke-stacked-decks", "cheapOpen": false }, { "wmType": "woke-mechanics" }, { "wmType": "woke-pob-builds" }] });
        h.settings(&mut s);
        assert_eq!(s["widgets"], json!([{ "wmType": "settings", "wokeSizes": { "main": { "w": 1128.0, "h": 720.0 } } }, { "wmType": "woke-stacked-decks", "cheapOpen": false }, { "wmType": "woke-mechanics", "tipsOpen": true }, { "wmType": "woke-pob-builds", "notablesOpen": false }]));
        let was = s.clone();
        had(json!({ "woke.settings.size": r#"{"w":50,"h":30}"# })).settings(&mut s);
        assert_eq!(s, was);
    }
}
