//! woke-app.json has two writers: this crate, and crates/background for the
//! stash reader's switches. Here that one is played by a copy of its `save`.
use serde_json::{Map, Value, json};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use woke_setup::{Desk, Places, Setup};

struct Quiet;
impl Desk for Quiet {
    fn places(&self) -> Places {
        Places::default()
    }
    fn version(&self) -> String {
        "0".into()
    }
}

/// `Prefs::save` in crates/background/src/site/prefs.rs, with the lock it needs.
fn their_save(file: &Path, exclude: &str) {
    let _file = woke_prefs_lock::hold();
    let mut all: Map<String, Value> = match std::fs::read(file) {
        Ok(b) => serde_json::from_slice(&b).expect("never half a file"),
        Err(_) => Map::new(),
    };
    for (k, v) in [("experimental", json!(true)), ("stashReader", json!(true)), ("stashReaderChosen", json!(true)), ("stashSignedIn", json!(true)), ("poe2StashSync", json!(true)), ("poe2StashExclude", json!([exclude])), ("poe2StashExcludeChosen", json!(true))] {
        all.insert(k.into(), v);
    }
    let tmp = file.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(&all).unwrap()).unwrap();
    std::fs::rename(tmp, file).unwrap();
}

const ROUNDS: usize = 60;

#[test]
fn neither_undoes_the_other() {
    // Also from a file of an older version, whose first read writes it.
    for (round, old) in [None, Some(json!({ "wizardShown": true, "stashReader": true, "poe2StashExclude": ["a"] }))].into_iter().enumerate() {
        let kept = std::env::temp_dir().join(format!("woke-shared-{round}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&kept);
        let file = kept.join("apt-data/woke-app.json");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        if let Some(old) = old {
            std::fs::write(&file, old.to_string()).unwrap();
        }
        let a = Setup::new(&kept, Arc::new(Quiet), Arc::new(|_: &str, _: Value| {}));
        let now = {
            let file = file.clone();
            move || -> Value {
                let _file = woke_prefs_lock::hold();
                serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap()
            }
        };
        let (done, ended) = std::sync::mpsc::channel();
        let theirs = {
            let (done, now, file) = (done.clone(), now.clone(), file.clone());
            move || {
                for i in 0..ROUNDS {
                    their_save(&file, &i.to_string());
                    assert_eq!(now()["poe2StashExclude"], json!([i.to_string()]), "theirs was undone");
                }
                done.send(()).unwrap();
            }
        };
        let ours = move || {
            for i in 0..ROUNDS {
                a.change_prefs(&json!({ "autoUpdate": i % 2 == 0, "updateWhilePlaying": i % 3 == 0 })).unwrap();
                let p = now();
                assert_eq!((&p["autoUpdate"], &p["updateWhilePlaying"]), (&json!(i % 2 == 0), &json!(i % 3 == 0)), "ours was undone");
            }
            done.send(()).unwrap();
        };
        let both = [std::thread::spawn(theirs), std::thread::spawn(ours)];
        for _ in 0..2 {
            ended.recv_timeout(Duration::from_secs(60)).expect("one of them failed or waits for ever");
        }
        both.into_iter().for_each(|t| t.join().unwrap());
        let p: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        assert_eq!((&p["poe2StashExclude"], &p["autoUpdate"], &p["stashSignedIn"]), (&json!([(ROUNDS - 1).to_string()]), &json!(false), &json!(true)));
        let _ = std::fs::remove_dir_all(kept);
    }
}

/// The stash reader's switches changed in the file since ours were read, and
/// it can't be read as the player changes another one.
#[test]
fn a_file_that_cannot_be_read_is_never_written_from_a_guess() {
    #[cfg(unix)]
    fn hold(file: &Path) -> impl Drop + Send + use<> {
        use std::os::unix::fs::PermissionsExt;
        struct Held(std::path::PathBuf);
        impl Drop for Held {
            fn drop(&mut self) {
                let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o600));
            }
        }
        std::fs::set_permissions(file, std::fs::Permissions::from_mode(0)).unwrap();
        Held(file.into())
    }
    // As a scanner or a backup has it: nobody else reads it, but it can be replaced.
    #[cfg(windows)]
    fn hold(file: &Path) -> impl Drop + Send + use<> {
        use std::os::windows::fs::OpenOptionsExt;
        struct Held(#[allow(dead_code)] std::fs::File);
        impl Drop for Held {
            fn drop(&mut self) {}
        }
        Held(std::fs::OpenOptions::new().read(true).share_mode(4).open(file).unwrap())
    }
    struct Half(std::path::PathBuf, String);
    impl Half {
        fn of(file: &Path) -> Half {
            let whole = std::fs::read_to_string(file).unwrap();
            std::fs::write(file, &whole[..whole.len() / 2]).unwrap();
            Half(file.into(), whole)
        }
    }
    impl Drop for Half {
        fn drop(&mut self) {
            // Not over what was saved meanwhile: that is what the test looks for.
            if std::fs::read_to_string(&self.0).is_ok_and(|t| serde_json::from_str::<Value>(&t).is_err()) {
                std::fs::write(&self.0, &self.1).unwrap();
            }
        }
    }
    for (name, half) in [("locked", false), ("half", true)] {
        for frees in [false, true] {
            let kept = std::env::temp_dir().join(format!("woke-unread-{name}-{frees}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&kept);
            let file = kept.join("apt-data/woke-app.json");
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, json!({ "stashReader": false, "stashReaderChosen": true, "autoUpdate": true }).to_string()).unwrap();
            let a = Setup::new(&kept, Arc::new(Quiet), Arc::new(|_: &str, _: Value| {}));
            assert!(!a.prefs().stash_reader);
            their_save(&file, "gems");
            let held: Box<dyn std::any::Any + Send> = if half { Box::new(Half::of(&file)) } else { Box::new(hold(&file)) };
            let later = frees.then_some(Duration::from_millis(50));
            let (held, freed) = match later {
                Some(ms) => (None, Some(std::thread::spawn(move || { std::thread::sleep(ms); drop(held) }))),
                None => (Some(held), None),
            };
            let done = a.change_prefs(&json!({ "autoUpdate": false }));
            drop(held);
            if let Some(t) = freed { t.join().unwrap() }
            let p: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
            assert_eq!((&p["stashReader"], &p["stashSignedIn"], &p["poe2StashSync"], &p["poe2StashExclude"]), (&json!(true), &json!(true), &json!(true), &json!(["gems"])), "{name}, frees {frees}: the reader's switches went back");
            assert_eq!((done.is_ok(), &p["autoUpdate"]), (frees, &json!(!frees)), "{name}, frees {frees}");
            // What wasn't saved isn't shown as if it was, and the next change works.
            assert_eq!(a.prefs().auto_update, !frees);
            assert!(!a.change_prefs(&json!({ "autoUpdate": false })).unwrap().auto_update);
            let _ = std::fs::remove_dir_all(kept);
        }
    }
}
