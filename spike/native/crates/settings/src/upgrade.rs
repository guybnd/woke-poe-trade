//! Settings of any older version of the app, brought up to date: every step of
//! today's `upgradeConfig` (renderer/src/web/Config.ts), in its order, without a page.
//! goldens/upgrade compares the two, on the files of every release.
//!
//! - Doing it twice changes nothing, so a page that does it once more after this
//!   finds nothing left to do.
//! - What no step knows stays as it is.
//! - An error is a file no step can be sure of. The caller keeps the file and says so.
use crate::{Book, Game, module_on, truthy};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::sync::OnceLock;
use woke_base::text::trim;

/// What every release of this app wrote. Below it is another app's file.
pub const CONFIG_VERSION: i64 = 18;
/// The own one-time steps, counted apart (modules.ts, WOKE_CONFIG_VERSION).
pub const WOKE_VERSION: i64 = 5;

/// A file's settings, as this version has them.
#[derive(Debug, PartialEq)]
pub enum Found {
    /// `moved`: something in them was from an older version.
    Now { value: Value, moved: bool },
    /// From a version newer than this one: as well as this one can read them. The file isn't ours to write.
    Newer(Value),
    /// Too old, or a part that every version has is missing or something else.
    Unusable(String),
}

/// `now`: the time, for what counts from here on.
pub fn read(game: Game, value: Value, now: i64) -> Found {
    let newer = number(value.get("configVersion")) > CONFIG_VERSION as f64;
    let before = value.clone();
    let mut config = value;
    match steps(game, &mut config, now) {
        Err(e) => Found::Unusable(e),
        Ok(()) if newer => Found::Newer(config),
        Ok(()) => {
            let moved = before != config && !only_order(&before, &config);
            Found::Now { value: config, moved }
        }
    }
}

type Done = Result<(), String>;

/// What a window new to the settings starts with, as today's app makes it (goldens/upgrade).
#[derive(Deserialize)]
struct Start {
    /// The windows there is always one of.
    singles: Vec<Value>,
    search: Value,
    filter: Value,
    essence: Value,
    runeshape: Value,
    library: Value,
}
fn start(game: Game) -> &'static Start {
    static ALL: [OnceLock<Start>; 2] = [OnceLock::new(), OnceLock::new()];
    let (i, text) = match game { Game::Poe1 => (0, include_str!("../data/start-poe1.json")), Game::Poe2 => (1, include_str!("../data/start-poe2.json")) };
    ALL[i].get_or_init(|| {
        let mut all: Start = serde_json::from_str(text).expect("the windows of a new player");
        for (k, v) in [("hotkey", json!(WATCH_KEY)), ("carryHotkey", json!(CARRY_KEY)), (KEYS_JX, json!(true))] { all.runeshape[k] = v }
        all
    })
}

/// Off for whoever has the tool it goes with off: the window, its module, that tool.
const FOLLOWS: &[(&str, &str, &str)] = &[("woke-stacked-decks", "stacked-decks", "farming"), ("woke-scrying", "scrying", "boss-runs"), ("woke-watchers-eye", "watchers-eye", "megalo")];
const REMOVED: &[&str] = &["timer", "image-strip", "delve-grid"];
/// Tools that are gone: their windows stay in the file, their keys don't.
const RETIRED: &[&str] = &["woke-map-scan", "woke-drop-counter", "woke-farming", "woke-league-invest", "woke-wealthy-exile", "woke-forbidden", "woke-session-story", "woke-death-recap"];
const SESSIONS: &str = "session-analytics";
/// Part of Sessions now: the window, its module.
const FOLDED: &[(&str, &str)] = &[("woke-session-story", "session-story"), ("woke-death-recap", "death-recap")];
const SCANS: &[&str] = &["woke-essence-scan", "woke-runeshape-scan"];
/// Awakened PoE Trade's own searches: they come along only with a name or a key.
const APT_SEARCHES: &[&str] = &["\"Pack Size: +3\"", "Reflect", "\"Cannot Leech Life\"", "\"Cannot Leech Mana\"", "Currency", "\"Divination Card\"", "Fossil", "\"Map Tier\"", "\"Map Device\" \"Rarity: Normal\"", "Tane Laboratory"];
/// Map mods the game has reworded.
const REWORDED: &[(&str, &[&str])] = &[
    ("Monsters reflect #% of Physical Damage", &["Rare Monsters have Physical Thorns reflecting # Physical Damage", "#% of Melee Physical Damage taken reflected to Attacker"]),
    ("Monsters reflect #% of Elemental Damage", &["Rare Monsters have Elemental Thorns reflecting # Elemental Damage"]),
];
const SOLVER: &str = "woke-runeshape-scan";
/// Expedition Solver's own keys: Watch, and a rune to the next Remnant.
pub const WATCH_KEY: &str = "Alt + J";
pub const CARRY_KEY: &str = "Alt + X";
/// As today's app has it. Its Watch has none.
pub(crate) const OLD_CARRY_KEY: &str = "Alt + U";
/// On a window that had its chance at those two: a key changed or cleared since stays so.
pub const KEYS_JX: &str = "keysJX";
const CRAFT_KEY: &str = "Alt + C";
const OLD_CRAFT_KEY: &str = "Alt + V";
/// Windows in front of each other count up from the base; past the cap they'd cover the tooltips.
const ORDER_CAP: f64 = 800.;
const ORDER_BASE: i64 = 100;

// ---- as JavaScript sees it ----

/// `Number(v)`. NaN compares false with everything, like there.
fn number(v: Option<&Value>) -> f64 {
    match v {
        None | Some(Value::Object(_)) => f64::NAN,
        Some(Value::Null) => 0.,
        Some(Value::Bool(b)) => f64::from(*b),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => { let s = trim(s); if s.is_empty() { 0. } else { s.parse().unwrap_or(f64::NAN) } }
        Some(Value::Array(l)) => match l.as_slice() { [] => 0., [one] if !one.is_boolean() => number(Some(one)), _ => f64::NAN },
    }
}
/// The same number, word or nothing. Two lists or objects never are.
fn same(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (Some(Value::Number(a)), Some(Value::Number(b))) => a.as_f64() == b.as_f64(),
        (Some(Value::Array(_) | Value::Object(_)), _) => false,
        (a, b) => a == b,
    }
}
fn missing(v: &Value, key: &str) -> bool { v[key].is_null() }
/// A setting nobody has set. One that is there as null was cleared by hand.
fn unset(o: &Map<String, Value>, key: &str) -> bool { !o.contains_key(key) }
/// A number as a key of an object, and as text.
fn said(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.as_f64().filter(|f| f.fract() == 0. && f.abs() < 9e15).map_or_else(|| n.to_string(), |f| (f as i64).to_string()),
        v => v.to_string(),
    }
}

// ---- the windows ----

fn list<'a>(v: &'a mut Value, what: &str) -> Result<&'a mut Vec<Value>, String> { v.as_array_mut().ok_or_else(|| format!("{what} isn't a list")) }
fn windows(config: &Value) -> &[Value] { config["widgets"].as_array().map_or(&[], |w| w) }
fn windows_mut(config: &mut Value) -> &mut Vec<Value> { config["widgets"].as_array_mut().expect("looked at first") }
fn is(w: &Value, kind: &str) -> bool { w["wmType"] == kind }
fn has(config: &Value, kind: &str) -> bool { windows(config).iter().any(|w| is(w, kind)) }
fn first<'a>(config: &'a mut Value, kind: &str) -> Option<&'a mut Value> { windows_mut(config).iter_mut().find(|w| is(w, kind)) }
/// One past the highest in use. Only numbers count, so a damaged one never makes a window without.
fn next_id(config: &Value) -> i64 { highest(windows(config).iter().map(|w| &w["wmId"])) + 1 }
fn highest<'a>(ids: impl Iterator<Item = &'a Value>) -> i64 { ids.map(|v| number(Some(v))).filter(|n| *n < 9e15).fold(0., f64::max) as i64 }
/// Puts a new window at the end, under the next free number.
fn add(config: &mut Value, mut window: Value) {
    window["wmId"] = next_id(config).into();
    windows_mut(config).push(window);
}

// ---- the tools' switches ----

fn woke(config: &mut Value) -> &mut Value {
    let woke = &mut config["woke"];
    if woke.is_null() { *woke = json!({ "setupDone": false, "version": WOKE_VERSION, "off": [] }) }
    woke
}
fn is_off(config: &Value, id: &str) -> bool { config["woke"]["off"].as_array().is_some_and(|off| off.iter().any(|o| o == id)) }
fn off(config: &mut Value) -> &mut Vec<Value> { woke(config)["off"].as_array_mut().expect("looked at first") }

// ---- keys ----

/// The keys of a hotkey in one order: "Shift + Alt + F" is "Alt + Shift + F".
fn sorted(key: &str) -> String {
    let mut keys: Vec<&str> = key.split(" + ").collect();
    keys.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    keys.join("+")
}
/// "Ctrl + Shift + A", and not "F5".
fn is_combined(text: &str) -> bool {
    let mut keys: Vec<&str> = text.split(" + ").collect();
    let last = keys.pop().unwrap_or("");
    let held = |k: &&str| { let mut c = k.chars(); c.next().is_some_and(|c| c.is_ascii_uppercase()) && k.len() > 1 && c.all(|c| c.is_ascii_lowercase()) };
    !keys.is_empty() && keys.iter().all(held) && !last.is_empty() && last.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
/// Every such key anywhere in the settings, as often as it's there.
fn combined(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(s) if is_combined(s) => out.push(s.clone()),
        Value::Array(l) => l.iter().for_each(|v| combined(v, out)),
        Value::Object(o) => for (k, v) in o {
            if is_combined(k) { out.push(k.clone()) }
            combined(v, out);
        },
        _ => {}
    }
}
/// The keys in use, but for those of some windows, with the price check's.
fn taken(config: &Value, but: impl Fn(&Value) -> bool) -> Vec<String> {
    let mut out = vec![];
    for (k, v) in config.as_object().into_iter().flatten() {
        if is_combined(k) { out.push(k.clone()) }
        if k != "widgets" { combined(v, &mut out) }
    }
    windows(config).iter().filter(|w| !but(w)).for_each(|w| combined(w, &mut out));
    if let Some(p) = windows(config).iter().find(|w| is(w, "price-check")) { out.push(format!("{} + {}", said(&p["hotkeyHold"]), said(&p["hotkey"]))) }
    out
}
/// A new window's keys that something else has are left out.
fn free(window: &mut Value, keys: &[&str], taken: &[String]) {
    let used: HashSet<String> = taken.iter().map(|k| sorted(k)).collect();
    for k in keys {
        if window[*k].as_str().is_some_and(|key| used.contains(&sorted(key))) { window[*k] = Value::Null }
    }
}

// ---- the steps ----

fn steps(game: Game, config: &mut Value, now: i64) -> Done {
    if !config.is_object() { return Err("it isn't settings".into()) }
    if number(config.get("configVersion")) < CONFIG_VERSION as f64 { return Err(format!("version {} is too old", said(&config["configVersion"]))) }
    let all = list(&mut config["widgets"], "widgets")?;
    if all.iter().any(Value::is_null) { return Err("a window is empty".into()) }
    if !config["woke"].is_null() && !config["woke"]["off"].is_array() { return Err("the tools' switches are damaged".into()) }

    removed_windows(config)?;
    // Every version has these two. Today's app starts over with defaults when one is missing; put
    // back, everything else can stay.
    for kind in ["price-check", "item-check"] {
        if !has(config, kind) { add(config, windows(&Book::of(game).default).iter().find(|w| is(w, kind)).expect("a new player has it").clone()) }
    }
    for (k, v) in [("language", json!("en")), ("realm", json!("pc-ggg")), ("useIntlSite", json!(false))] { config[k] = v }
    if unset(config.as_object().expect("checked"), "logKeys") { config["logKeys"] = false.into() }
    {
        let p = first(config, "price-check").expect("put there above").as_object_mut().expect("it has a type");
        if unset(p, "merchantOnly") { p.insert("merchantOnly".into(), true.into()); }
        if unset(p, "defaultCurrency") { p.insert("defaultCurrency".into(), Value::Null); }
    }
    keys_of_the_gone(config);
    {
        let i = first(config, "item-check").expect("put there above");
        if missing(i, "bookmarksKey") { i["bookmarksKey"] = Value::Null }
        if missing(i, "bookmarks") { i["bookmarks"] = json!([]) }
    }
    fold_into_sessions(game, config)?;
    new_windows(game, config, now);
    for w in windows_mut(config).iter_mut().filter(|w| is(w, "woke-megalo")) {
        // Damaged into text, there is no flag to take out: no reason to give up the whole file.
        if w["wmFlags"].is_string() { continue }
        list(&mut w["wmFlags"], "a window's flags")?.retain(|f| f != "menu::skip");
    }
    for w in windows_mut(config).iter_mut().filter(|w| is(w, crate::NET_WORTH)) { remove(w, "runHotkey") }
    if !has(config, "woke-search") {
        let mut w = start(game).search.clone();
        // This one by its letters only, as it always was.
        if taken(config, |_| false).iter().any(|k| w["hotkey"] == **k) { w["hotkey"] = Value::Null }
        add(config, w);
    }
    once_only(game, config);
    solver_keys(config);
    craft_key(config)?;
    reworded(config)?;
    searches_to_library(game, config)?;
    quantity(config)?;
    for w in windows_mut(config).iter_mut().filter(|w| is(w, "woke-scarab-flip")) {
        if w["family"] == "sell-for" { remove(w, "family") }
        remove(w, "sellSort");
    }
    // The Forbidden pair finder is a tab of the Jewel searcher now: whoever had only the finder on keeps it.
    let version = if missing(&config["woke"], "version") { 0. } else { number(config["woke"].get("version")) };
    if version < 5. && is_off(config, "megalo") && !is_off(config, "forbidden") { off(config).retain(|id| id != "megalo") }
    order_under_the_cap(config);
    // Every step above can be done again. One that can't goes by this number, once.
    let version = version.max(WOKE_VERSION as f64);
    if config["woke"]["version"].as_f64() != Some(version) { woke(config)["version"] = if version.fract() == 0. { (version as i64).into() } else { version.into() } }
    Ok(())
}

fn remove(w: &mut Value, key: &str) { if let Some(o) = w.as_object_mut() { o.shift_remove(key); } }
/// What the row of tools keeps under a window's number.
fn forget_names(menu: &mut Value, ids: &[Option<Value>]) {
    if let Some(labels) = menu.get_mut("labels").and_then(Value::as_object_mut) {
        for id in ids.iter().flatten() { labels.shift_remove(&said(id)); }
    }
}
fn pinned(menu: &mut Value) -> Result<Option<&mut Vec<Value>>, String> {
    if !truthy(&menu["pinned"]) { return Ok(None) }
    list(&mut menu["pinned"], "the pinned tools").map(Some)
}

/// Stopwatch, Image strip and Delve grid. The last one's entry stays, without its key: 1.330.47
/// and older register no hotkeys at all when it's missing.
fn removed_windows(config: &mut Value) -> Done {
    match first(config, "delve-grid") {
        Some(w) => w["toggleKey"] = Value::Null,
        None => add(config, json!({ "wmId": 0, "wmType": "delve-grid", "wmTitle": "", "wmWants": "hide", "wmZorder": null, "wmFlags": ["hide-on-focus", "menu::skip"], "toggleKey": null })),
    }
    let all = windows_mut(config);
    let delve = all.iter().position(|w| is(w, "delve-grid"));
    let gone: Vec<Option<Value>> = all.iter().filter(|w| REMOVED.iter().any(|t| is(w, t))).map(|w| w.get("wmId").cloned()).collect();
    let is_gone = |id: Option<&Value>| gone.iter().any(|g| same(g.as_ref(), id));
    let mut i = 0;
    // By what they are: today's app goes by the number, and takes another window with the same one along.
    all.retain(|w| { i += 1; Some(i - 1) == delve || !REMOVED.iter().any(|t| is(w, t)) });
    if let Some(menu) = first(config, "menu") {
        if let Some(pins) = pinned(menu)? { pins.retain(|id| !is_gone(Some(id))) }
        forget_names(menu, &gone);
    }
    Ok(())
}

/// They'd still count as taken.
fn keys_of_the_gone(config: &mut Value) {
    for w in windows_mut(config) {
        let Some(kind) = w["wmType"].as_str().map(str::to_string) else { continue };
        let Some(o) = w.as_object_mut() else { continue };
        if RETIRED.contains(&kind.as_str()) { o.retain(|k, _| { let k = k.to_lowercase(); !k.contains("hotkey") && !k.ends_with("key") }) }
        let gone: &[&str] = match kind.as_str() { "woke-map-mods" => &["scanHotkey", "scanRollHotkey", "scanAlertOnPass"], "woke-scarab-flip" => &["stashHotkey", "stashTotals"], _ => &[] };
        for k in gone { o.shift_remove(*k); }
    }
}

/// Session story and Death recap are parts of Sessions, which is on when any of the three was in use.
fn fold_into_sessions(game: Game, config: &mut Value) -> Done {
    const WINDOW: &str = "woke-session-analytics";
    for w in windows_mut(config).iter_mut().filter(|w| is(w, WINDOW) && w["wmTitle"] == "Session analytics") { w["wmTitle"] = "Sessions".into() }
    let with_switches = !config["woke"].is_null();
    let folded = |w: &Value| FOLDED.iter().any(|f| is(w, f.0));
    if windows(config).iter().any(folded) {
        let used = |kind: &str, id: &str| has(config, kind) && !is_off(config, id);
        let on = used(WINDOW, SESSIONS) || FOLDED.iter().any(|f| used(f.0, f.1));
        if with_switches {
            let off = off(config);
            off.retain(|id| id != SESSIONS);
            if !on { off.push(SESSIONS.into()) }
        }
        // Numbered while the old ones still have theirs.
        if !has(config, WINDOW) { let w = single(game, WINDOW, 0); add(config, w) }
        let (old, rest): (Vec<Value>, Vec<Value>) = std::mem::take(windows_mut(config)).into_iter().partition(folded);
        *windows_mut(config) = rest;
        let story = old.iter().find(|w| is(w, FOLDED[0].0));
        let sessions = first(config, WINDOW).expect("just made");
        let to = sessions.get("wmId").cloned().unwrap_or_default();
        if let Some(s) = story {
            if truthy(&s["skipAreas"]) && missing(sessions, "skipAreas") { sessions["skipAreas"] = s["skipAreas"].clone() }
            if truthy(&s["historySkipped"]) && missing(sessions, "historySkipped") { sessions["historySkipped"] = true.into() }
            // The summary after a map and the bar during one: as they were set.
            for k in ["glance", "glanceShow", "glanceFields", "glancePos", "chipSeconds", "chipPos", "chipSize"] { if !missing(s, k) && missing(sessions, k) { sessions[k] = s[k].clone() } }
            if s["chipPlace"] == "off" && missing(sessions, "afterMap") { sessions["afterMap"] = false.into() }
        }
        let ids: Vec<Option<Value>> = old.iter().map(|w| w.get("wmId").cloned()).collect();
        if let Some(menu) = first(config, "menu") {
            if let Some(pins) = pinned(menu)? {
                let from = story.map(|s| s.get("wmId"));
                let mut now: Vec<Value> = vec![];
                for pin in pins.drain(..) {
                    let pin = if from.is_some_and(|id| same(Some(&pin), id)) { to.clone() } else { pin };
                    if !now.iter().any(|n| same(Some(n), Some(&pin))) && !ids.iter().any(|id| same(id.as_ref(), Some(&pin))) { now.push(pin) }
                }
                *pins = now;
            }
            forget_names(menu, &ids);
        }
    }
    if !with_switches { return Ok(()) }
    let folded = |id: &Value| FOLDED.iter().any(|f| id == f.1);
    off(config).retain(|id| !folded(id));
    // The row of icons: Session story's is the Sessions icon now.
    let Some(dock) = config["woke"].get_mut("dock").filter(|d| d.is_object()) else { return Ok(()) };
    if truthy(&dock["hidden"]) {
        let hidden = list(&mut dock["hidden"], "the hidden icons")?;
        let mut now: Vec<Value> = vec![];
        for id in hidden.drain(..).filter(|id| id != FOLDED[1].1) {
            let id = if id == FOLDED[0].1 { SESSIONS.into() } else { id };
            if !now.iter().any(|n| same(Some(n), Some(&id))) { now.push(id) }
        }
        *hidden = now;
    }
    if truthy(&dock["noPeek"]) { list(&mut dock["noPeek"], "the icons without lines")?.retain(|id| !folded(id)) }
    if let Some(o) = dock.get_mut("dismissed").and_then(Value::as_object_mut) {
        let story = o.shift_remove(FOLDED[0].1);
        o.shift_remove(FOLDED[1].1);
        if let Some(s) = story.filter(|s| !s.is_null()) { o.insert(SESSIONS.into(), s); }
    }
    Ok(())
}

fn single(game: Game, kind: &str, now: i64) -> Value {
    let mut w = start(game).singles.iter().find(|w| is(w, kind)).expect("one of the windows").clone();
    // Cards in the game's log from before aren't counted.
    if kind == "woke-stacked-decks" { w["seenUntil"] = now.into() }
    w
}
/// Windows there is always one of, and that came with a later version.
fn new_windows(game: Game, config: &mut Value, now: i64) {
    for w in &start(game).singles {
        let kind = w["wmType"].as_str().expect("a window's type");
        if has(config, kind) { continue }
        add(config, single(game, kind, now));
        let Some((_, module, with)) = FOLLOWS.iter().find(|f| f.0 == kind) else { continue };
        // A tool this game doesn't have says nothing of what the player wants.
        if !config["woke"].is_null() && is_off(config, with) { off(config).push((*module).into()) }
    }
}

/// Tools whose key works without their window ever opened: put there once, so one taken out stays out.
fn once_only(game: Game, config: &mut Value) {
    let book = Book::of(game);
    let s = start(game);
    let owed = |config: &Value, mark: &str, module: &str| !truthy(&config["woke"][mark]) && module_on(book, config, module);
    if owed(config, "lootFilterSeeded", "loot-filter") {
        if !has(config, "woke-loot-filter") {
            let mut w = s.filter.clone();
            free(&mut w, &["sampleHotkey", "editorHotkey", "reloadHotkey", "stricterHotkey", "looserHotkey"], &taken(config, |_| false));
            add(config, w);
        }
        woke(config)["lootFilterSeeded"] = true.into();
    }
    if !truthy(&config["woke"]["lootOnByDefault"]) && (has(config, "woke-loot-filter") || !config["woke"].is_null()) {
        for w in windows_mut(config).iter_mut().filter(|w| is(w, "woke-loot-filter")) {
            loot_on(w);
            for p in w.get_mut("profiles").and_then(Value::as_array_mut).into_iter().flatten().filter(|p| p["data"].is_object()) { loot_on(&mut p["data"]) }
        }
        woke(config)["lootOnByDefault"] = true.into();
    }
    for (mark, module, window, keys) in [
        ("essenceScanSeeded", "essence-scan", &s.essence, &["hotkey"][..]),
        ("runeshapeScanSeeded", "runeshape-scan", &s.runeshape, &["hotkey", "scanHotkey", "carryHotkey", "resetHotkey"][..]),
    ] {
        if !owed(config, mark, module) { continue }
        if !has(config, window["wmType"].as_str().expect("a window's type")) {
            let mut w = window.clone();
            // The two scans share a key: they are never in the same game.
            let used = taken(config, |w| SCANS.iter().any(|t| is(w, t)));
            free(&mut w, keys, &used);
            // The old one does as well as none.
            if is(&w, SOLVER) && missing(&w, "carryHotkey") { w["carryHotkey"] = OLD_CARRY_KEY.into(); free(&mut w, &["carryHotkey"], &used) }
            add(config, w);
        }
        woke(config)[mark] = true.into();
    }
}
/// The filter's Loot and Equipment tabs.
fn loot_on(holder: &mut Value) {
    if holder["presets"].is_array() { return }
    if !holder["presets"].is_object() { holder["presets"] = json!({}) }
    for k in ["currency", "weights"] {
        let tab = &mut holder["presets"][k];
        if tab.is_array() { continue }
        if !tab.is_object() { *tab = json!({}) }
        tab["on"] = true.into();
    }
}

/// Expedition Solver's Watch gets a key, and carrying one that's easier to reach, where they are
/// free and the old ones weren't changed. Once.
fn solver_keys(config: &mut Value) {
    for i in 0..windows(config).len() {
        let w = &windows(config)[i];
        if !is(w, SOLVER) || truthy(&w[KEYS_JX]) { continue }
        // Bare, from All tools: it gets everything at once (fresh.rs).
        if !["hotkey", "scanHotkey", "carryHotkey"].iter().any(|k| w.get(*k).is_some()) { continue }
        // The two scans are never in the same game.
        let used = taken(config, |w| is(w, "woke-essence-scan"));
        let free = |key: &str| !used.iter().any(|k| sorted(k) == sorted(key));
        let (watch, carry) = (missing(w, "hotkey") && free(WATCH_KEY), w["carryHotkey"].as_str().is_some_and(|k| sorted(k) == sorted(OLD_CARRY_KEY)) && free(CARRY_KEY));
        let w = &mut windows_mut(config)[i];
        if watch { w["hotkey"] = WATCH_KEY.into() }
        if carry { w["carryHotkey"] = CARRY_KEY.into() }
        w[KEYS_JX] = true.into();
    }
}

/// Alt + C is the crafter, and no longer Craft of Exile. Once.
fn craft_key(config: &mut Value) -> Done {
    let keys = taken(config, |w| is(w, "woke-craft"));
    let coe = first(config, "item-check").expect("checked before")["craftOfExileKey"].clone();
    let Some(craft) = first(config, "woke-craft") else { return Ok(()) };
    if truthy(&craft["keysCV"]) { return Ok(()) }
    craft["keysCV"] = true.into();
    let fresh = craft["hotkey"] == CRAFT_KEY;
    if !fresh && craft["hotkey"] != OLD_CRAFT_KEY { return Ok(()) }
    let ours = |k: &str| sorted(k) == sorted(CRAFT_KEY);
    let from_coe = match &coe { Value::Null => false, Value::String(k) => ours(k), _ => return Err("Craft of Exile's key is damaged".into()) };
    if keys.iter().filter(|k| ours(k)).count() > usize::from(from_coe) {
        if fresh { craft["hotkey"] = Value::Null }
        return Ok(())
    }
    craft["hotkey"] = CRAFT_KEY.into();
    if from_coe { first(config, "item-check").expect("checked before")["craftOfExileKey"] = Value::Null }
    Ok(())
}

/// Ratings follow a map mod the game says differently now. One already on the new words stays.
fn reworded(config: &mut Value) -> Done {
    for w in windows_mut(config).iter_mut().filter(|w| is(w, "woke-map-mods")) {
        if missing(w, "profiles") || w["profiles"].is_string() { continue }
        for p in list(&mut w["profiles"], "Map mods' presets")? {
            if p.is_null() { return Err("a preset of Map mods is empty".into()) }
            let Some(ratings) = p.get_mut("ratings").and_then(Value::as_object_mut) else { continue };
            for (old, new) in REWORDED {
                if !ratings.get(*old).is_some_and(truthy) { continue }
                let rating = ratings.shift_remove(*old).expect("just seen");
                for m in *new {
                    if ratings.get(*m).is_none_or(Value::is_null) { ratings.insert(m.to_string(), rating.clone()); }
                }
            }
        }
    }
    Ok(())
}

/// The old Stash search's own strings go into the Regex library, and its windows go.
fn searches_to_library(game: Game, config: &mut Value) -> Done {
    const OLD: &str = "stash-search";
    const LIBRARY: &str = "woke-regex-library";
    if !has(config, OLD) { return Ok(()) }
    let bad = || "a saved search is damaged".to_string();
    let word = |v: &Value| match v { Value::Null => Ok(String::new()), Value::String(s) => Ok(trim(s).to_string()), _ => Err(bad()) };
    let entries = |w: &Value| match &w["entries"] { Value::Null | Value::String(_) => Ok(vec![]), Value::Array(l) => Ok(l.clone()), _ => Err(bad()) };
    let there = windows(config).iter().find(|w| is(w, LIBRARY)).map(entries).transpose()?;
    let mut have = there.iter().flatten().map(|e| e["text"].as_str().map(|t| trim(t).to_string()).ok_or_else(bad)).collect::<Result<HashSet<_>, _>>()?;
    let mut moved = vec![];
    for w in windows(config).iter().filter(|w| is(w, OLD)) {
        for e in entries(w)? {
            if e.is_null() { return Err(bad()) }
            let text = word(&e["text"])?;
            if text.is_empty() || have.contains(&text) || APT_SEARCHES.contains(&&*text) && !truthy(&e["name"]) && !truthy(&e["hotkey"]) { continue }
            let title = word(&w["wmTitle"])?;
            let name = if missing(&e, "name") { "".into() } else { e["name"].clone() };
            moved.push(json!({ "id": 0, "name": name, "text": text, "category": if title.is_empty() { "Stash search" } else { &title }, "tags": [], "notes": "", "hotkey": e["hotkey"] }));
            have.insert(text);
        }
    }
    if !moved.is_empty() {
        if there.is_none() { add(config, start(game).library.clone()) }
        let library = first(config, LIBRARY).expect("just made");
        if !library["entries"].is_array() { library["entries"] = json!([]) }
        let list = library["entries"].as_array_mut().expect("just made");
        let mut id = highest(list.iter().map(|e| &e["id"]));
        for mut e in moved { id += 1; e["id"] = id.into(); list.push(e) }
    }
    windows_mut(config).retain(|w| !is(w, OLD));
    Ok(())
}

/// 3.30 calls a map's Item Quantity line Atlas Drops: a saved search on the old name finds nothing.
fn quantity(config: &mut Value) -> Done {
    for w in windows_mut(config).iter_mut().filter(|w| is(w, "woke-regex-library")) {
        if missing(w, "entries") || w["entries"].is_string() { continue }
        for e in list(&mut w["entries"], "the Regex library")? {
            if e.is_null() { return Err("a saved string is empty".into()) }
            if e["category"] != "Maps" { continue }
            let Some(text) = e["text"].as_str() else { return Err("a saved string is damaged".into()) };
            if !text.contains("tity: ") { continue }
            e["text"] = text.replace("tity: \\+", "ops: \\+").replace("tity: .", "ops: .").into();
            if e["name"] == "Quantity 80%+" { e["name"] = "Atlas Drops 80%+".into() }
            if e["notes"] == "Item Quantity of 80% or more." { e["notes"] = "Atlas Drops (Item Quantity before 3.30) of 80% or more.".into() }
        }
    }
    Ok(())
}

/// In the same order, from the base up, once one is past the cap.
fn order_under_the_cap(config: &mut Value) {
    let of = |w: &Value| w["wmZorder"].as_f64();
    let mut all: Vec<f64> = windows(config).iter().filter_map(of).collect();
    if !all.iter().any(|z| *z > ORDER_CAP) { return }
    all.sort_by(f64::total_cmp);
    all.dedup();
    for w in windows_mut(config) {
        if let Some(i) = of(w).and_then(|z| all.iter().position(|a| *a == z)) { w["wmZorder"] = (ORDER_BASE + 1 + i as i64).into() }
    }
}
/// Nothing but which window is in front of which: that is no older version's.
fn only_order(before: &Value, after: &Value) -> bool {
    if !windows(before).iter().any(|w| w["wmZorder"].as_f64().is_some_and(|z| z > ORDER_CAP)) { return false }
    let mut before = before.clone();
    order_under_the_cap(&mut before);
    before == *after
}
