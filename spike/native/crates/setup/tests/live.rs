//! Native's own parts beside the pages: a change reaches them at once, nothing
//! waits for the disk, and nothing starts by itself.
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_setup::{Desk, Events, Game, Places, Setup};

struct Quiet;
impl Desk for Quiet {
    fn places(&self) -> Places {
        Places::default()
    }
    fn version(&self) -> String {
        "0".into()
    }
}
#[derive(Default)]
struct Heard(Mutex<Vec<(String, Value)>>);
impl Events for Heard {
    fn send(&self, name: &str, payload: Value) {
        self.0.lock().unwrap().push((name.into(), payload));
    }
}
fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("woke-setup-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}
fn app(kept: &PathBuf) -> (Arc<Setup>, Arc<Heard>) {
    let heard = Arc::new(Heard::default());
    (Setup::new(kept, Arc::new(Quiet), heard.clone()), heard)
}

#[test]
fn both_games_start_with_todays_defaults() {
    for game in [Game::Poe1, Game::Poe2] {
        let kept = folder(&format!("new-{game:?}"));
        let (a, _) = app(&kept);
        assert!(!kept.exists(), "opening writes nothing");
        assert_eq!(a.start(&[game]), game);
        assert_eq!(*a.settings(), woke_settings::Book::of(game).default);
        assert!(!kept.join("apt-data/config.json").exists());
        let _ = std::fs::remove_dir_all(kept);
    }
}

/// The other game, in the same run, has a settings file of its own.
#[test]
fn a_change_of_games_reads_the_other_games_file() {
    struct There(PathBuf);
    impl Desk for There {
        fn places(&self) -> Places {
            Places { documents: self.0.clone(), home: self.0.join("home") }
        }
        fn version(&self) -> String {
            "0".into()
        }
    }
    let kept = folder("both-files");
    let files = [(Game::Poe1, "My Games/Path of Exile/production_Config.ini", "65"), (Game::Poe2, "My Games/Path of Exile 2/poe2_production_Config.ini", "66")];
    for (_, at, key) in files {
        std::fs::create_dir_all(kept.join(at).parent().unwrap()).unwrap();
        std::fs::write(kept.join(at), format!("[ACTION_KEYS]\nopen_map={key}\n")).unwrap();
    }
    let a = Setup::new(&kept, Arc::new(There(kept.clone())), Arc::new(Heard::default()));
    for i in [0, 1, 0] {
        let (game, at, key) = files[i];
        a.playing(game);
        a.read_game_config();
        a.game_started();
        assert_eq!(a.game_config().path().map(PathBuf::from), Some(kept.join(at)));
        assert_eq!(a.game_config().binds()[0].hotkey, if key == "65" { "A" } else { "B" });
    }
    // One that isn't there: nothing of the first game stays.
    std::fs::remove_file(kept.join(files[1].1)).unwrap();
    a.playing(Game::Poe2);
    a.read_game_config();
    a.game_started();
    assert!(a.game_config().path().is_none() && a.game_config().binds().is_empty());
    let _ = std::fs::remove_dir_all(kept);
}

#[test]
fn a_change_reaches_everyone_at_once() {
    let kept = folder("live");
    let (a, heard) = app(&kept);
    a.start(&[Game::Poe2]);
    let seen: Arc<Mutex<Vec<Value>>> = Arc::default();
    let (to, me) = (seen.clone(), Arc::downgrade(&a));
    a.on_settings(move |v| {
        // Asking again from inside is fine, and already the new one.
        assert_eq!(*me.upgrade().unwrap().settings(), **v);
        to.lock().unwrap().push(v["fontSize"].clone());
    });
    // From a page, from a page that keeps quiet about it, and from a native window.
    a.event("CLIENT->MAIN::save-config", &json!({ "contents": r#"{"widgets":[],"fontSize":20}"#, "isTemporary": false }));
    a.event("CLIENT->MAIN::save-config", &json!({ "contents": r#"{"widgets":[],"fontSize":21}"#, "isTemporary": false, "quiet": true }));
    a.change(|v| v["fontSize"] = 22.into());
    assert_eq!(*seen.lock().unwrap(), [20, 21, 22]);
    let told: Vec<_> = heard.0.lock().unwrap().iter().filter(|(n, _)| n == "MAIN->CLIENT::config-changed").map(|(_, p)| p["contents"].clone()).collect();
    assert_eq!(told, [r#"{"widgets":[],"fontSize":20}"#, r#"{"widgets":[],"fontSize":22}"#]);
    a.before_quit();
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(kept.join("apt-data/config.json")).unwrap()).unwrap();
    assert_eq!(saved["fontSize"], 22);
    let _ = std::fs::remove_dir_all(kept);
}

#[test]
fn changes_from_many_threads_all_count() {
    let kept = folder("many");
    let (a, _) = app(&kept);
    a.start(&[Game::Poe1]);
    std::thread::scope(|s| {
        for t in 0..8 {
            let a = &a;
            s.spawn(move || (0..25).for_each(|i| a.change(|v| v[format!("t{t}-{i}")] = true.into())));
        }
    });
    a.store_flushed();
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(kept.join("apt-data/config.json")).unwrap()).unwrap();
    assert_eq!(saved.as_object().unwrap().keys().filter(|k| k.starts_with('t') && k.contains('-')).count(), 200);
    let _ = std::fs::remove_dir_all(kept);
}

/// crates/background changes the stash reader's switches in the same file.
#[test]
fn the_stash_readers_switches_are_not_overwritten() {
    let kept = folder("reader");
    let (a, _) = app(&kept);
    a.start(&[Game::Poe1]);
    let file = kept.join("apt-data/woke-app.json");
    let mut v: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    for (k, on) in [("stashReader", false), ("stashReaderChosen", true), ("stashSignedIn", true), ("poe2StashSync", true), ("experimental", true)] {
        v[k] = on.into();
    }
    v["poe2StashExclude"] = json!(["gem"]);
    v["poe2StashExcludeChosen"] = true.into();
    std::fs::write(&file, v.to_string()).unwrap();
    assert_eq!(a.answer("setup-prefs", &Value::Null).unwrap().unwrap()["stashSignedIn"], true);
    a.answer("setup-prefs-set", &json!({ "autoUpdate": false, "stashReader": true })).unwrap().unwrap();
    let now: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    v["autoUpdate"] = false.into();
    assert_eq!(now, v);
    let _ = std::fs::remove_dir_all(kept);
}

/// Reading a real player's settings once, and each look after that, which is
/// what a price check would do. Printed; the limits only catch a slip.
#[test]
fn quick() {
    let kept = folder("quick");
    let mut big = woke_settings::Book::of(Game::Poe1).default.clone();
    big["filler"] = Value::from_iter((0..4000).map(|i| json!({ "id": i, "name": "a saved search with a name", "on": true })));
    std::fs::create_dir_all(kept.join("apt-data")).unwrap();
    std::fs::write(kept.join("apt-data/config.json"), big.to_string()).unwrap();
    let from = Instant::now();
    let (a, _) = app(&kept);
    a.start(&[Game::Poe1]);
    a.settings();
    let first = from.elapsed();
    let from = Instant::now();
    (0..10_000).for_each(|_| drop(a.settings()));
    let look = from.elapsed() / 10_000;
    let from = Instant::now();
    a.save(&big.to_string(), false, false);
    let save = from.elapsed();
    println!("{} KB: first {first:?}, each look {look:?}, a save returns after {save:?}", big.to_string().len() / 1024);
    assert!(first < Duration::from_millis(500) && look < Duration::from_micros(50) && save < Duration::from_millis(200));
    a.store_flushed();
    let _ = std::fs::remove_dir_all(kept);
}
