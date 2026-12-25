//! What is done to a saved list, on the settings as they are at that moment:
//! only what is meant changes, and what this app doesn't know stays.
use crate::saved::{UNCATEGORIZED, View, each, folder_names, text, whole};
use serde_json::{Value, json};
use woke_price::saved_search::set_up;
use woke_tree::{Change, paths};

/// The game's list in the tool's entry, made the first time something is put into it.
pub fn list_mut(tool: &mut Value, poe2: bool) -> &mut Value {
    set_up(tool);
    if poe2 && !tool["poe2"].is_object() { tool["poe2"] = json!({}) }
    let list = if poe2 { &mut tool["poe2"] } else { tool };
    if !list["entries"].is_array() { list["entries"] = json!([]) }
    list
}
fn entries(list: &mut Value) -> &mut Vec<Value> { list["entries"].as_array_mut().expect("list_mut makes it") }
fn id(e: &Value) -> i64 { whole(&e["id"]).unwrap_or(0) }
fn entry(list: &mut Value, of: i64) -> Option<&mut Value> { entries(list).iter_mut().find(|e| id(e) == of) }
fn put(v: &mut Value, key: &str, to: Option<Value>) {
    match to { Some(to) => v[key] = to, None => if let Some(o) = v.as_object_mut() { o.remove(key); } }
}
/// These folders in this order, each with the record it had. Two for one folder: the first, with any icon.
fn set_folders(list: &mut Value, names: impl IntoIterator<Item = String>) {
    let had = list["folders"].take();
    let record = |name: String| {
        let mut all = each(&had).filter(|f| f["name"] == *name);
        let mut one = all.next().cloned().unwrap_or_else(|| json!({ "name": name }));
        if one["icon"].is_null() && let Some(icon) = all.find_map(|f| f["icon"].as_str()) { one["icon"] = icon.into() }
        one
    };
    list["folders"] = paths::unique(names).into_iter().map(record).collect();
}

/// What the folder tree says was done (woke_tree::Change), in the order it says it.
/// What only a window minds isn't for here.
pub fn apply(list: &mut Value, change: &Change) {
    match change {
        Change::Moved { from, to } => {
            // Before the rows follow: the records go along, with their icons.
            for f in list["folders"].as_array_mut().into_iter().flatten() {
                if let Some(n) = f["name"].as_str().filter(|n| paths::is_under(n, from)) { f["name"] = paths::moved(n, from, to).into() }
            }
            if let Some(last) = list["lastFolder"].as_str().filter(|l| paths::is_under(l, from)) { list["lastFolder"] = paths::moved(last, from, to).into() }
        }
        // One that came meanwhile goes last.
        Change::Order(ids) => entries(list).sort_by_key(|e| ids.iter().position(|i| *i == id(e)).unwrap_or(usize::MAX)),
        Change::Refile(i, folder) => if let Some(e) = entry(list, *i) { e["category"] = folder.as_str().into() },
        Change::Rename(i, name) => if let Some(e) = entry(list, *i) { e["name"] = name.as_str().into() },
        Change::Folders(f) => {
            set_folders(list, f.kept.iter().cloned());
            list["closedFolders"] = json!(f.closed);
        }
        Change::OwnOrder => list["sort"] = "manual".into(),
        Change::Select(_) | Change::Open(_) | Change::Remove(_) | Change::Copy(_) | Change::Note(_) | Change::Focus(_) => {}
    }
}
/// The builds whose Trades tab shows a folder go on showing it (build-links.ts). `poe2`: whose list it is.
pub fn move_build_links(settings: &mut Value, poe2: bool, from: &str, to: &str) {
    let here = if poe2 { "poe2" } else { "poe1" };
    for w in settings["widgets"].as_array_mut().into_iter().flatten().filter(|w| w["wmType"] == "woke-pob-builds") {
        let mine = if w["fieldsGame"].as_str().unwrap_or("poe1") == here { w } else {
            match w.get_mut("byGame").and_then(|g| g.get_mut(here)) { Some(g) => g, None => continue }
        };
        for (_, folder) in mine.get_mut("tradeFolders").and_then(Value::as_object_mut).into_iter().flatten() {
            if let Some(f) = folder.as_str().filter(|f| paths::is_under(f, from)) { *folder = paths::moved(f, from, to).into() }
        }
    }
}

pub fn opened(list: &mut Value, id: i64, now: i64) {
    if let Some(e) = entry(list, id) { (e["lastOpened"], e["openCount"]) = (now.into(), (whole(&e["openCount"]).unwrap_or(0) + 1).into()) }
}
pub fn pin(list: &mut Value, id: i64) { if let Some(e) = entry(list, id) { e["pinned"] = (e["pinned"] != true).into() } }
pub fn view(list: &mut Value, view: View) { list["view"] = view.key().into() }
/// One more at the end, unless it's there.
pub fn add_folder(list: &mut Value, folder: &str) {
    let mut names: Vec<String> = folder_names(list).into_iter().filter(|n| n != UNCATEGORIZED).collect();
    if !names.iter().any(|n| n == folder) { names.push(folder.into()) }
    set_folders(list, names);
}
/// None: a plain folder. Uncategorized is never kept: it's there as long as it holds searches.
pub fn set_icon(list: &mut Value, folder: &str, icon: Option<&str>) {
    add_folder(list, folder);
    if let Some(f) = list["folders"].as_array_mut().into_iter().flatten().find(|f| f["name"] == folder) { put(f, "icon", icon.map(Into::into)) }
}

/// What a click on Undo takes back.
#[derive(Clone, Debug)]
pub enum Undo {
    Removed(Vec<(usize, Value)>),
    /// The searches that were in it, and what was saved of the folders.
    Folder { from: Vec<(i64, Value)>, folders: Option<Value>, closed: Option<Value>, last: Option<Value> },
}
pub fn remove(list: &mut Value, ids: &[i64]) -> Option<Undo> {
    let out = woke_tree::take_out(entries(list), id, ids);
    (!out.is_empty()).then_some(Undo::Removed(out))
}
/// Its searches, and those of the folders in it, move up to the top.
pub fn remove_folder(list: &mut Value, folder: &str) -> Undo {
    let had = |k| list.get(k).filter(|v| !v.is_null()).cloned();
    let (folders, closed, last) = (had("folders"), had("closedFolders"), had("lastFolder"));
    let mut from = vec![];
    for e in entries(list) {
        if paths::is_under(&paths::clean(e["category"].as_str().unwrap_or("")), folder) { from.push((id(e), std::mem::replace(&mut e["category"], "".into()))) }
    }
    let out = |f: &str| !paths::is_under(f, folder);
    let left = each(&list["folders"]).filter(|f| out(&text(&f["name"]))).cloned().collect();
    list["folders"] = left;
    let left = each(&list["closedFolders"]).filter(|f| out(&text(f))).cloned().collect();
    list["closedFolders"] = left;
    if last.as_ref().and_then(Value::as_str).is_some_and(|l| !out(l)) { put(list, "lastFolder", None) }
    Undo::Folder { from, folders, closed, last }
}
/// Only what it changed: what was opened, renamed or added since stays.
pub fn undo(list: &mut Value, what: Undo) {
    match what {
        Undo::Removed(out) => woke_tree::put_back(entries(list), id, out, |e, free| e["id"] = free.into()),
        Undo::Folder { from, folders, closed, last } => {
            for (i, folder) in from { if let Some(e) = entry(list, i) && e["category"] == "" { e["category"] = folder } }
            for (key, was) in [("folders", folders), ("closedFolders", closed), ("lastFolder", last)] { put(list, key, was) }
        }
    }
}
