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

/// As this version has them.
fn up(v: &Value) -> Value {
    match woke_settings::upgrade::read(Game::Poe1, v.clone(), 0) {
        woke_settings::upgrade::Found::Now { value, .. } => value,
        other => panic!("{other:?}"),
    }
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

/// The settings on the test build's made-up PC (crates/made-up) come over for both games.
#[test]
fn the_test_builds_made_up_settings() {
    let (from, kept, pc) = (Folder::new("made-up"), Folder::new("made-up-kept"), Path::new(env!("CARGO_MANIFEST_DIR")).join("../made-up/pc"));
    for (to, name) in [("apt-data/config.json", "config.json"), ("apt-data/woke-app.json", "woke-app.json"), ("woke-docs/loot-filter/history.json", "history.json"), ("woke-docs/loot-filter-poe2/history.json", "history.json")] {
        from.put(to, std::fs::read(pc.join(name)).unwrap());
    }
    let a = app(&kept);
    assert_eq!(a.bring_over(&from.0).unwrap().left, Vec::<String>::new());
    assert!(!a.wants_setup(false));
    let of = |g: &str| kept.json(&format!("loot/{g}/settings.json"));
    assert_eq!((&of("poe1")["profiles"][0]["name"], &of("poe1")["neversink"]["level"]), (&json!("Made up 1"), &json!(5)));
    assert_eq!((&of("poe2")["profiles"][0]["name"], &of("poe2")["neversink"]["level"]), (&json!("Made up 2"), &json!(3)));
    // Nothing in them leads anywhere.
    let text = kept.text("apt-data/config.json").unwrap();
    assert!(!text.contains(":\\\\") && a.settings()["gameConfig"].is_null() && a.settings()["clientLog"].is_null());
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
    let older = "Those settings are from an older version. Update the app you had, start it once and try again.";
    let newer = "Those settings are from a newer version than this app knows.";
    let damaged = "The settings file there is damaged. Start the app you had once: it puts its own copy back.";
    let switches = "The settings file there is damaged.";
    for (name, config, why) in [
        ("none", None, "There are no settings in that folder."),
        ("half", Some("{\"widgets\":[".to_string()), damaged),
        ("no-windows", Some(v(json!({ "configVersion": 18 }))), damaged),
        ("17", Some(v(json!({ "configVersion": 17, "widgets": [] }))), older),
        ("unset", Some(v(json!({ "widgets": [] }))), older),
        ("19", Some(v(json!({ "configVersion": 19, "widgets": [] }))), newer),
        ("woke-4", Some(v(json!({ "configVersion": 18, "widgets": [], "woke": { "version": 4 } }))), switches),
        ("woke-unset", Some(v(json!({ "configVersion": 18, "widgets": [], "woke": {} }))), switches),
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
    // One of an earlier release comes over as it is, and is brought up to date here.
    let (from, kept) = (Folder::new("older-one"), Folder::new("older-one-kept"));
    let old = v(json!({ "configVersion": 18, "widgets": [], "league": "Mine", "woke": { "version": 3, "setupDone": true, "off": ["atlas"] } }));
    from.put("apt-data/config.json", &old);
    import::run(&from.0, &kept.0).unwrap();
    assert_eq!(kept.text("apt-data/config.json").as_ref(), Some(&old));
    let now = app(&kept).settings();
    assert_eq!((&now["league"], &now["woke"]["version"], &now["woke"]["off"][0]), (&json!("Mine"), &json!(5), &json!("atlas")));
    // Before the first setup is finished there is no "woke" yet.
    let (from, kept) = (Folder::new("early"), Folder::new("early-kept"));
    from.put("apt-data/config.json", v(json!({ "configVersion": 18, "widgets": [] })));
    import::run(&from.0, &kept.0).unwrap();
}

#[test]
fn never_onto_itself() {
    let (from, _) = player("self");
    let before = from.all();
    let own = "That is this app's own folder. Pick the one of the app you had.";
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
        assert_eq!(*a.settings(), up(&serde_json::from_str(&text).unwrap()), "{steps}");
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
    kept.put("apt-data/config.json", "{\"configVersion\":18,\"widgets\":[],\"mine\":1}");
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

/// Went back to today's app and played on there, then came to this one again:
/// today's is the newer of the two, and what only this one saw joins it.
#[test]
fn a_player_who_went_back_and_came_again() {
    let (from, _) = player("came-again");
    let _ = std::fs::remove_dir_all(from.0.join("Local Storage"));
    let kept = Folder::new("came-again-kept");
    for g in ["", "-poe2"] {
        from.put(&format!("woke-trades{g}/L.json"), json!([{ "id": "a", "at": 1 }]).to_string());
        from.put(&format!("woke-docs/net-worth{g}/L-gains.json"), json!([{ "at": 1 }]).to_string());
        from.put(&format!("woke-docs/net-worth{g}/L-ledger.json"), json!({ "points": [{ "at": 1 }], "diffs": [] }).to_string());
    }
    assert_eq!(start(&kept, Some(&from.0)), Some(true));
    catch_up::done(&kept.0);
    // Changed and seen here, then there.
    let mut here = kept.json("apt-data/config.json");
    here["league"] = "Here".into();
    kept.put("apt-data/config.json", here.to_string());
    let mut there = from.json("apt-data/config.json");
    there["league"] = "There".into();
    from.put("apt-data/config.json", there.to_string());
    for g in ["", "-poe2"] {
        kept.put(&format!("woke-trades{g}/L.json"), json!([{ "id": "a", "at": 1 }, { "id": "b", "at": 2 }]).to_string());
        from.put(&format!("woke-trades{g}/L.json"), json!([{ "id": "a", "at": 1 }, { "id": "c", "at": 3 }]).to_string());
        for (to, at) in [(&kept, 2), (&from, 3)] {
            to.put(&format!("woke-docs/net-worth{g}/L-gains.json"), json!([{ "at": 1 }, { "at": at }]).to_string());
            to.put(&format!("woke-docs/net-worth{g}/L-ledger.json"), json!({ "points": [{ "at": 1 }, { "at": at }], "diffs": [{ "at": at }] }).to_string());
        }
    }
    let before = from.all();
    // The first try finds no folder, and one is cut short after today's files came: it still ends.
    kept.put("takeover.json", json!({ "again": true, "back": true, "since": 1 }).to_string());
    assert_eq!(start(&kept, None), Some(false));
    assert_eq!(start(&kept, Some(&from.0)), None);
    takeover::ask(&kept.0);
    let mut cut = kept.json("takeover.json");
    (cut["again"], cut["why"]) = (Value::Null, Value::Null);
    import::run(&from.0, &kept.0).unwrap();
    kept.put("takeover.json", cut.to_string());
    assert_eq!(start(&kept, Some(&from.0)), Some(true));
    assert_eq!(kept.json("apt-data/config.json")["league"], "There");
    for g in ["", "-poe2"] {
        assert_eq!(kept.json(&format!("woke-trades{g}/L.json")).as_array().unwrap().iter().map(|t| t["id"].as_str().unwrap()).collect::<Vec<_>>(), ["a", "b", "c"]);
        let all = json!([{ "at": 1 }, { "at": 2 }, { "at": 3 }]);
        assert_eq!(kept.json(&format!("woke-docs/net-worth{g}/L-gains.json")), all);
        assert_eq!(kept.json(&format!("woke-docs/net-worth{g}/L-ledger.json")), json!({ "points": all, "diffs": [{ "at": 2 }, { "at": 3 }] }));
    }
    // What was set here is kept aside, and it's done once.
    assert!(kept.names().iter().any(|n| n.starts_with("before-import-") && n.ends_with("apt-data/config.json")));
    assert_eq!((takeover::problem(&kept.0), start(&kept, Some(&from.0)), from.all()), (None, None, before));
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
    kept.put("apt-data/config.json", "{\"configVersion\":18,\"widgets\":[]}");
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

// ---- a player with settings in both apps ----

/// What a player had when native first took it over, in both games.
fn shared() -> Value {
    let mut v = woke_settings::Book::of(Game::Poe1).default.clone();
    v["woke"] = json!({ "setupDone": true, "version": 5, "off": [], "seenNews": ["a"], "poe2": { "leagueId": "Two" }, "dock": { "x": 50, "y": 92, "centred": true, "vertical": false, "peeks": true, "noPeek": [], "hidden": [] } });
    let w = v["widgets"].as_array_mut().unwrap();
    w[0]["pinned"] = json!([6, 20]);
    let own = |id: i64, kind: &str, rest: Value| {
        let mut w = json!({ "wmId": id, "wmType": kind, "wmTitle": "", "wmWants": "hide", "wmZorder": null, "wmFlags": [], "anchor": { "pos": "tl", "x": 1, "y": 1 } });
        w.as_object_mut().unwrap().extend(rest.as_object().unwrap().clone());
        w
    };
    w.push(own(20, "woke-trade-searches", json!({ "entries": [{ "id": 1, "name": "Ring", "url": "u1", "category": "A", "openCount": 1 }], "folders": [{ "name": "A" }], "poe2": { "entries": [{ "id": 1, "name": "Bow", "url": "p1" }] } })));
    w.push(own(21, "woke-campaign", json!({ "zoneNotes": [{ "id": 1, "zone": "The Coast", "text": "left" }], "actNotes": { "1": "one" }, "charName": "" })));
    w.push(own(22, "woke-map-mods", json!({ "hotkey": "Alt + W", "activeProfile": 1, "profiles": [{ "id": 1, "name": "Main", "ratings": { "x": "good" } }], "farmTemplates": [], "poe2": { "waystone": { "ratings": { "w": "good" } } } })));
    w.push(own(23, "woke-pob-builds", json!({ "buildsDir": "", "pinned": ["a.xml"], "activeBuild": "a.xml", "myNotes": { "a.xml": "mine" }, "byGame": { "poe2": { "pinned": ["two.xml"], "myNotes": {} } } })));
    w.push(own(24, "woke-market", json!({ "watchlist": [{ "type": "Currency", "name": "Mirror", "variant": "", "aboveDiv": 5 }], "poe2": { "watchlist": [] } })));
    up(&v)
}
fn window<'a>(v: &'a mut Value, kind: &str) -> &'a mut Value {
    v["widgets"].as_array_mut().unwrap().iter_mut().find(|w| w["wmType"] == kind).unwrap()
}
fn push(list: &mut Value, e: Value) {
    list.as_array_mut().unwrap().push(e);
}

/// Changes in today's app since, in native since, and what must come of both.
fn two_ways() -> (Value, Value) {
    let (mut today, mut native) = (shared(), shared());
    today["fontSize"] = 18.into();
    today["overlayKey"] = "Ctrl + F1".into();
    today["accountName"] = "Made#1".into();
    today["logKeys"] = true.into();
    push(&mut today["commands"], json!({ "text": "/dnd", "hotkey": "F7", "send": true }));
    push(&mut today["commands"], json!({ "text": "/remaining", "hotkey": "F8", "send": true }));
    today["woke"]["seenNews"] = json!(["a", "b"]);
    today["woke"]["poe2"]["leagueId"] = "Newer".into();
    let w = window(&mut today, "woke-trade-searches");
    push(&mut w["entries"], json!({ "id": 2, "name": "Amulet", "url": "u2", "category": "B", "hotkeyOverlay": "F6" }));
    w["entries"][0]["openCount"] = 9.into();
    push(&mut w["folders"], json!({ "name": "B" }));
    push(&mut w["poe2"]["entries"], json!({ "id": 2, "name": "Staff", "url": "p2" }));
    let w = window(&mut today, "woke-campaign");
    push(&mut w["zoneNotes"], json!({ "id": 2, "zone": "The Ledge", "text": "up" }));
    w["actNotes"] = json!({ "1": "one more", "2": "two" });
    let w = window(&mut today, "woke-map-mods");
    push(&mut w["profiles"], json!({ "id": 2, "name": "Boss", "ratings": {} }));
    w["activeProfile"] = 2.into();
    w["profiles"][0]["ratings"]["y"] = "deadly".into();
    w["poe2"]["waystone"]["ratings"]["v"] = "warn".into();
    push(&mut w["farmTemplates"], json!({ "id": "t1", "name": "Farm" }));
    // PoE 2 ran last there: its builds are on top.
    let w = window(&mut today, "woke-pob-builds");
    w["fieldsGame"] = "poe2".into();
    w["pinned"] = json!(["two.xml", "three.xml"]);
    w["myNotes"] = json!({ "two.xml": "note 2" });
    w.as_object_mut().unwrap().remove("activeBuild");
    w["byGame"] = json!({ "poe1": { "buildsDir": "", "pinned": ["a.xml", "b.xml"], "activeBuild": "a.xml", "myNotes": { "a.xml": "mine", "b.xml": "new" } } });
    let w = window(&mut today, "woke-market");
    push(&mut w["watchlist"], json!({ "type": "Currency", "name": "Hinekora", "variant": "" }));
    push(&mut w["poe2"]["watchlist"], json!({ "type": "Currency", "name": "Divine", "variant": "" }));
    push(&mut window(&mut today, "woke-regex-library")["entries"], json!({ "id": 50, "name": "Mine", "text": "x|y", "hotkey": null }));
    // A tool opened there only, by a number that is another one's here.
    push(&mut today["widgets"], json!({ "wmId": 30, "wmType": "woke-atlas-strategies", "wmWants": "hide", "wmZorder": null, "wmFlags": [], "strategies": [{ "id": 1, "name": "Harvest" }] }));
    push(&mut today["widgets"][0]["pinned"], 30.into());
    today["widgets"][0]["labels"] = json!({ "30": "My atlas" });

    native["fontSize"] = 20.into();
    push(&mut native["commands"], json!({ "text": "/afk", "hotkey": "F8", "send": true }));
    native["woke"]["dock"]["x"] = 10.into();
    push(&mut native["widgets"], json!({ "wmId": 30, "wmType": "woke-disenchant", "wmWants": "hide", "wmZorder": null, "wmFlags": [], "bought": { "L": ["a"] } }));
    let w = window(&mut native, "woke-trade-searches");
    // The same number as the amulet above.
    push(&mut w["entries"], json!({ "id": 2, "name": "Belt", "url": "u9", "hotkeyOverlay": "F6" }));
    let w = window(&mut native, "woke-map-mods");
    push(&mut w["profiles"], json!({ "id": 2, "name": "Speed", "ratings": { "z": "good" } }));
    window(&mut native, "woke-campaign")["actNotes"]["1"] = "one, here".into();
    // A new player's own regex, taken out here.
    window(&mut native, "woke-regex-library")["entries"].as_array_mut().unwrap().remove(0);
    (today, native)
}

/// Everything in `was` is still in `now`; lists may be longer.
fn holds(was: &Value, now: &Value, at: &str) {
    match (was, now) {
        (Value::Object(a), Value::Object(b)) => a.iter().for_each(|(k, v)| holds(v, b.get(k).unwrap_or(&Value::Null), &format!("{at}.{k}"))),
        (Value::Array(a), Value::Array(b)) => a.iter().enumerate().for_each(|(i, v)| holds(v, b.get(i).unwrap_or(&Value::Null), &format!("{at}[{i}]"))),
        _ => assert_eq!(was, now, "{at}"),
    }
}

#[test]
fn settings_of_both_apps_become_one() {
    let (today, native) = two_ways();
    let (now, said) = woke_setup::join::join(&native, &today, false);
    // Only what was as a new player has it may be another now.
    let mut firm = native.clone();
    for k in ["overlayKey", "accountName"] {
        firm.as_object_mut().unwrap().remove(k);
    }
    holds(&firm, &now, "");
    assert_eq!((&now["overlayKey"], &now["accountName"], &now["fontSize"], &now["logKeys"], &now["woke"]["dock"]["x"]), (&json!("Ctrl + F1"), &json!("Made#1"), &json!(20), &json!(false), &json!(10)));
    // A key that is in use here is left out of what comes in.
    let command = |t: &str| now["commands"].as_array().unwrap().iter().find(|c| c["text"] == t).unwrap()["hotkey"].clone();
    assert_eq!((command("/afk"), command("/dnd"), command("/remaining")), (json!("F8"), json!("F7"), json!(null)));
    let get = |kind: &str| now["widgets"].as_array().unwrap().iter().find(|w| w["wmType"] == kind).unwrap();
    let list = |v: &Value, what: &str| v.as_array().unwrap().iter().map(|e| format!("{} {}", e["id"], e[what].as_str().unwrap())).collect::<Vec<_>>();
    let w = get("woke-trade-searches");
    assert_eq!((list(&w["entries"], "name"), &w["entries"][2]["hotkeyOverlay"]), (vec!["1 Ring".into(), "2 Belt".into(), "3 Amulet".into()], &json!(null)));
    assert_eq!((list(&w["poe2"]["entries"], "name"), w["folders"].as_array().unwrap().len()), (vec!["1 Bow".into(), "2 Staff".into()], 2));
    let w = get("woke-campaign");
    assert_eq!((list(&w["zoneNotes"], "zone"), &w["actNotes"]), (vec!["1 The Coast".into(), "2 The Ledge".into()], &json!({ "1": "one, here", "2": "two" })));
    let w = get("woke-map-mods");
    assert_eq!((list(&w["profiles"], "name"), &w["profiles"][0]["ratings"], &w["activeProfile"]), (vec!["1 Main".into(), "2 Speed".into(), "3 Boss".into()], &json!({ "x": "good", "y": "deadly" }), &json!(1)));
    assert_eq!((&w["poe2"]["waystone"]["ratings"], w["farmTemplates"].as_array().unwrap().len()), (&json!({ "w": "good", "v": "warn" }), 1));
    let w = get("woke-pob-builds");
    assert_eq!((&w["pinned"], &w["myNotes"], w.get("fieldsGame")), (&json!(["a.xml", "b.xml"]), &json!({ "a.xml": "mine", "b.xml": "new" }), None));
    assert_eq!(w["byGame"], json!({ "poe2": { "buildsDir": "", "pinned": ["two.xml", "three.xml"], "myNotes": { "two.xml": "note 2" } } }));
    let w = get("woke-market");
    assert_eq!((w["watchlist"].as_array().unwrap().len(), w["poe2"]["watchlist"].as_array().unwrap().len()), (2, 1));
    let regexes = list(&get("woke-regex-library")["entries"], "name");
    assert!(regexes.contains(&"50 Mine".into()) && !regexes.contains(&"1 No reflect".into()));
    // The new tool has a number of its own, and its place in the row and its name follow.
    let id = get("woke-atlas-strategies")["wmId"].as_i64().unwrap();
    assert!(id > 30);
    assert_eq!((&now["widgets"][0]["pinned"], &now["widgets"][0]["labels"][id.to_string()]), (&json!([6, 20, id]), &json!("My atlas")));
    let mut ids: Vec<_> = now["widgets"].as_array().unwrap().iter().map(|w| w["wmId"].as_i64()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), now["widgets"].as_array().unwrap().len());
    assert!(said.kept.contains(&"Settings: fontSize".into()) && said.kept.contains(&"Settings: hotkey".into()) && said.kept.iter().any(|k| k.ends_with("actNotes.1")), "{:?}", said.kept);
    assert!(!said.kept.iter().any(|k| k.contains("openCount") || k.contains("logKeys")));
    // Once more adds nothing.
    let (again, more) = woke_setup::join::join(&now, &today, false);
    assert_eq!((again, more.added.len(), more.settings), (now, 0, 0));
}

/// Never saved here since it came over: every newer setting is right.
#[test]
fn settings_that_were_only_brought_over_take_all_that_is_newer() {
    let (today, _) = two_ways();
    let (now, said) = woke_setup::join::join(&shared(), &today, true);
    assert_eq!((&now["fontSize"], &now["woke"]["poe2"]["leagueId"], said.kept.len()), (&json!(18), &json!("Newer"), 0));
    assert_eq!((&now["widgets"][0]["pinned"], &now["logKeys"]), (&json!([6, 20, 30]), &json!(false)));
}

const LOGIN: &[&str] = &["web/EBWebView/Default/Network/Cookies", "web/EBWebView/Local State", "signin.json"];

#[test]
fn a_start_with_settings_on_both_sides() {
    let (from, _) = player("both");
    let _ = std::fs::remove_dir_all(from.0.join("Local Storage"));
    let (today, native) = two_ways();
    from.put("apt-data/config.json", today.to_string());
    let kept = Folder::new("both-kept");
    let mine = serde_json::to_string_pretty(&native).unwrap();
    kept.put("apt-data/config.json", &mine);
    let prefs = json!({ "wizardShown": true, "stashReaderChosen": true, "stashReader": true, "stashSignedIn": true, "autoUpdate": false }).to_string();
    kept.put("apt-data/woke-app.json", &prefs);
    LOGIN.iter().for_each(|f| kept.put(f, "MADE-UP-LOGIN"));
    // The lists were joined by a build that left the settings alone.
    kept.put("caught-up.json", "{\"at\":1,\"done\":true}");
    let (before, login) = (from.all(), kept.all());
    assert_eq!(start(&kept, Some(&from.0)), None);
    let out = catch_up::once(&kept.0, || Some(from.0.clone())).unwrap();
    assert_eq!((from.all(), out.files, out.left.len()), (before.clone(), 0, 0));
    let now = kept.json("apt-data/config.json");
    assert_eq!(now, woke_setup::join::join(&native, &today, false).0);
    assert_eq!(kept.text("apt-data/woke-app.json").unwrap(), prefs);
    let same = |what: &BTreeMap<String, String>| LOGIN.iter().all(|f| what[*f] == login[*f]);
    assert!(same(&kept.all()));
    let note = catch_up::note(&kept.0).unwrap();
    assert_eq!(std::fs::read_to_string(note.folder.join("apt-data/config.json")).unwrap(), mine);
    assert!(note.short.starts_with("Added ") && note.short.contains(" kept as they are here.") && note.long.contains("Trade searches") && note.long.contains("Settings: font size") && note.long.contains(&note.folder.display().to_string()), "{note:?}");
    // The app reads them, and it is over: no second time, whatever changes there.
    assert_eq!(*app(&kept).settings(), now);
    assert_eq!(catch_up::once(&kept.0, || panic!("not again")), None);
    // Cut short before it was written down as done: the same settings, the same note.
    let mut half = kept.json("caught-up.json");
    half["settings"] = false.into();
    kept.put("caught-up.json", half.to_string());
    catch_up::once(&kept.0, || Some(from.0.clone())).unwrap();
    assert_eq!((kept.json("apt-data/config.json"), catch_up::note(&kept.0).unwrap()), (now, note));
    catch_up::close_note(&kept.0);
    assert_eq!((catch_up::note(&kept.0), from.all()), (None, before));
}

/// Native settings from before native had settings pages, and a login.
#[test]
fn a_start_after_a_build_from_before_the_settings_pages() {
    for cut in [false, true] {
        let (from, _) = player("older");
        let (today, native) = two_ways();
        from.put("apt-data/config.json", today.to_string());
        let kept = Folder::new("older-kept");
        kept.put("settings.json", native.to_string());
        kept.put("apt-data/woke-app.json", json!({ "stashReaderChosen": true, "stashReader": true, "stashSignedIn": true }).to_string());
        LOGIN.iter().for_each(|f| kept.put(f, "MADE-UP-LOGIN"));
        let (before, login) = (from.all(), kept.all());
        assert_eq!(start(&kept, Some(&from.0)), Some(true));
        if cut {
            // The app ended right here: the next start goes on.
            assert_eq!((start(&kept, Some(&from.0)), kept.json("apt-data/config.json")), (None, today.clone()));
        }
        catch_up::older(&kept.0);
        catch_up::done(&kept.0);
        assert_eq!(kept.json("apt-data/config.json"), woke_setup::join::join(&native, &today, false).0);
        assert_eq!((kept.json("settings.json"), &kept.json("apt-data/woke-app.json")["stashSignedIn"]), (native, &json!(true)));
        assert!(LOGIN.iter().all(|f| kept.all()[*f] == login[*f]));
        assert!(catch_up::note(&kept.0).unwrap().folder.join("settings.json").is_file());
        assert_eq!(from.all(), before);
        let now = kept.text("apt-data/config.json");
        catch_up::older(&kept.0);
        assert_eq!((catch_up::once(&kept.0, || panic!("done")), kept.text("apt-data/config.json")), (None, now));
    }
}

/// Another version of the settings: nothing is written, and it is tried at three starts.
#[test]
fn settings_of_another_version_are_left() {
    let (from, _) = player("version");
    let _ = std::fs::remove_dir_all(from.0.join("Local Storage"));
    let mut today = shared();
    today["configVersion"] = 19.into();
    from.put("apt-data/config.json", today.to_string());
    let kept = Folder::new("version-kept");
    kept.put("apt-data/config.json", shared().to_string());
    for _ in 0..3 {
        assert!(catch_up::once(&kept.0, || Some(from.0.clone())).unwrap().left.iter().any(|l| l.contains("newer version")));
    }
    assert_eq!((catch_up::once(&kept.0, || Some(from.0.clone())), kept.json("apt-data/config.json"), catch_up::note(&kept.0)), (None, shared(), None));
}
