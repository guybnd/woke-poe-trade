//! PoE 2's own list, the first time the library is there in PoE 2. Before it had
//! one, its strings went into the list both games shared: the player's own come
//! over from there, and what is PoE 1's alone doesn't.
use crate::change::{entries, list_mut};
use crate::list::{each, number, strings};
use crate::save::{folder_of, text_of, windows};
use crate::starters::{self, empty};
use crate::{apart, ATLAS, KIND, POB};
use serde_json::{Value, json};
use std::collections::HashSet;
use woke_tree::next_id;
use woke_tree::paths::{clean, is_under};

/// PoE 1's starters as older versions had them.
const OLD_STARTERS: [(&str, &str); 7] = [
    ("Maps", r#""tity: \+([89]\d|\d{3})%""#), ("Maps", r#""Pack Size: +3""#), ("Maps", "Reflect"), ("Maps", r#""Cannot Leech""#), ("Dump sorting", "Currency"), ("Dump sorting", r#""Divination Card""#), ("Dump sorting", r#""Map Tier""#),
];
/// PoE 2's starters have it too, so it isn't PoE 1's alone.
pub(crate) const BOTH: &str = "unidentified";
/// Folders only PoE 1's tools file into.
pub(crate) const POE1_FOLDERS: [&str; 8] = ["Heist", "Charts", "Bestiary", "Tattoo", "Runegraft", "Scarab", "Boat", "poe.re"];

/// The folders of the PoB builds a game's own settings name.
fn pob_folders(settings: &Value, game: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    let mut add = |f: &Value| {
        let listed = ["buildOrder", "pinned"].iter().flat_map(|k| each(&f[*k]));
        let of = f["followChars"].as_object().into_iter().flat_map(|o| o.values());
        let named = ["loadouts", "myNotes"].iter().flat_map(|k| f[*k].as_object().into_iter().flat_map(|o| o.keys()));
        for p in listed.chain([&f["activeBuild"]]).chain(of).filter_map(Value::as_str).chain(named.map(String::as_str)).filter(|p| !p.is_empty()) {
            let end = p.len().saturating_sub(4);
            let p = if p.get(end..).is_some_and(|e| e.eq_ignore_ascii_case(".xml")) { &p[..end] } else { p };
            out.insert(clean(&format!("{POB}/{p}")));
        }
    };
    for w in each(&settings["widgets"]).filter(|w| w["wmType"] == "woke-pob-builds") {
        if w["fieldsGame"].as_str().unwrap_or("poe1") == game { add(w) }
        add(&w["byGame"][game]);
    }
    out
}
/// The list a player starts PoE 2 with.
fn list(settings: &Value, w: &Value) -> Value {
    let nothing = || json!({ "entries": [] });
    if !windows(settings).any(|w| w["poe2Starters"] == true) { return nothing() }
    let (one, two) = (pob_folders(settings, "poe1"), pob_folders(settings, "poe2"));
    let poe1_only = |path: &str| {
        let c = clean(path);
        if is_under(&c, ATLAS) { true } else if is_under(&c, POB) { one.contains(&c) && !two.contains(&c) } else { POE1_FOLDERS.contains(&c.as_str()) }
    };
    let starter = |e: &Value| {
        let (c, t) = (folder_of(e), text_of(e));
        t != BOTH && (each(starters::poe1()).any(|s| s["category"] == c.as_str() && s["text"] == t) || OLD_STARTERS.contains(&(&c, t)))
    };
    let own: Vec<Value> = each(&w["entries"]).filter(|e| e["text"].is_string() && !starter(e) && !poe1_only(e["category"].as_str().unwrap_or(""))).map(|e| { let mut e = e.clone(); if !e["tags"].is_array() { e["tags"] = json!([]) } e }).collect();
    let used: HashSet<String> = own.iter().map(folder_of).collect();
    // A folder PoE 1's starters came in only with something of the player's in it.
    let theirs = |f: &str| each(starters::poe1()).any(|s| s["category"] == f);
    let wanted = |f: &String| !poe1_only(f) && (!theirs(f) || used.iter().any(|c| is_under(c, f)));
    let mut out = json!({ "entries": own });
    for key in ["folders", "folderOrder", "closedFolders"] {
        if !w[key].is_array() { continue }
        let kept: Vec<String> = strings(&w[key]).into_iter().filter(wanted).collect();
        if key != "folders" || !kept.is_empty() { out[key] = json!(kept) }
    }
    if w["sortBy"].as_str().is_some_and(|s| !s.is_empty()) { out["sortBy"] = w["sortBy"].clone() }
    out["starters"] = true.into();
    out
}
fn first(settings: &mut Value) -> Option<&mut Value> { settings["widgets"].as_array_mut()?.iter_mut().find(|w| w["wmType"] == KIND) }
/// The same for the window with this number: a second library has a list of its own.
pub fn make_for(settings: &mut Value, window: i64) {
    let Some(new) = windows(settings).find(|w| w["wmId"] == window && !w["poe2"]["entries"].is_array()).map(|w| list(settings, w)) else { return };
    if let Some(w) = settings["widgets"].as_array_mut().into_iter().flatten().find(|w| w["wmId"] == window) { w["poe2"] = new }
}
/// Makes it where it's missing.
pub(crate) fn make(settings: &mut Value) {
    let Some(new) = windows(settings).next().filter(|w| !w["poe2"]["entries"].is_array()).map(|w| list(settings, w)) else { return };
    if let Some(w) = first(settings) { w["poe2"] = new }
}

/// Whether `set_up` has something to do. In PoE 1 only for a player whose list was both games'.
pub fn needs(settings: &Value, poe2: bool) -> bool {
    apart::needs(settings) || (poe2 || windows(settings).any(|w| w["poe2Starters"] == true)) && starts(settings)
}
fn starts(settings: &Value) -> bool {
    windows(settings).next().is_some_and(|w| !w["poe2"]["entries"].is_array() || w["poe2"]["starters"] != true && !windows(settings).skip(1).any(|o| o["poe2"]["starters"] == true) || w["poe2Starters"] == true && w["poe2StartersMoved"] != true)
}
/// The list, with the ready-made searches once: those you delete stay away. And the
/// untouched ones that lie in PoE 1's list from before go out of it, once.
pub fn set_up(settings: &mut Value) {
    start(settings);
    apart::take(settings);
}
/// The same as the app before this one did it (goldens/regex-library).
pub fn start(settings: &mut Value) {
    make(settings);
    let others = windows(settings).skip(1).any(|w| w["poe2"]["starters"] == true);
    let Some(w) = first(settings) else { return };
    if w["poe2"]["starters"] != true && !others {
        let l = list_mut(w, true);
        let have: HashSet<String> = entries(l).iter().map(|e| text_of(e).to_string()).collect();
        for s in starters::poe2().iter().filter(|s| !have.contains(s["text"].as_str().unwrap_or(""))) {
            let mut e = empty(next_id(entries(l).iter().map(|e| number(&e["id"]))));
            for (k, v) in s.as_object().into_iter().flatten() { e[k] = v.clone() }
            entries(l).push(e);
        }
        l["starters"] = true.into();
    }
    if w["poe2Starters"] == true && w["poe2StartersMoved"] != true {
        let shipped = |e: &Value| e["hotkey"].is_null() && starters::poe2().iter().any(|s| ["category", "name", "text"].iter().all(|k| s[*k] == e[*k]));
        if let Some(all) = w["entries"].as_array_mut() { all.retain(|e| !shipped(e)) }
        w["poe2StartersMoved"] = true.into();
    }
}
