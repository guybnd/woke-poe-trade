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

/// The first library window's list, made with the window when there is none; none: it's switched off.
fn first(settings: &mut Value, poe2: bool) -> Option<&mut Value> {
    if !is_on(settings) { return None }
    if windows(settings).next().is_none() {
        if !settings["widgets"].is_array() { settings["widgets"] = json!([]) }
        let all = settings["widgets"].as_array_mut()?;
        let id = all.iter().filter_map(|w| w["wmId"].as_i64()).max().unwrap_or(0).max(0) + 1;
        all.push(json!({ "wmId": id, "wmType": KIND, "wmTitle": "Regex library", "wmWants": "hide", "wmZorder": null, "wmFlags": ["invisible-on-blur"], "anchor": { "pos": "tl", "x": 10, "y": 12 }, "enableHotkeys": true, "entries": poe1() }));
    }
    // Made from the shared list where the player used that in PoE 2.
    if poe2 { second::make(settings) }
    settings["widgets"].as_array_mut()?.iter_mut().find(|w| w["wmType"] == KIND).map(|w| crate::change::list_mut(w, poe2))
}
fn push(list: &mut Value, name: &str, text: &str, path: &str) {
    let mut new = empty(next_id(entries_mut(list).iter().map(|e| number(&e["id"]))));
    for (key, to) in [("name", name), ("text", trim(text)), ("category", path), ("patch", patch())] { new[key] = to.into() }
    entries_mut(list).push(new);
}
pub fn save(settings: &mut Value, poe2: bool, name: &str, text: &str, path: &str) -> Kept {
    let Some(list) = first(settings, poe2) else { return Kept::Off };
    if entries_mut(list).iter().any(|e| text_of(e) == trim(text)) { return Kept::Exists }
    push(list, name, text, path);
    Kept::Saved
}
/// For a tool with folders of its own there (an atlas strategy's): only that very folder is
/// looked in, so two strategies can both have a search.
pub fn add(settings: &mut Value, poe2: bool, name: &str, text: &str, folder: &str) -> Kept {
    if !is_on(settings) { return Kept::Off }
    let folder = clean(folder);
    if within(settings, poe2, &folder).iter().any(|e| trim(&e.text) == trim(text)) { return Kept::Exists }
    let Some(list) = first(settings, poe2) else { return Kept::Off };
    push(list, name, text, &folder);
    Kept::Saved
}
/// The list of every library window there is.
fn each(settings: &mut Value, poe2: bool) -> impl Iterator<Item = (i64, &mut Vec<Value>)> {
    settings["widgets"].as_array_mut().into_iter().flatten().filter(|w| w["wmType"] == KIND).filter_map(move |w| {
        let id = w["wmId"].as_i64()?;
        let list = if poe2 { w.get_mut("poe2")?.get_mut("entries")? } else { w.get_mut("entries")? };
        Some((id, list.as_array_mut()?))
    })
}
/// A search taken out, for Undo.
#[derive(Clone, Debug)]
pub struct Gone { window: i64, out: Vec<(usize, Value)> }
pub fn remove(settings: &mut Value, poe2: bool, at: &Entry) -> Option<Gone> {
    let (window, list) = each(settings, poe2).find(|(w, _)| *w == at.window)?;
    // Another search by now: not the one that was pointed at.
    let i = list.iter().position(|e| number(&e["id"]) == at.id && e["text"] == at.text)?;
    Some(Gone { window, out: vec![(i, list.remove(i))] })
}
pub fn put_back(settings: &mut Value, poe2: bool, gone: Gone) {
    if let Some((_, list)) = each(settings, poe2).find(|(w, _)| *w == gone.window) {
        woke_tree::put_back(list, |e| number(&e["id"]), gone.out, |e, free| e["id"] = free.into());
    }
}
/// What is right in one folder goes to another, not what is under it: a strategy can share
/// its path with a folder of strategies. How many went.
pub fn move_category(settings: &mut Value, poe2: bool, from: &str, to: &str) -> usize {
    let (from, to) = (clean(from), clean(to));
    if from.is_empty() || from == to { return 0 }
    let mut moved = 0;
    for e in each(settings, poe2).flat_map(|(_, l)| l).filter(|e| folder_of(e) == from) { e["category"] = to.as_str().into(); moved += 1 }
    moved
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
    #[test]
    fn a_tools_own_folders_are_kept_apart() {
        for poe2 in [false, true] {
            let mut s = json!({ "widgets": [] });
            assert_eq!(add(&mut s, poe2, "Maps", " \"!abc\" ", "Atlas strategies / Heist"), Kept::Saved);
            assert_eq!(add(&mut s, poe2, "Maps", "\"!abc\"", "Atlas strategies/Heist"), Kept::Exists);
            assert_eq!(add(&mut s, poe2, "Maps", "\"!abc\"", "Atlas strategies/Heist/Blight"), Kept::Saved);
            assert_eq!(add(&mut s, poe2, "More", "two", "Atlas strategies/Heist"), Kept::Saved);
            assert_eq!(move_category(&mut s, poe2, "Atlas strategies/Heist", "Atlas strategies/Rogues"), 2);
            assert_eq!((within(&s, poe2, "Atlas strategies/Heist").len(), within(&s, poe2, "Atlas strategies/Heist/Blight").len()), (0, 1));
            let was = within(&s, poe2, "Atlas strategies/Rogues");
            let gone = remove(&mut s, poe2, &was[0]).unwrap();
            assert!(remove(&mut s, poe2, &was[0]).is_none());
            assert_eq!(within(&s, poe2, "Atlas strategies/Rogues"), was[1..]);
            put_back(&mut s, poe2, gone);
            assert_eq!(within(&s, poe2, "Atlas strategies/Rogues"), was);
            s["woke"] = json!({ "off": ["regex-library"] });
            assert_eq!(add(&mut s, poe2, "a", "b", "Maps"), Kept::Off);
        }
    }
}
