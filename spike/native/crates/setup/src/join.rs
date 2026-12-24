//! Two settings files that went their own way, as one: `ours` with what only
//! `theirs` has added. Nothing of ours is taken out or replaced.
//!
//! - Lists of the player's own (notes, searches, builds...) are joined entry by
//!   entry. Ids are handed out from 1 in each app, so the same id can be two
//!   different things: then theirs gets a new one.
//! - A single setting is theirs only where ours is still what a new player has,
//!   or has nothing in it. Anything else that differs stays ours, and is named.
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashSet};
use woke_settings::{Book, Game};

#[derive(Debug, Default, PartialEq)]
pub struct Joined {
    /// Entries added to lists, by the tool's name.
    pub added: BTreeMap<String, usize>,
    /// Single settings taken.
    pub settings: usize,
    /// What differs and stayed as it was here.
    pub kept: Vec<String>,
}

/// Each app's own, or only where it was last: never taken, never named.
const OWN: &[&str] = &[
    "wmId", "wmType", "wmWants", "wmZorder", "wmFlags", "wmTitle", "configVersion", "version", "setupDone", "logKeys", "fieldsGame", "alertState", "lastOpened", "openCount", "seenUntil",
    "seenLines", "session", "recent", "queries", "newsOpen", "welcome", "rateTime", "inflation", "dismissed", "aptImported", "aptImportedFinal", "keysCV", "keyMoved", "poeReFolders",
];
/// Where a window or its page was left: taken where we have none, never named.
const VIEW: &[&str] = &["tab", "view", "kind", "sort", "sortBy", "lastFolder", "closedFolders", "folderOrder", "buildOrder", "wokeSizes", "leagues", "hints", "betrayalAt", "poe2View", "lastBase", "lastLevel", "leftW"];
/// Their parts only make sense together.
const WHOLE: &[&str] = &["anchor", "cardAnchor", "hitPos", "area", "goal"];
/// Lists of words where more is simply more.
const WORDS: &[&str] = &["seenNews", "valdoSeen", "closedTips", "carried", "staleHidden", "followOff", "pinned", "folders", "folderOrder", "buildOrder", "unlinkedSets"];
/// Words under the player's own names: a league's bought items, say.
const WORDS_IN: &[&str] = &["bought", "poe2Ignored"];
/// Says which entry of a list beside it: the list's name.
const POINTS: &[(&str, &str)] = &[("activeProfile", "profiles"), ("selectedId", "strategies")];
/// loot-filter's own files here have these (import.rs, `filter_of`).
const FILTER: &str = "woke-loot-filter";
/// search/widget.ts, PIN_MAX.
const PINS: usize = 5;

fn is_key(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    (n.contains("hotkey") && !["hotkeyHold", "enableHotkeys"].contains(&name)) || (name.ends_with("Key") && name != "key")
}
/// A key as it is compared: "Ctrl + D" and "D + ctrl" are one.
fn pressed(key: &str) -> String {
    let mut all: Vec<String> = key.split('+').map(|p| p.trim().to_ascii_lowercase()).collect();
    all.sort();
    all.join("+")
}
fn keys_in(v: &Value, out: &mut HashSet<String>) {
    match v {
        Value::Object(o) => {
            for (k, v) in o {
                match v.as_str() {
                    Some(s) if is_key(k) && !s.is_empty() => { out.insert(pressed(s)); }
                    _ => keys_in(v, out),
                }
            }
        }
        Value::Array(l) => l.iter().for_each(|v| keys_in(v, out)),
        _ => {}
    }
}
fn empty(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::String(s) => s.is_empty(),
        Value::Array(l) => l.is_empty(),
        Value::Object(o) => o.is_empty(),
        _ => false,
    }
}
fn bare(w: &Value) -> bool {
    w["wmFlags"].as_array().is_some_and(|f| f.iter().any(|f| f == "uninitialized"))
}
/// A new player's settings, with the dock's (dock.ts, DEFAULT_DOCK), which the page adds later.
fn new_player() -> Value {
    let mut v = Book::of(Game::Poe1).default.clone();
    v["woke"]["dock"] = json!({ "x": 50, "y": 92, "centred": true, "vertical": false, "peeks": true, "noPeek": [], "hidden": [] });
    v
}

struct Run {
    /// Ours is exactly what once came over: every setting that differs is newer.
    untouched: bool,
    used: HashSet<String>,
    tool: String,
    out: Joined,
}

/// `untouched`: ours was never saved here since it came over.
pub fn join(ours: &Value, theirs: &Value, untouched: bool) -> (Value, Joined) {
    let new = new_player();
    let mut now = ours.clone();
    let mut run = Run { untouched, used: HashSet::new(), tool: "Settings".into(), out: Joined::default() };
    keys_in(ours, &mut run.used);
    let mut theirs = theirs.clone();
    let their_windows = theirs.as_object_mut().and_then(|o| o.remove("widgets")).unwrap_or_default();
    run.object(&mut now, &theirs, &new, "");
    run.windows(&mut now, their_windows, &new);
    (now, run.out)
}

impl Run {
    fn add(&mut self, n: usize) {
        if n > 0 {
            *self.out.added.entry(self.tool.clone()).or_default() += n;
        }
    }
    fn keep(&mut self, at: &str) {
        let name = format!("{}: {at}", self.tool);
        if !self.out.kept.contains(&name) {
            self.out.kept.push(name);
        }
    }

    /// Keys in something new that are taken here already are left out of it.
    fn free(&mut self, v: &mut Value) {
        match v {
            Value::Object(o) => {
                for (k, v) in o.iter_mut() {
                    match v.as_str().map(pressed) {
                        Some(key) if is_key(k) && !key.is_empty() => {
                            if !self.used.insert(key) {
                                *v = Value::Null;
                                self.keep(k);
                            }
                        }
                        _ => self.free(v),
                    }
                }
            }
            Value::Array(l) => l.iter_mut().for_each(|v| self.free(v)),
            _ => {}
        }
    }

    fn object(&mut self, mine: &mut Value, theirs: &Value, new: &Value, at: &str) {
        let Some(theirs) = theirs.as_object() else { return };
        let mut moved: BTreeMap<&str, Vec<(Value, Value)>> = BTreeMap::new();
        // Lists first: what points at an entry follows it.
        let (lists, rest): (Vec<_>, Vec<_>) = theirs.iter().partition(|(_, v)| v.is_array());
        for (key, their) in lists.into_iter().chain(rest) {
            if OWN.contains(&key.as_str()) {
                continue;
            }
            let path = if at.is_empty() { key.clone() } else { format!("{at}.{key}") };
            let mut their = their.clone();
            if let Some(list) = POINTS.iter().find(|p| p.0 == key).and_then(|p| moved.get(p.1))
                && let Some((_, to)) = list.iter().find(|(from, _)| *from == their)
            {
                their = to.clone();
            }
            let o = mine.as_object_mut().expect("checked before");
            let have = o.get(key).cloned().unwrap_or_default();
            if have == their {
                continue;
            }
            let fresh = new.get(key);
            if have.is_object() && their.is_object() && !WHOLE.contains(&key.as_str()) {
                if WORDS_IN.contains(&key.as_str()) {
                    self.words_in(&mut o[key], &their);
                } else {
                    self.object(&mut o[key], &their, fresh.unwrap_or(&Value::Null), &path);
                }
                continue;
            }
            if let (Some(_), Some(list)) = (have.as_array(), their.as_array())
                && let Some(ids) = self.list(key, o[key].as_array_mut().expect("a list"), list, fresh.unwrap_or(&Value::Null), &path)
            {
                moved.insert(POINTS.iter().find(|p| p.1 == key).map_or("", |p| p.1), ids);
                continue;
            }
            self.single(o, key, their, fresh, &path);
        }
    }

    fn single(&mut self, o: &mut Map<String, Value>, key: &str, mut their: Value, fresh: Option<&Value>, path: &str) {
        let (there, have) = (o.contains_key(key), o.get(key).cloned().unwrap_or_default());
        // A cleared key was cleared; anything else that is empty has nothing to lose.
        let ours_is_new = match fresh {
            Some(f) if there => have == *f,
            _ => empty(&have) && (!there || !is_key(key)),
        };
        if !self.untouched && !ours_is_new {
            if !VIEW.contains(&key) && !(empty(&their) && !is_key(key)) {
                self.keep(path);
            }
            return;
        }
        if is_key(key) && let Some(k) = their.as_str().filter(|k| !k.is_empty()).map(pressed) {
            if !self.untouched && self.used.contains(&k) {
                return self.keep(path);
            }
            self.used.insert(k);
        } else if !self.untouched {
            self.free(&mut their);
        }
        let n = match &their {
            // A list we had nothing of.
            Value::Array(l) if l.iter().all(Value::is_object) => l.len(),
            _ => 0,
        };
        o.insert(key.into(), their);
        if n > 0 { self.add(n) } else if !VIEW.contains(&key) { self.out.settings += 1 }
    }

    fn words_in(&mut self, mine: &mut Value, theirs: &Value) {
        let mine = mine.as_object_mut().expect("checked before");
        for (k, v) in theirs.as_object().into_iter().flatten() {
            let list = mine.entry(k).or_insert_with(|| json!([]));
            if let (Some(l), Some(v)) = (list.as_array_mut(), v.as_array()) {
                let n = words(l, v);
                self.add(n);
            }
        }
    }

    /// None: not a list of entries, so one setting. Else what became of their ids.
    fn list(&mut self, key: &str, mine: &mut Vec<Value>, theirs: &[Value], new: &Value, path: &str) -> Option<Vec<(Value, Value)>> {
        if WORDS.contains(&key) && mine.iter().chain(theirs).all(Value::is_string) {
            let n = words(mine, theirs);
            if !VIEW.contains(&key) { self.add(n) }
            return Some(vec![]);
        }
        if !mine.iter().chain(theirs).all(Value::is_object) {
            return None;
        }
        // As a new player has it, and not here: taken out here.
        let gone = |e: &Value| new.as_array().is_some_and(|l| l.contains(e));
        let mut ids = vec![];
        if theirs.iter().chain(mine.iter()).all(|e| !e["id"].is_null()) {
            let number = |e: &Value| e["id"].as_i64().unwrap_or(0);
            let mut next = mine.iter().chain(theirs).map(number).max().unwrap_or(0) + 1;
            for e in theirs {
                let id = e["id"].clone();
                let same = mine.iter().position(|m| m["id"] == id && (id.is_string() || same_entry(m, e))).or_else(|| mine.iter().position(|m| copy_of(m, e)));
                if let Some(i) = same {
                    ids.push((id, mine[i]["id"].clone()));
                    self.object(&mut mine[i], &without_id(e), &Value::Null, &format!("{path}, {}", label(e)));
                    continue;
                }
                if gone(e) {
                    continue;
                }
                let mut e = e.clone();
                if mine.iter().any(|m| m["id"] == id) {
                    e["id"] = next.into();
                    next += 1;
                }
                ids.push((id, e["id"].clone()));
                if !self.untouched { self.free(&mut e) }
                mine.push(e);
                self.add(1);
            }
            return Some(ids);
        }
        let by: &[&str] = match key {
            "commands" => &["text"],
            "selectedStats" => &["matcher"],
            _ if theirs.iter().all(|e| e["name"].is_string()) => &["type", "name", "variant"],
            _ => return None,
        };
        let which = |e: &Value| by.iter().map(|k| e[*k].clone()).collect::<Vec<_>>();
        for e in theirs {
            if let Some(i) = mine.iter().position(|m| which(m) == which(e)) {
                let was = new.as_array().and_then(|l| l.iter().find(|n| which(n) == which(e))).cloned().unwrap_or_default();
                self.object(&mut mine[i], e, &was, &format!("{path}, {}", label(e)));
            } else if key == "pins" && mine.len() >= PINS {
                self.keep(path);
            } else if !gone(e) {
                let mut e = e.clone();
                if !self.untouched { self.free(&mut e) }
                mine.push(e);
                self.add(1);
            }
        }
        Some(vec![])
    }

    fn windows(&mut self, now: &mut Value, theirs: Value, new: &Value) {
        let (Value::Array(theirs), Some(mine)) = (theirs, now["widgets"].as_array_mut()) else { return };
        let count = |l: &[Value], kind: &Value| l.iter().filter(|w| w["wmType"] == *kind).count();
        let fresh = new["widgets"].as_array().expect("a new player's windows");
        let mut next = mine.iter().chain(&theirs).filter_map(|w| w["wmId"].as_i64()).max().unwrap_or(0) + 1;
        // Theirs, and what it is here: the row of tools names windows by number.
        let mut ids: Vec<(i64, i64)> = vec![];
        for w in &theirs {
            let kind = &w["wmType"];
            let Some(from) = w["wmId"].as_i64() else { continue };
            let one = count(mine, kind) == 1 && count(&theirs, kind) == 1;
            let at = mine.iter().position(|m| m["wmType"] == *kind && (one || m["wmId"] == from));
            self.tool = Book::of(Game::Poe1).tool(kind.as_str().unwrap_or("")).or_else(|| Book::of(Game::Poe2).tool(kind.as_str().unwrap_or(""))).map_or_else(|| kind.as_str().unwrap_or("").trim_start_matches("woke-").replace('-', " "), |t| t.name.clone());
            if let Some(i) = at {
                ids.push((from, mine[i]["wmId"].as_i64().unwrap_or(from)));
            }
            match at {
                _ if bare(w) => {}
                Some(i) if !bare(&mine[i]) => {
                    let mut w = w.clone();
                    if kind == "menu" {
                        for k in ["pinned", "labels"] { w.as_object_mut().expect("a window").remove(k); }
                    }
                    if kind == FILTER {
                        // The filter itself has files of its own here.
                        w.as_object_mut().expect("a window").retain(|k, _| !crate::import::is_filter_field(k));
                    }
                    if w["byGame"].is_object() || mine[i]["byGame"].is_object() {
                        same_game(&mut w, &mine[i]);
                    }
                    let was = fresh.iter().find(|f| f["wmType"] == *kind).unwrap_or(&Value::Null);
                    self.object(&mut mine[i], &w, was, "");
                }
                _ => {
                    // Not here, or never opened: theirs whole.
                    let mut w = w.clone();
                    let there = at.map(|i| mine[i].clone());
                    if let Some(m) = &there {
                        for k in ["wmId", "wmWants", "wmZorder"] { w[k] = m[k].clone(); }
                    } else if mine.iter().any(|m| m["wmId"] == from) {
                        w["wmId"] = next.into();
                        next += 1;
                    }
                    if there.is_none() {
                        ids.push((from, w["wmId"].as_i64().unwrap_or(from)));
                        if w["wmZorder"] == "exclusive" { w["wmWants"] = "hide".into() }
                    }
                    if !self.untouched { self.free(&mut w) }
                    match at { Some(i) => mine[i] = w, None => mine.push(w) }
                    self.add(1);
                }
            }
        }
        self.tool = "Row of tools".into();
        let to = |id: Option<i64>| id.and_then(|id| ids.iter().find(|i| i.0 == id)).map(|i| i.1);
        let find = |l: &[Value]| l.iter().position(|w| w["wmType"] == "menu");
        let (Some(their), Some(i)) = (find(&theirs), find(mine)) else { return };
        let their = &theirs[their];
        let pins: Vec<Value> = their["pinned"].as_array().into_iter().flatten().filter_map(|p| to(p.as_i64())).map(Value::from).collect();
        if !pins.is_empty() {
            if !mine[i]["pinned"].is_array() { mine[i]["pinned"] = json!([]) }
            let n = words(mine[i]["pinned"].as_array_mut().expect("just made"), &pins);
            self.add(n);
        }
        for (id, name) in their["labels"].as_object().into_iter().flatten() {
            let Some(id) = to(id.parse().ok()) else { continue };
            if !mine[i]["labels"].is_object() { mine[i]["labels"] = json!({}) }
            let labels = mine[i]["labels"].as_object_mut().expect("just made");
            match labels.get(&id.to_string()) {
                None => { labels.insert(id.to_string(), name.clone()); self.out.settings += 1 }
                Some(l) if l != name => self.keep("a tool's name"),
                Some(_) => {}
            }
        }
    }
}

fn words(mine: &mut Vec<Value>, theirs: &[Value]) -> usize {
    let before = mine.len();
    for w in theirs {
        if !mine.contains(w) { mine.push(w.clone()) }
    }
    mine.len() - before
}
fn without_id(e: &Value) -> Value {
    let mut e = e.clone();
    e.as_object_mut().expect("an entry").remove("id");
    e
}
const SAID: &[&str] = &["name", "title", "text", "url", "zone"];
/// The same id: is it the same thing, maybe changed in one of the two?
fn same_entry(a: &Value, b: &Value) -> bool {
    let both = |k: &&&str| !empty(&a[**k]) && !empty(&b[**k]);
    let mut any = SAID.iter().filter(both).peekable();
    any.peek().is_none() || any.any(|k| a[*k] == b[*k])
}
/// Another id, and the same in all that it says.
fn copy_of(a: &Value, b: &Value) -> bool {
    SAID.iter().any(|k| !empty(&a[*k])) && SAID.iter().all(|k| a[*k] == b[*k]) && a.get("ratings") == b.get("ratings")
}
fn label(e: &Value) -> String {
    let text = SAID.iter().chain(&["matcher"]).find_map(|k| e[*k].as_str().filter(|s| !s.is_empty())).unwrap_or("one without a name");
    text.chars().take(40).collect()
}

/// One game's fields are at the top and the other's under `byGame`
/// (shared/swap-game-fields.ts): `w` with the same game on top as `like`.
fn same_game(w: &mut Value, like: &Value) {
    let top = |v: &Value| v["fieldsGame"].as_str().unwrap_or("poe1").to_string();
    let (was, game) = (top(w), top(like));
    if was == game { return }
    // pob-builds/game-fields.ts, POB_GAME_FIELDS: the only other tool that has them.
    const FIELDS: &[&str] = &["buildsDir", "pobExe", "pinned", "activeBuild", "followChars", "followOff", "loadouts", "unlinkedSets", "tradeFolders", "buildOrder", "sortBy", "folders", "folderOrder", "closedFolders", "myNotes"];
    let back = w["byGame"][&game].as_object().cloned().unwrap_or_default();
    let o = w.as_object_mut().expect("a window");
    let kept: Map<String, Value> = FIELDS.iter().filter_map(|k| Some((k.to_string(), o.shift_remove(*k)?))).collect();
    o.extend(back);
    o.insert("byGame".into(), json!({ was: kept }));
    o.insert("fieldsGame".into(), game.into());
}
