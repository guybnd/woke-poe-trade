//! The settings as the tabs have them. Which windows are open is each side's
//! own: a tab isn't the overlay.
use serde_json::Value;

#[derive(Default)]
pub struct Theirs(Option<Value>, u64);
impl Theirs {
    /// A tab loaded these, saved them, or was told of them.
    pub fn have(&mut self, all: Value) { self.0 = Some(all) }
    /// A tab's page starts with these.
    pub fn load(&mut self, all: Value) { self.have(all); self.1 += 1 }
    pub fn loads(&self) -> u64 { self.1 }
    /// No tab is left.
    pub fn forget(&mut self) { self.0 = None }
    /// They changed in the app. What to tell the tabs; None when it's nothing
    /// new to them: a page that is told drops what it holds, and shuts Settings.
    pub fn changed(&mut self, now: &Value) -> Option<String> {
        let theirs = self.0.as_ref()?;
        let mut next = now.clone();
        for w in next["widgets"].as_array_mut().into_iter().flatten() {
            let old = theirs["widgets"].as_array().into_iter().flatten().find(|o| o["wmId"] == w["wmId"]);
            if let Some(wants) = old.and_then(|o| o.get("wmWants")) { w["wmWants"] = wants.clone() }
        }
        if next == *theirs { return None }
        let text = next.to_string();
        self.0 = Some(next);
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
        assert_eq!(t.changed(&all("Mirage", "show")), None, "no tab");
        t.have(all("Mirage", "hide"));
        assert_eq!(t.changed(&all("Mirage", "show")), None, "a window opened over the game");
        let told: Value = serde_json::from_str(&t.changed(&all("Standard", "show")).unwrap()).unwrap();
        assert_eq!(told, all("Standard", "hide"));
        assert_eq!(t.changed(&all("Standard", "show")), None, "once");
        // One that is new comes as it is.
        let mut more = all("Standard", "hide");
        more["widgets"].as_array_mut().unwrap().push(json!({ "wmId": 3, "wmWants": "show" }));
        let told: Value = serde_json::from_str(&t.changed(&more).unwrap()).unwrap();
        assert_eq!(told["widgets"][2]["wmWants"], "show");
        // Only a page's start counts as one.
        let loads = t.loads();
        t.have(all("Standard", "hide"));
        assert_eq!(t.loads(), loads);
        t.load(all("Standard", "hide"));
        t.forget();
        assert_eq!(t.loads(), loads + 1);
        assert_eq!(t.changed(&all("x", "hide")), None);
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
