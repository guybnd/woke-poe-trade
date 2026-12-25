//! What is done to a saved list, on the settings as they are at that moment:
//! only what is meant changes, and what this app doesn't know stays.
use crate::list::{Sort, number, strings};
use crate::starters::{empty, patch};
use crate::text::can_negate;
use serde_json::{Value, json};
use woke_base::text::trim;
use woke_tree::{Change, Folders, next_id, paths};

/// The game's list in the tool's entry, made the first time something is put into it.
pub fn list_mut(tool: &mut Value, poe2: bool) -> &mut Value {
    if poe2 && !tool["poe2"].is_object() { tool["poe2"] = json!({}) }
    let list = if poe2 { &mut tool["poe2"] } else { tool };
    if !list["entries"].is_array() { list["entries"] = json!([]) }
    list
}
pub(crate) fn entries(list: &mut Value) -> &mut Vec<Value> { list["entries"].as_array_mut().expect("list_mut makes it") }
fn id(e: &Value) -> i64 { number(&e["id"]) }
fn entry(list: &mut Value, of: i64) -> Option<&mut Value> { entries(list).iter_mut().find(|e| id(e) == of) }
fn free(list: &mut Value) -> i64 { next_id(entries(list).iter().map(id)) }

fn set_folders(list: &mut Value, f: &Folders) {
    // One that was never there isn't written empty.
    for (key, to) in [("folders", Some(&f.kept)), ("folderOrder", f.order.as_ref()), ("closedFolders", Some(&f.closed))] {
        if let Some(to) = to && !(to.is_empty() && list[key].is_null()) { list[key] = json!(to) }
    }
}
/// What the folder tree says was done (woke_tree::Change), in the order it says it.
/// What only a window minds isn't for here.
pub fn apply(list: &mut Value, change: &Change) {
    match change {
        // One that came meanwhile goes last.
        Change::Order(ids) => entries(list).sort_by_key(|e| ids.iter().position(|i| *i == id(e)).unwrap_or(usize::MAX)),
        Change::Refile(i, folder) => if let Some(e) = entry(list, *i) { e["category"] = folder.as_str().into() },
        Change::Rename(i, name) => if let Some(e) = entry(list, *i) { e["name"] = name.as_str().into() },
        Change::Folders(f) => set_folders(list, f),
        Change::OwnOrder => sort(list, Sort::Manual),
        Change::Moved { .. } | Change::Select(_) | Change::Open(_) | Change::Remove(_) | Change::Copy(_) | Change::Note(_) | Change::Focus(_) => {}
    }
}
pub fn sort(list: &mut Value, to: Sort) { list["sortBy"] = to.key().into() }

/// What the form says of a search.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft { pub name: String, pub text: String, pub folder: String, pub tags: Vec<String>, pub notes: String, pub hotkey: Option<String>, pub negate: bool }
/// Saves the form. `was`: the one it was opened on, and the text it had then. One that is
/// gone meanwhile comes as a new one, so nothing typed is lost. The number it has.
pub fn put(list: &mut Value, was: Option<(i64, &str)>, d: &Draft) -> i64 {
    let there = was.map(|w| w.0).filter(|w| entries(list).iter().any(|e| id(e) == *w));
    let number = there.unwrap_or_else(|| { let n = free(list); entries(list).push(empty(n)); n });
    let e = entry(list, number).expect("it was just put there");
    // Today's words; one whose text stays keeps the patch it was written in.
    if there.is_none() || was.is_none_or(|w| w.1 != d.text) || e["patch"].as_str().is_none_or(str::is_empty) { e["patch"] = patch().into() }
    for (key, to) in [("name", trim(&d.name)), ("text", &d.text), ("category", trim(&d.folder)), ("notes", trim(&d.notes))] { e[key] = to.into() }
    (e["tags"], e["hotkey"]) = (json!(d.tags), json!(d.hotkey));
    if d.negate && can_negate(&d.text) { e["negate"] = true.into() } else if let Some(o) = e.as_object_mut() { o.remove("negate"); }
    number
}

/// What a click on Undo takes back.
#[derive(Clone, Debug)]
pub struct Undo { out: Vec<(usize, Value)>, /** Folders that went with them. */ folders: Vec<String> }
impl Undo {
    /// How many searches went.
    pub fn count(&self) -> usize { self.out.len() }
}
pub fn remove(list: &mut Value, ids: &[i64]) -> Option<Undo> {
    let out = woke_tree::take_out(entries(list), id, ids);
    (!out.is_empty()).then_some(Undo { out, folders: vec![] })
}
/// A folder with every search in it, and the folders in it.
pub fn remove_folder(list: &mut Value, folder: &str) -> Undo {
    let inside: Vec<i64> = entries(list).iter().filter(|e| paths::is_under(&paths::clean(e["category"].as_str().unwrap_or("")), folder)).map(id).collect();
    let out = woke_tree::take_out(entries(list), id, &inside);
    let (folders, left): (Vec<String>, Vec<String>) = strings(&list["folders"]).into_iter().partition(|f| paths::is_under(f, folder));
    if !folders.is_empty() { list["folders"] = json!(left) }
    Undo { out, folders }
}
/// Only what it took: what was added or changed since stays.
pub fn undo(list: &mut Value, what: Undo) {
    woke_tree::put_back(entries(list), id, what.out, |e, free| e["id"] = free.into());
    if !what.folders.is_empty() { list["folders"] = json!(paths::unique(strings(&list["folders"]).into_iter().chain(what.folders))) }
}
