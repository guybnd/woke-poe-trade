//! Saving a search in the Regex library, for the tools that make one (Map mods,
//! poe.re's page). It works on the app's settings, with the library's window
//! closed too, or with none yet.
use crate::change::entries as entries_mut;
use crate::list::{list_of, number};
use crate::starters::{empty, patch, poe1};
use crate::{KIND, poe2 as second};
use serde_json::{Value, json};
use woke_base::text::trim;
use woke_tree::{next_id, paths::clean};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept { Saved, Exists, /** The library is switched off. */ Off }
impl Kept {
    pub fn words(self) -> &'static str {
        match self { Kept::Saved => "Saved to the Regex library", Kept::Exists => "Already in the Regex library", Kept::Off => "Turn on the Regex library in Settings → Modules to save searches" }
    }
}
/// A saved search, and where it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry { pub window: i64, pub id: i64, pub name: String, pub text: String }

pub(crate) fn text_of(e: &Value) -> &str { trim(e["text"].as_str().unwrap_or("")) }
/// "PoB builds / a" and "PoB builds/a" are one folder.
pub(crate) fn folder_of(e: &Value) -> String { clean(e["category"].as_str().unwrap_or("")) }
pub fn is_on(settings: &Value) -> bool { !settings["woke"]["off"].as_array().is_some_and(|off| off.iter().any(|o| o == "regex-library")) }
pub(crate) fn windows(settings: &Value) -> impl Iterator<Item = &Value> { settings["widgets"].as_array().into_iter().flatten().filter(|w| w["wmType"] == KIND) }
fn entries(window: &Value, poe2: bool) -> &[Value] { list_of(window, poe2)["entries"].as_array().map_or(&[], |e| e) }

/// What is filed right in this folder, from every library window.
pub fn within(settings: &Value, poe2: bool, path: &str) -> Vec<Entry> {
    let want = clean(path);
    windows(settings).flat_map(|w| entries(w, poe2).iter().filter(|e| folder_of(e) == want).filter_map(|e| Some(Entry {
        window: w["wmId"].as_i64()?, id: number(&e["id"]), name: e["name"].as_str().unwrap_or("").into(), text: e["text"].as_str().unwrap_or("").into(),
    }))).collect()
}
/// What a search is saved as already.
pub fn name_of(settings: &Value, poe2: bool, text: &str) -> Option<String> {
    if !is_on(settings) { return None }
    windows(settings).flat_map(|w| entries(w, poe2)).find(|e| text_of(e) == trim(text)).map(|e| e["name"].as_str().unwrap_or("").into())
}

pub fn save(settings: &mut Value, poe2: bool, name: &str, text: &str, path: &str) -> Kept {
    if !is_on(settings) { return Kept::Off }
    if windows(settings).next().is_none() {
        if !settings["widgets"].is_array() { settings["widgets"] = json!([]) }
        let Some(all) = settings["widgets"].as_array_mut() else { return Kept::Off };
        let id = all.iter().filter_map(|w| w["wmId"].as_i64()).max().unwrap_or(0).max(0) + 1;
        all.push(json!({ "wmId": id, "wmType": KIND, "wmTitle": "Regex library", "wmWants": "hide", "wmZorder": null, "wmFlags": ["invisible-on-blur"], "anchor": { "pos": "tl", "x": 10, "y": 12 }, "enableHotkeys": true, "entries": poe1() }));
    }
    // Made from the shared list where the player used that in PoE 2.
    if poe2 { second::make(settings) }
    let Some(w) = settings["widgets"].as_array_mut().into_iter().flatten().find(|w| w["wmType"] == KIND) else { return Kept::Off };
    let list = crate::change::list_mut(w, poe2);
    let text = trim(text);
    if entries_mut(list).iter().any(|e| text_of(e) == text) { return Kept::Exists }
    let mut new = empty(next_id(entries_mut(list).iter().map(|e| number(&e["id"]))));
    for (key, to) in [("name", name), ("text", text), ("category", path), ("patch", patch())] { new[key] = to.into() }
    entries_mut(list).push(new);
    Kept::Saved
}
fn change(settings: &mut Value, poe2: bool, which: impl Fn(&Value, &Value) -> bool, to: impl FnOnce(&mut Value)) -> bool {
    if !is_on(settings) { return false }
    for w in settings["widgets"].as_array_mut().into_iter().flatten().filter(|w| w["wmType"] == KIND) {
        let id = w["wmId"].clone();
        let list = if poe2 { w.get_mut("poe2").and_then(|l| l.get_mut("entries")) } else { w.get_mut("entries") };
        if let Some(e) = list.and_then(Value::as_array_mut).into_iter().flatten().find(|e| which(&id, e)) { to(e); return true }
    }
    false
}
/// Another name for the entry with this very search. False: it's gone, or the library is off.
pub fn rename(settings: &mut Value, poe2: bool, text: &str, name: &str) -> bool {
    !trim(name).is_empty() && change(settings, poe2, |_, e| text_of(e) == trim(text), |e| e["name"] = trim(name).into())
}
/// Another search in a saved entry: its name, folder, notes and hotkey stay.
pub fn overwrite(settings: &mut Value, poe2: bool, at: &Entry, text: &str) -> bool {
    !trim(text).is_empty() && change(settings, poe2, |w, e| *w == at.window && number(&e["id"]) == at.id && e["text"] == at.text, |e| { e["text"] = trim(text).into(); e["patch"] = patch().into(); })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_is_saved_renamed_and_replaced() {
        for poe2 in [false, true] {
            let mut s = json!({ "widgets": [{ "wmId": 4, "wmType": "woke-map-mods" }] });
            assert_eq!(save(&mut s, poe2, "Mine", " \"!abc\" ", "Maps"), Kept::Saved);
            assert_eq!(s["widgets"][1]["wmId"], 5);
            assert_eq!(save(&mut s, poe2, "Again", "\"!abc\"", "Heist"), Kept::Exists);
            assert_eq!(name_of(&s, poe2, "\"!abc\"").as_deref(), Some("Mine"));
            assert_eq!((name_of(&s, !poe2, "\"!abc\""), s["widgets"][1]["entries"].as_array().unwrap().len()), (None, if poe2 { 7 } else { 8 }));
            assert!(rename(&mut s, poe2, "\"!abc\"", " Yours ") && !rename(&mut s, poe2, "nothing", "x"));
            let there = within(&s, poe2, "Maps").pop().unwrap();
            assert_eq!(there.name, "Yours");
            assert!(overwrite(&mut s, poe2, &there, "\"!def\""));
            // It's another search by now.
            assert!(!overwrite(&mut s, poe2, &there, "\"!ghi\""));
            assert_eq!(within(&s, poe2, " Maps/").pop().unwrap(), Entry { text: "\"!def\"".into(), ..there });
            s["woke"] = json!({ "off": ["regex-library"] });
            assert_eq!((save(&mut s, poe2, "a", "b", "Maps"), name_of(&s, poe2, "\"!def\""), rename(&mut s, poe2, "\"!def\"", "c")), (Kept::Off, None, false));
        }
    }
}
