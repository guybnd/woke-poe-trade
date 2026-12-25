//! The settings as each tab has them. Which windows are open is each side's
//! own: a tab isn't the overlay.
//!
//! A tab's save says which settings it was made from (`had`, renderer/src/web/Config.ts), so
//! only what was changed in it is saved, whatever it hadn't heard yet. What it is told it puts
//! under its own unsaved changes. Here is only what a tab was last told or said, for what to tell it next.
use serde_json::Value;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A page asks for the settings right after it connected.
const SOON: Duration = Duration::from_secs(10);
struct Tab { id: u64, came: Instant, /** The settings, in this run. */ loaded: bool, /** As it was last told of them, or saved them. */ last: Option<Arc<Value>> }
/// The newest last.
#[derive(Default)]
pub struct Theirs { tabs: Vec<Tab> }
/// A tab's save, for the answer to it.
pub struct Saved<'a> { pub value: Value, pub text: &'a str, /** What it was made from. */ pub had: &'a Value, pub quiet: bool, /** Not quite what the tab sent. */ pub altered: bool }
impl Theirs {
    /// A tab connected.
    pub fn came(&mut self, tab: u64) { self.tabs.push(Tab { id: tab, came: Instant::now(), loaded: false, last: None }) }
    pub fn went(&mut self, tab: u64) { self.tabs.retain(|t| t.id != tab) }
    fn tab(&mut self, id: u64) -> Option<&mut Tab> { self.tabs.iter_mut().find(|t| t.id == id) }
    pub fn all(&self) -> Vec<u64> { self.tabs.iter().map(|t| t.id).collect() }
    /// As it had them last: the start of a save that doesn't say.
    pub fn last(&self, tab: u64) -> Option<Arc<Value>> { self.tabs.iter().find(|t| t.id == tab)?.last.clone() }
    /// A tab's page starts with these. It asks right after it connected, without saying which
    /// it is: the newest that didn't yet, for two can open at once. One that came a while ago never
    /// counts by it.
    pub fn load(&mut self, all: Arc<Value>) { self.load_at(all, Instant::now()) }
    fn load_at(&mut self, all: Arc<Value>, now: Instant) {
        if let Some(t) = self.tabs.iter_mut().rev().find(|t| !t.loaded && now.saturating_duration_since(t.came) < SOON) { (t.loaded, t.last) = (true, Some(all)) }
    }
    /// It loaded them itself. One that didn't is from before the app started again.
    pub fn is_current(&self, tab: u64) -> bool { self.tabs.iter().any(|t| t.id == tab && t.loaded) }
    /// It is told of them as they are now, whatever it held.
    pub fn catch_up(&mut self, tab: u64, now: Arc<Value>) { if let Some(t) = self.tab(tab) { (t.loaded, t.last) = (true, Some(now)) } }
    /// They changed in the app. What to tell this tab; None when it's nothing
    /// new to it: a page that is told shuts Settings.
    pub fn news(&mut self, tab: u64, now: &Value) -> Option<String> {
        let t = self.tab(tab)?;
        let mut next = now.clone();
        if let Some(had) = &t.last {
            for w in next["widgets"].as_array_mut().into_iter().flatten() {
                let old = had["widgets"].as_array().into_iter().flatten().find(|o| o["wmId"] == w["wmId"]);
                if let Some(wants) = old.and_then(|o| o.get("wmWants")) { w["wmWants"] = wants.clone() }
            }
            if next == **had { return None }
        }
        let text = next.to_string();
        t.last = Some(Arc::new(next));
        Some(text)
    }
    /// It saved, and `now` is what the settings became. The answer: its own words, which it waits
    /// for, or all of them if there is more. Of a quiet save it hears only what it lacks.
    pub fn saved(&mut self, tab: u64, s: Saved, now: &Value) -> Option<String> {
        let t = self.tab(tab)?;
        // Told of others' changes that its save hadn't taken in: it has them now in place of its own.
        let crossed = t.last.as_ref().is_some_and(|l| **l != *s.had);
        t.last = Some(Arc::new(s.value));
        self.news(tab, now).or_else(|| (!s.quiet || s.altered || crossed).then(|| s.text.into()))
    }
}

/// A file or folder of Windows', or a program. One of a page's regexes isn't.
fn is_path(t: &str) -> bool {
    let b = t.trim().as_bytes();
    let slash = |i: usize| matches!(b.get(i), Some(b'\\' | b'/'));
    b.first().is_some_and(u8::is_ascii_alphabetic) && b.get(1) == Some(&b':') && slash(2) || slash(0) && slash(1) || t.trim().to_ascii_lowercase().ends_with(".exe")
}
fn paths<'a>(v: &'a Value, into: &mut Vec<&'a str>) {
    match v {
        Value::String(t) if is_path(t) => into.push(t),
        Value::Array(all) => all.iter().for_each(|v| paths(v, into)),
        Value::Object(all) => all.values().for_each(|v| paths(v, into)),
        _ => {}
    }
}
/// `new` names a file or program that the settings don't. Another device may
/// not say what this computer reads or starts.
pub fn names_new_paths(new: &Value, settings: &Value) -> bool {
    let (mut asked, mut known) = (vec![], vec![]);
    paths(new, &mut asked);
    if asked.is_empty() { return false }
    paths(settings, &mut known);
    asked.iter().any(|p| !known.contains(p))
}
/// What another device may ask: what the tools show and keep. Not in it: files
/// and programs of the PC, its login, setup, starting again.
pub fn may_ask_from_afar(op: &str) -> bool {
    const ALL: [&str; 41] = ["game", "game-binds", "game-files", "game-filter", "game-log-tail", "game-log-range", "hotkey-failures", "personal-flag", "draw-mode", "setup-prefs", "config-fresh", "perf-stats", "ocr-check",
        "live-data-cached", "live-data-check", "update-check", "rollback-state", "crash-pending", "renderer-error", "ui-trace", "lab-layout-image", "unid-art-guess", "area-mods-read", "pob-list", "pob-read", "pob-timeless",
        "sessions-list", "sessions-save", "sessions-save-many", "sessions-delete", "stash-auth-status", "stash-reader-status", "stash-reader-read", "stash-cache", "stash-tab-list", "character-sync", "trade-history",
        "poe2-stash", "poe2-stash-history", "trade-allowance", "poe2-sync-exclusions"];
    ALL.contains(&op) || ["doc-", "deck-sessions-", "trades-", "offer-history-", "market-", "death-recap-", "stash-tab-choice", "stash-tab-set-"].iter().any(|p| op.starts_with(p))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn all(league: &str, open: &str) -> Value { json!({ "league": league, "widgets": [{ "wmId": 1, "wmWants": open }, { "wmId": 2, "wmWants": "hide" }] }) }
    fn read(text: Option<String>) -> Value { serde_json::from_str(&text.unwrap()).unwrap() }
    fn loaded(all: Value) -> Theirs { let mut t = Theirs::default(); t.came(1); t.load(Arc::new(all)); t }
    #[test]
    fn a_tab_hears_what_changed_and_keeps_its_own_windows() {
        assert_eq!(Theirs::default().news(1, &all("Mirage", "show")), None, "no tab");
        let mut t = loaded(all("Mirage", "hide"));
        assert_eq!(t.news(1, &all("Mirage", "show")), None, "a window opened over the game");
        assert_eq!(read(t.news(1, &all("Standard", "show"))), all("Standard", "hide"));
        assert_eq!(t.news(1, &all("Standard", "show")), None, "once");
        // One that is new comes as it is.
        let mut more = all("Standard", "hide");
        more["widgets"].as_array_mut().unwrap().push(json!({ "wmId": 3, "wmWants": "show" }));
        assert_eq!(read(t.news(1, &more))["widgets"][2]["wmWants"], "show");
    }
    #[test]
    fn a_save_is_answered_with_what_the_tab_lacks() {
        let mut t = loaded(all("Mirage", "hide"));
        let (had, mine) = (all("Mirage", "hide"), all("Standard", "show"));
        let save = |had, quiet| Saved { value: mine.clone(), text: "its own", had, quiet, altered: false };
        assert_eq!(t.saved(1, save(&had, false), &all("Standard", "hide")).as_deref(), Some("its own"));
        assert_eq!(t.saved(1, save(&mine, true), &mine), None, "quiet");
        // It was told of Hardcore, and its save from before that wins.
        assert!(t.news(1, &all("Hardcore", "hide")).is_some());
        assert_eq!(t.saved(1, save(&had, true), &mine).as_deref(), Some("its own"));
        // Something else changed meanwhile.
        let mut more = mine.clone();
        more["size"] = 1.into();
        assert_eq!(read(t.saved(1, save(&mine, true), &more)), more);
    }
    #[test]
    fn a_tab_from_before_stays_one_whatever_another_loads() {
        let (mut t, now) = (Theirs::default(), || Arc::new(all("Mirage", "hide")));
        // The old one comes back by itself, then a new one opens.
        t.came(1);
        t.tabs[0].came -= SOON;
        t.news(1, &now());
        assert!(!t.is_current(1), "told or saving isn't loading");
        t.came(2);
        t.load(now());
        assert_eq!((t.is_current(1), t.is_current(2)), (false, true));
        t.load(now());
        assert!(!t.is_current(1), "nor by a second load");
        // It reloads: another line.
        t.went(1);
        t.came(3);
        assert!(!t.is_current(3));
        t.load(now());
        assert_eq!((t.is_current(1), t.is_current(2), t.is_current(3)), (false, true, true));
        // The new one was first.
        let mut t = loaded(all("Mirage", "hide"));
        t.came(2);
        assert_eq!((t.is_current(1), t.is_current(2)), (true, false));
        // It hears of the settings as they are.
        t.catch_up(2, Arc::new(all("Standard", "hide")));
        assert_eq!((t.is_current(2), t.last(2).as_deref()), (true, Some(&all("Standard", "hide"))));
    }
    #[test]
    fn two_tabs_that_open_at_once_both_count() {
        let (mut t, now) = (Theirs::default(), || Arc::new(all("Mirage", "hide")));
        t.came(1);
        t.came(2);
        t.load(now());
        t.load(now());
        assert_eq!((t.is_current(1), t.is_current(2)), (true, true));
        // One that never asked in time was from before.
        t.came(3);
        let late = t.tabs[2].came + SOON;
        t.load_at(now(), late);
        assert!(!t.is_current(3));
    }
    #[test]
    fn another_device_names_no_file_or_program() {
        let settings = json!({ "clientLog": "C:\\PoE\\logs\\Client.txt", "widgets": [{ "pobExe": "D:/PoB/Path of Building.exe", "regex": "\\d+/x" }] });
        let with = |v: &str| json!({ "clientLog": "C:\\PoE\\logs\\Client.txt", "widgets": [{ "pobExe": v }] });
        assert!(!names_new_paths(&settings, &settings));
        for ok in ["", "D:/PoB/Path of Building.exe", "a: b", "/life|mana/", "https://pobb.in/x"] { assert!(!names_new_paths(&with(ok), &settings), "{ok}") }
        for bad in ["D:/PoB/other.exe", "\\\\host\\share\\x", "//host/x", "c:\\Windows\\win.ini", " calc.EXE "] { assert!(names_new_paths(&with(bad), &settings), "{bad}") }
        assert!(names_new_paths(&json!({ "dir": ["E:\\"] }), &settings));
        for no in ["pob-open", "pob-show", "pob-delete", "pob-live-save", "path-stat", "browse-path", "text-file-open", "text-file-save", "app-restart", "setup-finish", "stash-sign-in", "stash-sign-out", "sessions-export", "filter-write", "crash-folder", "gamer", "something-new"] { assert!(!may_ask_from_afar(no), "{no}") }
        for yes in ["game", "doc-get", "market-latest", "pob-list", "stash-reader-read"] { assert!(may_ask_from_afar(yes), "{yes}") }
    }
}
