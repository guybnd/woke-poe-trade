//! The page's looks out of the browser storage in tests/storage, which today's
//! page wrote in today's Electron (goldens/setup/storage.mjs --keep). It also
//! holds what other sites kept there, marked MADE-UP-SECRET.
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use woke_setup::storage::{Looks, bring};
use woke_setup::{Desk, Game, Places, Setup};

const ALL: [&str; 4] = ["poe1", "poe2", "poe1-packed", "poe2-packed"];
const DB: &str = "Local Storage/leveldb";

struct Folder(PathBuf);
impl Folder {
    fn new(name: &str) -> Folder {
        let d = std::env::temp_dir().join(format!("woke-looks-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Folder(d)
    }
    /// Today's folder with the storage of `which`.
    fn of(which: &str, name: &str) -> Folder {
        let f = Folder::new(&format!("{name}-{which}"));
        for (n, b) in files(&kept(which)) {
            if n != "expected.json" {
                f.put(&format!("{DB}/{n}"), b);
            }
        }
        f
    }
    fn put(&self, at: &str, b: impl AsRef<[u8]>) {
        let p = self.0.join(at);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, b).unwrap();
    }
    fn bring(&self) -> Looks {
        let before = files(&self.0.join(DB));
        let copy = self.0.join("copy");
        let out = bring(&self.0, &copy);
        assert!(!copy.exists(), "the copy is gone again");
        assert_eq!(files(&self.0.join(DB)), before);
        assert!(!format!("{out:?}").contains("MADE-UP-SECRET"));
        out
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn kept(which: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/storage").join(which)
}
fn expected(which: &str) -> Value {
    serde_json::from_slice(&std::fs::read(kept(which).join("expected.json")).unwrap()).unwrap()
}
fn files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| Some((e.file_name().into_string().ok()?, std::fs::read(e.path()).ok()?))).collect()
}

#[test]
fn as_todays_page_kept_them() {
    for which in ALL {
        let f = Folder::of(which, "as");
        let secret = files(&f.0.join(DB)).values().any(|b| b.windows(14).any(|w| w == b"MADE-UP-SECRET"));
        assert!(secret || which.ends_with("packed"), "{which}: other sites are in there");
        let out = f.bring();
        assert_eq!((Value::Object(out.values), out.problem), (expected(which), None), "{which}");
    }
}

#[test]
fn none_is_no_problem() {
    let f = Folder::new("none");
    assert_eq!(f.bring(), Looks::default());
    std::fs::create_dir_all(f.0.join("Local Storage")).unwrap();
    assert_eq!(f.bring(), Looks::default());
}

/// It says so, brings what is still sound, and never a changed value.
#[test]
fn damaged() {
    for which in ALL {
        let want = expected(which);
        let sound = |out: &Looks| out.values.iter().filter(|(k, v)| want[*k] != **v).map(|(k, _)| k.clone()).collect::<Vec<_>>();
        for name in files(&kept(which)).into_keys().filter(|n| n != "expected.json") {
            let gone = Folder::of(which, "gone");
            std::fs::remove_file(gone.0.join(DB).join(&name)).unwrap();
            let out = gone.bring();
            assert!(out.problem.is_some(), "{which} without {name}");
            if name == "CURRENT" || name.starts_with("MANIFEST") {
                assert_eq!(Value::Object(out.values), want, "{which} without {name}: the others have it all");
            }
            let noise = Folder::of(which, "noise");
            noise.put(&format!("{DB}/{name}"), [0x5au8; 900]);
            assert!(noise.bring().problem.is_some(), "{which}, noise as {name}");
        }
        let main = if which.ends_with("packed") { "000003.ldb" } else { "000003.log" };
        let whole = std::fs::read(kept(which).join(main)).unwrap();
        for part in [3, 2] {
            let mut b = whole.clone();
            b[whole.len() / part] ^= 0x10;
            let f = Folder::of(which, "bit");
            f.put(&format!("{DB}/{main}"), b);
            let out = f.bring();
            assert!(out.problem.is_some(), "{which}: one bit");
            assert_eq!(sound(&out), Vec::<String>::new(), "{which}: one bit");
        }
    }
}

/// Any bytes at all: an answer, never a crash, and never for long.
#[test]
fn any_change_is_survived() {
    let mut seed = 7u64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as usize
    };
    // One folder each: a damaged one is tried for a second.
    let jobs: Vec<_> = (0..160)
        .map(|i| {
            let which = ALL[i % 4];
            let f = Folder::of(which, &format!("any-{i}"));
            let names: Vec<String> = files(&f.0.join(DB)).into_keys().collect();
            let name = &names[next(names.len())];
            let mut b = std::fs::read(f.0.join(DB).join(name)).unwrap();
            match i % 3 {
                0 => b.truncate(next(b.len())),
                1 => (0..8).for_each(|_| {
                    let at = next(b.len());
                    b[at] = next(256) as u8;
                }),
                _ => {
                    let at = next(b.len());
                    b.splice(at..at, vec![0xff; 40]);
                }
            }
            f.put(&format!("{DB}/{name}"), b);
            std::thread::spawn(move || drop(f.bring()))
        })
        .collect();
    jobs.into_iter().for_each(|j| j.join().unwrap());
}

#[cfg(unix)]
#[test]
fn locked_or_a_link() {
    use std::os::unix::fs::PermissionsExt;
    let rights = |p: &Path, m: u32| std::fs::set_permissions(p, std::fs::Permissions::from_mode(m)).unwrap();
    for which in ALL {
        let f = Folder::of(which, "locked");
        for (name, _) in files(&f.0.join(DB)) {
            rights(&f.0.join(DB).join(&name), 0);
            assert!(f.bring().problem.is_some(), "{which}: {name}");
            rights(&f.0.join(DB).join(&name), 0o600);
        }
        rights(&f.0.join(DB), 0);
        let out = f.bring();
        rights(&f.0.join(DB), 0o700);
        assert!(out.problem.unwrap().starts_with("EACCES") && out.values.is_empty(), "{which}");

        let link = Folder::new(&format!("link-{which}"));
        std::fs::create_dir_all(link.0.join("Local Storage")).unwrap();
        std::os::unix::fs::symlink(f.0.join(DB), link.0.join(DB)).unwrap();
        assert_eq!(bring(&link.0, &link.0.join("copy")).problem.as_deref(), Some("It isn't a plain folder."), "{which}");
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

#[test]
fn with_the_rest_of_the_import() {
    for which in ALL {
        let game = if which.starts_with("poe2") { Game::Poe2 } else { Game::Poe1 };
        for whole in [true, false] {
            let from = Folder::of(which, "import");
            let mut config = woke_settings::Book::of(game).default.clone();
            config["league"] = "Made up".into();
            from.put("apt-data/config.json", config.to_string());
            if !whole {
                for (name, _) in files(&from.0.join(DB)) {
                    from.put(&format!("{DB}/{name}"), "no");
                }
            }
            let to = Folder::new(&format!("import-to-{which}"));
            // From an earlier time it was brought over.
            to.put("apt-data/page-storage.json", json!({ "at": 1, "values": { "woke.uiSize": "77" } }).to_string());
            let a = Setup::new(&to.0, Arc::new(Quiet), Arc::new(|_: &str, _: Value| {}));
            let out = a.bring_over(&from.0).unwrap();
            assert_eq!(a.start(&[game]), game);
            assert_eq!(a.settings()["league"], "Made up", "the settings come either way");
            assert!(std::fs::read_to_string(out.kept_aside.unwrap().join("apt-data/page-storage.json")).unwrap().contains("77"));
            if whole {
                let want = expected(which);
                assert_eq!((out.looks, out.looks_problem), (want.as_object().unwrap().len(), None));
                assert_eq!(Value::Object(a.page_storage()), want);
                let script = a.page_script().unwrap();
                assert!(script.contains("localStorage.setItem") && !script.contains('<'));
            } else {
                assert!(out.looks == 0 && out.looks_problem.is_some());
                assert_eq!((a.page_storage().len(), a.page_script()), (0, None));
            }
            // Nothing of the browser's own files or of other sites is left here.
            fn walk(d: &Path) {
                for e in std::fs::read_dir(d).unwrap().flatten() {
                    let (p, name) = (e.path(), e.file_name().into_string().unwrap());
                    assert!(!["Local Storage", "storage-copy", "CURRENT"].contains(&name.as_str()) && !name.ends_with(".ldb"), "{p:?}");
                    if p.is_dir() { walk(&p) } else { assert!(!String::from_utf8_lossy(&std::fs::read(&p).unwrap()).contains("MADE-UP-SECRET"), "{p:?}") }
                }
            }
            walk(&to.0);
        }
    }
}
