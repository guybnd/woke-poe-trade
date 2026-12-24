//! The settings as the tabs have them. Which windows are open is each side's
//! own: a tab isn't the overlay.
use serde_json::Value;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A tab takes new settings in at once. What it saves sooner than this after it was told may
/// have been on its way already.
const TAKES: Duration = Duration::from_secs(2);

/// A page asks for the settings right after it connected.
const SOON: Duration = Duration::from_secs(10);
struct Tab { id: u64, came: Instant, /** The settings, in this run. */ loaded: bool }
#[derive(Default)]
pub struct Theirs { all: Option<Arc<Value>>, /** And as they had them until they take in what they were told last. */ before: Option<(Arc<Value>, Instant)>, /** The newest last. */ tabs: Vec<Tab> }
impl Theirs {
    /// A tab loaded these, saved them, or was told of them.
    pub fn have(&mut self, all: Value) { (self.all, self.before) = (Some(Arc::new(all)), None) }
    /// As they have them: what a save of theirs is told from.
    pub fn base(&self, at: Instant) -> Option<Arc<Value>> { self.before.as_ref().filter(|b| at.duration_since(b.1) < TAKES).map(|b| b.0.clone()).or_else(|| self.all.clone()) }
    /// A tab connected.
    pub fn came(&mut self, tab: u64) { self.tabs.push(Tab { id: tab, came: Instant::now(), loaded: false }) }
    pub fn went(&mut self, tab: u64) { self.tabs.retain(|t| t.id != tab) }
    /// A tab's page starts with these. It asks right after it connected, without saying which
    /// it is: the newest that didn't yet, for two can open at once. One that came a while ago never
    /// counts by it.
    pub fn load(&mut self, all: Value) { self.load_at(all, Instant::now()) }
    fn load_at(&mut self, all: Value, now: Instant) {
        self.have(all);
        if let Some(t) = self.tabs.iter_mut().rev().find(|t| !t.loaded && now.saturating_duration_since(t.came) < SOON) { t.loaded = true }
    }
    /// It loaded them itself. One that didn't is from before the app started again: what it
    /// holds says nothing about now.
    pub fn is_current(&self, tab: u64) -> bool { self.tabs.iter().any(|t| t.id == tab && t.loaded) }
    /// It is told of them as they are now, whatever it held.
    pub fn catch_up(&mut self, tab: u64, now: Value) { self.have(now); for t in self.tabs.iter_mut().filter(|t| t.id == tab) { t.loaded = true } }
    /// They changed in the app. What to tell the tabs; None when it's nothing
    /// new to them: a page that is told drops what it holds, and shuts Settings.
    pub fn changed(&mut self, now: &Value, at: Instant) -> Option<String> {
        let theirs = self.all.as_deref()?;
        let mut next = now.clone();
        for w in next["widgets"].as_array_mut().into_iter().flatten() {
            let old = theirs["widgets"].as_array().into_iter().flatten().find(|o| o["wmId"] == w["wmId"]);
            if let Some(wants) = old.and_then(|o| o.get("wmWants")) { w["wmWants"] = wants.clone() }
        }
        if next == *theirs { return None }
        let text = next.to_string();
        let had = self.all.replace(Arc::new(next));
        if self.before.as_ref().is_none_or(|b| at.duration_since(b.1) >= TAKES) { self.before = had.map(|h| (h, at)) }
        Some(text)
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
    #[test]
    fn a_tab_hears_what_changed_and_keeps_its_own_windows() {
        let mut t = Theirs::default();
        assert_eq!(t.changed(&all("Mirage", "show"), Instant::now()), None, "no tab");
        t.have(all("Mirage", "hide"));
        assert_eq!(t.changed(&all("Mirage", "show"), Instant::now()), None, "a window opened over the game");
        let told: Value = serde_json::from_str(&t.changed(&all("Standard", "show"), Instant::now()).unwrap()).unwrap();
        assert_eq!(told, all("Standard", "hide"));
        assert_eq!(t.changed(&all("Standard", "show"), Instant::now()), None, "once");
        // One that is new comes as it is.
        let mut more = all("Standard", "hide");
        more["widgets"].as_array_mut().unwrap().push(json!({ "wmId": 3, "wmWants": "show" }));
        let told: Value = serde_json::from_str(&t.changed(&more, Instant::now()).unwrap()).unwrap();
        assert_eq!(told["widgets"][2]["wmWants"], "show");
    }
    /// A save that was on its way when they were told: what they were told isn't taken back by it.
    #[test]
    fn a_save_is_told_from_what_the_tab_had_when_it_sent_it() {
        let (mut t, at) = (Theirs::default(), Instant::now());
        t.have(all("Mirage", "hide"));
        assert!(t.changed(&all("Standard", "hide"), at).is_some() && t.changed(&all("Hardcore", "hide"), at + TAKES / 2).is_some());
        assert_eq!(*t.base(at + TAKES / 2).unwrap(), all("Mirage", "hide"));
        assert_eq!(*t.base(at + TAKES).unwrap(), all("Hardcore", "hide"));
        // Once it saved, that is what it has.
        t.have(all("Standard", "show"));
        assert_eq!(*t.base(at).unwrap(), all("Standard", "show"));
    }
    #[test]
    fn a_tab_from_before_stays_one_whatever_another_loads() {
        let (mut t, now) = (Theirs::default(), || all("Mirage", "hide"));
        // The old one comes back by itself, then a new one opens.
        t.came(1);
        t.tabs[0].came -= SOON;
        t.have(now());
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
        let mut t = Theirs::default();
        t.came(1);
        t.load(now());
        t.came(2);
        assert_eq!((t.is_current(1), t.is_current(2)), (true, false));
        // It hears of the settings as they are.
        t.catch_up(2, all("Standard", "hide"));
        assert_eq!((t.is_current(1), t.is_current(2), t.base(Instant::now()).as_deref()), (true, true, Some(&all("Standard", "hide"))));
    }
    #[test]
    fn two_tabs_that_open_at_once_both_count() {
        let (mut t, now) = (Theirs::default(), || all("Mirage", "hide"));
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
