//! The saved strategies as the settings hold them, and what is done to them there
//! (strategies.ts, strategy-ops.ts and AtlasWindow.vue without its drawing). Only what is meant
//! changes, and what this app doesn't know stays.
use crate::loadout::Thread;
use crate::tree::same;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use woke_base::names::by_name_and_number;
use woke_base::text::trim;
use woke_regex_library::save::{self, Entry, Kept};
use woke_tree::{Change, Folders, Item, List, next_id, paths};

/// They go in the map device: so many types, so many of each.
pub const THREAD_TYPES: [&str; 10] = ["Breach", "Ritual", "Ultimatum", "Expedition", "Incursion", "Abyss", "Bestiary", "Blight", "Betrayal", "Legion"];
pub const SLOTS: usize = 3;
pub const MOST: u32 = 8;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Strategy {
    pub id: i64,
    pub name: String,
    pub folder: String,
    pub league: String,
    pub tags: Vec<String>,
    /// The tree's link, as last saved.
    pub tree: String,
    pub threads: Vec<Thread>,
    /// What else each map takes, a line each. Saved as "scarabs", which it held before 3.30.
    pub costs: String,
    pub device: String,
    /// A map regex from before the Regex library kept them.
    pub regex: String,
    pub notes: String,
    /// Its own folder in the Regex library, taken once, so two of one name never share a list.
    pub regexes: String,
    /// In ms, for a sort.
    pub changed: f64,
}
fn string(v: &Value) -> String { v.as_str().unwrap_or("").into() }
fn number(v: &Value) -> i64 { v.as_i64().or(v.as_f64().map(|f| f as i64)).unwrap_or(0) }
fn each(v: &Value) -> impl Iterator<Item = &Value> { v.as_array().into_iter().flatten() }
fn strings(v: &Value) -> Vec<String> { each(v).filter_map(Value::as_str).map(Into::into).collect() }
fn threads(v: &Value) -> Vec<Thread> {
    let count = |c: &Value| c.as_f64().or_else(|| c.as_str()?.trim().parse().ok()).filter(|n| *n != 0.).map_or(1., |n: f64| woke_base::num::half_up(n)).clamp(1., f64::from(MOST + 2)) as u32;
    each(v).filter(|t| t.is_object()).map(|t| Thread { kind: string(&t["type"]), count: count(&t["count"]) }).filter(|t| !t.kind.is_empty()).take(SLOTS).collect()
}
impl Strategy {
    pub fn read(v: &Value) -> Strategy {
        Strategy {
            id: number(&v["id"]), name: string(&v["name"]), folder: string(&v["folder"]), league: string(&v["league"]), tags: strings(&v["tags"]), tree: string(&v["treeUrl"]), threads: threads(&v["threads"]),
            costs: string(&v["scarabs"]), device: string(&v["device"]), regex: string(&v["regex"]), notes: string(&v["notes"]), regexes: string(&v["regexFolder"]), changed: v["changedAt"].as_f64().unwrap_or(0.),
        }
    }
    /// What makes it up, in today's order.
    pub fn json(&self) -> Value {
        let threads: Vec<Value> = self.threads.iter().map(|t| json!({ "type": t.kind, "count": t.count })).collect();
        json!({ "name": self.name, "folder": self.folder, "league": self.league, "tags": self.tags, "treeUrl": self.tree, "threads": threads, "scarabs": self.costs, "device": self.device, "regex": self.regex, "notes": self.notes })
    }
    pub fn shown(&self) -> &str { if self.name.is_empty() { "Untitled" } else { &self.name } }
    pub fn found(&self, query: &str) -> bool {
        woke_tree::matches([&self.name, &self.folder, &self.league, &self.notes, &self.costs, &self.device].into_iter().chain(&self.tags).chain(self.threads.iter().map(|t| &t.kind)).map(String::as_str), query)
    }
}
/// "Atlas strategies/Juicing/Breach rush": where its name and place call for its regexes to be.
fn called_for(name: &str, folder: &str) -> String {
    let mut one = String::new();
    // A "/" in a name would nest.
    for c in if name.is_empty() { "Untitled" } else { name }.chars() { if !matches!(c, '/' | '\\') { one.push(c) } else if !one.ends_with('\0') { one.push('\0') } }
    [woke_regex_library::ATLAS, folder, &one.replace('\0', "-")].iter().flat_map(|p| p.split('/')).map(trim).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("/")
}
/// That, or "… (2)" and on where another has it or `taken` says so.
fn free(name: &str, folder: &str, owned: &HashSet<String>, taken: impl Fn(&str) -> bool) -> String {
    let base = called_for(name, folder);
    (1..).map(|i| if i == 1 { base.clone() } else { format!("{base} ({i})") }).find(|f| !owned.contains(f) && !taken(f)).expect("some number is free")
}
/// Those saved before they had one each take theirs, in the list's order: the first of two of a
/// name keeps the regexes that are there.
fn claimed(all: &mut [Strategy]) {
    for i in 0..all.len() {
        if !all[i].regexes.is_empty() { continue }
        let owned = all.iter().map(|s| s.regexes.clone()).filter(|r| !r.is_empty()).collect();
        all[i].regexes = free(&all[i].name, &all[i].folder, &owned, |_| false);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort { #[default] Manual, Name, Earnings, Changed }
impl Sort {
    pub const ALL: [(Sort, &str); 4] = [(Sort::Manual, "My order"), (Sort::Name, "Name"), (Sort::Earnings, "Earnings per hour"), (Sort::Changed, "Last changed")];
    pub fn key(self) -> &'static str { match self { Sort::Manual => "manual", Sort::Name => "name", Sort::Earnings => "earnings", Sort::Changed => "changed" } }
}
/// The tool's entry, read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Library {
    /// In the player's own order.
    pub all: Vec<Strategy>,
    pub selected: Option<i64>,
    pub folders: Folders,
    pub sort: Sort,
    /// Trees changed and not saved yet, by strategy.
    drafts: BTreeMap<i64, String>,
    /// How many of its points the tree shows, by strategy.
    points: BTreeMap<i64, usize>,
    /// Mechanics lit on the tree, in the order picked.
    pub lit: Vec<String>,
    pub tree_hidden: bool,
    pub mechanics_hidden: bool,
    pub totals_folded: bool,
    /// Where the tree's data is from; empty: GGG's.
    pub data_url: String,
}
impl Library {
    pub fn read(tool: &Value) -> Library {
        let mut all: Vec<Strategy> = each(&tool["strategies"]).filter(|s| s.is_object()).map(Strategy::read).collect();
        claimed(&mut all);
        // One whose strategy is gone would land on the next that gets its number.
        fn own<T>(v: &Value, all: &[Strategy], read: impl Fn(&Value) -> Option<T>) -> BTreeMap<i64, T> { v.as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.parse().ok()?, read(v)?))).filter(|(id, _)| all.iter().any(|s| s.id == *id)).collect() }
        Library {
            selected: tool["selectedId"].as_i64(),
            folders: Folders { kept: strings(&tool["folders"]), order: tool["folderOrder"].is_array().then(|| strings(&tool["folderOrder"])), closed: strings(&tool["closedFolders"]) },
            sort: Sort::ALL.into_iter().map(|s| s.0).find(|s| tool["sortBy"] == s.key()).unwrap_or_default(),
            drafts: own(&tool["drafts"], &all, |d| d.as_str().map(Into::into)), points: own(&tool["pointsAt"], &all, |n| n.as_u64().map(|n| n as usize)),
            lit: strings(&tool["lit"]), tree_hidden: tool["treeHidden"] == true, mechanics_hidden: tool["mechanicsHidden"] == true, totals_folded: tool["totalsFolded"] == true, data_url: string(&tool["dataUrl"]), all,
        }
    }
    pub fn get(&self, id: i64) -> Option<&Strategy> { self.all.iter().find(|s| s.id == id) }
    pub fn picked(&self) -> Option<&Strategy> { self.get(self.selected?) }
    /// The tree it's worked on with: the changed one, else the saved one.
    pub fn tree_of<'a>(&'a self, s: &'a Strategy) -> &'a str { self.drafts.get(&s.id).unwrap_or(&s.tree) }
    pub fn is_dirty(&self, s: &Strategy) -> bool { self.drafts.get(&s.id).is_some_and(|d| *d != s.tree) }
    pub fn dirty(&self) -> impl Iterator<Item = &Strategy> { self.all.iter().filter(|s| self.is_dirty(s)) }
    pub fn points_of(&self, id: i64) -> Option<usize> { self.points.get(&id).copied() }
    pub fn is_empty(&self) -> bool { self.all.is_empty() && self.folders.kept.is_empty() }
    pub fn all_folders(&self) -> Vec<String> { paths::all(self.folders.kept.iter().map(String::as_str).chain(self.all.iter().map(|s| s.folder.as_str()))) }
    /// The scarabs of 3.29 are gone.
    pub fn has_scarabs(&self) -> bool { self.all.iter().any(|s| s.costs.to_lowercase().contains("scarab")) }
    /// `per_hour`: what each earned, by name.
    pub fn tree(&self, query: &str, per_hour: impl Fn(&str) -> Option<f64>) -> List<'static> {
        let mut by: Vec<&Strategy> = self.all.iter().collect();
        match self.sort {
            Sort::Manual => {}
            Sort::Name => by.sort_by(|a, b| by_name_and_number(&a.name, &b.name)),
            Sort::Earnings => { let v = |s: &Strategy| per_hour(&s.name).unwrap_or(f64::NEG_INFINITY); by.sort_by(|a, b| v(b).total_cmp(&v(a))) }
            Sort::Changed => by.sort_by(|a, b| b.changed.total_cmp(&a.changed)),
        }
        let ids = |l: &[&Strategy]| l.iter().map(|s| s.id).collect::<Vec<_>>();
        List {
            only: (!trim(query).is_empty()).then(|| self.all.iter().filter(|s| s.found(query)).map(|s| s.id).collect()), sorted: (self.sort != Sort::Manual).then(|| ids(&by)), folders_by_name: self.sort == Sort::Name, selected: self.selected,
            ..List::new(self.all.iter().map(|s| Item { id: s.id, folder: s.folder.clone(), name: s.name.clone() }).collect(), self.folders.clone())
        }
    }
}

/// Its regexes, each with where it is; one from before the library first, which has no place there.
pub fn regexes(settings: &Value, s: &Strategy) -> Vec<Entry> {
    let old = (!s.regex.is_empty()).then(|| Entry { window: 0, id: 0, name: "Map mods".into(), text: s.regex.clone() });
    old.into_iter().chain(if save::is_on(settings) { save::within(settings, false, &s.regexes) } else { vec![] }).collect()
}

// ---- what is done to them, on the settings of that moment ----

/// `at`: the number of the tool's entry it's done in. Older settings can hold two, each with a list of its own.
fn tool(settings: &mut Value, at: i64) -> Option<&mut Value> { settings["widgets"].as_array_mut()?.iter_mut().find(|w| w["wmId"] == at) }
fn read(settings: &Value, at: i64) -> Library { settings["widgets"].as_array().into_iter().flatten().find(|w| w["wmId"] == at).map(Library::read).unwrap_or_default() }
fn list(tool: &mut Value) -> &mut Vec<Value> { if !tool["strategies"].is_array() { tool["strategies"] = json!([]) } tool["strategies"].as_array_mut().expect("just made") }
/// Old forms made new with the player's next change: a regex folder each, and an old map regex in it.
pub(crate) fn settle(settings: &mut Value, at: i64) {
    let now = read(settings, at);
    if let Some(t) = tool(settings, at) { for v in list(t).iter_mut().filter(|v| v.is_object()) { if v["regexFolder"].as_str().is_none_or(str::is_empty) && let Some(s) = now.get(number(&v["id"])) { v["regexFolder"] = s.regexes.as_str().into() } } }
    for s in now.all.iter().filter(|s| !trim(&s.regex).is_empty()) {
        if save::add(settings, false, "Map mods", &s.regex, &s.regexes) != Kept::Off { with(settings, at, s.id, |v| v["regex"] = "".into()) }
    }
}
fn with(settings: &mut Value, at: i64, id: i64, f: impl FnOnce(&mut Value)) { if let Some(v) = tool(settings, at).and_then(|t| list(t).iter_mut().find(|v| number(&v["id"]) == id)) { f(v) } }

/// One field, or all of a kind, of a strategy.
#[derive(Clone, Debug, PartialEq)]
pub enum Set { Name(String), League(String), Tags(Vec<String>), Threads(Vec<Thread>), Costs(String), Device(String), Notes(String), Regex(String), /** The saved tree itself; what was changed and not saved goes. */ Tree(String) }
#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    Of(i64, Set),
    /// The tree was changed on the map: kept, not saved, until `Save`. Back at the saved one it's no change.
    Draft(i64, String),
    Save(i64),
    Discard(i64),
    /// None: all of its points.
    Points(i64, Option<usize>),
    Select(Option<i64>),
    Sort(Sort),
    Lit(Vec<String>),
    HideTree(bool), HideMechanics(bool), FoldTotals(bool),
    OpenFolder(String),
}
fn drop_of(tool: &mut Value, what: &str, id: i64) { if let Some(all) = tool.get_mut(what).and_then(Value::as_object_mut) { all.remove(&id.to_string()); } }
fn put_of(tool: &mut Value, what: &str, id: i64, v: Value) { if !tool[what].is_object() { tool[what] = json!({}) } tool[what][id.to_string()] = v }

pub fn edit(settings: &mut Value, at: i64, what: &Edit, now: f64) {
    settle(settings, at);
    match what {
        Edit::Of(id, set) => {
            with(settings, at, *id, |v| {
                let was = v.clone();
                match set {
                    Set::Name(t) => v["name"] = trim(t).into(), Set::League(t) => v["league"] = t.as_str().into(), Set::Tags(t) => v["tags"] = json!(t), Set::Costs(t) => v["scarabs"] = t.as_str().into(), Set::Device(t) => v["device"] = t.as_str().into(), Set::Notes(t) => v["notes"] = t.as_str().into(),
                    Set::Regex(t) => v["regex"] = t.as_str().into(), Set::Tree(t) => v["treeUrl"] = trim(t).into(), Set::Threads(t) => v["threads"] = Strategy { threads: t.clone(), ..Strategy::default() }.json()["threads"].clone(),
                }
                if *v != was { v["changedAt"] = now.into() }
            });
            match set { Set::Name(_) => refile(settings, at, *id), Set::Tree(_) => if let Some(t) = tool(settings, at) { drop_of(t, "drafts", *id) }, _ => {} }
        }
        Edit::Save(id) => {
            let l = read(settings, at);
            if let Some(d) = l.get(*id).filter(|s| l.is_dirty(s)).map(|s| l.tree_of(s).to_string()) { with(settings, at, *id, |v| { v["treeUrl"] = d.into(); v["changedAt"] = now.into() }) }
            if let Some(t) = tool(settings, at) { drop_of(t, "drafts", *id) }
        }
        Edit::Draft(id, url) => if let Some(s) = read(settings, at).get(*id) && let Some(t) = tool(settings, at) { if same(url, &s.tree) { drop_of(t, "drafts", *id) } else { put_of(t, "drafts", *id, url.as_str().into()) } }
        Edit::Discard(id) => if let Some(t) = tool(settings, at) { drop_of(t, "drafts", *id) },
        Edit::Points(id, n) => if let Some(t) = tool(settings, at) { match n { Some(n) => put_of(t, "pointsAt", *id, json!(n)), None => drop_of(t, "pointsAt", *id) } },
        Edit::Select(id) => if let Some(t) = tool(settings, at) { t["selectedId"] = json!(id) },
        Edit::Sort(s) => if let Some(t) = tool(settings, at) { t["sortBy"] = s.key().into() },
        Edit::Lit(l) => if let Some(t) = tool(settings, at) { t["lit"] = json!(l) },
        Edit::HideTree(on) => if let Some(t) = tool(settings, at) { t["treeHidden"] = json!(on) },
        Edit::HideMechanics(on) => if let Some(t) = tool(settings, at) { t["mechanicsHidden"] = json!(on) },
        Edit::FoldTotals(on) => if let Some(t) = tool(settings, at) { t["totalsFolded"] = json!(on) },
        Edit::OpenFolder(path) => if let Some(t) = tool(settings, at) { open(t, path) },
    }
}
fn open(tool: &mut Value, path: &str) {
    let (way, closed) = (paths::way(path), strings(&tool["closedFolders"]));
    if closed.iter().any(|c| way.contains(c)) { tool["closedFolders"] = json!(closed.into_iter().filter(|c| !way.contains(c)).collect::<Vec<_>>()) }
}
/// After a rename or a move its regexes go to the folder it now calls for.
fn refile(settings: &mut Value, at: i64, id: i64) {
    let l = read(settings, at);
    let Some(s) = l.get(id) else { return };
    let owned = l.all.iter().filter(|o| o.id != id).map(|o| o.regexes.clone()).collect();
    let next = free(&s.name, &s.folder, &owned, |f| f != s.regexes && in_use(settings, f));
    if next != s.regexes { save::move_category(settings, false, &s.regexes, &next); }
    with(settings, at, id, |v| v["regexFolder"] = next.into());
}
fn in_use(settings: &Value, folder: &str) -> bool { save::is_on(settings) && !save::within(settings, false, folder).is_empty() }

/// What the folder tree says was done, in the order it says it.
pub fn apply(settings: &mut Value, at: i64, all: &[Change]) {
    settle(settings, at);
    for c in all {
        match c {
            Change::Refile(id, folder) => { with(settings, at, *id, |v| v["folder"] = folder.as_str().into()); refile(settings, at, *id) }
            Change::Rename(id, name) => { with(settings, at, *id, |v| if v["name"] != name.as_str() { v["name"] = name.as_str().into(); v["changedAt"] = woke_base::time::now_ms().into() }); refile(settings, at, *id) }
            _ => if let Some(t) = tool(settings, at) {
                match c {
                    // One that came meanwhile goes last.
                    Change::Order(ids) => list(t).sort_by_key(|v| ids.iter().position(|i| *i == number(&v["id"])).unwrap_or(usize::MAX)),
                    Change::Folders(f) => for (key, to) in [("folders", Some(&f.kept)), ("folderOrder", f.order.as_ref()), ("closedFolders", Some(&f.closed))] { if let Some(to) = to && !(to.is_empty() && t[key].is_null()) { t[key] = json!(to) } },
                    Change::OwnOrder => t["sortBy"] = Sort::Manual.key().into(),
                    Change::Select(id) => t["selectedId"] = json!(id),
                    _ => {}
                }
            }
        }
    }
}

/// A new one at the end of the list, picked, its tree and folder open. It gets a regex folder that
/// is nobody's and empty, so it never has a removed one's, with these in it. The number it has.
pub fn add(settings: &mut Value, at: i64, s: &Strategy, with: &[(String, String)], now: f64) -> i64 {
    put(settings, at, s.json(), with, now)
}
fn put(settings: &mut Value, at: i64, mut v: Value, with: &[(String, String)], now: f64) -> i64 {
    settle(settings, at);
    let l = read(settings, at);
    let s = Strategy::read(&v);
    let id = next_id(l.all.iter().map(|s| s.id));
    let folder = free(&s.name, &s.folder, &l.all.iter().map(|s| s.regexes.clone()).collect(), |f| in_use(settings, f));
    if save::is_on(settings) {
        for (name, text) in with { save::add(settings, false, name, text, &folder); }
        if !trim(&s.regex).is_empty() { save::add(settings, false, "Map mods", &s.regex, &folder); v["regex"] = "".into() }
    }
    for (key, to) in [("id", json!(id)), ("regexFolder", json!(folder)), ("changedAt", json!(now))] { v[key] = to }
    let Some(t) = tool(settings, at) else { return id };
    // What one that had this number left behind isn't this one's.
    for what in ["drafts", "pointsAt"] { drop_of(t, what, id) }
    list(t).push(v);
    t["selectedId"] = json!(id);
    open(t, &s.folder);
    id
}
/// A copy of one under another name, with its regexes. `tree`: its own; else the same.
fn copy(settings: &mut Value, at: i64, id: i64, name: &str, tree: Option<&str>, now: f64) -> Option<i64> {
    settle(settings, at);
    let s = read(settings, at).get(id)?.clone();
    let mut v = self::tool(settings, at).and_then(|t| list(t).iter().find(|v| number(&v["id"]) == id).cloned())?;
    v["name"] = name.into();
    if let Some(t) = tree { v["treeUrl"] = t.into() }
    let with: Vec<_> = regexes(settings, &s).into_iter().filter(|r| r.window != 0).map(|r| (r.name, r.text)).collect();
    Some(put(settings, at, v, &with, now))
}
pub fn duplicate(settings: &mut Value, at: i64, id: i64, now: f64) -> Option<i64> { let name = format!("{} (copy)", read(settings, at).get(id)?.shown()); copy(settings, at, id, &name, None, now) }
/// The changed tree under a new name; the one it was made on goes back to its saved tree.
pub fn save_as(settings: &mut Value, at: i64, id: i64, name: &str, now: f64) -> Option<i64> {
    let l = read(settings, at);
    let new = copy(settings, at, id, name, Some(l.tree_of(l.get(id)?)), now);
    if let Some(t) = tool(settings, at) { drop_of(t, "drafts", id) }
    new
}

/// What a click on Undo puts back: those alone, so what was made since stays.
#[derive(Clone, Debug)]
pub struct Undo { out: Vec<(usize, Value)>, selected: Option<i64>, drafts: Map<String, Value>, points: Map<String, Value>, folders: Vec<String>, order: Option<Vec<String>>, /** The folder that went. */ folder: String }
impl Undo { pub fn count(&self) -> usize { self.out.len() } }
fn take_of(tool: &mut Value, what: &str, ids: &[i64]) -> Map<String, Value> { let mut out = Map::new(); if let Some(all) = tool.get_mut(what).and_then(Value::as_object_mut) { for id in ids { if let Some((k, v)) = all.remove_entry(&id.to_string()) { out.insert(k, v); } } } out }
/// Their regexes stay in the library.
pub fn remove(settings: &mut Value, at: i64, ids: &[i64]) -> Option<Undo> {
    let t = tool(settings, at)?;
    let out = woke_tree::take_out(list(t), |v| number(&v["id"]), ids);
    if out.is_empty() { return None }
    let selected = t["selectedId"].as_i64().filter(|s| ids.contains(s));
    if selected.is_some() { t["selectedId"] = Value::Null }
    Some(Undo { out, selected, drafts: take_of(t, "drafts", ids), points: take_of(t, "pointsAt", ids), folders: vec![], order: None, folder: String::new() })
}
/// A folder with all in it.
pub fn remove_folder(settings: &mut Value, at: i64, folder: &str) -> Undo {
    let l = read(settings, at);
    let ids: Vec<i64> = l.all.iter().filter(|s| paths::is_under(&paths::clean(&s.folder), folder)).map(|s| s.id).collect();
    let mut undo = remove(settings, at, &ids).unwrap_or(Undo { out: vec![], selected: None, drafts: Map::new(), points: Map::new(), folders: vec![], order: None, folder: String::new() });
    let Some(t) = tool(settings, at) else { return undo };
    let (gone, left): (Vec<_>, Vec<_>) = l.folders.kept.into_iter().partition(|f| paths::is_under(f, folder));
    if !gone.is_empty() { t["folders"] = json!(left) }
    if let Some(o) = &l.folders.order { t["folderOrder"] = json!(o.iter().filter(|f| !paths::is_under(f, folder)).collect::<Vec<_>>()) }
    (undo.folders, undo.order, undo.folder) = (gone, l.folders.order, folder.into());
    undo
}
pub fn undo(settings: &mut Value, at: i64, what: Undo) {
    let Some(t) = tool(settings, at) else { return };
    // One made since may have its number: it comes back under a new one, and what is its own with it.
    let mut now: HashMap<i64, i64> = HashMap::new();
    for (at, v) in what.out {
        let was = number(&v["id"]);
        woke_tree::put_back(list(t), |v| number(&v["id"]), vec![(at, v)], |v, free| { now.insert(was, free); v["id"] = free.into() });
        now.entry(was).or_insert(was);
    }
    for (key, all) in [("drafts", what.drafts), ("pointsAt", what.points)] { for (id, v) in all { if let Some(id) = id.parse().ok().and_then(|i: i64| now.get(&i)) { put_of(t, key, *id, v) } } }
    if let Some(s) = what.selected.and_then(|s| now.get(&s)) { t["selectedId"] = json!(s) }
    if !what.folders.is_empty() { t["folders"] = json!(paths::unique(strings(&t["folders"]).into_iter().chain(what.folders))) }
    if let Some(o) = what.order && !strings(&t["folderOrder"]).iter().any(|f| paths::is_under(f, &what.folder)) { t["folderOrder"] = json!(o) }
}
