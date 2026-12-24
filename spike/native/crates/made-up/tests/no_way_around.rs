//! Reads the source of every crate: whoever asks Windows (or a variable) for a
//! folder of the player's is on this list, and asks the made-up PC first. A new
//! place fails here until it does too.
use std::path::Path;

/// File and what it may ask for: how often, and why that is right.
const KNOWN: &[(&str, &str, usize)] = &[
    // The made-up PC itself, and the installer: only `%LOCALAPPDATA%`, for its own two folders (tests/identity.rs)...
    ("made-up/src/lib.rs", "FOLDERID_", 1), ("made-up/src/lib.rs", "SHGetKnownFolderPath", 1),
    ("install/src/win/mod.rs", "SHGetKnownFolderPath", 2), ("install/src/win/mod.rs", "FOLDERID_", 2),
    // ...and the Start menu and desktop, for shortcuts by its own name.
    ("install/src/win/place.rs", "FOLDERID_", 2),
    // These ask `pc()` first: the line has to be in the same function.
    ("app/src/paths.rs", "\"LOCALAPPDATA\"", 1),
    ("setup/src/windows.rs", "FOLDERID_", 6), ("setup/src/windows.rs", "SHGetKnownFolderPath", 2),
    ("pob/src/launch.rs", "FOLDERID_", 1), ("pob/src/launch.rs", "SHGetKnownFolderPath", 1), ("pob/src/launch.rs", "\"USERPROFILE\"", 1), ("pob/src/launch.rs", "\"APPDATA\"", 1), ("pob/src/launch.rs", "\"ProgramFiles", 2),
    ("background/src/log/find.rs", "\"HOME\"", 1), ("background/src/log/find.rs", "Program Files", 7),
    ("filter-ui/src/sound.rs", "\"USERPROFILE\"", 1),
    // Only to take the name out of a problem report.
    ("pages/src/desk.rs", "\"USERPROFILE\"", 1),
];
const ASKS: &[&str] = &["FOLDERID_", "CSIDL_", "SHGetKnownFolderPath", "SHGetFolderPath", "SHGetSpecialFolder", "GetUserProfileDirectory", "ExpandEnvironmentStrings", "\"APPDATA\"", "\"LOCALAPPDATA\"", "\"USERPROFILE\"", "\"HOMEPATH\"", "\"HOME\"", "\"PUBLIC\"", "\"ProgramData\"", "\"ProgramFiles", "Program Files", "home_dir()", "dirs::", "GitHub\\\\"];

/// Without comments and without the tests at the end of a file.
fn code(text: &str) -> String {
    text.split("\n#[cfg(test)]\nmod tests").next().unwrap().lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n")
}

#[test]
fn nobody_else_asks_for_the_players_folders() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut found = vec![];
    fn walk(dir: &Path, crates: &Path, found: &mut Vec<(String, String, usize)>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() { walk(&p, crates, found); continue }
            if p.extension().is_none_or(|x| x != "rs") { continue }
            let (text, name) = (code(&std::fs::read_to_string(&p).unwrap()), p.strip_prefix(crates).unwrap().to_string_lossy().replace('\\', "/"));
            for a in ASKS { let n = text.matches(a).count(); if n > 0 { found.push((name.clone(), a.to_string(), n)) } }
        }
    }
    for c in std::fs::read_dir(crates).unwrap().flatten() { let src = c.path().join("src"); if src.is_dir() { walk(&src, crates, &mut found) } }
    let mut all: Vec<_> = KNOWN.iter().map(|(f, a, n)| (f.to_string(), a.to_string(), *n)).collect();
    (found.sort(), all.sort());
    assert_eq!(found, all, "Someone new asks for a folder of the player's (left): ask woke_made_up::pc() first, then add it to KNOWN");
}

/// The place that asks, and the line before it that keeps a test build out.
#[test]
fn those_who_do_ask_the_made_up_pc_first() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for (file, function) in [
        ("app/src/paths.rs", "pub fn kept()"), ("setup/src/windows.rs", "pub fn places()"), ("setup/src/windows.rs", "pub fn todays_folder()"),
        ("pob/src/launch.rs", "fn documents(&self) -> PathBuf {"), ("pob/src/launch.rs", "fn programs(&self) -> Vec<PathBuf> {"), ("pob/src/launch.rs", "fn command(&self, scheme: &str) -> Option<String> {"),
        ("background/src/log/find.rs", "fn candidates("), ("background/src/log/find.rs", "pub fn running_game_log("), ("app/src/again.rs", "fn todays_app_runs()"),
    ] {
        let text = std::fs::read_to_string(crates.join(file)).unwrap();
        let first: Vec<_> = text.split(function).skip(1).filter_map(|t| t.lines().nth(1)).collect();
        assert!(first.len() == 1 && first[0].contains("woke_made_up::") && first[0].contains("return"), "{file}: {function} {first:?}");
    }
}

/// The names built in are those of the test app, and no other app has them.
#[test]
fn the_names_are_the_test_apps() {
    let who = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging/test.json")).unwrap();
    for (key, is) in [("id", woke_made_up::ID), ("folder", woke_made_up::NAME), ("data", woke_made_up::NAME)] { assert!(who.contains(&format!("\"{key}\": \"{is}\"")), "{key}") }
    assert!(who.contains("\"was\": []") && who.matches("http://127.0.0.1:8765/").count() == 2);
}
