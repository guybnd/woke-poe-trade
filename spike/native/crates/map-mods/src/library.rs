//! Saving a search in the Regex library, for tools that make one. It works on the
//! app's settings and knows nothing of Map mods: the library's own port takes this
//! file over (TypeScript's regex-library/save.ts, folders.ts and game-list.ts).
//! PoE 2 has a list of its own on the same window, under `poe2`.
use serde_json::{Value, json};
use std::collections::HashSet;

pub const KIND: &str = "woke-regex-library";
/// The game patch a search was saved in; the library marks older ones.
const PATCH: &str = "3.30";
const ATLAS: &str = "Atlas strategies";
const POB: &str = "PoB builds";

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

/// "PoB builds / a" and "PoB builds/a" are one folder.
fn folder(path: &str) -> String { path.split('/').map(str::trim).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("/") }
fn under(path: &str, root: &str) -> bool { path == root || path.strip_prefix(root).is_some_and(|r| r.starts_with('/')) }
fn text_of(e: &Value) -> &str { e["text"].as_str().unwrap_or("").trim() }
fn folder_of(e: &Value) -> String { folder(e["category"].as_str().unwrap_or("")) }
pub fn is_on(settings: &Value) -> bool { !settings["woke"]["off"].as_array().is_some_and(|off| off.iter().any(|o| o == "regex-library")) }
fn windows(settings: &Value) -> impl Iterator<Item = &Value> { settings["widgets"].as_array().into_iter().flatten().filter(|w| w["wmType"] == KIND) }
fn entries(window: &Value, poe2: bool) -> &[Value] { (if poe2 { &window["poe2"]["entries"] } else { &window["entries"] }).as_array().map_or(&[], |e| e) }

/// What is filed right in this folder, from every library window.
pub fn within(settings: &Value, poe2: bool, path: &str) -> Vec<Entry> {
    let want = folder(path);
    windows(settings).flat_map(|w| entries(w, poe2).iter().filter(|e| folder_of(e) == want).filter_map(|e| Some(Entry {
        window: w["wmId"].as_i64()?, id: e["id"].as_i64()?, name: e["name"].as_str().unwrap_or("").into(), text: e["text"].as_str().unwrap_or("").into(),
    }))).collect()
}
/// What a search is saved as already.
pub fn name_of(settings: &Value, poe2: bool, text: &str) -> Option<String> {
    if !is_on(settings) { return None }
    windows(settings).flat_map(|w| entries(w, poe2)).find(|e| text_of(e) == text.trim()).map(|e| e["name"].as_str().unwrap_or("").into())
}

pub fn save(settings: &mut Value, poe2: bool, name: &str, text: &str, path: &str) -> Kept {
    if !is_on(settings) { return Kept::Off }
    if windows(settings).next().is_none() {
        if !settings["widgets"].is_array() { settings["widgets"] = json!([]) }
        let Some(all) = settings["widgets"].as_array_mut() else { return Kept::Off };
        let id = all.iter().filter_map(|w| w["wmId"].as_i64()).max().unwrap_or(0).max(0) + 1;
        all.push(json!({ "wmId": id, "wmType": KIND, "wmTitle": "Regex library", "wmWants": "hide", "wmZorder": null, "wmFlags": ["invisible-on-blur"], "anchor": { "pos": "tl", "x": 10, "y": 12 }, "enableHotkeys": true, "entries": starters() }));
    }
    // Made from the shared list where the player used that in PoE 2.
    let made = (poe2 && windows(settings).next().is_some_and(|w| !w["poe2"]["entries"].is_array())).then(|| poe2_list(settings));
    let Some(w) = settings["widgets"].as_array_mut().into_iter().flatten().find(|w| w["wmType"] == KIND) else { return Kept::Off };
    if let Some(list) = made { w["poe2"] = list }
    let at = if poe2 { &mut w["poe2"] } else { w };
    if !at["entries"].is_array() { at["entries"] = json!([]) }
    let Some(list) = at["entries"].as_array_mut() else { return Kept::Off };
    let text = text.trim();
    if list.iter().any(|e| text_of(e) == text) { return Kept::Exists }
    let id = list.iter().filter_map(|e| e["id"].as_i64()).max().unwrap_or(0).max(0) + 1;
    list.push(json!({ "id": id, "name": name, "text": text, "category": path, "tags": [], "notes": "", "hotkey": null, "patch": PATCH }));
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
    !name.trim().is_empty() && change(settings, poe2, |_, e| text_of(e) == text.trim(), |e| e["name"] = name.trim().into())
}
/// Another search in a saved entry: its name, folder, notes and hotkey stay.
pub fn overwrite(settings: &mut Value, poe2: bool, at: &Entry, text: &str) -> bool {
    !text.trim().is_empty() && change(settings, poe2, |w, e| *w == at.window && e["id"] == at.id && e["text"] == at.text, |e| { e["text"] = text.trim().into(); e["patch"] = PATCH.into(); })
}

/// What a new PoE 1 list starts with.
fn starters() -> Value {
    let all = [
        ("No reflect", r#""!eflec""#, "Maps", "safe", "Highlights maps without physical or elemental reflect."),
        ("No reflect, no regen", r#""!eflec|t regen""#, "Maps", "safe", "Also skips \"Players cannot Regenerate…\"."),
        ("Atlas Drops 80%+", r#""ops: \+([89]\d|\d{3})%""#, "Maps", "juice", "Atlas Drops (Item Quantity before 3.30) of 80% or more."),
        ("Pack size 30%+", r#""ze: \+([3-9]\d|\d{3})%""#, "Maps", "juice", "Monster Pack Size of 30% or more."),
        ("Chaos recipe (ilvl 60-74)", r#""m level: (6\d|7[0-4])""#, "Dump sorting", "vendor", "Item level 60 to 74, for the chaos recipe."),
        ("Unidentified", "unidentified", "Dump sorting", "vendor", ""),
        ("20% quality", r#""quality: \+20%""#, "Dump sorting", "vendor", "Gems and flasks for the quality recipe."),
    ];
    all.iter().enumerate().map(|(i, (name, text, folder, tag, notes))| json!({ "id": i + 1, "hotkey": null, "name": name, "text": text, "category": folder, "tags": [tag], "notes": notes })).collect()
}
/// PoE 1's starters as older versions had them. "unidentified" is in PoE 2's too, so it isn't PoE 1's alone.
const OLD_STARTERS: [(&str, &str); 7] = [
    ("Maps", r#""tity: \+([89]\d|\d{3})%""#), ("Maps", r#""Pack Size: +3""#), ("Maps", "Reflect"), ("Maps", r#""Cannot Leech""#), ("Dump sorting", "Currency"), ("Dump sorting", r#""Divination Card""#), ("Dump sorting", r#""Map Tier""#),
];
/// Folders only PoE 1's tools file into.
const POE1_FOLDERS: [&str; 8] = ["Heist", "Charts", "Bestiary", "Tattoo", "Runegraft", "Scarab", "Boat", "poe.re"];

/// The folders of the PoB builds a game's own settings name.
fn pob_folders(settings: &Value, game: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    let mut add = |f: &Value| {
        let listed = ["buildOrder", "pinned"].iter().flat_map(|k| f[*k].as_array().into_iter().flatten());
        let of = f["followChars"].as_object().into_iter().flat_map(|o| o.values());
        let named = ["loadouts", "myNotes"].iter().flat_map(|k| f[*k].as_object().into_iter().flat_map(|o| o.keys()));
        for p in listed.chain([&f["activeBuild"]]).chain(of).filter_map(Value::as_str).chain(named.map(String::as_str)).filter(|p| !p.is_empty()) {
            let end = p.len().saturating_sub(4);
            let p = if p.get(end..).is_some_and(|e| e.eq_ignore_ascii_case(".xml")) { &p[..end] } else { p };
            out.insert(folder(&format!("{POB}/{p}")));
        }
    };
    for w in settings["widgets"].as_array().into_iter().flatten().filter(|w| w["wmType"] == "woke-pob-builds") {
        if w["fieldsGame"].as_str().unwrap_or("poe1") == game { add(w) }
        add(&w["byGame"][game]);
    }
    out
}
/// PoE 2's list the first time it's needed. Before it had one, its strings went into the
/// shared list of a player who opened the library there: their own come over, and what is PoE 1's alone doesn't.
fn poe2_list(settings: &Value) -> Value {
    if !windows(settings).any(|w| w["poe2Starters"] == true) { return json!({ "entries": [] }) }
    let Some(w) = windows(settings).next() else { return json!({ "entries": [] }) };
    let (one, two) = (pob_folders(settings, "poe1"), pob_folders(settings, "poe2"));
    let poe1_only = |path: &str| {
        let c = folder(path);
        if under(&c, ATLAS) { true } else if under(&c, POB) { one.contains(&c) && !two.contains(&c) } else { POE1_FOLDERS.contains(&c.as_str()) }
    };
    let first = starters();
    let starter = |e: &Value| {
        let (c, t) = (folder_of(e), text_of(e));
        t != "unidentified" && (first.as_array().is_some_and(|all| all.iter().any(|s| s["category"] == c.as_str() && s["text"] == t)) || OLD_STARTERS.contains(&(&c, t)))
    };
    let own: Vec<Value> = entries(w, false).iter().filter(|e| e["text"].is_string() && !starter(e) && !poe1_only(e["category"].as_str().unwrap_or(""))).map(|e| { let mut e = e.clone(); if !e["tags"].is_array() { e["tags"] = json!([]) } e }).collect();
    let used: HashSet<String> = own.iter().map(folder_of).collect();
    let wanted = |f: &&Value| f.as_str().is_some_and(|f| !poe1_only(f) && (!["Maps", "Dump sorting"].contains(&f) || used.iter().any(|c| under(c, f))));
    let mut out = json!({ "entries": own });
    for key in ["folders", "folderOrder", "closedFolders"] {
        let Some(all) = w[key].as_array() else { continue };
        let kept: Vec<&Value> = all.iter().filter(wanted).collect();
        if key != "folders" || !kept.is_empty() { out[key] = json!(kept) }
    }
    if w["sortBy"].as_str().is_some_and(|s| !s.is_empty()) { out["sortBy"] = w["sortBy"].clone() }
    out["starters"] = true.into();
    out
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
    fn strings_saved_in_poe2_before_it_had_a_list_come_over() {
        let e = |id: i64, text: &str, category: &str| json!({ "id": id, "name": "n", "text": text, "category": category, "tags": [], "notes": "", "hotkey": null });
        let mut s = json!({ "widgets": [
            { "wmId": 1, "wmType": KIND, "poe2Starters": true, "folders": ["Maps", "Dump sorting", "Heist", "Empty"], "entries": [e(1, "\"!eflec\"", "Maps"), e(2, "own", "Maps"), e(3, "unidentified", "Else"), e(4, "h", "Heist"), e(5, "a", "Atlas strategies/x"), e(6, "p", "PoB builds/One"), e(7, "q", "PoB builds/Two")] },
            { "wmId": 2, "wmType": "woke-pob-builds", "pinned": ["One.xml"], "byGame": { "poe2": { "activeBuild": "Two.XML" } } }] });
        save(&mut s, true, "New", "new", "Waystones");
        let texts: Vec<&str> = entries(&s["widgets"][0], true).iter().map(text_of).collect();
        assert_eq!(texts, ["own", "unidentified", "q", "new"]);
        assert_eq!(s["widgets"][0]["poe2"]["folders"], json!(["Maps", "Empty"]));
        assert_eq!(s["widgets"][0]["entries"].as_array().unwrap().len(), 7);
    }
}
