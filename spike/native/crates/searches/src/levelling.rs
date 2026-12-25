//! The ready-made Levelling folder: gear for level 30 and 60, and uniques worth
//! levelling in. Added once to each game's list; changed, moved or removed, they're
//! the player's. levelling.json is today's app's own, written by goldens/searches.
use crate::saved::{each, text, whole};
use serde_json::{Value, json};
use std::collections::HashMap;
use woke_net::js::encode_uri_component;
use woke_tree::{Item, next_id, paths};

const NAME: &str = "Levelling";
const ICON: &str = "item:Blacksmith's Whetstone";
/// By game: folder, name, link.
type Ready = HashMap<String, Vec<[String; 3]>>;

/// Last in the list, and folded when the list has searches of the player's.
pub fn add(list: &mut Value, poe2: bool, league: &str) {
    if list["levelling"] == true { return }
    let mut all: Ready = serde_json::from_str(include_str!("levelling.json")).expect("made by today's app");
    let ready = all.remove(if poe2 { "poe2" } else { "poe1" }).unwrap_or_default();
    let had: Vec<Item> = each(&list["entries"]).map(|e| Item { id: whole(&e["id"]).unwrap_or(0), folder: text(&e["category"]), name: String::new() }).collect();
    let listed: Vec<String> = each(&list["folders"]).map(|f| text(&f["name"])).collect();
    // A Levelling folder of the player's own takes them.
    let own = listed.iter().chain(had.iter().map(|i| &i.folder)).map(|f| paths::clean(f)).filter_map(|p| p.split('/').next().map(str::to_string)).find(|p| ["leveling", "levelling"].iter().any(|l| p.eq_ignore_ascii_case(l)));
    let root = own.as_deref().unwrap_or(NAME);
    let folders = paths::unique(ready.iter().map(|r| format!("{root}/{}", r[0])));
    // The first gets the highest id: the list's own order is the newest first.
    let first = next_id(had.iter().map(|i| i.id)) + ready.len() as i64 - 1;
    let league = encode_uri_component(league);
    let entries = list["entries"].as_array_mut().expect("list_mut makes it");
    entries.extend(ready.iter().zip(0..).map(|([folder, name, url], i)| json!({
        "id": first - i, "name": name, "url": url.replacen("LEAGUE", &league, 1), "category": format!("{root}/{folder}"), "tags": [], "notes": "", "hotkeyOverlay": null, "hotkeyExternal": null, "preset": true
    })));
    list["levelling"] = true.into();
    // Every folder of the player's keeps its place as drawn, parents too; ours come after.
    let order = paths::unique(paths::full_order(&had, &listed, &listed).into_iter().chain(listed.iter().cloned()).chain([root.to_string()]).chain(folders.iter().cloned()));
    let was = list["folders"].take();
    list["folders"] = order.into_iter().map(|name| match each(&was).filter(|f| f["name"] == *name).last() {
        Some(f) => f.clone(),
        None if name == NAME => json!({ "name": name, "icon": ICON }),
        None => json!({ "name": name }),
    }).collect();
    if !had.is_empty() {
        let fold = if own.is_some() { folders } else { vec![root.to_string()] };
        list["closedFolders"] = json!(paths::unique(each(&list["closedFolders"]).map(text).chain(fold)));
    }
}
