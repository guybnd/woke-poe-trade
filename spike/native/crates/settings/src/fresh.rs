//! What a tool's entry in the settings starts with. One made from All tools is
//! bare, and one from an older version can lack what came later (today's
//! shared/fill-defaults.ts).
use serde_json::{Map, Value, json};

/// The app's own, in every entry.
const BASICS: [&str; 7] = ["wmId", "wmType", "wmTitle", "wmWants", "wmZorder", "wmFlags", "anchor"];

/// Fills in what `entry` lacks of `first`, and touches nothing that is there: a
/// null is a key taken off on purpose. A switch it lacks is off, as an older
/// version meant it, unless nothing of the tool's own is there. True: it changed.
pub fn fill(entry: &mut Value, first: &Map<String, Value>) -> bool {
    let Some(e) = entry.as_object_mut() else { return false };
    let bare = e.get("wmFlags").and_then(Value::as_array).is_none_or(|f| f.iter().any(|f| f == "uninitialized"));
    if bare {
        e.insert("wmFlags".into(), first.get("wmFlags").cloned().unwrap_or_else(|| json!(["invisible-on-blur"])));
        if let Some(t) = first.get("wmTitle") { e.insert("wmTitle".into(), t.clone()); }
    }
    let empty = !first.keys().any(|k| !BASICS.contains(&k.as_str()) && e.contains_key(k));
    let mut changed = bare;
    for (k, v) in first.iter().filter(|(k, _)| !BASICS.contains(&k.as_str()) || *k == "anchor") {
        // Nor may one that was there be called another game's: without the word it's PoE 1's.
        if e.contains_key(k) || !(bare || empty) && (v.is_boolean() || k == "fieldsGame") { continue }
        e.insert(k.clone(), v.clone());
        changed = true;
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fills_what_is_missing() {
        let first = json!({ "wmTitle": "Runs", "anchor": { "pos": "cc", "x": 50, "y": 50 }, "hotkey": "Alt + R", "sound": true, "rows": 5 });
        let first = first.as_object().unwrap();
        let with = |mut e: Value| { let changed = fill(&mut e, first); (e, changed) };
        let (new, changed) = with(json!({ "wmId": 3, "wmType": "t", "wmTitle": "", "wmWants": "show", "wmZorder": 4, "wmFlags": ["uninitialized"] }));
        assert!(changed);
        assert_eq!((&new["wmTitle"], &new["hotkey"], &new["sound"], &new["wmWants"], &new["wmZorder"], &new["wmFlags"]), (&json!("Runs"), &json!("Alt + R"), &json!(true), &json!("show"), &json!(4), &json!(["invisible-on-blur"])));
        assert_eq!(with(new.clone()), (new, false));
        // An older one: its key stays off, and so does a switch it never had.
        let (old, changed) = with(json!({ "wmTitle": "Mine", "wmFlags": [], "hotkey": null }));
        assert!(changed);
        assert_eq!(old, json!({ "wmTitle": "Mine", "wmFlags": [], "hotkey": null, "anchor": { "pos": "cc", "x": 50, "y": 50 }, "rows": 5 }));
        // Nothing of the tool's own in it.
        assert_eq!(with(json!({ "wmFlags": [], "anchor": {} })).0["sound"], true);
        // PoE 1's builds, at PoE 2's first start.
        let second = json!({ "buildsDir": "", "pinned": [], "fieldsGame": "poe2" });
        let (mut old, mut new) = (json!({ "wmFlags": [], "anchor": {}, "pinned": ["a.xml"] }), json!({ "wmFlags": ["uninitialized"] }));
        for e in [&mut old, &mut new] { fill(e, second.as_object().unwrap()); }
        assert_eq!((old.get("fieldsGame"), &old["pinned"], &new["fieldsGame"]), (None, &json!(["a.xml"]), &json!("poe2")));
    }
}
