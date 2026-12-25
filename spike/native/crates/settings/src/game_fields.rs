//! The settings a tool keeps apart for PoE 1 and PoE 2 (ipc/game-fields.ts): the top level of its
//! widget has the game `fieldsGame` says, the other game's are under `byGame`.
use serde_json::{Map, Value, json};
use std::borrow::Cow;

const LOOT: &[&str] = &["folder", "sourceName", "sourceOnline", "sourceTitle", "saveMode", "edits", "fallbackAreaLevel", "buildRules", "savedBuildSig", "savedExtraSig", "savedLootSig", "savedDefaultsSig", "savedUserSig", "savedPricesAt", "savedPricesLeague", "noApp", "savedSettings", "savedStepTs", "savedLevel", "priceTiers", "safetyNet", "history", "neversink", "ownBase", "ownBaseSavePending", "strictAuto", "rules", "presets", "netDismissed", "timeline", "noticesOff", "noticesSeen", "profiles", "activeProfile", "lastProfileId", "lootFresh"];
const POB: &[&str] = &["buildsDir", "pobExe", "pinned", "activeBuild", "followChars", "followOff", "loadouts", "unlinkedSets", "tradeFolders", "buildOrder", "sortBy", "folders", "folderOrder", "closedFolders", "myNotes"];

fn fields(w: &Value) -> Option<&'static [&'static str]> {
    match w["wmType"].as_str()? { "woke-loot-filter" => Some(LOOT), "woke-pob-builds" => Some(POB), _ => None }
}
pub fn on_top(w: &Value) -> &str { w["fieldsGame"].as_str().unwrap_or("poe1") }

/// The same widget with `game`'s settings at its top level, whichever page saved it.
pub fn with_on_top<'a>(w: &'a Value, game: &str) -> Cow<'a, Value> {
    let was = on_top(w);
    let (Some(fields), Some(o)) = (fields(w), w.as_object()) else { return Cow::Borrowed(w) };
    if was == game { return Cow::Borrowed(w) }
    let (mut out, mut others) = (o.clone(), w["byGame"].as_object().cloned().unwrap_or_default());
    let back = others.shift_remove(game).unwrap_or(Value::Null);
    let mut kept = Map::new();
    for k in fields {
        if let Some(v) = out.shift_remove(*k) { kept.insert(k.to_string(), v); }
        if let Some(v) = back.get(k) { out.insert(k.to_string(), v.clone()); }
    }
    others.insert(was.into(), json!(kept));
    out.insert("byGame".into(), Value::Object(others));
    if game == "poe1" { out.shift_remove("fieldsGame"); } else { out.insert("fieldsGame".into(), game.into()); }
    Cow::Owned(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_lists_are_the_pages() {
        let ts = include_str!("../../../../../ipc/game-fields.ts");
        for (name, list) in [("LOOT_GAME_FIELDS", LOOT), ("POB_GAME_FIELDS", POB)] {
            let text = ts.split_once(&format!("{name} = [")).unwrap().1.split_once(']').unwrap().0;
            assert_eq!(text.split('\'').skip(1).step_by(2).collect::<Vec<_>>(), list, "{name}");
        }
    }
    #[test]
    fn there_and_back() {
        let w = json!({ "wmType": "woke-pob-builds", "wmId": 3, "pinned": ["a"], "reload": true, "byGame": { "poe2": { "pinned": ["b"] } } });
        let two = with_on_top(&w, "poe2").into_owned();
        assert_eq!(two, json!({ "wmType": "woke-pob-builds", "wmId": 3, "pinned": ["b"], "reload": true, "byGame": { "poe1": { "pinned": ["a"] } }, "fieldsGame": "poe2" }));
        assert_eq!(*with_on_top(&two, "poe1"), w);
    }
}
