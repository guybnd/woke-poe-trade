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
                for i in 0..1500 {
                    their_save(&file, &i.to_string());
                    assert_eq!(now()["poe2StashExclude"], json!([i.to_string()]), "theirs was undone");
                }
                done.send(()).unwrap();
            }
        };
        let ours = move || {
            for i in 0..1500 {
                a.change_prefs(&json!({ "autoUpdate": i % 2 == 0, "updateWhilePlaying": i % 3 == 0 }));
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
        assert_eq!((&p["poe2StashExclude"], &p["autoUpdate"], &p["stashSignedIn"]), (&json!(["1499"]), &json!(false), &json!(true)));
        let _ = std::fs::remove_dir_all(kept);
    }
}
