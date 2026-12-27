//! The saved list as the settings hold it. PoE 1's is the tool's own entry,
//! PoE 2's lies in that under `poe2`: the two never mix.
use crate::text::{self, Marks};
use crate::{ATLAS, POB};
use serde_json::Value;
use std::sync::Arc;
use woke_base::names::by_name_and_number;
use woke_base::text::trim;
use woke_tree::{Folders, Item, List, paths};

#[derive(Clone, Debug, PartialEq)]
pub struct Regex {
    pub id: i64,
    pub name: String,
    pub text: String,
    /// As it goes into the game's box.
    pub typed: String,
    /// As saved; an untidy path is the same folder as the tidy one.
    pub folder: String,
    pub tags: Vec<String>,
    pub notes: String,
    pub hotkey: Option<String>,
    pub negate: bool,
    pub patch: Option<String>,
}
impl Regex {
    pub fn read(e: &Value) -> Regex {
        let (text, negate) = (string(&e["text"]), e["negate"] == true);
        Regex {
            id: number(&e["id"]), name: string(&e["name"]), typed: text::in_game(&text, negate), text, folder: string(&e["category"]), tags: strings(&e["tags"]), notes: string(&e["notes"]),
            hotkey: e["hotkey"].as_str().map(Into::into), negate, patch: e["patch"].as_str().map(Into::into),
        }
    }
    pub fn shown(&self) -> &str { if self.name.is_empty() { &self.typed } else { &self.name } }
    pub fn marks(&self) -> Marks { text::marks(&self.typed, self.patch.as_deref()) }
    pub fn found(&self, query: &str) -> bool { woke_tree::matches([&self.name, &self.text, &self.folder, &self.notes].into_iter().chain(&self.tags).map(String::as_str), query) }
    /// Its hover: the search, its tags and its notes.
    pub fn says(&self) -> String {
        let tags = (!self.tags.is_empty()).then(|| format!("Tags: {}", self.tags.join(", "))).unwrap_or_default();
        [self.typed.clone(), tags, self.notes.clone()].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n")
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort { #[default] Manual, Name, Hotkey }
impl Sort {
    pub const ALL: [(Sort, &str); 3] = [(Sort::Manual, "My order"), (Sort::Name, "Name"), (Sort::Hotkey, "Hotkeyed first")];
    pub fn key(self) -> &'static str { match self { Sort::Manual => "manual", Sort::Name => "name", Sort::Hotkey => "hotkey" } }
    fn of(v: &Value) -> Sort { Sort::ALL.into_iter().map(|s| s.0).find(|s| v == s.key()).unwrap_or_default() }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Library {
    /// In the player's own order.
    pub all: Vec<Regex>,
    pub folders: Folders,
    pub sort: Sort,
}

fn string(v: &Value) -> String { v.as_str().unwrap_or("").into() }
pub(crate) fn number(v: &Value) -> i64 { v.as_i64().or(v.as_f64().map(|f| f as i64)).unwrap_or(0) }
pub(crate) fn each(v: &Value) -> impl Iterator<Item = &Value> { v.as_array().into_iter().flatten() }
pub(crate) fn strings(v: &Value) -> Vec<String> { each(v).filter_map(Value::as_str).map(Into::into).collect() }
/// A game's list in the tool's entry; null when it has none yet.
pub fn list_of(tool: &Value, poe2: bool) -> &Value { if poe2 { &tool["poe2"] } else { tool } }

/// Why a folder can't be renamed or moved here.
fn locked(path: &str) -> Option<String> { is_locked(path).then(|| "Atlas strategies and PoB builds keep their regexes in this folder: rename or move them there".into()) }
pub fn is_locked(path: &str) -> bool { [ATLAS, POB].iter().any(|root| paths::is_under(path, root)) }

impl Library {
    pub fn read(tool: &Value, poe2: bool) -> Library {
        let l = list_of(tool, poe2);
        Library {
            all: each(&l["entries"]).filter(|e| e.is_object()).map(Regex::read).collect(),
            folders: Folders { kept: strings(&l["folders"]), order: l["folderOrder"].is_array().then(|| strings(&l["folderOrder"])), closed: strings(&l["closedFolders"]) },
            sort: Sort::of(&l["sortBy"]),
        }
    }
    pub fn get(&self, id: i64) -> Option<&Regex> { self.all.iter().find(|r| r.id == id) }
    pub fn is_empty(&self) -> bool { self.all.is_empty() && self.folders.kept.is_empty() }
    /// None: your own order.
    pub fn sorted(&self, sort: Sort) -> Option<Vec<i64>> {
        let mut all: Vec<&Regex> = self.all.iter().collect();
        match sort {
            Sort::Manual => return None,
            Sort::Name => all.sort_by(|a, b| by_name_and_number(a.shown(), b.shown())),
            Sort::Hotkey => all.sort_by_key(|r| r.hotkey.is_none()),
        }
        Some(all.iter().map(|r| r.id).collect())
    }
    pub fn found(&self, query: &str) -> Vec<i64> { self.all.iter().filter(|r| r.found(query)).map(|r| r.id).collect() }
    /// For the clipboard, a line each.
    pub fn lines(&self, ids: &[i64]) -> String { ids.iter().filter_map(|i| self.get(*i)).map(|r| r.typed.as_str()).collect::<Vec<_>>().join("\n") }
    /// The folder a new one goes in: the one you filter by, else that of the row clicked last.
    pub fn new_goes_in(&self, query: &str, selected: Option<i64>) -> String {
        let q = trim(query);
        if !q.is_empty() { return if self.all.iter().any(|r| r.folder == q) { q.into() } else { String::new() } }
        selected.and_then(|i| self.get(i)).map(|r| r.folder.clone()).unwrap_or_default()
    }

    /// For the folder tree (crates/tree). `selected`: the row clicked last. `open`: in the form, so it stays whatever the filter says.
    pub fn tree(&self, query: &str, selected: Option<i64>, open: Option<i64>) -> List<'static> {
        let only = (!trim(query).is_empty()).then(|| self.all.iter().filter(|r| Some(r.id) == open || r.found(query)).map(|r| r.id).collect());
        let items = self.all.iter().map(|r| Item { id: r.id, folder: r.folder.clone(), name: r.shown().into() }).collect();
        List { only, sorted: self.sorted(self.sort), folders_by_name: self.sort == Sort::Name, selected, locked: Some(&locked), ..List::new(items, self.folders.clone()) }
    }
}
/// None: the tool has the same list as before.
pub fn read_if_new(was: &mut Value, tool: Value, poe2: bool) -> Option<Arc<Library>> {
    if *was == tool { return None }
    *was = tool;
    Some(Arc::new(Library::read(was, poe2)))
}
