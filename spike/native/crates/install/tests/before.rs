//! Taking the place of today's app and giving it back, without Windows: what is
//! where after an error or a power cut at every step, and what is asked and fetched first.
// A test build refuses the names used here, which is its job: tests/lock.rs looks at that.
#![cfg(not(feature = "test-build"))]
use sha2::Digest;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use woke_install::before::*;
use woke_install::fetch::{Reply, Web};
use woke_install::identity::Identity;
use woke_install::layout::Root;
use woke_install::pack::Fail;
use woke_install::{Version, before, now_ms};

struct Dir(PathBuf);
impl Dir {
    fn new() -> Dir { static N: AtomicU32 = AtomicU32::new(0); let d = std::env::temp_dir().join(format!("woke-before-{}-{}", std::process::id(), N.fetch_add(1, Relaxed))); std::fs::create_dir_all(&d).unwrap(); Dir(d) }
}
impl Drop for Dir { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
fn v(s: &str) -> Version { Version::read(s).unwrap() }
fn put(at: &Path, b: impl AsRef<[u8]>) { std::fs::create_dir_all(at.parent().unwrap()).unwrap(); std::fs::write(at, b).unwrap() }
fn who() -> Identity { Identity::read(include_bytes!("../../../packaging/today.json")).unwrap() }
/// Every file below, with what is in it.
fn all(dir: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(d: &Path, top: &Path, out: &mut Vec<(String, Vec<u8>)>) { for e in std::fs::read_dir(d).into_iter().flatten().flatten() { let p = e.path(); if p.is_dir() { walk(&p, top, out) } else { out.push((p.strip_prefix(top).unwrap().to_string_lossy().into(), std::fs::read(&p).unwrap())) } } }
    let mut out = vec![];
    walk(dir, dir, &mut out);
    out.sort();
    out
}

struct Pc { dir: Dir, who: Identity, b: Beside }
impl Pc {
    /// Today's app in its folder, and this one whole beside it.
    fn new() -> Pc {
        let (dir, who) = (Dir::new(), who());
        let b = Beside::of(&who, &dir.0);
        for f in ["Woke PoE Trade.exe", "resources/app.asar", "resources/elevate.exe", "locales/en-US.pak", "Uninstall Woke PoE Trade.exe", "icudtl.dat"] { put(&b.root.join(f), format!("today's {f}")) }
        for f in ["Woke PoE Trade.exe", "install.json", "state.json", "Uninstall.exe", "versions/1.340.0/woke-app.exe"] { put(&b.new.join(f), format!("native's {f}")) }
        Pc { dir, who, b }
    }
    fn root(&self) -> Root { Root(self.b.root.clone()) }
    fn record(&self, version: &str) {
        let (files, bytes) = size_of(&self.b.before).unwrap();
        let cached = self.dir.0.join("woke-poe-trade-updater/installer.exe");
        write_record(&self.b.root, &Record { version: Some(v(version)), at: now_ms(), files, bytes, setup: woke_install::pack::sum_of(&cached) }).unwrap();
    }
}

#[test]
fn both_ways() {
    let pc = Pc::new();
    let (today, native) = (all(&pc.b.root), all(&pc.b.new));
    assert!(pc.b.has_todays(&pc.who));
    exchange(&pc.b, &pc.b.before, Some(&pc.b.new)).unwrap();
    assert_eq!((all(&pc.b.root), all(&pc.b.before)), (native.clone(), today.clone()));
    assert!(!pc.b.new.exists() && !pc.b.moving.exists() && !pc.b.has_todays(&pc.who));
    exchange(&pc.b, &pc.b.left, Some(&pc.b.before)).unwrap();
    assert_eq!((all(&pc.b.root), all(&pc.b.left)), (today, native));
    assert!(!pc.b.before.exists() && pc.b.has_todays(&pc.who));
}

/// An error at each step: everything is where it was. And a power cut there: the next look puts it back.
#[test]
fn a_stop_at_every_step() {
    for cut in [false, true] {
        for at in 0.. {
            let pc = Pc::new();
            let (today, native) = (all(&pc.b.root), all(&pc.b.new));
            let mut n = 0;
            let mut shift = |a: &Path, b: &Path| {
                n += 1;
                if n == at + 1 { if cut { panic!("power cut") } return Err("in use".into()) }
                std::fs::rename(a, b).map_err(|e| e.to_string())
            };
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| exchange_with(&pc.b, &pc.b.before, Some(&pc.b.new), &mut shift)));
            match got {
                Ok(Ok(())) => { assert_eq!(at, 10, "every step was tried"); assert_eq!(all(&pc.b.before), today); break }
                Ok(Err(e)) => assert_eq!(e, "in use"),
                Err(_) => assert!(undo(&pc.b).unwrap()),
            }
            assert_eq!((all(&pc.b.root), all(&pc.b.new)), (today, native), "step {at}, cut {cut}");
            assert!(!pc.b.moving.exists() && !pc.b.before.exists());
            assert!(!undo(&pc.b).unwrap());
        }
    }
}

/// Cut off while it was putting things back: once more does the rest.
#[test]
fn undoing_can_be_cut_too() {
    let pc = Pc::new();
    let (today, native) = (all(&pc.b.root), all(&pc.b.new));
    let mut n = 0;
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| exchange_with(&pc.b, &pc.b.before, Some(&pc.b.new), &mut |a, b| { n += 1; assert!(n < 9); std::fs::rename(a, b).map_err(|e| e.to_string()) })));
    // By hand, a part of what undo does.
    std::fs::rename(pc.b.root.join("Woke PoE Trade.exe"), pc.b.new.join("Woke PoE Trade.exe")).ok();
    std::fs::rename(pc.b.before.join("icudtl.dat"), pc.b.root.join("icudtl.dat")).ok();
    assert!(undo(&pc.b).unwrap());
    assert_eq!((all(&pc.b.root), all(&pc.b.new)), (today, native));
}

/// Its own setup puts it in, and stops halfway: this app is back whole.
#[test]
fn a_setup_that_stops_halfway() {
    let pc = Pc::new();
    exchange(&pc.b, &pc.b.before, Some(&pc.b.new)).unwrap();
    let native = all(&pc.b.root);
    exchange(&pc.b, &pc.b.left, None).unwrap();
    assert!(all(&pc.b.root).is_empty() && pc.b.moving.exists());
    put(&pc.b.root.join("Woke PoE Trade.exe"), "half");
    put(&pc.b.root.join("resources/app.asar"), "half");
    assert!(undo(&pc.b).unwrap());
    assert_eq!(all(&pc.b.root), native);
    exchange(&pc.b, &pc.b.left, None).unwrap();
    put(&pc.b.root.join("Woke PoE Trade.exe"), "whole");
    settled(&pc.b).unwrap();
    assert!(!undo(&pc.b).unwrap() && all(&pc.b.root).len() == 1);
}

/// Another program works in the folder itself: its files move all the same.
#[cfg(windows)]
#[test]
fn a_program_that_works_in_the_folder() {
    let pc = Pc::new();
    let mut c = std::process::Command::new("cmd").args(["/c", "ping -n 20 127.0.0.1 > nul"]).current_dir(&pc.b.root).spawn().unwrap();
    let got = exchange(&pc.b, &pc.b.before, Some(&pc.b.new));
    let _ = c.kill();
    let _ = c.wait();
    got.unwrap();
    // And a file that is open keeps all of it where it is.
    let native = all(&pc.b.root);
    let _open = { use std::os::windows::fs::OpenOptionsExt; std::fs::File::options().read(true).share_mode(1).open(pc.b.root.join("Uninstall.exe")).unwrap() };
    assert!(exchange(&pc.b, &pc.b.left, Some(&pc.b.before)).is_err());
    assert_eq!(all(&pc.b.root), native);
}

// ---------- What is asked and fetched ----------

#[derive(Default)]
struct Fake { files: HashMap<String, Vec<u8>>, /** Every answer ends after so many bytes. */ cut: Option<usize>, asked: std::sync::Mutex<Vec<String>> }
impl Web for Fake {
    fn get(&self, url: &str, range: Option<(u64, u64)>) -> Result<Reply, String> {
        self.asked.lock().unwrap().push(url.into());
        let Some(b) = self.files.get(url) else { return if self.files.is_empty() { Err("Couldn't connect: no network".into()) } else { Ok(Reply { status: 404, from: None, body: Box::new(std::io::empty()) }) } };
        let (from, to) = range.map_or((0, b.len()), |(a, z)| (a as usize, z as usize));
        let part = b[from..to].iter().copied().take(self.cut.filter(|_| range.is_some()).unwrap_or(usize::MAX)).collect::<Vec<_>>();
        Ok(Reply { status: if range.is_some() { 206 } else { 200 }, from: range.map(|r| r.0), body: Box::new(std::io::Cursor::new(part)) })
    }
}
/// The last version of today's app: packaging/last-of-today.mjs.
fn last() -> String { who().over.unwrap().newest.to_string() }
fn feed(text: &str) -> Fake { Fake { files: [(who().over.unwrap().feed, text.as_bytes().to_vec())].into(), ..Default::default() } }

#[test]
fn only_a_version_that_is_still_given_out() {
    let over = who().over.unwrap();
    let ask = |t: &str| may_come(&feed(t), &over, v("1.340.0"));
    for yes in ["version: 1.340.0\n", "version: 1.340.0\nstagingPercentage: 5\n", "version: '1.340.1'\nstagingPercentage: 100\n", "version: 1.340.0\nstagingPercentage: 0.5\n"] { assert_eq!(ask(yes), Ok(()), "{yes}") }
    for no in ["version: 1.340.0\nstagingPercentage: 0\n", "version: 1.330.47\n", "<html>", ""] { assert!(ask(no).is_err(), "{no}") }
    assert!(may_come(&Fake::default(), &over, v("1.340.0")).unwrap_err().contains("another time"));
}

const TODAYS: &[u8] = b"MZ today's own setup, long enough to come in a few parts";
fn release(version: &str) -> Fake {
    let over = who().over.unwrap();
    let (at, name) = (over.releases.replace("{version}", version), over.setup_of(v(version)));
    let sum = woke_base::text::base64(&sha2::Sha512::digest(TODAYS));
    let list = format!("version: {version}\nfiles:\n  - url: {name}\n    sha512: {sum}\n    size: {}\npath: {name}\nsha512: {sum}\nreleaseDate: '2026-12-24T03:58:00.000Z'\n", TODAYS.len());
    Fake { files: [(format!("{at}latest.yml"), list.into_bytes()), (format!("{at}{name}"), TODAYS.to_vec())].into(), ..Default::default() }
}
fn ready(pc: &Pc, web: &Fake) -> Result<(), Fail> { prepare(&pc.root(), &pc.who, &pc.dir.0, web, &Default::default(), &|_, _| {}) }

#[test]
fn its_own_files_first_then_its_setup_then_a_download() {
    let pc = Pc::new();
    put(&pc.dir.0.join("woke-poe-trade-updater/installer.exe"), TODAYS);
    exchange(&pc.b, &pc.b.before, Some(&pc.b.new)).unwrap();
    pc.record(&last());
    let none = Fake::default();
    ready(&pc, &none).unwrap();
    assert_eq!(way(&pc.root(), &pc.who, &pc.b), Some(Way::Folder));
    // A cleaner took one of its files: with no connection its setup does.
    std::fs::remove_file(pc.b.before.join("icudtl.dat")).unwrap();
    assert_eq!(way(&pc.root(), &pc.who, &pc.b), None);
    ready(&pc, &none).unwrap();
    let setup = pc.b.root.join(SETUP);
    assert_eq!(way(&pc.root(), &pc.who, &pc.b), Some(Way::Setup(setup.clone())));
    assert_eq!(std::fs::read(&setup).unwrap(), TODAYS);
    // That one is damaged: fetched, also when each answer breaks off.
    std::fs::remove_file(&setup).unwrap();
    put(&pc.dir.0.join("woke-poe-trade-updater/installer.exe"), "damaged");
    assert!(ready(&pc, &none).is_err() && way(&pc.root(), &pc.who, &pc.b).is_none());
    ready(&pc, &Fake { cut: Some(20), ..release(&last()) }).unwrap();
    assert_eq!(std::fs::read(&setup).unwrap(), TODAYS);
}

#[test]
fn a_wrong_download_is_never_kept() {
    let pc = Pc::new();
    exchange(&pc.b, &pc.b.before, Some(&pc.b.new)).unwrap();
    put(&pc.b.root.join("before.json"), "{}");
    let mut web = release(&last());
    web.files.iter_mut().filter(|f| f.0.ends_with(".exe")).for_each(|f| f.1[5] ^= 1);
    assert!(matches!(ready(&pc, &web), Err(Fail::Damaged(_))));
    assert!(way(&pc.root(), &pc.who, &pc.b).is_none() && !pc.b.root.join("before-setup.half").exists());
}

/// One from before today's app could leave updates alone would take this one again at once.
#[test]
fn an_older_one_goes_back_to_the_newest() {
    let pc = Pc::new();
    put(&pc.dir.0.join("woke-poe-trade-updater/installer.exe"), "an old setup");
    exchange(&pc.b, &pc.b.before, Some(&pc.b.new)).unwrap();
    pc.record("1.330.9");
    assert_eq!(offered(&pc.root(), &pc.who, None), Some(v(&last())));
    assert_eq!(way(&pc.root(), &pc.who, &pc.b), None);
    ready(&pc, &release(&last())).unwrap();
    assert_eq!(std::fs::read(pc.b.root.join(SETUP)).unwrap(), TODAYS);
    pc.record("1.330.10");
    assert_eq!(offered(&pc.root(), &pc.who, None), Some(v("1.330.10")));
}

#[test]
fn who_had_the_portable_one_or_none() {
    let pc = Pc::new();
    let roaming = pc.dir.0.join("Roaming");
    assert_eq!(offered(&pc.root(), &pc.who, Some(&roaming)), None);
    put(&roaming.join("woke-poe-trade/apt-data/config.json"), "{}");
    assert_eq!(offered(&pc.root(), &pc.who, Some(&roaming)), Some(v(&last())));
}

#[test]
fn the_one_file_in_todays_data() {
    let (d, over) = (Dir::new(), who().over.unwrap());
    let data = d.0.join("woke-poe-trade");
    for f in ["apt-data/config.json", "apt-data/woke-app.json", "woke-docs/a.json"] { put(&data.join(f), f) }
    let before = all(&data);
    let skip = |t: &str| serde_json::from_str::<serde_json::Value>(t).unwrap()["skip"].clone();
    let at = data.join("apt-data/woke-rollback.json");
    let s = Skip::write(&d.0, &over).unwrap();
    assert_eq!(skip(&std::fs::read_to_string(&at).unwrap()), "1.999.999");
    let mut now = all(&data);
    now.retain(|f| !f.0.ends_with("woke-rollback.json"));
    assert_eq!(now, before);
    s.take_back();
    assert_eq!(all(&data), before);
    // What is there stays, as does a skip that reaches further.
    let had = r#"{"skip":"1.330.45","more":1}"#;
    assert_eq!(serde_json::from_str::<serde_json::Value>(&skipping(Some(had), over.skip)).unwrap(), serde_json::json!({ "skip": "1.999.999", "more": 1 }));
    assert_eq!(skip(&skipping(Some(r#"{"skip":"3.0.0"}"#), over.skip)), "3.0.0");
    for bad in ["", "[]", "nonsense", r#"{"skip":7}"#] { assert_eq!(skip(&skipping(Some(bad), over.skip)), "1.999.999") }
    put(&at, had);
    Skip::write(&d.0, &over).unwrap().take_back();
    assert_eq!(std::fs::read_to_string(&at).unwrap(), had);
}

#[test]
fn its_folder_goes_after_two_weeks() {
    let pc = Pc::new();
    put(&pc.dir.0.join("woke-poe-trade-updater/installer.exe"), TODAYS);
    put(&pc.dir.0.join("woke-poe-trade-updater/pending/new.exe"), "native's setup");
    exchange(&pc.b, &pc.b.before, Some(&pc.b.new)).unwrap();
    pc.record(&last());
    before::tidy(&pc.root(), &pc.who, &pc.dir.0);
    assert!(pc.b.before.exists());
    let mut r = record(&pc.root()).unwrap();
    r.at -= (KEPT_DAYS * 24 + 1) * 3600 * 1000;
    write_record(&pc.b.root, &r).unwrap();
    before::tidy(&pc.root(), &pc.who, &pc.dir.0);
    assert!(!pc.b.before.exists() && !pc.dir.0.join("woke-poe-trade-updater/pending").exists());
    ready(&pc, &Fake::default()).unwrap();
    assert!(matches!(way(&pc.root(), &pc.who, &pc.b), Some(Way::Setup(_))));
}

/// The versions this app will have are below what today's is told to skip, and it is this app's entry.
#[test]
fn the_description_of_today() {
    let w = who();
    let o = w.over.as_ref().unwrap();
    assert_eq!((w.entry(), w.starter().as_str(), w.folder.as_str()), ("800d5147-2814-58fe-a1a2-25d40c5ddaf2", "Woke PoE Trade.exe", "woke-poe-trade"));
    assert!(o.goes_to(None) == v(&last()) && o.oldest == v("1.330.10") && o.skip == v("1.999.999"));
    let text = include_str!("../../../packaging/today.json");
    for (a, b) in [("\"1.999.999\"", "\"1.330.40\""), ("woke-poe-trade-updater", ".."), ("Setup-{version}.exe", "Setup.exe")] { assert!(text.contains(a)); assert!(Identity::read(text.replace(a, b).as_bytes()).is_err(), "{b}") }
}

/// The three descriptions tell of one today's app, and the real one's updates don't hang on GitHub's "latest".
#[test]
fn the_real_description() {
    let read = |t: &str| serde_json::from_str::<serde_json::Value>(t).unwrap();
    let (real, wine, made_up) = (read(include_str!("../../../packaging/real.json")), read(include_str!("../../../packaging/today.json")), read(include_str!("../../../packaging/move.json")));
    for k in ["oldest", "newest", "skip"] { assert!(real["over"][k] == wine["over"][k] && real["over"][k] == made_up["over"][k], "{k}: use packaging/last-of-today.mjs") }
    let mut same = real.clone();
    for k in ["latest", "releases"] { same[k] = wine[k].clone(); }
    for k in ["feed", "releases"] { same["over"][k] = wine["over"][k].clone(); }
    assert_eq!(same, wine, "only the addresses differ");
    let i = Identity::read(real.to_string().as_bytes()).unwrap();
    let o = i.over.unwrap();
    for a in [&i.latest, &i.releases, &o.feed, &o.releases] { assert!(a.starts_with("https://") && a.contains("guybnd/woke-poe-trade"), "{a}") }
    assert!(!i.latest.contains("releases/latest") && !i.releases.contains("latest") && o.feed.ends_with("/releases/latest/download/latest.yml"));
}
