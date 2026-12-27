//! Old, damaged and newer settings files as a whole, against today's app with the same
//! (goldens/upgrade): what the settings are then, what is said, and what is left on the disk.
use serde_json::{Value, json};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use woke_setup::{Desk, Events, Game, Places, Setup, files};

struct Quiet;
impl Desk for Quiet {
    fn places(&self) -> Places { Places::default() }
    fn version(&self) -> String { "0".into() }
}
#[derive(Default)]
struct Heard(Mutex<Vec<String>>);
impl Events for Heard {
    fn send(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) { self.0.lock().unwrap().push(line.into()) }
}
struct Folder(PathBuf);
impl Folder {
    fn new(name: &str) -> Folder {
        let d = std::env::temp_dir().join(format!("woke-setup-upgrade-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("apt-data")).unwrap();
        Folder(d)
    }
    fn put(&self, name: &str, text: &str) { std::fs::write(self.0.join("apt-data").join(name), text).unwrap() }
    fn get(&self, name: &str) -> Option<String> { std::fs::read_to_string(self.0.join("apt-data").join(name)).ok() }
    /// Every file but the app's own switches, with the time in a name left out.
    fn all(&self) -> std::collections::BTreeMap<String, String> {
        let mut all = std::collections::BTreeMap::new();
        for e in std::fs::read_dir(self.0.join("apt-data")).unwrap().flatten().filter(|e| e.file_name() != "woke-app.json") {
            let name = e.file_name().into_string().unwrap();
            let mut name = name.split(|c: char| c.is_ascii_digit()).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("N");
            // Two copies kept a moment apart are two.
            while all.contains_key(&name) { name.push('+') }
            all.insert(name, std::fs::read_to_string(e.path()).unwrap());
        }
        all
    }
    fn start(&self, game: Game) -> Arc<Setup> {
        let a = Setup::new(&self.0, Arc::new(Quiet), Arc::new(Heard::default()));
        a.start(&[game]);
        a
    }
}
impl Drop for Folder { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

fn lines(name: &str) -> Vec<Value> {
    let mut text = String::new();
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../goldens/upgrade/files-{name}.ndjson.gz"));
    flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap()).read_to_string(&mut text).unwrap();
    text.lines().map(|l| files::parse(l).unwrap()).collect()
}
fn plain(v: &Value) -> Value {
    let mut v = v.clone();
    for w in v["widgets"].as_array_mut().unwrap() { if w["wmType"] == "woke-stacked-decks" { w["seenUntil"] = 0.into() } }
    // The Expedition Solver's easier keys are this app's own (settings/tests/upgrade.rs).
    for w in v["widgets"].as_array_mut().unwrap().iter_mut().filter(|w| w["wmType"] == "woke-runeshape-scan") {
        if w.as_object_mut().unwrap().shift_remove("keysJX").is_none() { continue }
        assert_eq!((&w["hotkey"], &w["carryHotkey"]), (&json!("Alt + J"), &json!("Alt + X")));
        (w["hotkey"], w["carryHotkey"]) = (Value::Null, "Alt + U".into());
    }
    if v["woke"].is_null() { v.as_object_mut().unwrap().shift_remove("woke"); }
    v
}

fn differs(a: &Value, b: &Value) -> String {
    let (x, y) = (a.as_object().unwrap(), b.as_object().unwrap());
    let kinds = |v: &Value| v["widgets"].as_array().unwrap().iter().map(|w| w.to_string()).collect::<Vec<_>>();
    let only = |a: &Value, b: &Value| kinds(a).into_iter().filter(|k| !kinds(b).contains(k)).map(|k| format!("{k:.300}")).collect::<Vec<_>>();
    let keys: Vec<_> = x.keys().chain(y.keys()).filter(|k| *k != "widgets" && x.get(*k) != y.get(*k)).map(|k| format!("{k}: {:?} / {:?}", x.get(k), y.get(k))).collect();
    format!("{keys:?}, windows only here {:?}, only there {:?}", only(a, b), only(b, a))
}

/// Files with every kind of backup beside them, and others with a good one.
const EVERY: [&str; 2] = ["cut in the middle", "missing"];
const GOOD: [&str; 12] = ["good", "empty", "no windows", "no window at all", "zeros", "a mark in front", "half an emoji", "older", "newer", "unsaid", "without the price check", "switches damaged"];

fn check(name: &str, game: Game) {
    let all: Vec<Value> = lines(name).into_iter().filter(|c| EVERY.iter().any(|n| c["name"] == *n) || c["beside"] == "good" && GOOD.iter().any(|n| c["name"] == *n)).collect();
    assert_eq!(all.len(), EVERY.len() * 4 + GOOD.len());
    let mut wrong = vec![];
    let mut better = 0;
    for (i, case) in all.iter().enumerate() {
        let what = format!("{} (backup {})", case["name"], case["beside"]);
        let f = Folder::new(&format!("{name}-{i}"));
        if let Some(t) = case["contents"].as_str() { f.put("config.json", t) }
        if let Some(t) = case["backup"].as_str() { f.put("config.backup.json", t) }
        let a = f.start(game);
        let now = a.settings();
        let mut mine = plain(&now);
        // A new player's have no switches in the file before the first save.
        let today = plain(&case["after"]);
        if today["woke"].is_null() { mine.as_object_mut().unwrap().shift_remove("woke"); }
        let mut said = a.notice();
        let mut want = (today, case["notice"].as_str());
        if want.1 == Some("upgrade-failed") && said.is_none() && ["\"without the price check\"", "\"no window at all\""].contains(&&*case["name"].to_string()) {
            // Put back, and everything else stays the player's.
            assert_eq!(now["accountName"], "Made up");
            better += 1;
            (mine, said) = (want.0.clone(), want.1);
        }
        // Off by when today's page hears of the game.
        if let Some(off) = want.0.pointer_mut("/woke/off").and_then(Value::as_array_mut) { off.retain(|o| o != "stacked-decks") }
        let left: std::collections::BTreeMap<String, String> = serde_json::from_value(case["left"].clone()).unwrap();
        if mine != want.0 { wrong.push(format!("{what}: other settings: {}", differs(&mine, &want.0))) }
        if said != want.1 { wrong.push(format!("{what}: says {said:?}, today {:?}", want.1)) }
        if f.all() != left { wrong.push(format!("{what}: files {:?}, today {:?}", f.all().iter().map(|(k, v)| (k.clone(), v.len())).collect::<Vec<_>>(), left.iter().map(|(k, v)| (k, v.len())).collect::<Vec<_>>())) }

        // Whatever happens next, what was in the file is still on the disk.
        let was = f.get("config.json");
        a.edit(|v| v["fontSize"] = 33.into());
        assert_eq!(a.last_try(Duration::from_secs(5)), woke_setup::End::Saved);
        if let Some(t) = was && !f.all().values().any(|v| *v == t) { wrong.push(format!("{what}: the old file is gone")) }
        if let Some(t) = case["contents"].as_str() && !t.is_empty() && !f.all().values().any(|v| *v == t) { wrong.push(format!("{what}: what the player had is gone")) }
        // And a page that loads later in this run has them all.
        let page = files::parse(a.host_state(Value::Null)["contents"].as_str().unwrap()).unwrap();
        if page["fontSize"] != 33 { wrong.push(format!("{what}: a page doesn't get what was saved")) }
    }
    println!("{name}: {} whole files, {better} where native keeps more", all.len());
    assert!(wrong.is_empty(), "{} wrong\n{}", wrong.len(), wrong.join("\n"));
}
#[test] fn poe1() { check("poe1", Game::Poe1) }
#[test] fn poe2() { check("poe2", Game::Poe2) }

/// Settings from before the Craft window and the switches of today.
fn old() -> Value {
    let mut v = woke_settings::Book::of(Game::Poe1).default.clone();
    v["widgets"].as_array_mut().unwrap().retain(|w| w["wmType"] != "woke-craft");
    v["woke"] = json!({ "setupDone": true, "version": 3, "off": ["megalo"], "mine": { "kept": 1 } });
    v["ofLater"] = json!([1, { "two": null }]);
    v
}

#[test]
fn the_file_is_copied_once_before_it_is_first_written() {
    let f = Folder::new("once");
    let text = old().to_string();
    f.put("config.json", &text);
    let copies = |f: &Folder| { let mut l: Vec<_> = std::fs::read_dir(f.0.join("apt-data")).unwrap().flatten().filter(|e| e.file_name().to_str().unwrap().starts_with("config.before-upgrade-")).map(|e| std::fs::read_to_string(e.path()).unwrap()).collect(); l.sort(); l };
    let a = f.start(Game::Poe1);
    let now = a.settings();
    assert_eq!((&now["woke"]["version"], &now["woke"]["mine"], &now["ofLater"]), (&json!(5), &json!({ "kept": 1 }), &old()["ofLater"]));
    assert!(now["widgets"].as_array().unwrap().iter().any(|w| w["wmType"] == "woke-craft"));
    // Every page gets them as they are now, and only a save writes.
    assert_eq!(files::parse(a.host_state(Value::Null)["contents"].as_str().unwrap()).unwrap(), *now);
    assert_eq!(files::parse(a.host_state(Value::Null)["contents"].as_str().unwrap()).unwrap(), *now, "the second page too");
    assert_eq!((f.get("config.json"), copies(&f).len()), (Some(text.clone()), 0));
    for n in 1..4 { a.edit(|v| v["fontSize"] = (20 + n).into()); a.store_flushed(); }
    assert_eq!(copies(&f), [text.clone()]);
    drop(a);
    // The next start has nothing to do, and makes no copy.
    let saved = f.get("config.json").unwrap();
    let b = f.start(Game::Poe1);
    assert_eq!(*b.settings(), files::parse(&saved).unwrap());
    b.edit(|v| v["fontSize"] = 30.into());
    b.store_flushed();
    assert_eq!(copies(&f), [text]);
}

#[test]
fn the_other_games_steps_come_with_the_game() {
    let f = Folder::new("other");
    f.put("config.json", &old().to_string());
    let a = f.start(Game::Poe1);
    let has = |a: &Setup, kind: &str| a.settings()["widgets"].as_array().unwrap().iter().any(|w| w["wmType"] == kind);
    assert!(has(&a, "woke-essence-scan") && !has(&a, "woke-runeshape-scan"));
    let heard = Arc::new(Mutex::new(0));
    let h = heard.clone();
    a.on_settings(move |_| *h.lock().unwrap() += 1);
    a.playing(Game::Poe2);
    assert!(has(&a, "woke-runeshape-scan") && has(&a, "woke-essence-scan"));
    a.playing(Game::Poe1);
    a.playing(Game::Poe2);
    assert_eq!(*heard.lock().unwrap(), 1, "once, and never again");
}

#[test]
fn settings_that_cannot_be_used_never_take_the_place_of_good_ones() {
    let f = Folder::new("replace");
    f.put("config.json", &old().to_string());
    let a = f.start(Game::Poe1);
    let now = a.settings();
    for bad in ["", "{", "{\"configVersion\":18}", "{\"configVersion\":12,\"widgets\":[]}", "{\"configVersion\":19,\"widgets\":[]}"] {
        assert!(!a.replace(bad, false, true), "{bad}");
        assert_eq!(a.settings(), now);
        // The page that sent them hears what counts instead.
        assert_eq!(a.save_from(bad, false, true, woke_setup::Keys::AsSaid), Some(now.clone()));
    }
    // Nor while saving beside a file for another reason than that it's newer.
    let f = Folder::new("replace-beside");
    f.put("config.json", "{\"configVersion\":12,\"widgets\":[]}");
    let b = f.start(Game::Poe1);
    let now = b.settings();
    assert_eq!(b.notice(), Some("upgrade-failed"));
    assert!(!b.replace("{\"configVersion\":19,\"widgets\":[]}", false, true));
    assert_eq!(b.settings(), now);
    // An older one is brought up to date, whoever brings it.
    let mut older = old();
    older["fontSize"] = 27.into();
    assert!(a.replace(&older.to_string(), false, true));
    assert_eq!((&a.settings()["fontSize"], &a.settings()["woke"]["version"], &a.settings()["ofLater"]), (&json!(27), &json!(5), &older["ofLater"]));
}

/// The page's first ask and the game's window come at the same moment.
#[test]
fn a_change_of_games_during_the_first_load_counts() {
    for i in 0..3 {
        let f = Folder::new(&format!("race-{i}"));
        let mut v = old();
        v["filler"] = Value::from_iter((0..20_000).map(|n| json!({ "id": n })));
        f.put("config.json", &v.to_string());
        let a = f.start(Game::Poe1);
        std::thread::scope(|s| {
            s.spawn(|| a.settings());
            std::thread::sleep(Duration::from_millis(i * 12));
            a.playing(Game::Poe2);
        });
        assert!(a.settings()["widgets"].as_array().unwrap().iter().any(|w| w["wmType"] == "woke-runeshape-scan"), "{i}");
    }
}

/// The file can't be used in this run: the other game's tools come all the same, saved beside it.
#[test]
fn a_change_of_games_counts_while_saving_beside_the_file() {
    let held = "(held)";
    for (name, file) in [("beside-failed", json!({ "configVersion": 12, "widgets": [] }).to_string()), ("beside-unread", held.to_string())] {
        let f = Folder::new(name);
        let at = f.0.join("apt-data/config.json");
        if file == held { std::fs::create_dir(&at).unwrap(); std::fs::write(at.join("in use"), "").unwrap() } else { f.put("config.json", &file) }
        let a = f.start(Game::Poe1);
        a.edit(|v| v["fontSize"] = 21.into());
        assert_eq!(a.notice(), Some(if file == held { "unreadable" } else { "upgrade-failed" }));
        a.playing(Game::Poe2);
        a.store_flushed();
        let saved = files::parse(&f.get("config.json.tmp").unwrap()).unwrap();
        for v in [&*a.settings(), &saved] {
            assert!(v["fontSize"] == 21 && v["widgets"].as_array().unwrap().iter().any(|w| w["wmType"] == "woke-runeshape-scan"), "{name}");
        }
        if file == held { assert!(at.join("in use").is_file()) } else { assert_eq!(f.get("config.json").unwrap(), file) }
    }
    // One from a newer version isn't changed by this one's steps.
    let f = Folder::new("beside-newer");
    let newer = { let mut v = old(); v["configVersion"] = 19.into(); v };
    f.put("config.json", &newer.to_string());
    let a = f.start(Game::Poe1);
    let was = a.settings();
    a.playing(Game::Poe2);
    a.store_flushed();
    assert_eq!((a.settings(), a.notice(), f.get("config.json").unwrap(), f.get("config.json.tmp")), (was, Some("newer"), newer.to_string(), None));
}

/// An import or a page's whole settings, before anything here has read the file.
#[test]
fn settings_that_come_before_the_file_was_read() {
    let mut new = woke_settings::Book::of(Game::Poe1).default.clone();
    new["fontSize"] = 31.into();
    let newer = { let mut v = old(); v["configVersion"] = 19.into(); v };
    for (name, file, stays) in [("first-old", old().to_string(), false), ("first-newer", newer.to_string(), true), ("first-broken", "{\"widgets\":[".to_string(), false)] {
        let f = Folder::new(name);
        f.put("config.json", &file);
        let a = Setup::new(&f.0, Arc::new(Quiet), Arc::new(Heard::default()));
        assert!(a.replace(&new.to_string(), false, true));
        a.store_flushed();
        assert_eq!(a.settings()["fontSize"], 31);
        // By name: the backup has an old one's text too, but only until the next.
        let at = match name { "first-old" => "config.before-upgrade-", "first-broken" => "config.broken-", _ => "config.json" };
        assert!(f.all().iter().any(|(k, t)| k.starts_with(at) && *t == file), "{name}: {:?}", f.all().keys());
        assert_eq!(f.get("config.json").unwrap() == file, stays, "{name}");
    }
    // What a page then changes in the newer one's settings is saved too, beside it.
    let f = Folder::new("newer-page");
    f.put("config.json", &newer.to_string());
    let a = f.start(Game::Poe1);
    let mut page = files::parse(a.host_state(Value::Null)["contents"].as_str().unwrap()).unwrap();
    page["fontSize"] = 32.into();
    a.event("CLIENT->MAIN::save-config", &json!({ "contents": page.to_string(), "isTemporary": false }));
    a.store_flushed();
    assert_eq!((a.settings()["fontSize"].clone(), a.settings()["configVersion"].clone(), f.get("config.json").unwrap()), (json!(32), json!(19), newer.to_string()));
    assert_eq!(files::parse(&f.get("config.json.tmp").unwrap()).unwrap()["fontSize"], 32);
}

/// A page may read it: it is no damaged file, so it isn't set aside as one, nor written over.
#[test]
fn a_file_too_deep_to_read_stays() {
    let f = Folder::new("deep");
    let text = old().to_string().replacen('{', &format!("{{\"deep\":{}{},", "[".repeat(200), "]".repeat(200)), 1);
    f.put("config.json", &text);
    let a = f.start(Game::Poe1);
    assert_eq!((a.settings()["accountName"].clone(), a.notice()), (json!(""), Some("upgrade-failed")));
    a.edit(|v| v["fontSize"] = 20.into());
    a.store_flushed();
    assert_eq!((f.get("config.json"), a.settings()["fontSize"].clone()), (Some(text), json!(20)));
}

/// Its last run was the first of this version, and never got to write or copy the file.
#[test]
fn what_waited_beside_an_old_file_does_not_cover_it() {
    let f = Folder::new("beside");
    f.put("config.json", &old().to_string());
    std::thread::sleep(Duration::from_millis(30));
    let mut newer = woke_settings::Book::of(Game::Poe1).default.clone();
    newer["fontSize"] = 28.into();
    f.put("config.unsaved.json", &newer.to_string());
    let a = f.start(Game::Poe1);
    assert_eq!(a.settings()["fontSize"], 28);
    assert!(f.all().values().any(|t| *t == old().to_string()), "{:?}", f.all().keys());

    // Nor the backup, when that is all there is.
    let f = Folder::new("beside-backup");
    f.put("config.backup.json", &old().to_string());
    f.put("config.unsaved.json", &newer.to_string());
    let a = f.start(Game::Poe1);
    assert_eq!(a.settings()["fontSize"], 28);
    assert!(f.all().iter().any(|(k, t)| k.starts_with("config.before-upgrade") && *t == old().to_string()), "{:?}", f.all().keys());

    // Nor one that is damaged, or that can't be read just then (a folder is in its place).
    for held in [false, true] {
        let f = Folder::new(if held { "beside-held" } else { "beside-damaged" });
        let was = if held { old().to_string() } else { "{\"widgets\":[{".to_string() };
        let (at, aside) = (f.0.join("apt-data/config.json"), f.0.join("aside.json"));
        std::fs::write(if held { &aside } else { &at }, &was).unwrap();
        if held { std::fs::create_dir(&at).unwrap(); std::fs::write(at.join("in use"), "").unwrap() }
        std::thread::sleep(Duration::from_millis(30));
        f.put("config.unsaved.json", &newer.to_string());
        let a = f.start(Game::Poe1);
        assert_eq!(a.settings()["fontSize"], 28);
        if held { std::fs::remove_dir_all(&at).unwrap(); std::fs::rename(&aside, &at).unwrap() }
        a.edit(|v| v["fontSize"] = 29.into());
        assert_eq!(a.last_try(Duration::from_secs(5)), woke_setup::End::Saved);
        assert_eq!(files::parse(&f.get("config.json").unwrap()).unwrap()["fontSize"], 29);
        assert!(f.all().iter().any(|(k, t)| k.starts_with("config.before-upgrade") && *t == was), "{held}: {:?}", f.all().iter().map(|(k, t)| (k.clone(), t.chars().take(40).collect::<String>())).collect::<Vec<_>>());
    }
}
