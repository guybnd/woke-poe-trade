//! Saving a search among the player's trade searches (trade-searches/widget.ts,
//! propose-name.ts and SaveSearchButton.vue): what the box offers, and what
//! saving does to the saved window. PoE 2's list is that window's own `poe2`.
use crate::{FilterNumeric, FilterOrGroup, FilterTag};
use crate::filters::waystone;
use crate::filters::pick_list::locale_cmp;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;
use woke_core::parser::item::ItemRarity;
use woke_core::{GameData, Namespace, ParsedItem};

pub const SAVED_FROM_PRICE_CHECK: &str = "Saved from price check";
const WINDOW: &str = "woke-trade-searches";
const UNCATEGORIZED: &str = "Uncategorized";
/// The most letters the name box takes.
pub const NAME_MAX: usize = 120;
const LONGEST: usize = 70;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SavedSearch { pub id: i64, pub name: String, pub url: String, pub category: String }
impl SavedSearch {
    /// Its line in the Replace list.
    pub fn label(&self) -> String {
        if self.category.is_empty() { self.name.clone() } else { format!("{} \u{203a} {}", self.category, self.name) }
    }
}

/// The game's saved searches as the box needs them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SavedList { pub entries: Vec<SavedSearch>, last_folder: Option<String>, folders: Vec<(String, Option<String>)> }

/// What the box was left with.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ToSave { pub name: String, pub folder: String, pub url: String, /** The search it takes the place of. */ pub replace: Option<i64> }

fn text(v: &Value) -> String { v.as_str().unwrap_or("").to_owned() }

impl SavedList {
    /// From the Trade searches window's settings; null when the player has no such window.
    pub fn read(widget: &Value, poe2: bool) -> Option<SavedList> {
        if !widget.is_object() { return None }
        let list = if poe2 { &widget["poe2"] } else { widget };
        Some(SavedList {
            entries: list["entries"].as_array().into_iter().flatten()
                .map(|e| SavedSearch { id: e["id"].as_i64().unwrap_or(0), name: text(&e["name"]), url: text(&e["url"]), category: text(&e["category"]) }).collect(),
            last_folder: list["lastFolder"].as_str().map(Into::into),
            folders: list["folders"].as_array().into_iter().flatten().map(|f| (text(&f["name"]), f["icon"].as_str().map(Into::into))).collect(),
        })
    }
    /// The search with this link, if it's saved already: saving then renames it.
    pub fn saved_as(&self, url: &str) -> Option<&SavedSearch> { self.entries.iter().find(|e| same_search(&e.url, url)) }
    pub fn by_id(&self, id: i64) -> Option<&SavedSearch> { self.entries.iter().find(|e| e.id == id) }
    /// What can be replaced, by folder and name.
    pub fn replaceable(&self) -> Vec<&SavedSearch> {
        let mut all: Vec<_> = self.entries.iter().filter(|e| !e.url.is_empty()).collect();
        all.sort_by(|a, b| locale_cmp(&a.category, &b.category).then_with(|| locale_cmp(&a.name, &b.name)));
        all
    }
    /// The player's order first, then any others by name, and the price check's own.
    pub fn folder_names(&self) -> Vec<String> {
        let mut out: Vec<String> = self.folders.iter().map(|f| f.0.clone()).collect();
        let mut others: Vec<String> = Vec::new();
        for e in &self.entries {
            let f = if e.category.trim().is_empty() { UNCATEGORIZED } else { e.category.trim() };
            if !out.iter().chain(&others).any(|o| o == f) { others.push(f.into()) }
        }
        others.sort_by(|a, b| locale_cmp(a, b));
        out.extend(others);
        out.retain(|f| f != UNCATEGORIZED);
        if !out.iter().any(|f| f == SAVED_FROM_PRICE_CHECK) { out.push(SAVED_FROM_PRICE_CHECK.into()) }
        out
    }
    /// The picture the player gave a folder.
    pub fn folder_art(&self, name: &str, data: &GameData) -> Option<String> {
        icon_art(self.folders.iter().find(|f| f.0 == name)?.1.as_deref()?, data)
    }
    /// The folder a search goes to with none typed: one that has none keeps none.
    pub fn blank_folder(&self, url: &str, replace: Option<i64>) -> &'static str {
        match replace.and_then(|id| self.by_id(id)).or_else(|| self.saved_as(url)) {
            Some(e) if e.category.trim().is_empty() => "",
            _ => SAVED_FROM_PRICE_CHECK,
        }
    }
    /// The name and folder the box starts with.
    pub fn start(&self, url: &str, proposed: &str) -> (String, String) {
        let was = self.saved_as(url);
        let name = was.map(|e| e.name.clone()).filter(|n| !n.is_empty())
            .or_else(|| Some(proposed.to_owned()).filter(|n| !n.is_empty()))
            .or_else(|| Some(name_from_url(url)).filter(|n| !n.is_empty())).unwrap_or_else(|| "Saved search".into());
        (name, was.map(|e| e.category.clone()).or_else(|| self.last_folder.clone()).unwrap_or_else(|| SAVED_FROM_PRICE_CHECK.into()))
    }
    /// What saving will do, and its sentence; none for a new search.
    pub fn will(&self, url: &str, replace: Option<i64>) -> Option<(char, &'static str, String)> {
        let was = self.saved_as(url);
        match (replace.and_then(|id| self.by_id(id)), was) {
            (Some(to), Some(was)) if was.id != to.id => Some(('\u{f362}', "replaces it, drops the copy", format!("Saving replaces it and removes the copy saved as \"{}\".", was.name))),
            (Some(_), _) => Some(('\u{f362}', "replaces its search", "Saving replaces its search.".into())),
            (None, Some(_)) => Some(('\u{f304}', "renames the saved one", "Already saved. Saving renames it.".into())),
            _ => None,
        }
    }
}

/// A folder's picture by its key: "item:Chaos Orb", "mechanic:delve".
pub fn icon_art(key: &str, data: &GameData) -> Option<String> {
    let (kind, art) = key.split_once(':')?;
    let item = |name: &str| data.items_by_ref(Namespace::Item, name)?.first().map(|i| i.icon.clone()).filter(|i| !i.is_empty() && i != "%NOT_FOUND%");
    if kind != "mechanic" { return item(art) }
    Some(match art {
        "map" => "/images/maps/normal.png".into(),
        "essence" => "/images/essence.png".into(),
        "delve" => "/images/delve.png".into(),
        "stash" => "/images/stash.png".into(),
        "expedition" => return item("Exotic Coinage"),
        "delirium" => return item("Simulacrum Splinter"),
        "blight" => return item("Clear Oil"),
        "harvest" => return item("Wild Crystallised Lifeforce"),
        "legion" => return item("Timeless Karui Splinter"),
        "breach" => return item("Breach Ring"),
        "heist" => return item("Rogue's Marker"),
        "sanctum" => return item("Forbidden Tome"),
        _ => return None,
    })
}

/// A tool put on the overlay but not seen yet (`Settings::place`) gets what a new one
/// starts with. Today's window would do it as it opens, and empty the list with that.
pub fn set_up(widget: &mut Value) {
    if !widget["wmFlags"].as_array().is_some_and(|f| f.iter().any(|f| f == "uninitialized")) { return }
    (widget["wmFlags"], widget["wmTitle"]) = (json!(["invisible-on-blur"]), "Trade searches".into());
    for (key, new) in [("anchor", json!({ "pos": "tl", "x": 10, "y": 12 })), ("enableHotkeys", true.into()), ("entries", json!([]))] { if widget[key].is_null() { widget[key] = new } }
}

/// `edit` gets the Trade searches window's settings. A player who never opened that window
/// has none: `edit` gets a new one, kept only when something was changed in it.
pub fn in_window(settings: &mut Value, edit: &mut dyn FnMut(&mut Value) -> bool) -> bool {
    let Some(all) = settings["widgets"].as_array_mut() else { return false };
    if let Some(w) = all.iter_mut().find(|w| w["wmType"] == WINDOW) { return edit(w) }
    let id = all.iter().filter_map(|w| w["wmId"].as_i64()).max().unwrap_or(0) + 1;
    let mut new = json!({ "wmId": id, "wmType": WINDOW, "wmTitle": "", "wmWants": "hide", "wmZorder": null, "wmFlags": ["uninitialized"] });
    let changed = edit(&mut new);
    if changed { all.push(new) }
    changed
}

/// Saves it in the window's settings. False when nothing changed.
pub fn save(widget: &mut Value, poe2: bool, ask: &ToSave) -> bool {
    let name = ask.name.trim();
    if name.is_empty() || !is_link(&ask.url) { return false }
    if poe2 && widget.is_object() && !widget["poe2"]["entries"].is_array() { widget["poe2"] = json!({ "entries": [] }) }
    let Some(seen) = SavedList::read(widget, poe2) else { return false };
    set_up(widget);
    let list = if poe2 { &mut widget["poe2"] } else { widget };
    if !list["entries"].is_array() { list["entries"] = json!([]) }
    let folder = match ask.folder.trim() { "" => seen.blank_folder(&ask.url, ask.replace), f => f }.to_owned();
    let mut to = ask.replace.and_then(|id| seen.entries.iter().position(|e| e.id == id));
    let was = seen.entries.iter().position(|e| same_search(&e.url, &ask.url));
    let entries = list["entries"].as_array_mut().expect("made above");
    // Replacing one with a link already saved as another: one entry keeps it, not two.
    if let (Some(t), Some(w)) = (to, was) && t != w {
        entries.remove(w);
        if w < t { to = Some(t - 1) }
    } else { to = to.or(was) }
    match to {
        Some(at) => {
            let e = &mut entries[at];
            (e["name"], e["category"], e["url"]) = (name.into(), folder.clone().into(), ask.url.clone().into());
            if let Some(e) = e.as_object_mut() { e.remove("preset"); }
        }
        None => {
            let id = seen.entries.iter().map(|e| e.id).max().unwrap_or(0).max(0) + 1;
            entries.push(json!({ "id": id, "name": name, "url": ask.url, "category": folder, "tags": [], "notes": "", "hotkeyOverlay": null, "hotkeyExternal": null }));
        }
    }
    if !folder.is_empty() { list["lastFolder"] = folder.into() }
    true
}

pub fn is_link(url: &str) -> bool { url.starts_with("https://") || url.starts_with("http://") }

/// The item or base in a link that carries its whole search.
fn name_from_url(url: &str) -> String {
    let query = || -> Option<Value> {
        let q = url.split_once('?')?.1.split('#').next()?.split('&').find_map(|p| p.strip_prefix("q="))?;
        let mut bytes = Vec::new();
        let mut rest = q.bytes();
        while let Some(b) = rest.next() {
            bytes.push(match b {
                b'%' => { let hex = [rest.next()?, rest.next()?]; u8::from_str_radix(std::str::from_utf8(&hex).ok()?, 16).ok()? }
                b'+' => b' ',
                b => b,
            });
        }
        Some(serde_json::from_slice::<Value>(&bytes).ok()?["query"].take())
    };
    let Some(q) = query() else { return String::new() };
    let pick = |v: &Value| v.as_str().or_else(|| v["option"].as_str()).unwrap_or("").to_owned();
    [pick(&q["name"]), pick(&q["type"])].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
}

/// "+#% to Fire Resistance" as "Fire Resistance".
pub fn short_label(text: &str) -> String {
    static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[+-]?#%?").unwrap());
    static LEAD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i-u)^(to|increased|total) ").unwrap());
    static ADDS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i-u)^Adds to ").unwrap());
    let bare = NUMBER.replace_all(text, " ").split_whitespace().collect::<Vec<_>>().join(" ");
    let bare = ADDS.replace(&bare, "Adds ").into_owned();
    let bare = LEAD.replace(&bare, "").into_owned();
    bare.strip_suffix(':').unwrap_or(&bare).trim().to_owned()
}

/// What you'd call the item: a unique or gem by name, anything else with its first two ticked mods.
pub fn propose_name(item: &ParsedItem, stats: &[FilterOrGroup], map_tier: Option<FilterNumeric>) -> String {
    let name = &item.info.name;
    let whole = |n: f64| n != 0.;
    let clip = |s: String| if s.chars().count() > LONGEST { format!("{}\u{2026}", s.chars().take(LONGEST - 1).collect::<String>().trim_end()) } else { s };
    if item.rarity == Some(ItemRarity::Unique) {
        return clip(match item.sockets.as_ref().and_then(|s| s.linked).filter(|n| *n > 0) { Some(n) => format!("{name} {n}L"), None => name.clone() });
    }
    if let Some(level) = item.gem_level {
        return clip(match item.quality.filter(|q| whole(*q)) { Some(q) => format!("{name} {level}/{q}"), None => format!("{name} {level}") });
    }
    // A waystone's name has its tier: the one searched.
    if waystone::tier_of(name).is_some() { return waystone::name_at_tier(name, map_tier).into_owned() }
    if let Some(tier) = item.map_tier { return clip(format!("{name} T{tier}")) }
    let mut labels: Vec<String> = Vec::new();
    for s in stats {
        let FilterOrGroup::Row(s) = s else { continue };
        if s.disabled || s.not || s.map_kind.is_some() || s.hidden.is_some() || s.tag == FilterTag::Property || s.text.is_empty() { continue }
        let label = short_label(&s.text);
        if !label.is_empty() && !labels.contains(&label) { labels.push(label) }
        if labels.len() == 2 { break }
    }
    clip(if labels.is_empty() { name.clone() } else { format!("{name}: {}", labels.join(", ")) })
}

/// Two links to one search. Today's app writes the filters as they are after
/// "?q=", this one with "%7B" and the like, as a browser does.
fn same_search(a: &str, b: &str) -> bool {
    let read = |url: &str| {
        let (page, q) = url.split_once("?q=")?;
        Some((plain(page)?, serde_json::from_str::<serde_json::Value>(q).ok().or_else(|| serde_json::from_str(&plain(q)?).ok())?))
    };
    a == b || read(a).is_some_and(|a| read(b).is_some_and(|b| a == b))
}
/// "%20" and the like read.
fn plain(text: &str) -> Option<String> {
    let (mut out, mut rest) = (vec![], text.as_bytes());
    while let Some((&b, more)) = rest.split_first() {
        let hex = (b == b'%').then(|| more.get(..2)).flatten().and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok());
        rest = if hex.is_some() { &more[2..] } else { more };
        out.push(hex.unwrap_or(b));
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "https://www.pathofexile.com/trade/search/Standard/abc";
    const B: &str = "https://www.pathofexile.com/trade2/search/poe2/Standard/new";
    fn entry(id: i64, name: &str, url: &str, category: &str) -> Value {
        json!({ "id": id, "name": name, "url": url, "category": category, "tags": ["t"], "notes": "n", "hotkeyOverlay": "F2", "hotkeyExternal": null, "preset": true })
    }
    fn window(poe2: bool, list: Value) -> Value {
        if poe2 { json!({ "wmType": "woke-trade-searches", "entries": [entry(9, "PoE 1's", A, "x")], "poe2": list }) } else { list }
    }
    fn list(w: &Value, poe2: bool) -> &Value { if poe2 { &w["poe2"] } else { w } }
    fn ask(name: &str, folder: &str, url: &str, replace: Option<i64>) -> ToSave { ToSave { name: name.into(), folder: folder.into(), url: url.into(), replace } }

    #[test]
    fn a_new_search_goes_last_with_an_id_of_its_own() {
        for poe2 in [false, true] {
            let mut w = window(poe2, json!({ "entries": [entry(4, "Old", A, "Gems")] }));
            assert!(save(&mut w, poe2, &ask(" Boots ", "", B, None)));
            let l = list(&w, poe2);
            assert_eq!(l["entries"][1], json!({ "id": 5, "name": "Boots", "url": B, "category": SAVED_FROM_PRICE_CHECK, "tags": [], "notes": "", "hotkeyOverlay": null, "hotkeyExternal": null }));
            assert_eq!(l["lastFolder"], SAVED_FROM_PRICE_CHECK);
            if poe2 { assert_eq!(w["entries"].as_array().unwrap().len(), 1) }
        }
    }
    #[test]
    fn poe2_gets_a_list_of_its_own_the_first_time() {
        let mut w = json!({ "entries": [entry(1, "One", A, "")] });
        assert_eq!(SavedList::read(&w, true).unwrap().entries, []);
        assert!(save(&mut w, true, &ask("Two", "Mine", B, None)));
        assert_eq!((w["entries"].as_array().unwrap().len(), &w["poe2"]["entries"][0]["id"], &w["poe2"]["lastFolder"]), (1, &json!(1), &json!("Mine")));
        assert_eq!(SavedList::read(&Value::Null, false), None);
        assert!(!save(&mut Value::Null, true, &ask("Two", "Mine", B, None)));
    }
    #[test]
    fn a_window_not_seen_yet_keeps_what_is_saved() {
        for poe2 in [false, true] {
            let mut w = json!({ "wmId": 4, "wmWants": "hide", "wmFlags": ["uninitialized"], "wmTitle": "", "liveAlert": true });
            assert!(save(&mut w, poe2, &ask("One", "Mine", A, None)));
            assert_eq!((&w["wmFlags"], &w["wmWants"], &w["enableHotkeys"], &w["liveAlert"], list(&w, poe2)["entries"].as_array().unwrap().len()), (&json!(["invisible-on-blur"]), &json!("hide"), &json!(true), &json!(true), 1));
            assert_eq!(w["entries"].as_array().unwrap().len(), usize::from(!poe2));
        }
    }
    #[test]
    fn without_the_window_a_save_makes_it() {
        for poe2 in [false, true] {
            let mut s = json!({ "widgets": [{ "wmId": 7, "wmType": "menu" }] });
            let before = s.clone();
            // Looking, as the bookmark and its box do, leaves nothing behind.
            assert!(!in_window(&mut s, &mut |w| { assert_eq!(SavedList::read(w, poe2).unwrap().entries, []); false }));
            assert_eq!(s, before);
            assert!(in_window(&mut s, &mut |w| save(w, poe2, &ask("One", "Mine", A, None))));
            assert!(in_window(&mut s, &mut |w| save(w, poe2, &ask("Two", "Mine", B, None))));
            let all = s["widgets"].as_array().unwrap();
            assert_eq!((all.len(), &all[1]["wmId"], &all[1]["wmType"], &all[1]["wmTitle"], list(&all[1], poe2)["entries"].as_array().unwrap().len()), (2, &json!(8), &json!(WINDOW), &json!("Trade searches"), 2));
        }
    }
    #[test]
    fn a_saved_link_is_renamed_and_keeps_its_place() {
        for poe2 in [false, true] {
            let mut w = window(poe2, json!({ "entries": [entry(1, "Old", A, "")], "lastFolder": "Gems" }));
            assert!(save(&mut w, poe2, &ask("New name", "", A, None)));
            let e = &list(&w, poe2)["entries"][0];
            // In no folder it stays in none; its keys and notes stay, and it is no longer a ready-made one.
            assert_eq!(*e, json!({ "id": 1, "name": "New name", "url": A, "category": "", "tags": ["t"], "notes": "n", "hotkeyOverlay": "F2", "hotkeyExternal": null }));
            assert_eq!(list(&w, poe2)["lastFolder"], "Gems");
            assert!(save(&mut w, poe2, &ask("New name", "Gems", A, None)));
            assert_eq!(list(&w, poe2)["entries"][0]["category"], "Gems");
        }
    }
    #[test]
    fn replacing_one_drops_the_copy() {
        for (order, left) in [([1, 2], 2), ([2, 1], 2)] {
            let of = |id: i64| if id == 1 { entry(1, "Copy", A, "x") } else { entry(2, "Kept", B, "y") };
            let mut w = json!({ "entries": order.map(of) });
            let l = SavedList::read(&w, false).unwrap();
            assert_eq!(l.will(A, Some(2)).unwrap().1, "replaces it, drops the copy");
            assert!(save(&mut w, false, &ask("Kept", "y", A, Some(2))));
            assert_eq!((w["entries"].as_array().unwrap().len(), &w["entries"][0]["id"], &w["entries"][0]["url"]), (1, &json!(left), &json!(A)));
        }
        let l = SavedList::read(&json!({ "entries": [entry(1, "Copy", A, "x"), entry(2, "Kept", B, "y")] }), false).unwrap();
        // Saved by today's app, before the search ran: the filters stand there as they are.
        let raw = r#"https://t/search/The%20League?q={"query":{"term":"50% more é"}}"#;
        let l2 = SavedList::read(&json!({ "entries": [entry(1, "Raw", raw, "x")] }), false).unwrap();
        assert!(l2.saved_as("https://t/search/The%20League?q=%7B%22query%22%3A%7B%22term%22%3A%2250%25%20more%20%C3%A9%22%7D%7D").is_some());
        assert!(l2.saved_as("https://t/search/The%20League?q=%7B%22query%22%3A%7B%22term%22%3A%22less%22%7D%7D").is_none());
        assert_eq!((l.will(A, None).unwrap().1, l.will(A, Some(1)).unwrap().1, l.will("https://other", None)), ("renames the saved one", "replaces its search", None));
    }
}
