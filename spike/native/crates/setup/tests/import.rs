//! Bringing over today's settings, on made-up folders only. Every test also
//! checks that the folder it came from is exactly as it was.
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use woke_setup::{Desk, Game, Places, Setup, catch_up, import, takeover};

struct Folder(PathBuf);
impl Folder {
    fn new(name: &str) -> Folder {
        let d = std::env::temp_dir().join(format!("woke-import-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Folder(d)
    }
    fn put(&self, at: &str, text: impl AsRef<[u8]>) {
        let p = self.0.join(at);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    fn text(&self, at: &str) -> Option<String> {
        std::fs::read_to_string(self.0.join(at)).ok()
    }
    fn json(&self, at: &str) -> Value {
        serde_json::from_str(&self.text(at).unwrap_or("null".into())).unwrap()
    }
    /// Every file: what is in it, when it was last changed, and its rights.
    fn all(&self) -> BTreeMap<String, String> {
        fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, String>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let (p, m) = (e.path(), std::fs::symlink_metadata(e.path()).unwrap());
                let name = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                let what = if m.is_file() { format!("{:?}", std::fs::read(&p)) } else { "-".into() };
                out.insert(name, format!("{what} {:?} {:?}", m.modified().unwrap(), m.permissions()));
                if m.is_dir() {
                    walk(root, &p, out);
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(&self.0, &self.0, &mut out);
        out
    }
    fn names(&self) -> Vec<String> {
        self.all().into_keys().collect()
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Quiet;
impl Desk for Quiet {
    fn places(&self) -> Places {
        Places::default()
    }
    fn version(&self) -> String {
        "0".into()
    }
}
fn app(kept: &Folder) -> Arc<Setup> {
    Setup::new(&kept.0, Arc::new(Quiet), Arc::new(|_: &str, _: Value| {}))
}

/// What a player of both games has, with the login's files as Chromium keeps them.
fn player(name: &str) -> (Folder, String) {
    let f = Folder::new(name);
    let mut config = woke_settings::Book::of(Game::Poe1).default.clone();
    config["woke"]["setupDone"] = true.into();
    config["league"] = "Made up \u{1f600}".into();
    let widgets = config["widgets"].as_array_mut().unwrap();
    widgets.retain(|w| w["wmType"] != "woke-loot-filter");
    widgets.push(json!({
        "wmId": 900, "wmType": "woke-loot-filter", "anchor": { "x": 1 }, "fieldsGame": "poe2",
        "presets": { "currency": { "on": true } }, "neversink": { "level": 3 }, "edits": [], "savedPricesAt": 1.5, "history": [1],
        "profiles": [{ "id": 1, "name": "Two" }], "activeProfile": 1,
        "byGame": { "poe1": { "presets": { "weights": { "on": true } }, "neversink": { "level": 5 }, "profiles": [{ "id": 1, "name": "One" }, { "id": 2, "name": "Other", "data": {} }], "activeProfile": 1 } }
    }));
    let text = serde_json::to_string(&config).unwrap();
    f.put("apt-data/config.json", &text);
    f.put("apt-data/config.backup.json", "{\"widgets\":[]}");
    f.put("apt-data/config.json.writing", "{half");
    f.put("apt-data/woke-app.json", json!({ "wizardShown": true, "autoUpdate": false, "stashReader": true, "stashReaderChosen": true, "stashSignedIn": true, "poe2StashSync": true, "game": "poe2", "gameChosen": true, "lastGame": "poe2" }).to_string());
    f.put("apt-data/woke-new-filters.json", "[1]");
    f.put("apt-data/cv-ocr/eng/data.bin", [0u8, 255, 7]);
    for d in ["woke-market", "woke-sessions", "woke-deck-sessions", "woke-trades", "woke-offer-history", "woke-death-recap", "woke-personal"] {
        f.put(&format!("{d}/one.json"), format!("\"{d}\""));
        f.put(&format!("{d}-poe2/deep/er/two.json"), format!("\"{d} 2\""));
    }
    f.put("woke-docs/loot-filter/history.json", "{\"timeline\":{\"steps\":[]},\"saves\":[]}");
    f.put("woke-docs/loot-filter/history-2.json", "{\"saves\":[]}");
    f.put("woke-docs/loot-filter/step-hold.json", "{\"league\":\"A\",\"p\":{\"x\":2},\"s\":{},\"h\":{}}");
    f.put("woke-docs/loot-filter/move-log.json", "[]");
    f.put("woke-docs/loot-filter-poe2/history.json", "{\"saves\":[]}");
    f.put("woke-docs/price-log/a.json", "1");
    f.put("woke-docs/price-log/a.json.tmp", "half");
    f.put("woke-docs/price-log/a.json.broken-1700000000000", "half");
    f.put("woke-character/x.json", "2");
    for secret in ["Network/Cookies", "Cookies", "Local State", "Local Storage/leveldb/1.ldb", "Partitions/x/Cookies", "Preferences", "lockfile", "Session Storage/2.ldb"] {
        f.put(secret, "MADE-UP-SECRET");
    }
    for own in ["live-data/items.json", "crash-reports/a.json", "rollback/setup.exe", "logs/x.log"] {
        f.put(own, "MADE-UP-OTHER");
    }
    (f, text)
}

#[test]
fn everything_comes_over_and_nothing_changes_there() {
    let (from, text) = player("all");
    let before = from.all();
    let kept = Folder::new("all-kept");
    assert_eq!(import::look(&from.0).unwrap(), import::Found { setup_done: true, widgets: serde_json::from_str::<Value>(&text).unwrap()["widgets"].as_array().unwrap().len(), poe2: true });
    assert!(kept.names().is_empty(), "looking writes nothing");

    let a = app(&kept);
    let out = a.bring_over(&from.0).unwrap();
    assert_eq!(from.all(), before);
    assert_eq!((out.left, out.kept_aside), (vec![], None));
    // This made-up storage isn't one, and that stops nothing.
    assert_eq!((out.looks, out.looks_problem.as_deref()), (0, Some("Its list of files is damaged.")));
    assert_eq!((a.page_script(), a.page_storage().len()), (None, 0));

    assert_eq!(kept.text("apt-data/config.json").unwrap(), text);
    for (name, _) in before.iter().filter(|(n, _)| n.starts_with("woke-") || n.contains("cv-ocr") || n.contains("new-filters")) {
        let half = name.ends_with(".tmp") || name.contains(".broken-");
        assert_eq!(kept.0.join(name).exists(), !half, "{name}");
        if !half && from.0.join(name).is_file() {
            assert_eq!(std::fs::read(kept.0.join(name)).unwrap(), std::fs::read(from.0.join(name)).unwrap(), "{name}");
        }
    }
    let tops: Vec<String> = std::fs::read_dir(&kept.0).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).filter(|n| !n.starts_with("woke-")).collect();
    assert!(tops.iter().all(|n| ["apt-data", "loot"].contains(&n.as_str())), "{tops:?}");
    assert!(kept.all().values().zip(kept.names()).all(|(_, n)| std::fs::read(kept.0.join(&n)).map_or(true, |b| !String::from_utf8_lossy(&b).contains("MADE-UP-"))));

    // Signed out, everything else as it was.
    let p = kept.json("apt-data/woke-app.json");
    assert_eq!((&p["stashSignedIn"], &p["stashReader"], &p["autoUpdate"], &p["poe2StashSync"], &p["game"]), (&json!(false), &json!(true), &json!(false), &json!(true), &json!("poe2")));

    // This run uses them at once.
    assert_eq!(a.start(&[]), Game::Poe2);
    assert_eq!(a.settings()["league"], "Made up \u{1f600}");
    assert!(!a.wants_setup(false));
    assert_eq!(a.answer("setup-prefs", &Value::Null).unwrap().unwrap()["migration"], "toolkit");
    assert_eq!(a.bring_over(&from.0).unwrap_err(), "The settings are already in use. Start the app again first.");
}

#[test]
fn the_loot_filter_of_each_game() {
    let (from, _) = player("filter");
    let kept = Folder::new("filter-kept");
    import::run(&from.0, &kept.0).unwrap();
    let (one, two) = (kept.json("loot/poe1/settings.json"), kept.json("loot/poe2/settings.json"));
    assert_eq!((&one["neversink"]["level"], &two["neversink"]["level"], &two["savedPricesAt"]), (&json!(5), &json!(3), &json!(1.5)));
    for v in [&one, &two] {
        assert!(["wmId", "wmType", "anchor", "byGame", "fieldsGame", "history"].iter().all(|k| v.get(k).is_none()));
    }
    // As the native filter reads its files.
    let read = |v: Value, g| woke_loot::profiles::Profiles::read(v, g);
    let p = read(one, woke_loot::tuning::Game::Poe1);
    assert_eq!((p.list().len(), p.settings().level, p.settings().presets.weights.on), (2, 5, true));
    assert_eq!(read(two, woke_loot::tuning::Game::Poe2).settings().level, 3);
    assert!(woke_loot::step_hold::StepHold::read(&kept.json("loot/poe1/hold.json")).is_some());
    for f in ["loot/poe1/history.json", "loot/poe1/history-2.json", "loot/poe1/move-log.json", "loot/poe2/history.json"] {
        assert!(kept.0.join(f).is_file(), "{f}");
    }

    // Never opened: a new player's filter, not an empty one.
    from.put("apt-data/config.json", json!({ "configVersion": 18, "widgets": [{ "wmType": "woke-loot-filter", "wmId": 1 }] }).to_string());
    let other = Folder::new("filter-new");
    import::run(&from.0, &other.0).unwrap();
    assert!(!other.0.join("loot").exists());
}

#[test]
fn what_was_here_is_kept_aside() {
    let (from, text) = player("aside");
    let kept = Folder::new("aside-kept");
    kept.put("apt-data/config.json", "{\"widgets\":[],\"mine\":1}");
    kept.put("apt-data/config.backup.json", "{\"widgets\":[],\"mine\":2}");
    kept.put("apt-data/other.json", "3");
    kept.put("woke-docs/mine.json", "4");
    kept.put("loot/poe1/settings.json", "{\"mine\":5}");
    kept.put("login.bin", "6");
    let aside = import::run(&from.0, &kept.0).unwrap().kept_aside.unwrap();
    let old = |at: &str| std::fs::read_to_string(aside.join(at)).unwrap();
    assert_eq!((old("apt-data/config.json"), old("apt-data/config.backup.json"), old("woke-docs/mine.json"), old("loot/poe1/settings.json")), ("{\"widgets\":[],\"mine\":1}".into(), "{\"widgets\":[],\"mine\":2}".into(), "4".into(), "{\"mine\":5}".into()));
    assert_eq!(kept.text("apt-data/config.json").unwrap(), text);
    assert_eq!((kept.text("apt-data/other.json"), kept.text("login.bin"), kept.text("woke-docs/mine.json"), kept.text("apt-data/config.backup.json")), (Some("3".into()), Some("6".into()), None, None));
}

#[test]
fn refuses_what_it_cannot_read_and_writes_nothing() {
    let v = |c: Value| c.to_string();
    let older = "Those settings are from an older version. Update today's app, start it once and try again.";
    let newer = "Those settings are from a newer version than this app knows.";
    let damaged = "The settings file there is damaged. Start today's app once: it puts its own copy back.";
    for (name, config, why) in [
        ("none", None, "There are no settings in that folder."),
        ("half", Some("{\"widgets\":[".to_string()), damaged),
        ("no-windows", Some(v(json!({ "configVersion": 18 }))), damaged),
        ("17", Some(v(json!({ "configVersion": 17, "widgets": [] }))), older),
        ("unset", Some(v(json!({ "widgets": [] }))), older),
        ("19", Some(v(json!({ "configVersion": 19, "widgets": [] }))), newer),
        ("woke-4", Some(v(json!({ "configVersion": 18, "widgets": [], "woke": { "version": 4 } }))), older),
        ("woke-unset", Some(v(json!({ "configVersion": 18, "widgets": [], "woke": {} }))), older),
        ("woke-6", Some(v(json!({ "configVersion": 18, "widgets": [], "woke": { "version": 6 } }))), newer),
    ] {
        let (from, kept) = (Folder::new(name), Folder::new(&format!("{name}-kept")));
        if let Some(c) = config {
            from.put("apt-data/config.json", c);
        }
        let before = from.all();
        assert_eq!(import::look(&from.0).unwrap_err(), why, "{name}");
        assert_eq!(import::run(&from.0, &kept.0).unwrap_err(), why, "{name}");
        assert_eq!(from.all(), before, "{name}");
        assert!(kept.names().is_empty(), "{name}: {:?}", kept.names());
    }
    // Before the first setup is finished there is no "woke" yet.
    let (from, kept) = (Folder::new("early"), Folder::new("early-kept"));
    from.put("apt-data/config.json", v(json!({ "configVersion": 18, "widgets": [] })));
    import::run(&from.0, &kept.0).unwrap();
}

#[test]
fn never_onto_itself() {
    let (from, _) = player("self");
    let before = from.all();
    let own = "That is this app's own folder. Pick the one today's app uses.";
    assert_eq!(import::run(&from.0, &from.0).unwrap_err(), own);
    assert_eq!(import::run(&from.0, &from.0.join("apt-data")).unwrap_err(), own);
    assert_eq!(from.all(), before);
}

/// Cut off after any step, the next start finishes it.
#[test]
fn a_crash_halfway_is_finished_at_the_next_start() {
    let (from, text) = player("crash");
    let whole = Folder::new("crash-whole");
    import::run(&from.0, &whole.0).unwrap();
    let old = |f: &Folder| {
        f.put("apt-data/config.json", "{\"widgets\":[],\"mine\":1}");
        f.put("apt-data/config.backup.json", "{\"widgets\":[],\"mine\":2}");
        f.put("woke-docs/mine.json", "4");
    };
    let items = ["apt-data/config.json", "apt-data/woke-app.json", "loot/poe1", "loot/poe2", "woke-docs", "woke-market"];
    for steps in 0..=items.len() * 2 {
        let kept = Folder::new("crash-kept");
        old(&kept);
        // The staged copy and its list, as `run` leaves them before it moves anything.
        let staged = kept.0.join("import-1");
        copy(&whole.0, &staged);
        kept.put("import-running.json", json!({ "staged": "import-1", "aside": "before-import-1", "items": items, "clear": ["apt-data/config.backup.json", "apt-data/page-storage.json"] }).to_string());
        let mut left = steps;
        for item in items {
            for (a, b) in [(kept.0.join(item), kept.0.join("before-import-1").join(item)), (staged.join(item), kept.0.join(item))] {
                if left == 0 {
                    break;
                }
                left -= 1;
                if a.exists() {
                    std::fs::create_dir_all(b.parent().unwrap()).unwrap();
                    std::fs::rename(a, b).unwrap();
                }
            }
        }
        let a = app(&kept);
        assert_eq!(*a.settings(), serde_json::from_str::<Value>(&text).unwrap(), "{steps}");
        assert_eq!(kept.text("before-import-1/apt-data/config.json").unwrap(), "{\"widgets\":[],\"mine\":1}", "{steps}");
        assert_eq!(kept.text("before-import-1/woke-docs/mine.json").unwrap(), "4", "{steps}");
        assert_eq!(kept.text("woke-docs/mine.json"), None, "{steps}");
        assert!(kept.text("import-running.json").is_none() && !staged.exists(), "{steps}");
        assert!(kept.0.join("woke-market/one.json").is_file() && kept.0.join("loot/poe2/settings.json").is_file(), "{steps}");
    }
    fn copy(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap().flatten() {
            if e.path().is_dir() { copy(&e.path(), &to.join(e.file_name())) } else { std::fs::copy(e.path(), to.join(e.file_name())).map(|_| ()).unwrap() }
        }
    }
}

#[test]
fn a_list_that_leads_out_of_the_folder_moves_nothing() {
    let kept = Folder::new("list");
    kept.put("apt-data/config.json", "{\"widgets\":[]}");
    kept.put("import-running.json", json!({ "staged": "../x", "aside": "a", "items": ["apt-data/config.json"] }).to_string());
    assert!(import::finish(&kept.0).is_err());
    assert!(kept.0.join("apt-data/config.json").is_file());
}

#[cfg(unix)]
#[test]
fn links_are_left_and_a_locked_file_is_named() {
    use std::os::unix::fs::PermissionsExt;
    let (from, _) = player("links");
    let away = Folder::new("links-away");
    away.put("secret.json", "MADE-UP-SECRET");
    std::os::unix::fs::symlink(away.0.join("secret.json"), from.0.join("woke-docs/link.json")).unwrap();
    std::os::unix::fs::symlink(&away.0, from.0.join("woke-docs/folder")).unwrap();
    let locked = from.0.join("woke-trades/one.json");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0)).unwrap();
    let kept = Folder::new("links-kept");
    let out = import::run(&from.0, &kept.0).unwrap();
    assert_eq!(out.left, ["woke-trades/one.json"]);
    assert!(!kept.0.join("woke-docs/link.json").exists() && !kept.0.join("woke-docs/folder").exists());

    // The settings themselves are never left out: then nothing comes over.
    std::fs::set_permissions(from.0.join("apt-data/woke-app.json"), std::fs::Permissions::from_mode(0)).unwrap();
    let none = Folder::new("links-none");
    assert!(import::run(&from.0, &none.0).unwrap_err().starts_with("Couldn't read the app's preferences there: EACCES"));
    assert!(none.names().is_empty(), "{:?}", none.names());
}

/// Today's app may be running and saving meanwhile.
#[test]
fn while_the_other_app_saves() {
    let (from, text) = player("busy");
    // Nothing to wait for there: this is about the settings.
    std::fs::remove_dir_all(from.0.join("Local Storage")).unwrap();
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let saver = {
        let (stop, file, text) = (stop.clone(), from.0.join("apt-data/config.json"), text.clone());
        std::thread::spawn(move || {
            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                let tmp = file.with_extension("json.writing");
                std::fs::write(&tmp, &text).unwrap();
                std::fs::rename(&tmp, &file).unwrap();
            }
        })
    };
    for i in 0..20 {
        let kept = Folder::new(&format!("busy-kept-{i}"));
        import::run(&from.0, &kept.0).unwrap();
        assert_eq!(kept.text("apt-data/config.json").unwrap(), text);
        assert!(!kept.0.join("apt-data/config.json.writing").exists());
    }
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    saver.join().unwrap();
}

/// Starts the app on `kept`: what it says, and whether something came over.
fn start(kept: &Folder, from: Option<&Path>) -> Option<bool> {
    takeover::at_start(&app(kept), &kept.0, || from.map(Path::to_path_buf)).map(|(_, over)| over)
}

#[test]
fn a_failed_takeover_is_offered_and_never_repeats_by_itself() {
    let (from, text) = player("again");
    let _ = std::fs::remove_dir_all(from.0.join("Local Storage"));
    from.put("apt-data/config.json", "{\"widgets\":[");
    let kept = Folder::new("again-kept");
    let before = from.all();
    assert_eq!(start(&kept, Some(&from.0)), Some(false));
    let p = takeover::problem(&kept.0).unwrap();
    assert!(p.why.starts_with("The settings file there is damaged.") && !p.partly && !p.closed);
    // Not by itself, whether or not something was saved here since.
    assert_eq!(start(&kept, Some(&from.0)), None);
    kept.put("apt-data/config.json", "{\"widgets\":[],\"mine\":1}");
    assert_eq!(start(&kept, Some(&from.0)), None);
    takeover::close(&kept.0);
    assert!(takeover::problem(&kept.0).unwrap().closed);
    // Asked for: once, and it fails again.
    takeover::ask(&kept.0);
    assert_eq!(start(&kept, Some(&from.0)), Some(false));
    assert!(!takeover::problem(&kept.0).unwrap().closed);
    assert_eq!(start(&kept, Some(&from.0)), None);
    // Asked for, and the app breaks halfway: the ask is used up before the try.
    takeover::ask(&kept.0);
    let a = app(&kept);
    let broke = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| takeover::at_start(&a, &kept.0, || panic!("made up"))));
    assert!(broke.is_err());
    assert_eq!(start(&kept, Some(&from.0)), None);
    assert!(takeover::problem(&kept.0).is_some());
    assert_eq!(from.all(), before);
    // Its folder is gone meanwhile.
    takeover::ask(&kept.0);
    assert_eq!(start(&kept, None), Some(false));
    // Repaired there: it comes over, and what was here is kept aside.
    from.put("apt-data/config.json", &text);
    let before = from.all();
    takeover::ask(&kept.0);
    assert_eq!(start(&kept, Some(&from.0)), Some(true));
    assert_eq!((kept.text("apt-data/config.json").unwrap(), takeover::problem(&kept.0)), (text, None));
    assert!(kept.all().iter().any(|(n, _)| n.starts_with("before-import-") && n.ends_with("apt-data/config.json")), "{:?}", kept.names());
    assert_eq!(start(&kept, Some(&from.0)), None);
    takeover::ask(&kept.0);
    assert_eq!((start(&kept, Some(&from.0)), from.all()), (None, before));
}

#[test]
fn a_takeover_that_left_something_is_offered_too() {
    // This made-up storage isn't one.
    let (from, _) = player("partly");
    let kept = Folder::new("partly-kept");
    assert_eq!(start(&kept, Some(&from.0)), Some(true));
    assert!(takeover::problem(&kept.0).unwrap().partly);
    // A new player has nothing to hear about.
    let new = Folder::new("partly-new");
    assert_eq!((start(&new, None), takeover::problem(&new.0)), (None, None));
}

#[test]
fn whose_settings_come_over() {
    let d = Folder::new("whose");
    let (own, old) = (d.0.join("woke-poe-trade"), d.0.join("awakened-poe-trade"));
    let config = |v: u32| json!({ "configVersion": v, "widgets": [] }).to_string();
    assert_eq!(takeover::source(&d.0), None);
    // Awakened PoE Trade's, once they are as new as this app reads.
    d.put("awakened-poe-trade/apt-data/config.json", config(17));
    assert_eq!(takeover::source(&d.0), None);
    d.put("awakened-poe-trade/apt-data/config.json", config(18));
    assert_eq!(takeover::source(&d.0), Some(old));
    // Its own that broke: not older ones instead.
    d.put("woke-poe-trade/apt-data/config.broken-1.json", "{");
    assert_eq!(takeover::source(&d.0), Some(own.clone()));
    d.put("woke-poe-trade/apt-data/config.json", config(18));
    assert_eq!(takeover::source(&d.0), Some(own));
}

/// Used before it could take everything over: what is missing comes in once,
/// what was here stays, and today's folder is only read.
#[test]
fn a_player_who_was_here_already_gets_what_is_missing() {
    let (from, _) = player("late");
    let _ = std::fs::remove_dir_all(from.0.join("Local Storage"));
    let kept = Folder::new("late-kept");
    let both = |at: &str, theirs: Value, mine: Value| {
        from.put(at, theirs.to_string());
        kept.put(at, mine.to_string());
    };
    kept.put("apt-data/config.json", "{\"widgets\":[],\"mine\":1}");
    kept.put("loot/poe1/settings.json", "{\"mine\":5}");
    for g in ["", "-poe2"] {
        both(&format!("woke-trades{g}/L.json"), json!([{ "id": "a", "at": 1 }, { "id": "b", "at": 3, "chaos": 9 }, { "id": "d", "at": 5 }]), json!([{ "id": "b", "at": 3, "chaos": 1 }, { "id": "c", "at": 4 }]));
        both(&format!("woke-death-recap{g}/deaths.json"), json!({ "deaths": [{ "id": "y", "at": 9 }, { "id": "x", "at": 1 }], "runs": [] }), json!({ "deaths": [{ "id": "z", "at": 5 }, { "id": "w", "at": 4 }], "runs": [] }));
        both(&format!("woke-market{g}/L/daily/2026-12-01.json"), json!([{ "type": "T", "name": "A", "variant": "", "chaos": 1 }, { "type": "T", "name": "B", "variant": "" }]), json!([{ "type": "T", "name": "A", "variant": "", "chaos": 2 }]));
        both(&format!("woke-docs/net-worth{g}/L.json"), json!({ "days": { "2026-12-01": 1, "2026-12-02": 2 }, "today": 7 }), json!({ "days": { "2026-12-02": 3 }, "today": 8 }));
        both(&format!("woke-docs/net-worth{g}/L-gains.json"), json!([{ "at": 1 }, { "at": 5 }, { "at": 9 }]), json!([{ "at": 4 }, { "at": 6 }]));
        both(&format!("woke-docs/session-story{g}/nights.json"), json!([{ "id": "n3", "startedAt": 50, "endedAt": 60 }, { "id": "n1", "startedAt": 1, "endedAt": 5 }]), json!([{ "id": "m", "startedAt": 55, "endedAt": 70 }]));
    }
    both("woke-docs/price-log/checks.json", json!([{ "key": "k", "ts": 1, "fair": 1 }, { "key": "k", "ts": 5, "fair": 2 }]), json!([{ "key": "k", "ts": 5, "fair": 3 }]));
    // Another shape than ours, and one of ours that broke: both stay as they are.
    both("woke-docs/net-worth/M-runs.json", json!({ "live": null, "done": [{ "id": "1" }] }), json!([1]));
    from.put("woke-docs/net-worth/N.json", "{\"days\":{\"a\":1}}");
    kept.put("woke-docs/net-worth/N.json", "{half");
    from.put("woke-sessions/L/broken.json", "{half");
    let before = from.all();

    assert_eq!(start(&kept, Some(&from.0)), None);
    // Cut short before: what it left is no trouble.
    kept.put("catch-up-copy/file", "half");
    let out = catch_up::once(&kept.0, || Some(from.0.clone())).unwrap();
    assert_eq!(from.all(), before);
    assert_eq!(out.left, Vec::<String>::new());
    for g in ["", "-poe2"] {
        assert_eq!(kept.json(&format!("woke-trades{g}/L.json")), json!([{ "id": "a", "at": 1 }, { "id": "b", "at": 3, "chaos": 1 }, { "id": "c", "at": 4 }, { "id": "d", "at": 5 }]));
        assert_eq!(kept.json(&format!("woke-death-recap{g}/deaths.json"))["deaths"], json!([{ "id": "y", "at": 9 }, { "id": "z", "at": 5 }, { "id": "w", "at": 4 }, { "id": "x", "at": 1 }]));
        assert_eq!(kept.json(&format!("woke-market{g}/L/daily/2026-12-01.json")), json!([{ "type": "T", "name": "A", "variant": "", "chaos": 2 }, { "type": "T", "name": "B", "variant": "" }]));
        assert_eq!(kept.json(&format!("woke-docs/net-worth{g}/L.json")), json!({ "days": { "2026-12-01": 1, "2026-12-02": 3 }, "today": 8 }));
        assert_eq!(kept.json(&format!("woke-docs/net-worth{g}/L-gains.json")), json!([{ "at": 1 }, { "at": 4 }, { "at": 6 }]));
        assert_eq!(kept.json(&format!("woke-docs/session-story{g}/nights.json")).as_array().unwrap().iter().map(|n| n["id"].as_str().unwrap()).collect::<Vec<_>>(), ["m", "n1"]);
    }
    assert_eq!(kept.json("woke-docs/price-log/checks.json"), json!([{ "key": "k", "ts": 1, "fair": 1 }, { "key": "k", "ts": 5, "fair": 3 }]));
    assert_eq!((kept.json("woke-docs/net-worth/M-runs.json"), kept.text("woke-docs/net-worth/N.json").unwrap()), (json!([1]), "{half".into()));
    // Whole files that weren't here, never a damaged or half one.
    assert!(kept.0.join("woke-sessions/one.json").is_file() && kept.0.join("woke-personal-poe2/deep/er/two.json").is_file() && kept.0.join("woke-character/x.json").is_file());
    assert!(!kept.0.join("woke-sessions/L/broken.json").exists() && !kept.names().iter().any(|n| n.ends_with(".tmp") || n.contains(".broken-") || n.starts_with("catch-up-copy")));
    // The settings and a used filter are ours; the other game's filter comes.
    assert_eq!((kept.json("apt-data/config.json")["mine"].clone(), kept.json("loot/poe1/settings.json")), (json!(1), json!({ "mine": 5 })));
    assert_eq!(kept.json("loot/poe2/settings.json")["neversink"]["level"], 3);
    assert!(kept.0.join("loot/poe2/history.json").is_file() && !kept.0.join("woke-docs/loot-filter").exists());
    // What a joined list was before is kept.
    assert!(kept.all().iter().any(|(n, _)| n.starts_with("before-import-") && n.ends_with("woke-trades/L.json")));
    assert!(kept.names().iter().all(|n| !std::fs::read(kept.0.join(n)).is_ok_and(|b| String::from_utf8_lossy(&b).contains("MADE-UP-"))));

    // Once: something removed here since doesn't come back.
    std::fs::remove_file(kept.0.join("woke-character/x.json")).unwrap();
    assert_eq!(catch_up::once(&kept.0, || panic!("not again")), None);
    assert!(!kept.0.join("woke-character/x.json").exists());
    // Cut short at the very end: the same again adds nothing twice.
    std::fs::remove_file(kept.0.join("caught-up.json")).unwrap();
    let again = catch_up::once(&kept.0, || Some(from.0.clone())).unwrap();
    assert_eq!((again.files, again.entries), (1, 0));
}

#[test]
fn nothing_is_added_before_or_after_a_takeover() {
    let (from, _) = player("never");
    // A new player: the first start's own work.
    let new = Folder::new("never-new");
    assert_eq!(catch_up::once(&new.0, || Some(from.0.clone())), None);
    // One whose takeover failed is asked first.
    let bad = Folder::new("never-bad");
    bad.put("apt-data/config.json", "{\"widgets\":[]}");
    bad.put("takeover.json", "{\"why\":\"made up\",\"partly\":false}");
    assert_eq!(catch_up::once(&bad.0, || Some(from.0.clone())), None);
    // After one that worked.
    let kept = Folder::new("never-kept");
    import::run(&from.0, &kept.0).unwrap();
    catch_up::done(&kept.0);
    assert_eq!(catch_up::once(&kept.0, || panic!("done already")), None);
    // Not onto itself.
    let before = from.all();
    assert_eq!(catch_up::once(&from.0, || Some(from.0.clone())), None);
    assert_eq!(from.all(), before);
}

#[cfg(unix)]
#[test]
fn a_locked_file_is_tried_at_three_starts() {
    use std::os::unix::fs::PermissionsExt;
    let (from, _) = player("held");
    let kept = Folder::new("held-kept");
    kept.put("apt-data/config.json", "{\"widgets\":[]}");
    std::fs::set_permissions(from.0.join("woke-trades/one.json"), std::fs::Permissions::from_mode(0)).unwrap();
    for _ in 0..3 {
        assert_eq!(catch_up::once(&kept.0, || Some(from.0.clone())).unwrap().left, ["woke-trades/one.json"]);
    }
    assert_eq!(catch_up::once(&kept.0, || Some(from.0.clone())), None);
}

/// personal.flag kept the reader on whatever the switch said.
#[test]
fn a_reader_kept_on_by_hand_stays_on() {
    let (from, _) = player("flag");
    from.put("apt-data/woke-app.json", json!({ "stashReader": false, "stashReaderChosen": true }).to_string());
    from.put("personal.flag", "");
    let kept = Folder::new("flag-kept");
    import::run(&from.0, &kept.0).unwrap();
    let p = kept.json("apt-data/woke-app.json");
    assert_eq!((&p["stashReader"], &p["stashSignedIn"], kept.0.join("personal.flag").exists()), (&json!(true), &json!(false), false));
}
