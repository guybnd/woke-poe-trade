//! What other tools keep of a build, shown on its tabs: its loot filter rules, its
//! folder of trade searches, its regexes. Each is changed where it's kept.
use crate::change::{mine, mine_mut, regex_folder};
use serde_json::{Value, json};
use std::sync::Arc;
use woke_searches::saved::{Saved, UNCATEGORIZED};
use woke_settings::{Book, Game, is_module_on};
use woke_tree::paths;

pub const FILTER: &str = "woke-loot-filter";
pub const SEARCHES: &str = woke_searches::feature::KIND;
const REGEXES: &str = "woke-regex-library";
const JEWELS: &str = "woke-megalo";
const FORBIDDEN: &str = "woke-forbidden";

/// PoE 2's gems drop uncut and its sockets have no colours, so it has only the last three.
const RULES: [(&str, &str); 5] = [
    ("gems", "Show my gems while levelling"), ("links", "Linked items in my colours while levelling"), ("uniques", "My uniques"),
    ("bases", "My rare bases"), ("hideWeapons", "Hide other weapon types while levelling"),
];
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rules { /** Its key, its words, and whether it's on. */ pub all: Vec<(&'static str, &'static str, bool)>, /** Opens the filter's window. */ pub hotkey: Option<String> }
#[derive(Clone, Debug, PartialEq)]
pub struct Regex { pub id: i64, pub name: String, pub text: String }
impl Regex { pub fn shown(&self) -> &str { if self.name.is_empty() { "Regex" } else { &self.name } } }

#[derive(Clone, Default)]
pub struct Others {
    /// This game has the tool.
    pub filter_tab: bool,
    pub trades_tab: bool,
    /// None: it isn't set up yet.
    pub filter: Option<Rules>,
    pub searches: Option<Arc<Saved>>,
    /// The Regex library is on.
    pub regexes_on: bool,
    /// By the cleaned folder.
    regexes: Arc<Vec<(String, Regex)>>,
    /// What all this was read from.
    from: Arc<Vec<Value>>,
}

fn tools<'a>(settings: &'a Value, kind: &'a str) -> impl Iterator<Item = &'a Value> { settings["widgets"].as_array().into_iter().flatten().filter(move |w| w["wmType"] == kind) }
fn id_of(v: &Value) -> i64 { v["id"].as_i64().or(v["id"].as_f64().map(|n| n as i64)).unwrap_or(0) }
fn list(w: &Value, poe2: bool) -> &Value { if poe2 { &w["poe2"] } else { w } }

impl Others {
    /// None: nothing of it changed.
    pub fn read(&self, settings: &Value, game: Game) -> Option<Others> {
        let from: Vec<Value> = [FILTER, SEARCHES, REGEXES].iter().flat_map(|k| tools(settings, k)).cloned().chain([settings["woke"]["off"].clone(), (game == Game::Poe2).into()]).collect();
        if from == *self.from { return None }
        let (poe2, has) = (game == Game::Poe2, |k: &str| Book::of(game).tool(k).is_some());
        let first = |k: &'static str| tools(settings, k).next();
        let rules = first(FILTER).and_then(|w| Some((w, mine(w, poe2)["buildRules"].as_object()?)));
        let regexes = tools(settings, REGEXES).flat_map(|w| list(w, poe2)["entries"].as_array().into_iter().flatten()).map(|e| {
            let text = |k: &str| e[k].as_str().unwrap_or("").to_string();
            (paths::clean(&text("category")), Regex { id: id_of(e), name: text("name"), text: text("text") })
        });
        Some(Others {
            filter_tab: has(FILTER), trades_tab: has(SEARCHES),
            filter: rules.map(|(w, on)| Rules { all: RULES.iter().skip(if poe2 { 2 } else { 0 }).map(|(k, says)| (*k, *says, on.get(*k).is_some_and(|v| v == true))).collect(), hotkey: w["editorHotkey"].as_str().filter(|k| !k.is_empty()).map(Into::into) }),
            searches: first(SEARCHES).map(|w| Arc::new(Saved::read(w, poe2))),
            regexes_on: is_module_on(game, settings, "regex-library"), regexes: Arc::new(regexes.collect()), from: Arc::new(from),
        })
    }
    /// Those kept right in that build's folder.
    pub fn regexes(&self, rel: &str) -> Vec<Regex> { let f = regex_folder(rel); self.regexes.iter().filter(|r| r.0 == f).map(|r| r.1.clone()).collect() }
}

/// Folders a build can have as its own: in your order, then the rest by name, and last the searches with none.
pub fn folders(s: &Saved) -> Vec<String> {
    let own = s.folders.iter().map(|f| paths::clean(&f.name)).filter(|f| !f.is_empty());
    let mut out = paths::unique(own.clone().chain(paths::all(own.collect::<Vec<_>>().iter().map(String::as_str).chain(s.searches.iter().map(|x| x.folder.as_str())))));
    if !out.iter().any(|f| f == UNCATEGORIZED) && s.searches.iter().any(|x| paths::clean(&x.folder).is_empty()) { out.push(UNCATEGORIZED.into()) }
    out
}
/// The searches in a folder and in those under it: the pinned first, then the latest opened. With each the rest of its path.
pub fn searches_in(s: &Saved, folder: &str) -> Vec<(i64, String)> {
    let mut all: Vec<_> = s.searches.iter().filter_map(|x| {
        let f = paths::clean(&x.folder);
        if f.is_empty() && folder == UNCATEGORIZED { return Some((x, String::new())) }
        paths::is_under(&f, folder).then(|| (x, f[folder.len()..].trim_start_matches('/').to_string()))
    }).collect();
    all.sort_by_key(|(x, _)| (!x.pinned, std::cmp::Reverse(x.opened.unwrap_or(0))));
    all.into_iter().map(|(x, sub)| (x.id, sub)).collect()
}

/// The settings of the filter's tool. It only takes a rule once it has some.
pub fn set_rule(filter: &mut Value, poe2: bool, key: &str, on: bool) {
    if !mine(filter, poe2)["buildRules"].is_object() { return }
    mine_mut(filter, poe2)["buildRules"][key] = on.into();
}

fn libraries(settings: &mut Value) -> impl Iterator<Item = &mut Value> { settings["widgets"].as_array_mut().into_iter().flatten().filter(|w| w["wmType"] == REGEXES) }
/// Keeps one in a build's folder of the Regex library. What to say when it can't.
pub fn add_regex(settings: &mut Value, poe2: bool, rel: &str, name: &str, text: &str) -> Result<(), &'static str> {
    let (folder, text) = (regex_folder(rel), woke_base::text::trim(text));
    let same = |e: &Value| paths::clean(e["category"].as_str().unwrap_or("")) == folder && e["text"].as_str().is_some_and(|t| woke_base::text::trim(t) == text);
    if tools(settings, REGEXES).flat_map(|w| list(w, poe2)["entries"].as_array().into_iter().flatten()).any(same) { return Err("Already in the Regex library") }
    let seeded = tools(settings, REGEXES).any(|w| w["poe2Starters"] == true);
    let Some(w) = libraries(settings).next() else { return Err("Open the Regex library once, then add it here") };
    if poe2 && !w["poe2"]["entries"].is_array() {
        // Its own strings of PoE 2 are still in the shared list: the library's window moves them first.
        if seeded { return Err("Open the Regex library once, then add it here") }
        w["poe2"] = json!({ "entries": [] });
    }
    let l = if poe2 { &mut w["poe2"] } else { w };
    if !l["entries"].is_array() { l["entries"] = json!([]) }
    let all = l["entries"].as_array_mut().expect("just made");
    let id = all.iter().map(id_of).max().unwrap_or(0) + 1;
    let name = woke_base::text::trim(name);
    all.push(json!({ "id": id, "name": if name.is_empty() { "Regex" } else { name }, "text": text, "category": folder, "tags": [], "notes": "", "hotkey": null, "patch": "3.30" }));
    Ok(())
}
/// One that was taken out: which library it was in, and where.
#[derive(Clone, Debug)]
pub struct Gone { library: Value, at: usize, entry: Value }
pub fn remove_regex(settings: &mut Value, poe2: bool, rel: &str, id: i64) -> Option<Gone> {
    let folder = regex_folder(rel);
    libraries(settings).find_map(|w| {
        let library = w["wmId"].clone();
        let all = (if poe2 { w.get_mut("poe2")? } else { w }).get_mut("entries")?.as_array_mut()?;
        let at = all.iter().position(|e| id_of(e) == id && paths::clean(e["category"].as_str().unwrap_or("")) == folder)?;
        Some(Gone { library, at, entry: all.remove(at) })
    })
}
pub fn put_back(settings: &mut Value, poe2: bool, g: Gone) {
    let Some(all) = libraries(settings).find(|w| w["wmId"] == g.library).and_then(|w| (if poe2 { w.get_mut("poe2")? } else { w }).get_mut("entries")?.as_array_mut()) else { return };
    let mut e = g.entry;
    if all.iter().any(|x| id_of(x) == id_of(&e)) { e["id"] = (all.iter().map(id_of).max().unwrap_or(0) + 1).into() }
    all.insert(g.at.min(all.len()), e);
}

/// The Jewel searcher set to look for this build's. The window to open.
pub fn jewel_search(settings: &mut Value, rel: &str, forbidden: bool) -> &'static str {
    // Switched off: asking for it from a build turns it on.
    if let Some(off) = settings["woke"]["off"].as_array_mut() { off.retain(|o| o != "megalo") }
    let mut set = |kind: &str, new: Value, what: Value| {
        let Some(all) = settings["widgets"].as_array_mut() else { return };
        if !all.iter().any(|w| w["wmType"] == kind) {
            let id = all.iter().filter_map(|w| w["wmId"].as_i64()).max().unwrap_or(0) + 1;
            let mut w = json!({ "wmId": id, "wmType": kind, "wmWants": "hide", "wmZorder": null, "wmFlags": ["invisible-on-blur"], "anchor": { "pos": "tl", "x": 10, "y": 12 } });
            for (k, v) in new.as_object().into_iter().flatten() { w[k] = v.clone() }
            all.push(w);
        }
        let w = all.iter_mut().find(|w| w["wmType"] == kind).expect("just made");
        for (k, v) in what.as_object().into_iter().flatten() { w[k] = v.clone() }
    };
    if forbidden { set(FORBIDDEN, json!({ "wmTitle": "Forbidden pair finder", "pickClass": "Witch" }), json!({ "source": "pob", "pobPath": rel, "focus": null })) }
    // Its other fields are the window's own to fill in.
    set(JEWELS, json!({ "wmTitle": "Jewel searcher" }), if forbidden { json!({ "tab": "forbidden" }) } else { json!({ "tab": "megalo", "source": "pob", "pobPath": rel }) });
    JEWELS
}

#[cfg(test)]
mod tests {
    use super::*;
    const REL: &str = "3.30/RF Jugg.xml";
    fn settings() -> Value {
        json!({ "woke": { "off": ["megalo", "x"] }, "widgets": [
            { "wmId": 1, "wmType": FILTER, "editorHotkey": "Alt + F", "buildRules": { "gems": true }, "byGame": { "poe2": { "buildRules": { "bases": true } } } },
            { "wmId": 2, "wmType": REGEXES, "entries": [{ "id": 4, "name": "a", "text": "t1", "category": "PoB builds / 3.30/RF Jugg" }, { "id": 5, "name": "b", "text": "t2", "category": "Maps" }] },
        ] })
    }
    #[test]
    fn a_regex_goes_in_and_out() {
        let mut s = settings();
        assert_eq!(add_regex(&mut s, false, REL, " ", " t1 "), Err("Already in the Regex library"));
        assert_eq!(add_regex(&mut s, false, REL, " ", " t2 "), Ok(()));
        let read = |s: &Value, g| Others::default().read(s, g).unwrap();
        let ids = |s: &Value, g| read(s, g).regexes(REL).iter().map(|r| (r.id, r.shown().to_string(), r.text.clone())).collect::<Vec<_>>();
        assert_eq!(ids(&s, Game::Poe1), [(4, "a".into(), "t1".into()), (6, "Regex".into(), "t2".into())]);
        let gone = remove_regex(&mut s, false, REL, 4).unwrap();
        assert_eq!(ids(&s, Game::Poe1).len(), 1);
        put_back(&mut s, false, gone);
        assert_eq!(ids(&s, Game::Poe1)[0].0, 4);
        // PoE 2 has a list of its own.
        assert!(ids(&s, Game::Poe2).is_empty());
        assert_eq!(add_regex(&mut s, true, REL, "x", "t1"), Ok(()));
        assert_eq!((ids(&s, Game::Poe2).len(), ids(&s, Game::Poe1).len()), (1, 2));
        s["widgets"][1]["poe2"] = Value::Null;
        s["widgets"][1]["poe2Starters"] = true.into();
        assert!(add_regex(&mut s, true, REL, "x", "t1").is_err());
        assert!(s["widgets"][1]["poe2"].is_null());
    }
    #[test]
    fn each_game_has_its_own_rules() {
        let mut s = settings();
        let on = |s: &Value, g| Others::default().read(s, g).unwrap().filter.unwrap().all.iter().filter(|r| r.2).map(|r| r.0).collect::<Vec<_>>();
        assert_eq!((on(&s, Game::Poe1), on(&s, Game::Poe2)), (vec!["gems"], vec!["bases"]));
        set_rule(&mut s["widgets"][0], true, "uniques", true);
        set_rule(&mut s["widgets"][0], false, "gems", false);
        assert_eq!((on(&s, Game::Poe1), on(&s, Game::Poe2)), (vec![], vec!["uniques", "bases"]));
        let read = Others::default().read(&s, Game::Poe1).unwrap();
        assert!(read.read(&s, Game::Poe1).is_none() && read.read(&s, Game::Poe2).is_some());
    }
    #[test]
    fn the_jewel_searcher_looks_for_this_build() {
        let mut s = settings();
        assert_eq!(jewel_search(&mut s, REL, true), JEWELS);
        assert_eq!(s["woke"]["off"], json!(["x"]));
        assert_eq!((&s["widgets"][2]["pobPath"], &s["widgets"][3]["tab"], &s["widgets"][3]["pobPath"]), (&json!(REL), &json!("forbidden"), &Value::Null));
        jewel_search(&mut s, REL, false);
        assert_eq!((s["widgets"].as_array().unwrap().len(), &s["widgets"][3]["tab"], &s["widgets"][3]["source"]), (4, &json!("megalo"), &json!("pob")));
    }
    #[test]
    fn a_folder_of_searches() {
        let one = |id: i64, folder: &str, pinned: bool, opened: i64| json!({ "id": id, "name": "n", "url": "u", "category": folder, "pinned": pinned, "lastOpened": opened });
        let s = Saved::read(&json!({ "folders": [{ "name": "Z" }], "entries": [one(1, "Z", false, 5), one(2, "Z/In", false, 9), one(3, "Z", true, 1), one(4, "", false, 1), one(5, "Zed", false, 1)] }), false);
        assert_eq!(folders(&s), ["Z", "Z/In", "Zed", "Uncategorized"]);
        assert_eq!(searches_in(&s, "Z"), [(3, "".into()), (2, "In".into()), (1, "".into())]);
        assert_eq!(searches_in(&s, "Uncategorized"), [(4, "".into())]);
    }
}
