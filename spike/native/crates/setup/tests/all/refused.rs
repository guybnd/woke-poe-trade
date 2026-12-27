//! A settings file that can't be written for a while: a folder in its place refuses as one
//! that another program holds. No change is lost, whoever made it.
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_setup::held::Held;
use woke_setup::{Desk, End, Events, Places, Setup};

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
struct Log(Mutex<Vec<String>>);
impl Events for Log {
    fn send(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) {
        self.0.lock().unwrap().push(line.into());
    }
}
impl Log {
    fn count(&self, word: &str) -> usize {
        self.0.lock().unwrap().iter().filter(|l| l.contains(word)).count()
    }
}
struct Pc {
    kept: PathBuf,
    aside: PathBuf,
}
impl Pc {
    fn new(name: &str, first: &Value) -> Pc {
        let kept = std::env::temp_dir().join(format!("woke-refused-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&kept);
        std::fs::create_dir_all(kept.join("apt-data")).unwrap();
        std::fs::write(kept.join("apt-data/config.json"), first.to_string()).unwrap();
        Pc { aside: kept.join("aside.json"), kept }
    }
    fn app(&self) -> (Arc<Setup>, Arc<Log>) {
        let log = Arc::new(Log::default());
        (Setup::new(&self.kept, Arc::new(Quiet), log.clone()), log)
    }
    fn at(&self) -> PathBuf {
        self.kept.join("apt-data/config.json")
    }
    fn unsaved(&self) -> PathBuf {
        self.kept.join("apt-data/config.unsaved.json")
    }
    fn hold(&self) {
        std::fs::rename(self.at(), &self.aside).unwrap();
        std::fs::create_dir(self.at()).unwrap();
        std::fs::write(self.at().join("in use"), "").unwrap();
    }
    fn let_go(&self) {
        std::fs::remove_dir_all(self.at()).unwrap();
        // The app tries all the time and may have saved in between: a link never goes over that, a rename would.
        match std::fs::hard_link(&self.aside, self.at()) {
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            put => put.unwrap(),
        }
        std::fs::remove_file(&self.aside).unwrap();
    }
}
impl Drop for Pc {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.kept);
    }
}
fn read(f: &Path) -> Value {
    std::fs::read(f).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default()
}
fn soon(what: impl Fn() -> bool) -> bool {
    let until = Instant::now() + Duration::from_secs(12);
    while Instant::now() < until {
        if what() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}
fn first() -> Value {
    let mut v = woke_settings::Book::of(woke_setup::Game::Poe1).default.clone();
    v["widgets"].as_array_mut().unwrap().insert(0, json!({ "wmId": 900, "wmType": "woke-map-mods", "wmWants": "hide", "ratings": {} }));
    (v["fontSize"], v["leagueId"], v["woke"]) = (16.into(), "Standard".into(), json!({ "setupDone": true, "version": 5, "off": [] }));
    match woke_settings::upgrade::read(woke_setup::Game::Poe1, v, 0) {
        woke_settings::upgrade::Found::Now { value, .. } => value,
        other => panic!("{other:?}"),
    }
}
fn with(v: &Value, f: impl FnOnce(&mut Value)) -> Value {
    let mut v = v.clone();
    f(&mut v);
    v
}

#[test]
fn it_is_tried_again_by_itself() {
    let pc = Pc::new("itself", &first());
    let (a, log) = pc.app();
    assert_eq!(*a.settings(), first());
    pc.hold();
    a.change(|v| v["fontSize"] = 20.into());
    a.store_flushed();
    assert_eq!(a.settings()["fontSize"], 20);
    // A page that loads now, and the setup window, get what is true, not what the file has.
    let page = a.host_state(Value::Null)["contents"].as_str().and_then(|t| serde_json::from_str::<Value>(t).ok()).unwrap();
    assert_eq!(page["fontSize"], 20);
    std::thread::sleep(Duration::from_millis(900));
    assert_eq!(log.count("Couldn't save"), 1, "said once, however often it's tried");
    assert_eq!(read(&pc.aside)["fontSize"], 16);
    pc.let_go();
    // No other change comes.
    assert!(soon(|| read(&pc.at())["fontSize"] == 20));
    assert!(soon(|| !pc.unsaved().exists()));
    assert!(soon(|| log.count("saved now") == 1));
    assert_eq!(a.before_quit(), End::Saved);
}

/// The overlay, the setup window, a browser tab and a map's ratings, each with a copy of its own.
#[test]
fn every_holders_change_is_there_after() {
    let pc = Pc::new("holders", &first());
    let (a, _) = pc.app();
    let had = a.settings();
    let mut setup = Held::new(had.clone());
    pc.hold();
    a.save_since(&had, &with(&had, |v| v["fontSize"] = 20.into()));
    a.store_flushed();
    // Setup asks for the settings first, as it does before each save.
    let fresh = a.fresh(Duration::ZERO).unwrap();
    setup.begins(Some(&fresh.clone().into()));
    let asked: Value = serde_json::from_str(&fresh).unwrap();
    assert_eq!(asked["fontSize"], 20);
    let picked = with(&asked, |v| v["leagueId"] = "Mirage".into());
    setup.saved(&a, picked.clone(), &picked.to_string(), true);
    a.store_flushed();
    a.save_since(&had, &with(&had, |v| v["animations"] = false.into()));
    a.store_flushed();
    a.save_with(|now| with(now, |v| v["widgets"][0]["ratings"] = json!({ "reflect": 3 })));
    a.store_flushed();
    let all = with(&had, |v| {
        v["fontSize"] = 20.into();
        v["leagueId"] = "Mirage".into();
        v["animations"] = false.into();
        v["widgets"][0]["ratings"] = json!({ "reflect": 3 });
    });
    assert_eq!(*a.settings(), all);
    pc.let_go();
    // One more, that knows of none of them.
    a.save_since(&had, &with(&had, |v| v["overlayKey"] = "F6".into()));
    assert!(soon(|| read(&pc.at())["overlayKey"] == "F6"));
    assert_eq!(read(&pc.at()), with(&all, |v| v["overlayKey"] = "F6".into()));
}

#[test]
fn let_go_while_the_app_ends() {
    let pc = Pc::new("ends", &first());
    let (a, _) = pc.app();
    a.settings();
    pc.hold();
    a.change(|v| v["fontSize"] = 20.into());
    std::thread::sleep(Duration::from_millis(1200));
    std::thread::scope(|s| {
        let end = s.spawn(|| a.before_quit());
        std::thread::sleep(Duration::from_millis(1000));
        pc.let_go();
        assert_eq!(end.join().unwrap(), End::Saved);
    });
    assert_eq!(read(&pc.at())["fontSize"], 20);
    assert!(!pc.unsaved().exists());
}

#[test]
fn held_to_the_end_the_next_start_has_it() {
    for still in [false, true] {
        let pc = Pc::new(if still { "next-held" } else { "next" }, &first());
        let (a, log) = pc.app();
        a.settings();
        pc.hold();
        a.change(|v| v["fontSize"] = 20.into());
        let begun = Instant::now();
        assert_eq!(a.before_quit(), End::Beside);
        assert!(begun.elapsed() < Duration::from_secs(4));
        assert_eq!(log.count("next start"), 1);
        // That run is over: its thread mustn't help this one.
        std::mem::forget(a);
        let copy = std::env::temp_dir().join(format!("woke-refused-{still}-copy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&copy);
        std::fs::create_dir_all(copy.join("apt-data")).unwrap();
        let next = Pc { aside: copy.join("aside.json"), kept: copy };
        std::fs::copy(&pc.aside, next.at()).unwrap();
        if still {
            next.hold();
        }
        // After that: the folder in the file's place is new, and Windows copies a file with its old time.
        std::fs::write(next.unsaved(), std::fs::read(pc.unsaved()).unwrap()).unwrap();
        let (b, _) = next.app();
        assert_eq!(b.settings()["fontSize"], 20);
        assert_eq!(b.notice(), None);
        if still {
            next.let_go();
            b.change(|v| v["leagueId"] = "Mirage".into());
            b.store_flushed();
        } else {
            assert!(!next.unsaved().exists());
        }
        assert_eq!(read(&next.at())["fontSize"], 20);
    }
}

/// Something else saved the settings since, such as an older version of the app: those are newer.
#[test]
fn an_older_leftover_doesnt_go_over_newer_settings() {
    let pc = Pc::new("older", &first());
    std::fs::write(pc.unsaved(), with(&first(), |v| v["fontSize"] = 20.into()).to_string()).unwrap();
    std::thread::sleep(Duration::from_millis(50));
    std::fs::write(pc.at(), with(&first(), |v| v["fontSize"] = 24.into()).to_string()).unwrap();
    let (a, _) = pc.app();
    assert_eq!(a.settings()["fontSize"], 24);
    assert!(!pc.unsaved().exists());
}

struct Breaks(Mutex<bool>);
impl Events for Breaks {
    fn send(&self, _: &str, _: Value) {}
    fn log(&self, line: &str) {
        if line.contains("Couldn't save") && !std::mem::replace(&mut *self.0.lock().unwrap(), true) {
            std::panic::resume_unwind(Box::new(()))
        }
    }
}

/// What waits beside the file goes only when the file has it, not when a page's temporary save is written.
#[test]
fn a_temporary_save_leaves_what_waits() {
    let pc = Pc::new("temporary", &first());
    pc.hold();
    std::thread::sleep(Duration::from_millis(50));
    let waits = with(&first(), |v| v["fontSize"] = 20.into());
    std::fs::write(pc.unsaved(), waits.to_string()).unwrap();
    let log = Arc::new(Breaks(Mutex::default()));
    let app = Setup::new(&pc.kept, Arc::new(Quiet), log.clone());
    assert_eq!(app.settings()["fontSize"], 20);
    let tmp = pc.kept.join("apt-data/config.json.tmp");
    std::fs::create_dir(&tmp).unwrap();
    std::fs::write(tmp.join("in use"), "").unwrap();
    assert!(app.replace(&with(&waits, |v| v["fontSize"] = 21.into()).to_string(), true, true));
    assert!(soon(|| *log.0.lock().unwrap()));
    std::fs::remove_dir_all(&tmp).unwrap();
    // The thread says so a moment after it broke off.
    assert!(soon(|| app.last_try(Duration::from_secs(1)) == End::Saved));
    assert_eq!((read(&tmp)["fontSize"].clone(), read(&pc.unsaved())), (21.into(), waits));
}

/// A panic in a write leaves the next save to be written, and the end of the app doesn't wait.
#[test]
fn a_write_that_broke_off_is_not_the_last() {
    let pc = Pc::new("broke", &json!({ "widgets": [], "n": 0 }));
    let log = Arc::new(Breaks(Mutex::default()));
    let app = Setup::new(&pc.kept, Arc::new(Quiet), log.clone());
    app.settings();
    pc.hold();
    app.edit(|v| v["n"] = 1.into());
    assert!(soon(|| *log.0.lock().unwrap()));
    pc.let_go();
    app.edit(|v| v["n"] = 2.into());
    assert!(soon(|| read(&pc.at())["n"] == 2));
    assert_eq!(app.last_try(Duration::from_secs(5)), End::Saved);
    // The app ends before another save comes: the one that broke off goes in, or waits beside the file.
    *log.0.lock().unwrap() = false;
    pc.hold();
    app.edit(|v| v["n"] = 3.into());
    assert!(soon(|| *log.0.lock().unwrap()));
    assert_eq!(app.last_try(Duration::from_secs(1)), End::Beside);
    assert_eq!(read(&pc.unsaved())["n"], 3);
    // Nobody waits for a write that no thread is at: the app ends right after this.
    let (done, ended) = std::sync::mpsc::channel();
    let same = app.clone();
    std::thread::spawn(move || {
        same.store_flushed();
        same.host_state(Value::Null);
        same.playing(woke_setup::Game::Poe1);
        let _ = done.send(same.settings()["n"].clone());
    });
    assert_eq!(ended.recv_timeout(Duration::from_secs(10)), Ok(3.into()));
    pc.let_go();
    assert_eq!(app.last_try(Duration::from_secs(5)), End::Saved);
    assert_eq!((read(&pc.at())["n"].clone(), pc.unsaved().exists()), (3.into(), false));
}
