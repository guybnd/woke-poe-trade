//! The list as the settings have it: each entry with its `id`, its `name` and its folder in `category`.
use crate::Change;
use serde_json::{Value, json};

pub fn id(e: &Value) -> i64 { e["id"].as_i64().or(e["id"].as_f64().map(|f| f as i64)).unwrap_or(0) }
/// The game's list in the tool's entry, made the first time something is put into it.
pub fn list_mut(tool: &mut Value, poe2: bool) -> &mut Value {
    if poe2 && !tool["poe2"].is_object() { tool["poe2"] = json!({}) }
    let list = if poe2 { &mut tool["poe2"] } else { tool };
    if !list["entries"].is_array() { list["entries"] = json!([]) }
    list
}
pub fn entries(list: &mut Value) -> &mut Vec<Value> { list["entries"].as_array_mut().expect("list_mut makes it") }
pub fn entry(list: &mut Value, of: i64) -> Option<&mut Value> { entries(list).iter_mut().find(|e| id(e) == of) }
/// What was done to the entries. The folders are saved another way in each tool.
pub fn apply(list: &mut Value, change: &Change) {
    match change {
        // One that came meanwhile goes last.
        Change::Order(ids) => entries(list).sort_by_key(|e| ids.iter().position(|i| *i == id(e)).unwrap_or(usize::MAX)),
        Change::Refile(i, folder) => if let Some(e) = entry(list, *i) { e["category"] = folder.as_str().into() },
        Change::Rename(i, name) => if let Some(e) = entry(list, *i) { e["name"] = name.as_str().into() },
        _ => {}
    }
}
