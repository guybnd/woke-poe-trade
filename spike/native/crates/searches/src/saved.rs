//! The saved list as the settings hold it. PoE 1's is the tool's own entry,
//! PoE 2's lies in that under `poe2`: the two never mix.
use crate::link;
use serde_json::Value;
use std::cmp::Reverse;
use woke_base::{names::by_name, text::trim};
use woke_tree::{Folders, Item, List, paths};

pub const UNCATEGORIZED: &str = "Uncategorized";
const DAY: i64 = 86_400_000;
const RECENT_DAYS: i64 = 7;

#[derive(Clone, Debug, PartialEq)]
pub struct Search {
    pub id: i64,
    pub name: String,
    pub url: String,
    /// As saved; an untidy path is the same folder as the tidy one.
    pub folder: String,
    pub pinned: bool,
    /// A ready-made one: no league of its own, it always opens in yours.
    pub preset: bool,
    /// The key that opens it here.
    pub hotkey: Option<String>,
    /// The one that opens it in the player's own browser.
    pub browser_key: Option<String>,
    /// When it was last opened, and how often.
    pub opened: Option<i64>,
    pub times: i64,
    /// Its notes and tags, for the filter.
    words: Vec<String>,
}
impl Search {
    pub fn shown(&self) -> &str { if self.name.is_empty() { &self.url } else { &self.name } }
    pub fn notes(&self) -> &str { self.words.first().map_or("", |n| n) }
    pub fn tag_list(&self) -> &[String] { self.words.get(1..).unwrap_or_default() }
    /// "Tags: a, b".
    pub fn tags(&self) -> Option<String> { self.words.get(1..).filter(|t| !t.is_empty()).map(|t| format!("Tags: {}", t.join(", "))) }
    pub fn is_live(&self) -> bool { link::is_live(&self.url) }
    fn found(&self, query: &str) -> bool { woke_tree::matches([&self.name, &self.url, &self.folder].into_iter().chain(&self.words).map(String::as_str), query) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View { #[default] All, Pinned, Recent, Live }
impl View {
    pub const ALL: [View; 4] = [View::All, View::Pinned, View::Recent, View::Live];
    pub fn key(self) -> &'static str { match self { View::All => "all", View::Pinned => "pinned", View::Recent => "recent", View::Live => "live" } }
    /// A view of one folder, from before folders were in the list, is all of them.
    fn of(v: &Value) -> View { View::ALL.into_iter().find(|k| v == k.key()).unwrap_or_default() }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort { Manual, #[default] Opened, Name, Count, Added }
impl Sort {
    pub const ALL: [(Sort, &str); 5] = [(Sort::Manual, "My order"), (Sort::Opened, "Last opened"), (Sort::Name, "Name"), (Sort::Count, "Times opened"), (Sort::Added, "Newest")];
    pub fn key(self) -> &'static str { match self { Sort::Manual => "manual", Sort::Opened => "opened", Sort::Name => "name", Sort::Count => "count", Sort::Added => "added" } }
    fn of(v: &Value) -> Sort { Sort::ALL.into_iter().map(|s| s.0).find(|s| v == s.key()).unwrap_or_default() }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Folder { pub name: String, /** "item:<name>" or "mechanic:<id>". */ pub icon: Option<String> }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Saved {
    /// In the player's own order.
    pub searches: Vec<Search>,
    /// In their order; a folder nobody touched yet is only in its searches.
    pub folders: Vec<Folder>,
    pub closed: Vec<String>,
    pub view: View,
    pub sort: Sort,
    /// The ready-made ones were added once.
    pub levelling: bool,
}

pub(crate) fn text(v: &Value) -> String { v.as_str().unwrap_or("").into() }
pub(crate) fn whole(v: &Value) -> Option<i64> { v.as_i64().or(v.as_f64().map(|f| f as i64)) }
pub(crate) fn each(v: &Value) -> impl Iterator<Item = &Value> { v.as_array().into_iter().flatten() }
/// A game's list in the tool's entry; null when it has none yet.
pub fn list_of(tool: &Value, poe2: bool) -> &Value { if poe2 { &tool["poe2"] } else { tool } }

impl Saved {
    pub fn read(tool: &Value, poe2: bool) -> Saved {
        let l = list_of(tool, poe2);
        let search = |e: &Value| Search {
            id: whole(&e["id"]).unwrap_or(0), name: text(&e["name"]), url: text(&e["url"]), folder: text(&e["category"]), pinned: e["pinned"] == true, preset: e["preset"] == true,
            hotkey: e["hotkeyOverlay"].as_str().filter(|k| !k.is_empty()).map(Into::into), browser_key: e["hotkeyExternal"].as_str().filter(|k| !k.is_empty()).map(Into::into), opened: whole(&e["lastOpened"]), times: whole(&e["openCount"]).unwrap_or(0),
            words: std::iter::once(&e["notes"]).chain(each(&e["tags"])).map(text).collect(),
        };
        Saved {
            searches: each(&l["entries"]).filter(|e| e.is_object()).map(search).collect(),
            folders: each(&l["folders"]).filter(|f| f["name"].is_string()).map(|f| Folder { name: text(&f["name"]), icon: f["icon"].as_str().map(Into::into) }).collect(),
            closed: each(&l["closedFolders"]).map(text).collect(),
            view: View::of(&l["view"]), sort: Sort::of(&l["sort"]), levelling: l["levelling"] == true,
        }
    }
    pub fn get(&self, id: i64) -> Option<&Search> { self.searches.iter().find(|s| s.id == id) }
    pub fn icon(&self, folder: &str) -> Option<&str> { self.folders.iter().find(|f| f.name == folder)?.icon.as_deref() }

    pub fn in_view(&self, s: &Search, view: View, now: i64) -> bool {
        match view {
            View::All => true,
            View::Pinned => s.pinned,
            View::Recent => s.opened.is_some_and(|t| now - t < RECENT_DAYS * DAY),
            View::Live => s.is_live(),
        }
    }
    pub fn count(&self, view: View, now: i64) -> usize { self.searches.iter().filter(|s| self.in_view(s, view, now)).count() }

    /// All of them in a sort, the pinned first. None: your own order, where nothing leads.
    pub fn sorted(&self, sort: Sort) -> Option<Vec<i64>> {
        let mut all: Vec<&Search> = self.searches.iter().collect();
        let named = |a: &&Search, b: &&Search| by_name(a.shown(), b.shown());
        match sort {
            Sort::Manual => return None,
            Sort::Opened => all.sort_by_key(|s| Reverse((s.opened.unwrap_or(0), s.id))),
            Sort::Name => all.sort_by(named),
            Sort::Count => all.sort_by(|a, b| b.times.cmp(&a.times).then_with(|| named(a, b))),
            Sort::Added => all.sort_by_key(|s| Reverse(s.id)),
        }
        all.sort_by_key(|s| !s.pinned);
        Some(all.iter().map(|s| s.id).collect())
    }
    /// What the filter finds, in every folder and view.
    pub fn found(&self, query: &str) -> Vec<i64> { self.searches.iter().filter(|s| s.found(query)).map(|s| s.id).collect() }

    /// For the folder tree (crates/tree). `selected`: the row clicked last.
    pub fn tree(&self, query: &str, selected: Option<i64>, now: i64) -> List<'static> {
        let kept: Vec<String> = self.folders.iter().map(|f| f.name.clone()).collect();
        let only = if !trim(query).is_empty() { Some(self.found(query)) } else {
            (self.view != View::All).then(|| self.searches.iter().filter(|s| self.in_view(s, self.view, now)).map(|s| s.id).collect())
        };
        let items = self.searches.iter().map(|s| Item { id: s.id, folder: s.folder.clone(), name: s.shown().into() }).collect();
        List { only, sorted: self.sorted(self.sort), folders_by_name: self.sort == Sort::Name, selected, kept_is_order: true, ..List::new(items, Folders { order: Some(kept.clone()), kept, closed: self.closed.clone() }) }
    }
}

/// Folders as the save box and the icon picker list them: the player's order, then any others by name.
pub(crate) fn folder_names(list: &Value) -> Vec<String> {
    let mut out: Vec<String> = each(&list["folders"]).map(|f| text(&f["name"])).collect();
    let mut others: Vec<String> = each(&list["entries"]).map(|e| match trim(e["category"].as_str().unwrap_or("")) { "" => UNCATEGORIZED.into(), f => f.to_string() }).filter(|f| !out.contains(f)).collect();
    others = paths::unique(others);
    others.sort_by(|a, b| by_name(a, b));
    out.extend(others);
    out
}
