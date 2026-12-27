//! Which user's folders the app may touch. A test never gets the real ones:
//! `--test`, `--title` or `--rig` (a stand-in game) or `WOKE_TEST_HOME` makes
//! this run a test. It then needs both `WOKE_TEST_HOME`, a made-up user's folder, and
//! `WOKE_NATIVE_KEPT`, the app's own, and stops with an error instead of
//! falling back on what Windows says.
//!
//! An app built to be tried out on a player's PC (crates/made-up) goes before all
//! of that: it has folders of its own built in, and no switch or variable here
//! moves them.
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

pub const HOME: &str = "WOKE_TEST_HOME";
pub const KEPT: &str = "WOKE_NATIVE_KEPT";
/// Makes a run a test and changes nothing else: setup and all that a player's start does go on.
pub const TEST: &str = "--test";
/// In the program for the test script to look for: one without it doesn't know `--test`, and
/// would start as the player's own. Never change it.
pub const KNOWS_TEST: &str = "[woke-home] --test makes this run a test by itself";
/// What this run ends with when a test would have used a real folder.
pub const REFUSED: i32 = 78;

/// In place of Windows' own, below the made-up home.
pub const DOCUMENTS: &str = "Documents";
pub const ROAMING: &str = "AppData/Roaming";
pub const LOCAL: &str = "AppData/Local";
pub const PROGRAMS: &str = "AppData/Roaming/Microsoft/Windows/Start Menu/Programs";
pub const DESKTOP: &str = "Desktop";

/// Everything the rules look at, so they can be tried without a process.
#[derive(Clone, Debug, Default)]
struct Run { args: Vec<String>, home: Option<PathBuf>, kept: Option<PathBuf>, /** Set up by an installer. */ installed: bool, /** The real user's: home, then the app folders. */ real: Vec<PathBuf> }

/// Without `.` and `..`, in one spelling.
fn plain(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c { Component::CurDir => {} Component::ParentDir => { out.pop(); } c => out.push(c) }
    }
    if cfg!(windows) { PathBuf::from(out.to_string_lossy().trim_start_matches(r"\\?\").replace('/', "\\").to_lowercase()) } else { out }
}
/// Links followed as far as the path is there.
fn led(p: &Path) -> PathBuf {
    let mut rest = vec![];
    let mut at = p;
    loop {
        if let Ok(full) = at.canonicalize() { return plain(&rest.iter().rev().fold(full, |d, n| d.join(n))) }
        let (Some(up), Some(name)) = (at.parent(), at.file_name()) else { return plain(p) };
        rest.push(name.to_owned());
        at = up;
    }
}
fn below(p: &Path, of: &Path) -> bool { let of = led(of); led(p).starts_with(&of) }

impl Run {
    fn now() -> Run {
        let var = |n: &str| std::env::var_os(n).filter(|v| !v.is_empty()).map(PathBuf::from);
        let user = var("USERPROFILE").or_else(|| var("HOME"));
        // The game's settings and filters: below OneDrive a made-up home would find them again.
        let games = |docs: &str| user.as_ref().map(|u| u.join(docs).join("My Games"));
        Run {
            args: std::env::args().skip(1).collect(), home: var(HOME), kept: var(KEPT), installed: var("WOKE_APP_ID").is_some(),
            real: [user.clone(), games(DOCUMENTS), games("OneDrive/Documents"), var("APPDATA").map(|d| d.join("woke-poe-trade")), var("APPDATA").map(|d| d.join("awakened-poe-trade")), var("LOCALAPPDATA").map(|d| d.join("woke-native-spike"))].into_iter().flatten().collect(),
        }
    }
    fn is_test(&self) -> bool { std::env::var_os(HOME).is_some() || self.home.is_some() || self.args.iter().any(|a| [TEST, "--title", "--rig"].contains(&a.as_str())) }
    /// Why this test may not go on.
    fn wrong(&self) -> Option<String> {
        if self.installed { return Some("this is an installed copy, with a player's own folder".into()) }
        for (name, dir) in [(HOME, &self.home), (KEPT, &self.kept)] {
            let Some(dir) = dir else { return Some(format!("{name} isn't set")) };
            if !dir.is_absolute() { return Some(format!("{name} isn't a full path: {}", dir.display())) }
            if name == HOME && !dir.is_dir() { return Some(format!("{name} isn't there: {}", dir.display())) }
            // The laptop's own data, with a real login (start.cmd).
            if led(dir).components().any(|c| c.as_os_str() == "native-data") { return Some(format!("{name} is the folder start.cmd plays with: {}", dir.display())) }
            // The real home itself or a folder above it; or anywhere in what an app of ours keeps.
            if let Some(real) = self.real.iter().enumerate().find(|(i, real)| below(real, dir) || *i > 0 && below(dir, real)) { return Some(format!("{name} is a real folder: {} ({})", dir.display(), real.1.display())) }
        }
        None
    }
}

fn run() -> &'static (bool, Option<String>) {
    static RUN: OnceLock<(bool, Option<String>)> = OnceLock::new();
    RUN.get_or_init(|| { let r = Run::now(); let test = !woke_made_up::TEST && r.is_test(); (test, if test { r.wrong() } else { None }) })
}
pub fn is_test() -> bool { run().0 }

pub fn stop(why: &str) -> ! {
    let line = format!("Stopped: a test would have used the real user's folders. {why}. Set {HOME} (a made-up user's folder) and {KEPT} (a folder for the app).");
    // The stand-ins read what the app prints, a person reads the errors.
    println!("{line}");
    eprintln!("{line}");
    // Read here, or the release build leaves it out.
    eprintln!("{}", std::hint::black_box(KNOWS_TEST));
    std::process::exit(REFUSED)
}
/// First thing in `main`.
pub fn check() { if let Some(why) = &run().1 { stop(why) } }

/// In a test, the made-up user's folder. None: not a test, ask Windows.
pub fn at(sub: &str) -> Option<PathBuf> {
    if let Some(pc) = woke_made_up::pc() { return Some(if sub.is_empty() { pc.root.clone() } else { pc.root.join(sub) }) }
    if !is_test() { return None }
    check();
    match std::env::var_os(HOME) { Some(h) => Some(PathBuf::from(h).join(sub)), None => stop(&format!("asked for {sub}")) }
}
/// A path from the settings: a test's must lie in the made-up folders too.
pub fn allow(what: &str, path: &Path) {
    if !woke_made_up::may(path) { stop(&format!("{what} is {}, and this test build has only made-up folders", path.display())) }
    if !is_test() { return }
    check();
    let ours = [HOME, KEPT].iter().filter_map(std::env::var_os).any(|d| below(path, Path::new(&d)));
    if !ours { stop(&format!("{what} is {}", path.display())) }
}
/// Below the user's part of the registry: a test has a branch of its own.
pub fn key(sub: &str) -> String { if is_test() { check(); format!(r"Software\Woke PoE Trade test\{sub}") } else { sub.into() } }

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("woke-home-{name}-{}", std::process::id()));
        for s in ["user/AppData/Roaming/woke-poe-trade", "user/AppData/Local/Temp/made", "user/OneDrive/Documents/My Games/Path of Exile 2", "made", "kept"] { std::fs::create_dir_all(d.join(s)).unwrap() }
        d
    }
    fn good(d: &Path) -> Run {
        let user = d.join("user");
        Run { args: vec!["--title".into(), "Woke 1".into()], home: Some(d.join("made")), kept: Some(d.join("kept")), installed: false, real: vec![user.clone(), user.join("OneDrive/Documents/My Games"), user.join("AppData/Roaming/woke-poe-trade"), user.join("AppData/Local/woke-native-spike")] }
    }
    #[test]
    fn a_player_is_no_test() {
        // What the starter and start.cmd set.
        let r = Run { args: vec!["--log".into()], kept: Some("/x".into()), installed: true, ..Run::default() };
        assert!(!r.is_test());
        for a in ["--test", "--title", "--rig"] { assert!(Run { args: vec![a.into()], ..Run::default() }.is_test()) }
        assert!(Run { home: Some("/x".into()), ..Run::default() }.is_test());
    }
    #[test]
    fn a_test_needs_made_up_folders() {
        let d = dir("needs");
        let ok = good(&d);
        assert_eq!(ok.wrong(), None);
        // Windows' temp folder lies in the real home: that's no real folder.
        assert_eq!(Run { home: Some(d.join("user/AppData/Local/Temp/made")), ..ok.clone() }.wrong(), None);
        let no = |r: Run, says: &str| { let w = r.wrong().unwrap_or_default(); assert!(w.contains(says), "{says}: {w}") };
        no(Run { home: None, ..ok.clone() }, "WOKE_TEST_HOME isn't set");
        no(Run { kept: None, ..ok.clone() }, "WOKE_NATIVE_KEPT isn't set");
        no(Run { home: Some("made".into()), ..ok.clone() }, "full path");
        no(Run { home: Some(d.join("gone")), ..ok.clone() }, "isn't there");
        no(Run { kept: Some(d.join("native-data")), ..ok.clone() }, "start.cmd");
        no(Run { installed: true, ..ok.clone() }, "installed");
        let user = d.join("user");
        for real in [user.clone(), d.clone(), user.join("OneDrive"), user.join("OneDrive/Documents/My Games/Path of Exile 2"), user.join("../user"), user.join("AppData/Roaming/woke-poe-trade"), user.join("AppData/Roaming")] {
            no(Run { home: Some(real.clone()), ..ok.clone() }, "real folder");
            no(Run { kept: Some(real), ..ok.clone() }, "real folder");
        }
        no(Run { kept: Some(user.join("AppData/Local/woke-native-spike/x")), ..ok.clone() }, "real folder");
        std::fs::remove_dir_all(d).unwrap();
    }
    /// Run by the test below, in a process of its own.
    #[test]
    fn started_as_a_test() { if std::env::var_os("WOKE_HOME_TRIES").is_some() { check(); println!("went on in {}", at(ROAMING).unwrap().display()) } }
    #[test]
    fn test_alone_never_starts_as_the_player() {
        let d = dir("alone");
        let go = |args: &[&str], home: Option<&str>, kept: Option<&str>| {
            // The test runner takes a `--test` too, and does nothing else with it.
            let mut c = std::process::Command::new(std::env::current_exe().unwrap());
            c.args(["tests::started_as_a_test", "--exact", "--nocapture"]).args(args).env("WOKE_HOME_TRIES", "1").env_remove(HOME).env_remove(KEPT).env_remove("WOKE_APP_ID");
            for (n, v) in [(HOME, home), (KEPT, kept)] { if let Some(v) = v { c.env(n, d.join(v)); } }
            let out = c.output().unwrap();
            (out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
        };
        for (home, kept) in [(None, None), (Some("made"), None), (None, Some("kept"))] {
            let (code, said, wrong) = go(&[TEST], home, kept);
            assert_eq!(code, Some(REFUSED), "{home:?} {kept:?}: {said}");
            assert!(said.contains("Stopped: a test would have used the real user's folders") && wrong.contains(KNOWS_TEST) && !said.contains("went on"));
        }
        let (code, said, _) = go(&[TEST], Some("made"), Some("kept"));
        assert!(code == Some(0) && said.contains(&format!("went on in {}", d.join("made").join(ROAMING).display())), "{said}");
        std::fs::remove_dir_all(d).unwrap();
    }
    #[cfg(unix)]
    #[test]
    fn a_link_to_the_real_one_is_the_real_one() {
        let d = dir("link");
        std::os::unix::fs::symlink(d.join("user"), d.join("looks-made-up")).unwrap();
        assert!(Run { home: Some(d.join("looks-made-up")), ..good(&d) }.wrong().unwrap().contains("real folder"));
        std::fs::remove_dir_all(d).unwrap();
    }
    /// Windows' list of apps, start with Windows, the note for the next sign-in: the installer opens all
    /// of them in one file, and each function there asks `key` for the place (or `saved`, `own`, which do).
    #[test]
    fn the_installer_asks_for_every_key() {
        let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../install/src/win/place.rs")).unwrap();
        let mut functions: Vec<String> = vec![];
        for l in text.lines().filter(|l| !l.trim_start().starts_with("//")) {
            if l.starts_with("pub fn ") || l.starts_with("fn ") { functions.push(String::new()) }
            if let Some(f) = functions.last_mut() { *f += l; f.push('\n') }
        }
        // These get the whole place from whoever calls them.
        let given = ["pub fn text(", "fn copy_key(", "fn has_key("];
        let opens: Vec<&String> = functions.iter().filter(|f| ["HKEY_CURRENT_USER", "copy_key(", "has_key("].iter().any(|a| f.contains(a)) && !given.iter().any(|g| f.starts_with(g))).collect();
        assert!(opens.len() >= 10 && given.iter().all(|g| functions.iter().any(|f| f.starts_with(g))), "{}", opens.len());
        for f in opens { assert!(f.contains("woke_home::key(") || f.contains("saved(over)"), "{f}") }
    }
    /// A new place that asks Windows for a folder comes past this crate first.
    #[test]
    fn nobody_else_asks_windows() {
        const ASKS: [&str; 10] = ["SHGetKnownFolderPath(", "SHGetFolderPath", "HKEY_CURRENT_USER", "\"USERPROFILE\"", "\"LOCALAPPDATA\"", "\"APPDATA\"", "\"HOMEPATH\"", "\"ProgramFiles", "ExpandEnvironmentStrings", "home_dir("];
        // The table in README.md.
        const KNOWN: [&str; 11] = ["made-up/src/lib.rs", "app/src/made_up.rs", "home/src/lib.rs", "app/src/paths.rs", "setup/src/windows.rs", "background/src/log/find.rs", "filter-ui/src/sound.rs", "pob/src/launch.rs", "install/src/win/mod.rs", "install/src/win/place.rs", "install/src/runtime.rs"];
        const NAME_ONLY: &str = "pages/src/desk.rs";
        fn walk(d: &Path, found: &mut Vec<PathBuf>) {
            for e in std::fs::read_dir(d).unwrap().flatten() { let p = e.path(); if p.is_dir() { walk(&p, found) } else if p.extension().is_some_and(|x| x == "rs") { found.push(p) } }
        }
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut files = vec![];
        for c in std::fs::read_dir(crates).unwrap().flatten() { if c.path().join("src").is_dir() { walk(&c.path().join("src"), &mut files) } }
        assert!(files.len() > 100);
        let mut new = vec![];
        for f in files {
            let name = f.strip_prefix(crates).unwrap().to_string_lossy().replace('\\', "/");
            let text = std::fs::read_to_string(&f).unwrap();
            if !KNOWN.contains(&name.as_str()) && name != NAME_ONLY && let Some(a) = ASKS.iter().find(|a| text.contains(**a)) { new.push(format!("{name}: {a}")) }
        }
        assert!(new.is_empty(), "add these to crates/home and its README: {new:?}");
    }
}
