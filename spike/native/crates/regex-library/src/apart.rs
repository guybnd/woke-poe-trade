//! Takes the two games' lists apart, once. PoE 2's list began as a copy of the one
//! both games shared (`poe2::list`), so strings made for PoE 1 lie in it, and some made
//! in PoE 2 are left in PoE 1's. Only a string that is in both lists goes out of one,
//! and both lists as they were stay beside them, under `before`.
use crate::{KIND, POB};
use crate::list::{each, number, strings};
use crate::poe2::{BOTH, POE1_FOLDERS};
use crate::save::{folder_of, text_of, windows};
use crate::starters;
use serde_json::{Value, json};
use std::collections::HashSet;
use woke_tree::paths::is_under;

/// Words of one game's items, mods and maps that the other's don't have (renderer/public/data).
const POE1_WORDS: [&str; 18] = [
    "scarab", "sextant", "maven", "searing exarch", "eater of worlds", "blueprint", "divination", "map tier", "atlas drops", "item quantity", "t17", "tier 17", "nightmare map",
    "bestiary", "runegraft", "cluster jewel", "tincture", "synthesised",
];
/// What is searched for a PoE 1 map's Atlas Drops and its Item Quantity.
const POE1_SEARCHES: [&str; 2] = ["ops: ", "tity: "];
const POE2_WORDS: [&str; 6] = ["waystone", "to spirit", "uncut ", "rune of", "greater rune", "freeze buildup"];
/// Folders only PoE 2's tools and starters file into.
const POE2_FOLDERS: [&str; 3] = ["PoE 2", "Waystones", "Tablets"];

#[derive(Clone, Copy, PartialEq)]
enum Made { Poe1, Poe2 }
/// The game it was made for. `first`: the number of the first PoE 2 starter, which came with the
/// first look at the library in PoE 2: what has a smaller one was there before.
fn made(e: &Value, first: Option<i64>) -> Option<Made> {
    let folder = folder_of(e);
    let all = [&e["name"], &e["text"], &e["notes"]].into_iter().chain(each(&e["tags"])).filter_map(Value::as_str).chain([folder.as_str()]).collect::<Vec<_>>().join("\n").to_lowercase();
    let one = POE1_FOLDERS.contains(&folder.as_str()) || POE1_WORDS.iter().any(|w| all.contains(w)) || POE1_SEARCHES.iter().any(|w| text_of(e).contains(w));
    let two = POE2_FOLDERS.iter().any(|f| is_under(&folder, f)) || POE2_WORDS.iter().any(|w| all.contains(w));
    match (one, two) {
        (true, false) => Some(Made::Poe1),
        (false, true) => Some(Made::Poe2),
        // Both games' builds keep theirs there, and the clear ones are sorted already.
        _ if is_under(&folder, POB) => None,
        _ => first.filter(|f| (1..*f).contains(&number(&e["id"]))).map(|_| Made::Poe1),
    }
}
fn first_starter(list: &Value) -> Option<i64> {
    each(&list["entries"]).filter(|e| is_under(&folder_of(e), POE2_FOLDERS[0]) && starters::poe2().iter().any(|s| s["text"] == text_of(e))).map(|e| number(&e["id"])).min()
}
/// Takes out of `list` what was made for that game and is in the other's list too, with the folders
/// that were only there for it. One that was changed since, or has a key of its own, stays.
fn take_out(list: &mut Value, other: &Value, of: Made, first: Option<i64>) {
    let twin = |e: &Value| each(&other["entries"]).any(|o| text_of(o) == text_of(e) && (o["negate"] == true) == (e["negate"] == true) && folder_of(o) == folder_of(e) && ["name", "notes"].iter().all(|k| o[*k] == e[*k]) && (e["hotkey"].is_null() || o["hotkey"] == e["hotkey"]));
    let goes = |e: &Value| !text_of(e).is_empty() && text_of(e) != BOTH && made(e, first) == Some(of) && twin(e);
    let Some(all) = list["entries"].as_array_mut() else { return };
    let had = all.len();
    all.retain(|e| !goes(e));
    if all.len() == had { return }
    let used: Vec<String> = all.iter().map(folder_of).collect();
    let there: HashSet<String> = each(&other["entries"]).map(folder_of).chain(strings(&other["folders"])).collect();
    for key in ["folders", "folderOrder", "closedFolders"] {
        if let Some(all) = list[key].as_array_mut() { all.retain(|f| f.as_str().is_none_or(|f| used.iter().any(|u| is_under(u, f)) || !there.iter().any(|t| is_under(t, f)))) }
    }
}
fn copy(list: &Value) -> Value {
    let mut out = json!({});
    for key in ["entries", "folders", "folderOrder", "closedFolders"] { if !list[key].is_null() { out[key] = list[key].clone() } }
    out
}

fn owed(w: &Value) -> bool { w["poe2"]["entries"].is_array() && w["poe2"]["apart"] != true }
/// Only a player who used the shared list in PoE 2 has anything to take apart.
fn shared(settings: &Value) -> bool { windows(settings).any(|w| w["poe2Starters"] == true) }
/// The shared list was used in PoE 2, and is not taken apart yet.
pub(crate) fn needs(settings: &Value) -> bool { shared(settings) && windows(settings).any(owed) }
pub(crate) fn take(settings: &mut Value) {
    if !needs(settings) { return }
    for w in settings["widgets"].as_array_mut().into_iter().flatten().filter(|w| w["wmType"] == KIND && owed(w)) {
        let first = first_starter(&w["poe2"]);
        let before = json!({ "poe1": copy(w), "poe2": copy(&w["poe2"]) });
        let mut two = w["poe2"].take();
        // One after the other: a string that went out of one list is never taken out of the second too.
        take_out(&mut two, w, Made::Poe1, first);
        take_out(w, &two, Made::Poe2, first);
        if copy(w) != before["poe1"] || copy(&two) != before["poe2"] { two["before"] = before }
        w["poe2"] = two;
        w["poe2"]["apart"] = true.into();
    }
}

#[cfg(test)]
mod tests {
    use crate::change::list_mut;
    use crate::poe2::{needs, set_up, start};
    use crate::starters::{self, empty};
    use crate::KIND;
    use serde_json::{Value, json};

    fn one(id: i64, name: &str, text: &str, folder: &str) -> Value {
        let mut e = empty(id);
        for (k, v) in [("name", name), ("text", text), ("category", folder)] { e[k] = v.into() }
        e
    }
    fn names(list: &Value) -> Vec<&str> { list["entries"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect() }
    fn ready(name: &str) -> bool { starters::poe2().iter().any(|s| s["name"] == name) }
    fn own<'a>(list: &'a Value) -> Vec<&'a str> { names(list).into_iter().filter(|n| !ready(n)).collect() }
    /// What both games shared: strings from before PoE 2, its starters, and what came after them.
    fn shared() -> Value {
        let mut all = vec![one(8, "90 curr", "\"urr.*9\\d%\"", "Mine"), one(9, "Map Ele Hit", "\"ele\"", ""), one(10, "Waystone early", "waystone", "")];
        for (i, s) in starters::poe2().iter().enumerate() { let mut e = empty(11 + i as i64); for (k, v) in s.as_object().unwrap() { e[k] = v.clone() } all.push(e) }
        all.extend([one(40, "t17 rush", "\"abc\"", ""), one(41, "Good waystone", "\"xyz\"", "Two"), one(42, "Life", "\"maximum life\"", "")]);
        json!({ "widgets": [{ "wmId": 5, "wmType": KIND, "poe2Starters": true, "folders": ["Mine", "Two", "Empty"], "folderOrder": ["Two", "Mine"], "entries": all }] })
    }

    #[test]
    fn a_shared_list_is_taken_apart_once() {
        // As an older version has it, and as the last one left it. First opened in either game.
        for (split, poe2) in [(false, false), (false, true), (true, false), (true, true)] {
            let mut s = shared();
            if split { start(&mut s) }
            s["widgets"][0]["entries"][0]["hotkey"] = "F5".into();
            if split { s["widgets"][0]["poe2"]["entries"][0]["hotkey"] = "F5".into() }
            let was = s["widgets"][0].clone();
            assert!(needs(&s, poe2));
            set_up(&mut s);
            let w = &s["widgets"][0];
            assert_eq!(names(w), ["90 curr", "Map Ele Hit", "t17 rush", "Life"]);
            assert_eq!(own(&w["poe2"]), ["Waystone early", "Good waystone", "Life"]);
            assert_eq!(names(&w["poe2"]).len(), 3 + starters::poe2().len());
            assert_eq!(w["entries"][0]["hotkey"], "F5");
            assert_eq!((&w["folders"], &w["poe2"]["folders"], &w["poe2"]["folderOrder"]), (&json!(["Mine", "Empty"]), &json!(["Two"]), &json!(["Two"])));
            if split { assert_eq!((&w["poe2"]["before"]["poe2"]["entries"], &w["poe2"]["before"]["poe2"]["folders"]), (&was["poe2"]["entries"], &was["poe2"]["folders"])) }
            assert_eq!(names(&w["poe2"]["before"]["poe2"]).len(), 6 + starters::poe2().len());
            // Put back by hand, it stays.
            s["widgets"][0]["poe2"]["entries"].as_array_mut().unwrap().push(one(99, "Map Ele Hit", "\"ele\"", ""));
            assert!(!needs(&s, true) && !needs(&s, false));
            let now = s.clone();
            set_up(&mut s);
            assert_eq!(s, now);
        }
    }
    #[test]
    fn no_string_is_ever_lost() {
        let mut s = shared();
        start(&mut s);
        let w = &mut s["widgets"][0];
        // Gone from PoE 1 since, changed for PoE 2, and with a key only PoE 2 has.
        w["entries"].as_array_mut().unwrap().retain(|e| e["id"] != 9);
        list_mut(w, true)["entries"][0]["text"] = "changed".into();
        for e in w["poe2"]["entries"].as_array_mut().unwrap() { if e["name"] == "t17 rush" { e["name"] = "My t17".into() } }
        // Called another game's thing in each list, and two with one number.
        w["entries"].as_array_mut().unwrap().push(one(50, "For waystones", "both", ""));
        w["poe2"]["entries"].as_array_mut().unwrap().extend([one(51, "For scarabs", "both", ""), one(51, "Other", "another", "")]);
        let mut key = one(52, "scarab key", "\"maximum life\"", "");
        key["hotkey"] = "F6".into();
        w["poe2"]["entries"].as_array_mut().unwrap().push(key);
        set_up(&mut s);
        let w = &s["widgets"][0];
        assert_eq!(names(w), ["90 curr", "t17 rush", "Life", "For waystones"]);
        assert_eq!(own(&w["poe2"]), ["90 curr", "Map Ele Hit", "Waystone early", "My t17", "Good waystone", "Life", "For scarabs", "Other", "scarab key"]);
    }
    #[test]
    fn a_list_only_one_game_had_stays() {
        let mine = || json!({ "wmId": 5, "wmType": KIND, "entries": [one(1, "scarabs", "scarab", "")] });
        for w in [mine(), json!({ "wmId": 5, "wmType": KIND, "entries": [] }), json!({ "wmId": 5, "wmType": KIND })] {
            let mut s = json!({ "widgets": [w.clone()] });
            assert!(!needs(&s, false) && needs(&s, true));
            set_up(&mut s);
            assert_eq!(s["widgets"][0]["entries"].as_array().map_or(0, Vec::len), w["entries"].as_array().map_or(0, Vec::len));
            assert!(own(&s["widgets"][0]["poe2"]).is_empty() && !needs(&s, true) && !needs(&s, false));
        }
        // The shared list with nothing in it, or none of a list.
        for entries in [json!([]), Value::Null, json!("text")] {
            let mut s = json!({ "widgets": [{ "wmId": 5, "wmType": KIND, "poe2Starters": true, "entries": entries }] });
            set_up(&mut s);
            assert!(!needs(&s, true) && !needs(&s, false) && s["widgets"][0]["poe2"]["before"].is_null(), "{s}");
        }
        assert!(!needs(&json!({}), true) && !needs(&json!({ "widgets": [] }), false));
    }
}
