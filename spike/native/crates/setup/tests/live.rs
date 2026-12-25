//! Native's own parts beside the pages: a change reaches them at once, nothing
//! waits for the disk, and nothing starts by itself.
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_setup::{Desk, Events, Game, Keys, Places, Setup};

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
    fn log(&self, line: &str) {
        self.0.lock().unwrap().push(("log".into(), line.into()));
    }
}
fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("woke-setup-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}
/// Up to date settings with these in them.
fn all(game: Game, with: Value) -> Value {
    let mut v = woke_settings::Book::of(game).default.clone();
    v.as_object_mut().unwrap().extend(with.as_object().unwrap().clone());
    match woke_settings::upgrade::read(game, v, 0) {
        woke_settings::upgrade::Found::Now { value, .. } => value,
        other => panic!("{other:?}"),
    }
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

/// The overlay saves the settings it holds while the setup window has just saved its own.
#[test]
fn a_save_from_an_older_copy_keeps_what_was_saved_since() {
    let kept = folder("over");
    let (a, _) = app(&kept);
    let all = |league: &str, size: u32| all(Game::Poe1, json!({ "leagueId": league, "fontSize": size }));
    a.replace(&all("Standard", 16).to_string(), false, true);
    let had = a.settings();
    a.replace(&all("Mirage", 16).to_string(), false, true);
    assert_eq!(*a.save_since(&had, &all("Standard", 20)), all("Mirage", 20));
    assert_eq!(*a.settings(), all("Mirage", 20));
    // It still holds the old league when it saves again.
    a.save_since(&Arc::new(all("Standard", 20)), &all("Standard", 22));
    assert_eq!(*a.settings(), all("Mirage", 22));
    // Nobody else saved: as it is.
    a.save_since(&Arc::new(all("Mirage", 22)), &all("Keepers", 16));
    assert_eq!(*a.settings(), all("Keepers", 16));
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
    let text = |size: u32| all(Game::Poe2, json!({ "fontSize": size })).to_string();
    // From a page, from a page that keeps quiet about it, and from a native window.
    a.event("CLIENT->MAIN::save-config", &json!({ "contents": text(20), "isTemporary": false }));
    a.event("CLIENT->MAIN::save-config", &json!({ "contents": text(21), "isTemporary": false, "quiet": true }));
    a.change(|v| v["fontSize"] = 22.into());
    assert_eq!(*seen.lock().unwrap(), [20, 21, 22]);
    let told: Vec<_> = heard.0.lock().unwrap().iter().filter(|(n, _)| n == "MAIN->CLIENT::config-changed").map(|(_, p)| p["contents"].clone()).collect();
    assert_eq!(told, [text(20), text(22)]);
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
    a.replace(&big.to_string(), false, false);
    let save = from.elapsed();
    println!("{} KB: first {first:?}, each look {look:?}, a save returns after {save:?}", big.to_string().len() / 1024);
    assert!(first < Duration::from_millis(500) && look < Duration::from_micros(50) && save < Duration::from_millis(200));
    a.store_flushed();
    let _ = std::fs::remove_dir_all(kept);
}

fn on_disk(kept: &std::path::Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(kept.join("apt-data/config.json")).unwrap()).unwrap()
}

#[test]
fn log_keys_is_off_at_every_start() {
    for game in [Game::Poe1, Game::Poe2] {
        let kept = folder(&format!("keys-{game:?}"));
        std::fs::create_dir_all(kept.join("apt-data")).unwrap();
        // As an older version, a backup or today's app left it.
        let with = |on: bool, league: &str| all(game, json!({ "logKeys": on, "league": league }));
        let old = &with(true, "Mirage").to_string();
        std::fs::write(kept.join("apt-data/config.json"), old).unwrap();
        let (a, heard) = app(&kept);
        a.start(&[game]);
        assert_eq!(*a.settings(), with(false, "Mirage"));
        let page = |a: &Setup| serde_json::from_str::<Value>(a.host_state(Value::Null)["contents"].as_str().unwrap()).unwrap();
        assert_eq!(page(&a)["logKeys"], false);
        // Turned on again it works, for every window of this run, and a page that loads anew has it.
        a.replace(old, false, false);
        assert_eq!(a.settings()["logKeys"], true);
        let told = heard.0.lock().unwrap().iter().rfind(|(n, _)| n == "MAIN->CLIENT::config-changed").unwrap().1["contents"].clone();
        assert_eq!(told, **old, "a page knows its own save by its text");
        a.store_flushed();
        assert_eq!(on_disk(&kept), with(false, "Mirage"), "no start finds it on");
        assert_eq!(page(&a)["logKeys"], true);
        a.replace(&with(true, "Standard").to_string(), false, false);
        assert_eq!(a.settings()["logKeys"], true, "another setting leaves it on");
        a.store_flushed();
        drop(a);
        // The next start, also after a crash: nothing was said at the end.
        let (b, _) = app(&kept);
        b.start(&[game]);
        assert_eq!((b.settings()["logKeys"].clone(), b.settings()["league"].clone()), (false.into(), "Standard".into()));
        let _ = std::fs::remove_dir_all(kept);
    }
}

#[test]
fn another_device_or_an_old_tab_cannot_turn_log_keys_on() {
    for game in [Game::Poe1, Game::Poe2] {
        let kept = folder(&format!("keys-afar-{game:?}"));
        let (a, heard) = app(&kept);
        a.start(&[game]);
        let with = |on: bool, league: &str| all(game, json!({ "logKeys": on, "league": league }));
        let all = |on: bool, league: &str| with(on, league).to_string();
        let said = || heard.0.lock().unwrap().iter().filter(|(n, l)| n == "log" && l.as_str().unwrap().contains("Log keys stays off: why")).count();
        for quiet in [false, true] {
            let saved = a.save_from(&all(true, "Mirage"), false, quiet, Keys::Stay("why")).unwrap();
            assert_eq!((&*saved, &*a.settings()), (&with(false, "Mirage"), &*saved), "the rest is saved");
        }
        assert_eq!(said(), 2);
        // Anything else goes in as it was sent.
        assert!(a.save_from(&all(false, "Standard"), false, false, Keys::Stay("why")).is_none());
        // On at the PC: another device's save of something else leaves it so, and may turn it off.
        assert!(a.save_from(&all(true, "Standard"), false, false, Keys::AsSaid).is_none());
        assert!(a.save_from(&all(true, "Mirage"), false, false, Keys::Stay("why")).is_none());
        assert_eq!((a.settings()["logKeys"].clone(), a.settings()["league"].clone()), (true.into(), "Mirage".into()));
        a.save_from(&all(false, "Mirage"), false, false, Keys::Stay("why"));
        assert_eq!(a.settings()["logKeys"], false);
        // It held the old settings, and saves them whole.
        assert!(a.save_from(&all(true, "Mirage"), false, false, Keys::Stay("why")).is_some());
        assert_eq!((a.settings()["logKeys"].clone(), said()), (false.into(), 3));
        a.before_quit();
        let _ = std::fs::remove_dir_all(kept);
    }
}

/// The other game's keys are never shown for this one, also when it has no file yet.
#[test]
fn each_game_has_its_own_keys() {
    use woke_setup::game_config::{GameConfig, Places};
    let at = folder("keys");
    let of = |g| if g == Game::Poe2 { "Path of Exile 2/poe2_production_Config.ini" } else { "Path of Exile/production_Config.ini" };
    for (one, two) in [(Game::Poe1, Game::Poe2), (Game::Poe2, Game::Poe1)] {
        let _ = std::fs::remove_dir_all(&at);
        let file = at.join("My Games").join(of(one));
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "[ACTION_KEYS]\nopen_map=77\n").unwrap();
        let (places, c) = (Places { documents: at.clone(), home: at.clone() }, GameConfig::new(Arc::new(Heard::default())));
        c.read("", &places, one);
        assert_eq!(c.binds().len(), 1, "{one:?}");
        c.read("", &places, two);
        assert!(c.binds().is_empty() && c.path().is_none(), "{two:?}");
        c.read("", &places, one);
        assert_eq!(c.binds().len(), 1);
    }
    let _ = std::fs::remove_dir_all(at);
}

/// The overlay, the setup window and a browser tab each hold a copy, and hear of each
/// other's saves a moment late.
#[test]
fn a_save_never_takes_back_what_another_window_changed() {
    for (game, league) in [(Game::Poe1, "league"), (Game::Poe2, "poe2")] {
        let kept = folder(&format!("both-{game:?}"));
        let (a, heard) = app(&kept);
        a.start(&[game]);
        let first = a.settings();
        let changed = |f: &dyn Fn(&mut Value)| { let mut v = (*first).clone(); f(&mut v); v };
        let widget = first["widgets"][0]["wmId"].clone();
        assert!(widget.is_i64());
        // All three from the same copy.
        let setup = changed(&|v| { v["woke"]["off"] = json!(["campaign"]); v["woke"][league] = json!({ "picked": "Mirage" }) });
        let overlay = changed(&|v| { v["fontSize"] = 21.into(); v["widgets"][0]["moved"] = 5.into() });
        let tab = changed(&|v| v["widgets"][0]["note"] = "x".into());
        a.save_since(&first, &setup);
        a.save_since(&first, &overlay);
        let now = a.save_since(&first, &tab);
        let whole = |v: &Value| {
            assert_eq!(v["woke"]["off"], json!(["campaign"]));
            assert_eq!(v["woke"][league]["picked"], "Mirage");
            assert_eq!(v["fontSize"], 21);
            assert_eq!((&v["widgets"][0]["wmId"], &v["widgets"][0]["moved"], &v["widgets"][0]["note"]), (&widget, &json!(5), &json!("x")));
        };
        whole(&now);
        assert!(Arc::ptr_eq(&now, &a.settings()));
        // The overlay hasn't heard yet and saves again: only what is new in its own copy counts.
        let had = Arc::new(overlay.clone());
        let mut again = overlay;
        again["fontSize"] = 16.into();
        let now = a.save_since(&had, &again);
        assert_eq!((&now["fontSize"], &now["woke"]["off"]), (&json!(16), &json!(["campaign"])));
        // Taking something back works too.
        let mut back = (*now).clone();
        back["woke"]["off"] = json!([]);
        assert_eq!(a.save_since(&now, &back)["woke"]["off"], json!([]));
        a.store_flushed();
        let file: Value = serde_json::from_str(&std::fs::read_to_string(kept.join("apt-data/config.json")).unwrap()).unwrap();
        assert_eq!(file, *a.settings());
        assert!(!heard.0.lock().unwrap().iter().any(|e| e.0 == "MAIN->CLIENT::config-changed"), "who tells whom is the app's");
        let _ = std::fs::remove_dir_all(kept);
    }
}

#[test]
fn saves_at_the_same_moment_all_count() {
    let kept = folder("same-moment");
    let (a, _) = app(&kept);
    a.start(&[Game::Poe1]);
    let first = a.settings();
    std::thread::scope(|s| {
        for n in 0..8 {
            let (a, first) = (&a, &first);
            s.spawn(move || {
                let (mut had, mut mine) = (first.clone(), (**first).clone());
                for i in 1..=20 {
                    mine["woke"][format!("holder{n}")] = i.into();
                    a.save_since(&had, &mine);
                    had = Arc::new(mine.clone());
                }
            });
        }
    });
    let now = a.settings();
    for n in 0..8 { assert_eq!(now["woke"][format!("holder{n}")], 20, "{n}") }
    a.store_flushed();
    let _ = std::fs::remove_dir_all(kept);
}
