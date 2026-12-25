//! What the settings of today's pages say to the filter, and hear from it: its page in
//! Settings, the build in use and your place in the campaign.
use serde_json::{Value, json};
use woke_loot::build_rules::Switches;

pub use woke_pob::in_use::build_of;

/// What the tool's entry starts with, of what its page in Settings sets (initLootFilterWidget). The rest is in the filter's own file.
pub fn first() -> Value {
    json!({
        "wmTitle": "Loot filter", "wmFlags": ["invisible-on-blur"], "anchor": { "pos": "tl", "x": 10, "y": 12 },
        "sampleHotkey": "Alt + F", "editorHotkey": "Alt + Shift + F", "reloadHotkey": "Ctrl + Alt + F", "stricterHotkey": "Alt + BracketRight", "looserHotkey": "Alt + BracketLeft",
        "folder": "", "reloadViaChat": true, "reloadWhenSafe": true, "fallbackAreaLevel": 83,
    })
}
/// The filter page's own fields of `poe2`'s filter: the other game's lie apart (swap-game-fields.ts).
pub fn page_of(w: &Value, poe2: bool) -> Value {
    let here = if poe2 { "poe2" } else { "poe1" };
    let mine = if w["fieldsGame"].as_str().unwrap_or("poe1") == here { w } else { &w["byGame"][here] };
    let mut out = json!({ "folder": mine["folder"].as_str().unwrap_or("") });
    if mine["fallbackAreaLevel"].is_number() { out["fallbackAreaLevel"] = mine["fallbackAreaLevel"].clone() }
    if mine["buildRules"].is_object() { out["buildRules"] = mine["buildRules"].clone() }
    for k in crate::HOTKEYS { if w[k].is_string() { out[k] = w[k].clone() } }
    for k in ["reloadViaChat", "reloadWhenSafe"] { if w[k].is_boolean() { out[k] = w[k].clone() } }
    out
}
/// What the pages say of the filter: the switches of the build's rules (PoB builds' Filter tab), the file
/// it saves to (Settings), and that there is one (Ctrl + Space, the hotkey list). False when they have it.
pub fn tell_page(w: &mut Value, poe2: bool, rules: Switches, file: &str) -> bool {
    let here = if poe2 { "poe2" } else { "poe1" };
    if !w.is_object() { return false }
    let mine = if w["fieldsGame"].as_str().unwrap_or("poe1") == here { &mut *w } else {
        if !w["byGame"].is_object() { w["byGame"] = json!({}) }
        let g = &mut w["byGame"][here];
        // As a game's first start has it (loot-filter/game-fields.ts).
        if !g.is_object() { *g = json!({ "ownBase": true, "lootFresh": true }) }
        g
    };
    let mut new = false;
    if !mine["buildRules"].is_object() || Switches::read(&mine["buildRules"]) != rules { (mine["buildRules"], new) = (json!(rules), true) }
    if mine["ownBase"] != true { (mine["ownBase"], new) = (true.into(), true) }
    if w["native"][here]["file"] != file {
        if !w["native"].is_object() { w["native"] = json!({}) }
        (w["native"][here], new) = (json!({ "file": file }), true);
    }
    new
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::my_build::Progress;
    #[test]
    fn each_game_has_its_own_folder() {
        let one = json!({ "folder": "C:\\One", "fallbackAreaLevel": 80, "reloadViaChat": false, "byGame": { "poe2": { "folder": "C:\\Two" } } });
        assert_eq!(page_of(&one, false), json!({ "folder": "C:\\One", "fallbackAreaLevel": 80, "reloadViaChat": false }));
        assert_eq!(page_of(&one, true), json!({ "folder": "C:\\Two", "reloadViaChat": false }));
        let two = json!({ "folder": "C:\\Two", "fieldsGame": "poe2", "byGame": { "poe1": { "folder": "C:\\One" } } });
        assert_eq!((page_of(&two, true), page_of(&two, false)), (json!({ "folder": "C:\\Two" }), json!({ "folder": "C:\\One" })));
        // Its keys are both games' alike.
        let three = json!({ "folder": "", "sampleHotkey": "Alt + G", "reloadHotkey": null, "fieldsGame": "poe2" });
        assert_eq!((page_of(&three, false), page_of(&three, true)), (json!({ "folder": "", "sampleHotkey": "Alt + G" }), json!({ "folder": "", "sampleHotkey": "Alt + G" })));
        // The PoB builds page's switches, each game's own.
        let four = json!({ "folder": "", "buildRules": { "bases": true }, "byGame": { "poe2": { "buildRules": { "uniques": false } } } });
        assert_eq!((&page_of(&four, false)["buildRules"], &page_of(&four, true)["buildRules"]), (&json!({ "bases": true }), &json!({ "uniques": false })));
        // Never set, or never read by the page yet.
        assert_eq!(page_of(&Value::Null, true), json!({ "folder": "" }));
    }
    #[test]
    fn the_page_gets_the_switches() {
        let all = Switches { bases: true, ..Switches::default() };
        for two in [false, true] {
            let mut w = json!({ "folder": "" });
            assert!(tell_page(&mut w, two, all, "Mine") && !tell_page(&mut w, two, all, "Mine"));
            assert_eq!(Switches::read(&page_of(&w, two)["buildRules"]), all);
            assert_eq!(if two { &w["byGame"]["poe2"]["ownBase"] } else { &w["ownBase"] }, true);
            // Another profile, so another file.
            assert!(tell_page(&mut w, two, all, "Other") && w["native"][if two { "poe2" } else { "poe1" }]["file"] == "Other");
            assert!(page_of(&w, !two).get("buildRules").is_none());
        }
        assert!(!tell_page(&mut Value::Null, false, all, ""));
    }
    #[test]
    fn the_build_in_use() {
        let pob = json!({ "activeBuild": "a/Mine.xml", "buildsDir": "", "loadouts": { "a/Mine.xml": { "itemSet": "Act 3" } } });
        let campaign = json!({ "state": { "level": 31, "act": 4, "questPoints": 3 }, "poe2": { "state": { "level": 55, "act": 22, "questPoints": 12 } } });
        let of = |two| build_of(&pob, &campaign, two).unwrap();
        assert_eq!(of(false), (String::new(), "a/Mine.xml".into(), Progress { level: Some(31), act: Some(4), skill_set: None, item_set: Some("Act 3".into()), quest_points: None }));
        assert_eq!(of(true).2, Progress { level: Some(55), act: Some(4), skill_set: None, item_set: Some("Act 3".into()), quest_points: Some(12) });
        assert_eq!(build_of(&json!({ "activeBuild": null }), &campaign, false), None);
    }
}
