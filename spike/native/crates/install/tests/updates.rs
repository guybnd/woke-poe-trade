//! A whole player's folder against a server on this PC: updating, going back,
//! and every way a download can go wrong. Runs on Windows too (WinHTTP).
// A test build refuses the names used here, which is its job: tests/lock.rs looks at that.
// One for Wine starts only versions with its own mark, which the made-up ones here don't have.
#![cfg(not(any(feature = "test-build", feature = "wine-build")))]
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_install::identity::Identity;
use woke_install::layout::{Note, Ready, Root, State};
use woke_install::pack::{self, Fail, LIST, Manifest, OnDisk, Watch, stage};
use woke_install::rules::is_game;
use woke_install::update::{App, Updater, fetching, there_is, waiting, waits as waits_for};
use woke_install::{Version, fetch, now_ms};

// ---------- A server that can misbehave ----------

#[derive(Default)]
struct Faults {
    /// The next this many answers end halfway.
    cut: AtomicU32,
    /// Every answer ends after this many bytes; 0: none does.
    cut_at: AtomicU64,
    /// The next this many answers for a pack have a wrong byte.
    bad: AtomicU32,
    /// No parts of files: always the whole.
    whole: AtomicBool,
    /// Answers for packs wait.
    slow: AtomicBool,
    /// This status for packs.
    status: AtomicU32,
}
struct Server { at: String, files: Mutex<HashMap<String, Vec<u8>>>, faults: Faults, sent: AtomicU64, asked: Mutex<Vec<String>> }
fn take(n: &AtomicU32) -> bool { n.fetch_update(Relaxed, Relaxed, |v| v.checked_sub(1)).is_ok() }
impl Server {
    fn start() -> Arc<Server> {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let s = Arc::new(Server { at: format!("http://127.0.0.1:{}", l.local_addr().unwrap().port()), files: Mutex::default(), faults: Faults::default(), sent: AtomicU64::new(0), asked: Mutex::default() });
        let it = s.clone();
        std::thread::spawn(move || for c in l.incoming().flatten() { let it = it.clone(); std::thread::spawn(move || it.answer(c)); });
        s
    }
    fn answer(&self, c: TcpStream) -> Option<()> {
        let (mut line, mut range) = (String::new(), None);
        let mut r = BufReader::new(c.try_clone().ok()?);
        r.read_line(&mut line).ok()?;
        let path = line.split(' ').nth(1)?.to_string();
        loop {
            line.clear();
            r.read_line(&mut line).ok()?;
            if line.trim().is_empty() { break }
            if let Some(v) = line.to_ascii_lowercase().strip_prefix("range: bytes=") { let (a, b) = v.trim().split_once('-')?; range = Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()? + 1)) }
        }
        self.asked.lock().unwrap().push(path.clone());
        let mut c = c;
        let is_pack = path.ends_with(".pack");
        let Some(mut body) = self.files.lock().unwrap().get(&path).cloned() else { return write!(c, "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").ok() };
        let status = self.faults.status.load(Relaxed);
        if is_pack && status > 0 { return write!(c, "HTTP/1.1 {status} No\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").ok() }
        let all = body.len();
        let mut head = "HTTP/1.1 200 OK\r\n".to_string();
        if let Some((a, b)) = range.filter(|_| !self.faults.whole.load(Relaxed)) {
            head = format!("HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {a}-{}/{all}\r\n", b - 1);
            body = body[a..b].to_vec();
        }
        write!(c, "{head}Content-Length: {}\r\nConnection: close\r\n\r\n", body.len()).ok()?;
        if is_pack {
            if take(&self.faults.bad) { let mid = body.len() / 2; body[mid] ^= 0x55 }
            if take(&self.faults.cut) { body.truncate(body.len() / 2) }
            let at = self.faults.cut_at.load(Relaxed) as usize;
            if at > 0 { body.truncate(at) }
        }
        for part in body.chunks(16 << 10) {
            while is_pack && self.faults.slow.load(Relaxed) { std::thread::sleep(Duration::from_millis(5)) }
            c.write_all(part).ok()?;
            if is_pack { self.sent.fetch_add(part.len() as u64, Relaxed); }
        }
        c.flush().ok()
    }
    /// As it would lie on the release page: its own folder, and as the newest.
    fn publish(&self, out: &Path, v: &str, newest: bool) {
        let mut f = self.files.lock().unwrap();
        for e in std::fs::read_dir(out).unwrap().flatten() {
            let (name, bytes) = (e.file_name().into_string().unwrap(), std::fs::read(e.path()).unwrap());
            if newest && name == LIST { f.insert(format!("/latest/{name}"), bytes.clone()); }
            f.insert(format!("/{v}/{name}"), bytes);
        }
    }
}

// ---------- A player's PC ----------

struct Dir(PathBuf);
impl Dir {
    fn new() -> Dir {
        static N: AtomicU32 = AtomicU32::new(0);
        let d = std::env::temp_dir().join(format!("woke-install-{}-{}", std::process::id(), N.fetch_add(1, Relaxed)));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }
}
impl Drop for Dir { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }

fn v(s: &str) -> Version { Version::read(s).unwrap() }
/// Bytes that don't squeeze.
fn noise(seed: u64, n: usize) -> Vec<u8> { let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1; (0..n).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x as u8 }).collect() }
fn put(at: &Path, bytes: &[u8]) { std::fs::create_dir_all(at.parent().unwrap()).unwrap(); std::fs::write(at, bytes).unwrap() }

/// An app of one version: a program of its own, a big file that never changes, one that does.
fn release(dir: &Path, version: &str, before: Option<&str>) -> PathBuf {
    let (app, out) = (dir.join(format!("app-{version}")), dir.join(format!("out-{version}")));
    let seed = version.bytes().fold(7u64, |a, b| a * 31 + b as u64);
    put(&app.join("woke-app.exe"), &noise(seed, 90_000));
    put(&app.join("assets/same.bin"), &noise(1, 400_000));
    put(&app.join("assets/twice.bin"), &noise(1, 400_000));
    put(&app.join("page/index.html"), format!("<p>{version}</p>").repeat(500).as_bytes());
    put(&app.join("page/empty.txt"), b"");
    pack::make(&app, v(version), before.map(v), "woke-app.exe", &out).unwrap();
    out
}
fn who(at: &str) -> Identity {
    Identity::read(&serde_json::to_vec(&json!({ "id": "test.woke", "name": "Woke Test", "publisher": "x", "folder": "woke-test", "data": "woke-test-data", "was": ["woke-native-spike"], "latest": format!("{at}/latest/native.json"), "releases": format!("{at}/{{version}}/") })).unwrap()).unwrap()
}
fn install(root: &Root, out: &Path) {
    let m = Manifest::at(out).unwrap();
    stage(&m, &root.incoming(m.version), &[], &mut OnDisk(out.join(&m.pack.name)), &Watch::default()).unwrap();
    root.settle(&m).unwrap();
    root.change(|s| s.ready = Some(Ready { version: m.version, back: false })).unwrap();
    assert_eq!(root.choose().unwrap(), Some(m.version));
    root.change(|s| { s.note = None; s.trying = None }).unwrap();
}
fn is_right(root: &Root, version: &str, dir: &Path) {
    let (have, app) = (root.version(v(version)), dir.join(format!("app-{version}")));
    for f in Manifest::at(&have).unwrap().files { assert_eq!(std::fs::read(have.join(&f.path)).unwrap(), std::fs::read(app.join(&f.path)).unwrap(), "{}", f.path) }
}

#[derive(Default)]
struct Fake { told: Mutex<Vec<(String, Value)>>, notes: Mutex<Vec<String>>, log: Mutex<Vec<String>>, restarts: AtomicU32, game: Mutex<Option<&'static str>>, used: AtomicBool }
impl App for Fake {
    fn tell(&self, what: &'static str, state: Value) { self.told.lock().unwrap().push((what.into(), state)) }
    fn notify(&self, t: &str, _: &str) { self.notes.lock().unwrap().push(t.into()) }
    fn log(&self, l: &str) { self.log.lock().unwrap().push(l.into()) }
    fn game_runs(&self) -> Option<bool> { Some(self.game.lock().unwrap().is_some_and(is_game)) }
    fn in_use(&self) -> bool { false }
    fn unused_for(&self) -> Option<Duration> { self.used.load(Relaxed).then_some(Duration::ZERO) }
    fn restart(&self) { self.restarts.fetch_add(1, Relaxed); }
}
/// The settings of both games.
const BOTH: &[u8] = br#"{"woke":{"gameConfig":"poe1.ini","poe2":{"gameConfig":"poe2.ini"}}}"#;
struct Pc { dir: Dir, server: Arc<Server>, root: Root, who: Identity }
impl Pc {
    /// 1.0.0 is in use, 1.0.1 is out. The player has a sign-in and a browser folder.
    fn new() -> Pc {
        let (dir, server) = (Dir::new(), Server::start());
        let who = who(&server.at);
        let root = Root(who.root(&dir.0));
        let one = release(&dir.0, "1.0.0", None);
        server.publish(&one, "1.0.0", false);
        install(&root, &one);
        put(&dir.0.join("woke-test-data/login.bin"), b"secret");
        put(&dir.0.join("woke-test-data/web/EBWebView/Default/Cookies"), b"cookies");
        put(&dir.0.join("woke-test-data/apt-data/config.json"), BOTH);
        let pc = Pc { dir, server, root, who };
        pc.out("1.0.1", Some("1.0.0"));
        pc
    }
    fn out(&self, version: &str, before: Option<&str>) { self.server.publish(&release(&self.dir.0, version, before), version, true) }
    fn open(&self, auto: bool) -> (Arc<Updater>, Arc<Fake>) {
        let current = self.root.choose().unwrap().unwrap();
        let app = Arc::new(Fake::default());
        // Used, so nothing restarts by itself.
        app.used.store(true, Relaxed);
        (Updater::with_wait(self.root.clone(), self.who.clone(), current, fetch::web().unwrap(), app.clone(), auto, false, Duration::from_millis(1)), app)
    }
    fn data_is_whole(&self) {
        assert_eq!(std::fs::read(self.dir.0.join("woke-test-data/apt-data/config.json")).unwrap(), BOTH);
        assert_eq!(std::fs::read(self.dir.0.join("woke-test-data/login.bin")).unwrap(), b"secret");
        assert_eq!(std::fs::read(self.dir.0.join("woke-test-data/web/EBWebView/Default/Cookies")).unwrap(), b"cookies");
    }
}
fn until(what: &str, f: impl Fn() -> bool) { let t = Instant::now(); while !f() { assert!(t.elapsed() < Duration::from_secs(30), "never: {what}"); std::thread::sleep(Duration::from_millis(5)) } }
fn reaches(u: &Updater, state: &str) { until(state, || u.state()["state"] == state) }

// ---------- Updating ----------

#[test]
fn an_update_goes_in_at_the_next_start() {
    let pc = Pc::new();
    let (u, app) = pc.open(true);
    u.begin();
    reaches(&u, "update-downloaded");
    assert_eq!(u.state()["version"], "1.0.1");
    let last = app.told.lock().unwrap().iter().filter(|(what, _)| what == "updater-state").filter_map(|(_, s)| fetching(s)).last();
    assert_eq!(last, Some(("1.0.1".into(), Some(1.))), "it said how far the download was");
    assert_eq!(fetching(&u.state()), None);
    assert_eq!(pc.root.state().current, Some(v("1.0.0")), "the one in use stays until the start");
    is_right(&pc.root, "1.0.0", &pc.dir.0);
    is_right(&pc.root, "1.0.1", &pc.dir.0);
    assert_eq!(waiting(&u.state()), Some(("1.0.1".into(), "when Path of Exile is closed")));
    // The big file was there already: only what changed was fetched.
    assert!(pc.server.sent.load(Relaxed) < 100_000, "{}", pc.server.sent.load(Relaxed));
    assert_eq!(app.restarts.load(Relaxed), 0);
    assert!(u.action("update-and-restart"));
    until("a restart", || app.restarts.load(Relaxed) == 1);
    u.end();
    let (u, app) = pc.open(true);
    assert_eq!((pc.root.state().current, pc.root.state().previous), (Some(v("1.0.1")), Some(v("1.0.0"))));
    u.begin();
    reaches(&u, "update-not-available");
    assert_eq!(*app.notes.lock().unwrap(), ["Updated to 1.0.1"]);
    pc.data_is_whole();
}

#[test]
fn just_opened_it_restarts_by_itself_and_later_never_over_the_game() {
    let pc = Pc::new();
    let (u, app) = pc.open(true);
    app.used.store(false, Relaxed);
    u.begin();
    until("a restart", || app.restarts.load(Relaxed) == 1);
    let (u, app) = pc.open(true);
    pc.out("1.0.2", Some("1.0.1"));
    *app.game.lock().unwrap() = Some("PathOfExile.exe");
    u.begin();
    reaches(&u, "update-downloaded");
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(app.restarts.load(Relaxed), 0);
    assert!(app.log.lock().unwrap().iter().any(|l| l.contains("Path of Exile is running")));
}

/// The app was opened a moment ago, nothing of it was used, and the game is open.
fn never_over(game: &'static str) {
    let pc = Pc::new();
    let (u, app) = pc.open(true);
    app.used.store(false, Relaxed);
    *app.game.lock().unwrap() = Some(game);
    u.begin();
    reaches(&u, "update-downloaded");
    let waits = || app.log.lock().unwrap().iter().any(|l| l.contains("Path of Exile is running"));
    until("it waits for the game", waits);
    assert_eq!(app.restarts.load(Relaxed), 0);
    assert_eq!(waiting(&u.state()), Some(("1.0.1".into(), "when Path of Exile is closed")), "what the note says is what it does");
    // The player asked for it: Restart now.
    assert!(u.action("update-and-restart"));
    until("a restart", || app.restarts.load(Relaxed) == 1);
    u.end();
    // Or with "Restart to update while playing".
    let pc = Pc::new();
    let (u, app) = pc.open(true);
    app.used.store(false, Relaxed);
    *app.game.lock().unwrap() = Some(game);
    u.begin();
    reaches(&u, "update-downloaded");
    until("it waits for the game", || app.log.lock().unwrap().iter().any(|l| l.contains("Path of Exile is running")));
    assert_eq!(app.restarts.load(Relaxed), 0);
    u.set_while_playing(true);
    assert_eq!(waiting(&u.state()).unwrap().1, "when you leave the overlay alone a few minutes");
    until("a restart", || app.restarts.load(Relaxed) == 1);
    u.end();
}
#[test]
fn never_over_poe1_just_after_the_start() { for g in ["PathOfExile_x64Steam.exe", "PathOfExile.exe"] { never_over(g) } }
#[test]
fn never_over_poe2_just_after_the_start() { for g in ["PathOfExile2Steam.exe", "PathOfExileSteam.exe"] { never_over(g) } }

#[test]
fn off_means_told_only() {
    let pc = Pc::new();
    let (u, _) = pc.open(false);
    let said = u.answer("update-check", &Value::Null).unwrap().unwrap();
    assert_eq!((said["kind"].as_str(), said["version"].as_str()), (Some("available"), Some("1.0.1")));
    assert_eq!(pc.server.sent.load(Relaxed), 0);
    assert!(!pc.root.incoming(v("1.0.1")).exists());
    // Turned on: fetched, but it doesn't close the app over the player's click.
    u.set_auto(true);
    reaches(&u, "update-downloaded");
    assert_eq!(waiting(&u.state()), Some(("1.0.1".into(), "when you quit")));
    u.set_while_playing(true);
    assert_eq!(waiting(&u.state()), Some(("1.0.1".into(), "when you leave the overlay alone a few minutes")));
}

#[test]
fn a_cut_line_goes_on_where_it_was() {
    let pc = Pc::new();
    pc.server.faults.cut.store(3, Relaxed);
    let (u, _) = pc.open(true);
    u.begin();
    reaches(&u, "update-downloaded");
    is_right(&pc.root, "1.0.1", &pc.dir.0);
}

#[test]
fn given_up_and_gone_on_with_after_a_restart() {
    let pc = Pc::new();
    // The page comes through; the program after it never does.
    pc.server.faults.cut_at.store(10_000, Relaxed);
    let (u, _) = pc.open(true);
    u.begin();
    reaches(&u, "error");
    let half = pc.root.incoming(v("1.0.1"));
    assert!(half.join("page/index.html").exists() && !half.join("woke-app.exe").exists() && !half.join(LIST).exists());
    assert_eq!(pc.root.state().ready, None);
    u.end();
    pc.server.faults.cut_at.store(0, Relaxed);
    pc.server.sent.store(0, Relaxed);
    let (u, _) = pc.open(true);
    assert_eq!(pc.root.state().current, Some(v("1.0.0")));
    u.begin();
    reaches(&u, "update-downloaded");
    assert_eq!(pc.server.sent.load(Relaxed), 90_000, "the page wasn't fetched again");
    is_right(&pc.root, "1.0.1", &pc.dir.0);
}

#[test]
fn one_wrong_byte_is_fetched_again_and_two_are_refused() {
    let pc = Pc::new();
    pc.server.faults.bad.store(1, Relaxed);
    let (u, _) = pc.open(true);
    u.begin();
    reaches(&u, "update-downloaded");
    is_right(&pc.root, "1.0.1", &pc.dir.0);

    let pc = Pc::new();
    pc.server.faults.bad.store(99, Relaxed);
    let (u, _) = pc.open(true);
    u.begin();
    reaches(&u, "error");
    assert!(u.state()["why"].as_str().unwrap().contains("damaged"), "{}", u.state());
    assert!(!pc.root.version(v("1.0.1")).exists() && !pc.root.incoming(v("1.0.1")).exists());
    assert_eq!(pc.root.choose().unwrap(), Some(v("1.0.0")));
}

#[test]
fn a_server_without_parts_works_too() {
    let pc = Pc::new();
    pc.server.faults.whole.store(true, Relaxed);
    let (u, _) = pc.open(true);
    u.begin();
    reaches(&u, "update-downloaded");
    is_right(&pc.root, "1.0.1", &pc.dir.0);
}

#[test]
fn a_refused_file_is_told() {
    let pc = Pc::new();
    pc.server.faults.status.store(403, Relaxed);
    let (u, _) = pc.open(true);
    u.begin();
    reaches(&u, "error");
    assert_eq!(pc.server.asked.lock().unwrap().iter().filter(|p| p.ends_with(".pack")).count(), 1, "not asked again and again");
}

#[test]
fn no_connection() {
    let pc = Pc::new();
    let mut who = pc.who.clone();
    // Nothing listens there.
    who.latest = "http://127.0.0.1:9/latest/native.json".into();
    let u = Updater::with_wait(pc.root.clone(), who, v("1.0.0"), fetch::web().unwrap(), Arc::new(Fake::default()), true, false, Duration::from_millis(1));
    let said = u.answer("update-check", &Value::Null).unwrap().unwrap();
    assert_eq!(said["kind"], "error");
    assert!(said["message"].as_str().unwrap().contains("Couldn't reach"), "{said}");
}

#[test]
fn a_damaged_file_of_the_old_version_is_never_copied() {
    let pc = Pc::new();
    let same = pc.root.version(v("1.0.0")).join("assets/same.bin");
    let mut bytes = std::fs::read(&same).unwrap();
    bytes[5] ^= 1;
    std::fs::write(&same, &bytes).unwrap();
    std::fs::write(pc.root.version(v("1.0.0")).join("assets/twice.bin"), &bytes).unwrap();
    let (u, _) = pc.open(true);
    u.begin();
    reaches(&u, "update-downloaded");
    is_right(&pc.root, "1.0.1", &pc.dir.0);
}

#[test]
fn a_pulled_release_does_not_go_in() {
    let pc = Pc::new();
    let (u, _) = pc.open(true);
    u.begin();
    reaches(&u, "update-downloaded");
    pc.server.publish(&pc.dir.0.join("out-1.0.0"), "1.0.0", true);
    u.action("check-for-update");
    reaches(&u, "update-not-available");
    assert_eq!(pc.root.choose().unwrap(), Some(v("1.0.0")));
}

impl Pc {
    /// The newest release goes to so many of 100.
    fn share(&self, n: Value) {
        let mut f = self.server.files.lock().unwrap();
        let list = f.get_mut(&format!("/latest/{LIST}")).unwrap();
        let mut feed: Value = serde_json::from_slice(list).unwrap();
        feed["share"] = n;
        *list = serde_json::to_vec(&feed).unwrap();
    }
    /// What a check says, by hand as by itself.
    fn asks(&self) -> Value { let (u, _) = self.open(true); let a = u.answer("update-check", &Value::Null).unwrap().unwrap(); u.end(); a }
}

#[test]
fn a_release_reaches_its_share_and_who_has_it_keeps_it() {
    let pc = Pc::new();
    pc.share(json!(0));
    assert_eq!(pc.asks(), json!({ "kind": "up-to-date", "current": "1.0.0" }));
    assert_eq!(pc.root.state().place, None, "nobody's turn: no place is needed");
    pc.share(json!(20));
    pc.asks();
    let place = pc.root.state().place.expect("a place in the line");
    assert!((0. ..100.).contains(&place));
    // It never changes, whatever the share does.
    for share in [1, 20, 50, 99] {
        pc.root.change(|s| (s.ready, s.place) = (None, Some(place))).unwrap();
        pc.share(json!(share));
        let got = pc.asks()["kind"] != "up-to-date";
        assert_eq!((got, pc.root.state().place), (place < share as f64, Some(place)), "{share}");
    }
    for (place, share, given) in [(19.99, 20, true), (20., 20, false), (0., 1, true), (99.99, 100, true), (0., 0, false)] {
        pc.root.change(|s| s.place = Some(place)).unwrap();
        assert_eq!(pc.root.is_given(share as f64), given, "{place} of {share}");
    }
    // Anything else in its place gives it to nobody.
    for bad in [json!("20"), json!(-1), json!(101), json!(null)] { pc.share(bad); assert_eq!(pc.asks()["kind"], "error") }
}

#[test]
fn a_stopped_release_does_not_go_in_though_it_waits() {
    let pc = Pc::new();
    let (u, app) = pc.open(true);
    app.used.store(false, Relaxed);
    *app.game.lock().unwrap() = Some("PathOfExile.exe");
    u.begin();
    reaches(&u, "update-downloaded");
    pc.share(json!(0));
    std::thread::sleep(Duration::from_millis(700));
    // The game closes, and before it restarts for the update the app asks once more by itself.
    *app.game.lock().unwrap() = None;
    u.set_while_playing(false);
    reaches(&u, "update-not-available");
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(app.restarts.load(Relaxed), 0);
    assert_eq!(pc.root.choose().unwrap(), Some(v("1.0.0")));
    u.end();
}

/// Fetched, then the app was closed: what the starter does at the next start.
#[test]
fn a_version_that_waited_is_asked_for_again_before_it_goes_in() {
    use woke_install::layout::WAITS;
    let start = |pc: &Pc| { let w = waits_for(&pc.root, &pc.who, fetch::web(), Duration::from_secs(2)); (w, pc.root.choose_now(w).unwrap().unwrap().to_string()) };
    let old = |pc: &Pc| pc.root.change(|s| s.asked = None).unwrap();
    let ready = || { let pc = Pc::new(); let (u, _) = pc.open(true); u.begin(); reaches(&u, "update-downloaded"); u.end(); pc };
    // The answer is a moment old: no question, no wait.
    let pc = ready();
    pc.server.files.lock().unwrap().clear();
    assert_eq!(start(&pc), (false, "1.0.1".into()));
    // Still given.
    let pc = ready();
    old(&pc);
    assert_eq!(start(&pc), (false, "1.0.1".into()));
    // Stopped, or given to fewer than this player's place: dropped.
    for share in [0, 20] {
        let pc = ready();
        old(&pc);
        pc.root.change(|s| s.place = Some(50.)).unwrap();
        pc.share(json!(share));
        assert_eq!(start(&pc), (false, "1.0.0".into()));
        assert_eq!(pc.root.state().ready, None);
    }
    // No answer: it waits, start after start, and goes in with the next yes.
    let pc = ready();
    old(&pc);
    let files = std::mem::take(&mut *pc.server.files.lock().unwrap());
    for _ in 0..2 { assert_eq!(start(&pc), (true, "1.0.0".into())) }
    assert!(pc.root.state().ready.is_some() && pc.root.state().previous.is_none());
    // Tidying leaves it.
    pc.root.tidy();
    *pc.server.files.lock().unwrap() = files.clone();
    assert_eq!(start(&pc), (false, "1.0.1".into()));
    // Not for ever.
    let pc = ready();
    pc.server.files.lock().unwrap().clear();
    pc.root.change(|s| (s.asked, s.unasked) = (None, Some(now_ms() - WAITS.as_millis() as u64 + 60_000))).unwrap();
    assert_eq!(start(&pc), (true, "1.0.0".into()));
    pc.root.change(|s| s.unasked = Some(now_ms() - WAITS.as_millis() as u64)).unwrap();
    assert_eq!(start(&pc), (false, "1.0.1".into()));
    // A clock that was wrong doesn't hold it for longer.
    let pc = ready();
    pc.server.files.lock().unwrap().clear();
    pc.root.change(|s| (s.asked, s.unasked) = (Some((v("1.0.1"), now_ms() + 9_000_000)), Some(now_ms() + 9_000_000))).unwrap();
    assert_eq!(start(&pc), (true, "1.0.0".into()));
    assert!(pc.root.state().unasked.unwrap() <= now_ms());
    // Going back never asks.
    let pc = updated();
    pc.server.files.lock().unwrap().clear();
    pc.root.change(|s| (s.asked, s.ready) = (None, Some(Ready { version: v("1.0.0"), back: true }))).unwrap();
    assert_eq!(start(&pc), (false, "1.0.0".into()));
}

/// Asked by hand or by itself, with the feed gone: the app stays as it is, and doesn't restart over and over.
#[test]
fn no_restart_for_a_version_that_cant_be_asked_for() {
    let pc = Pc::new();
    let (u, app) = pc.open(true);
    u.begin();
    reaches(&u, "update-downloaded");
    let files = std::mem::take(&mut *pc.server.files.lock().unwrap());
    std::thread::sleep(Duration::from_millis(700));
    app.used.store(false, Relaxed);
    u.action("update-and-restart");
    until("asked", || pc.root.state().unasked.is_some());
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(app.restarts.load(Relaxed), 0);
    // It answers again.
    *pc.server.files.lock().unwrap() = files;
    u.action("update-and-restart");
    until("restarts", || app.restarts.load(Relaxed) == 1);
    u.end();
}

#[test]
fn a_ready_version_that_lost_a_file_is_left_and_never_loops() {
    let pc = Pc::new();
    let (u, _) = pc.open(true);
    u.begin();
    reaches(&u, "update-downloaded");
    u.end();
    std::fs::remove_file(pc.root.version(v("1.0.1")).join("woke-app.exe")).unwrap();
    let (u, app) = pc.open(true);
    assert_eq!((pc.root.state().current, pc.root.state().lost), (Some(v("1.0.0")), Some(v("1.0.1"))));
    app.used.store(false, Relaxed);
    u.begin();
    reaches(&u, "update-downloaded");
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(app.restarts.load(Relaxed), 0);
    is_right(&pc.root, "1.0.1", &pc.dir.0);
}

// ---------- Going back ----------

fn updated() -> Pc {
    let pc = Pc::new();
    let (u, _) = pc.open(true);
    u.begin();
    reaches(&u, "update-downloaded");
    u.end();
    pc.root.choose().unwrap();
    pc.root.runs_well(v("1.0.1")).unwrap();
    pc
}

#[test]
fn going_back_uses_the_one_on_the_disk() {
    let pc = updated();
    pc.server.asked.lock().unwrap().clear();
    let (u, _) = pc.open(true);
    let ask = |op| u.answer(op, &Value::Null).unwrap().unwrap();
    assert_eq!(ask("rollback-state")["previous"], "1.0.0");
    assert_eq!(u.tray(), [("Go back to 1.0.0".into(), "rollback-start")]);
    ask("rollback-start");
    until("ready", || ask("rollback-state")["phase"] == "ready");
    assert_eq!(ask("rollback-state")["skip"], "1.0.1");
    assert_eq!(waiting(&u.state()), None);
    assert!(pc.server.asked.lock().unwrap().is_empty(), "works with no connection");
    u.end();
    let (u, _) = pc.open(true);
    assert_eq!((pc.root.state().current, pc.root.state().skip), (Some(v("1.0.0")), Some(v("1.0.1"))));
    // The version left doesn't come back by itself; a newer one does.
    let said = u.answer("update-check", &Value::Null).unwrap().unwrap();
    assert_eq!((said["kind"].as_str(), said["skipped"].as_str()), (Some("up-to-date"), Some("1.0.1")));
    pc.root.tidy();
    assert!(!pc.root.version(v("1.0.1")).exists());
    pc.out("1.0.2", Some("1.0.1"));
    u.action("check-for-update");
    reaches(&u, "update-downloaded");
    assert_eq!(pc.root.choose().unwrap(), Some(v("1.0.2")));
    pc.data_is_whole();
}

#[test]
fn going_back_from_a_fresh_install_downloads_it() {
    let pc = Pc::new();
    let _ = std::fs::remove_dir_all(&pc.root.0);
    install(&pc.root, &pc.dir.0.join("out-1.0.1"));
    let (u, _) = pc.open(true);
    let ask = |op| u.answer(op, &Value::Null).unwrap().unwrap();
    assert_eq!(ask("rollback-state")["previous"], "1.0.0");
    ask("rollback-start");
    until("ready", || ask("rollback-state")["phase"] == "ready");
    is_right(&pc.root, "1.0.0", &pc.dir.0);
    u.end();
    assert_eq!(pc.root.choose().unwrap(), Some(v("1.0.0")));
}

#[test]
fn stopping_and_starting_again() {
    let pc = Pc::new();
    let _ = std::fs::remove_dir_all(&pc.root.0);
    install(&pc.root, &pc.dir.0.join("out-1.0.1"));
    pc.server.faults.slow.store(true, Relaxed);
    let (u, _) = pc.open(true);
    let ask = |op| u.answer(op, &Value::Null).unwrap().unwrap();
    ask("rollback-start");
    until("asked for", || pc.server.asked.lock().unwrap().iter().any(|p| p.ends_with(".pack")));
    assert_eq!(ask("rollback-cancel")["phase"], "idle");
    ask("rollback-start");
    pc.server.faults.slow.store(false, Relaxed);
    until("ready", || ask("rollback-state")["phase"] == "ready");
    // Stopped when it is there: the next start stays.
    ask("rollback-cancel");
    assert_eq!(pc.root.choose().unwrap(), Some(v("1.0.1")));
    pc.data_is_whole();
}

#[test]
fn a_broken_way_back_is_told_and_leaves_all_as_it_was() {
    let pc = Pc::new();
    let _ = std::fs::remove_dir_all(&pc.root.0);
    install(&pc.root, &pc.dir.0.join("out-1.0.1"));
    pc.server.faults.bad.store(99, Relaxed);
    let (u, app) = pc.open(true);
    u.answer("rollback-start", &Value::Null);
    until("failed", || u.rollback_state()["phase"] == "failed");
    assert!(u.rollback_state()["error"].as_str().unwrap().contains("damaged"));
    assert_eq!(app.notes.lock().unwrap().len(), 1);
    assert_eq!(pc.root.choose().unwrap(), Some(v("1.0.1")));
}

#[test]
fn a_new_version_that_never_starts_is_left() {
    let pc = Pc::new();
    let (u, _) = pc.open(true);
    u.begin();
    reaches(&u, "update-downloaded");
    u.end();
    for _ in 0..3 {
        assert_eq!(pc.root.choose().unwrap(), Some(v("1.0.1")));
        pc.root.starting(v("1.0.1")).unwrap();
    }
    assert_eq!(pc.root.choose().unwrap(), Some(v("1.0.0")));
    assert_eq!(pc.root.state().note, Some(Note::WentBack { from: v("1.0.1"), to: v("1.0.0") }));
    let (u, app) = pc.open(true);
    u.begin();
    reaches(&u, "update-not-available");
    assert_eq!(u.state()["skipped"], "1.0.1");
    assert_eq!(*app.notes.lock().unwrap(), ["Back on 1.0.0"]);
    // The player wants it after all.
    u.answer("rollback-undo-skip", &Value::Null);
    reaches(&u, "update-downloaded");
}

#[test]
fn a_first_install_that_never_starts_has_nothing_to_go_back_to() {
    let pc = Pc::new();
    pc.root.change(|s| s.trying = Some(woke_install::layout::Trying { version: v("1.0.0"), starts: 3 })).unwrap();
    assert_eq!(pc.root.choose().unwrap(), Some(v("1.0.0")));
    assert_eq!((pc.root.state().trying, pc.root.state().skip), (None, None));
}

// ---------- The folder ----------

#[test]
fn a_disk_that_takes_nothing_still_opens_the_app() {
    let pc = updated();
    pc.root.change(|s| (s.current, s.previous, s.ready, s.trying) = (Some(v("1.0.0")), None, Some(Ready { version: v("1.0.1"), back: false }), Some(woke_install::layout::Trying { version: v("1.0.0"), starts: 1 }))).unwrap();
    // Where the new state is written first.
    std::fs::create_dir_all(pc.root.0.join("state.half")).unwrap();
    assert!(pc.root.change(|s| s.skip = Some(v("0.0.1"))).is_err());
    assert_eq!(pc.root.choose().unwrap(), Some(v("1.0.0")), "no switch that can't be kept");
    // Opened on the old one again, unused and just started: it must not restart itself for ever.
    let app = Arc::new(Fake::default());
    let u = Updater::with_wait(pc.root.clone(), pc.who.clone(), v("1.0.0"), fetch::web().unwrap(), app.clone(), true, true, Duration::from_millis(1));
    u.begin();
    reaches(&u, "update-downloaded");
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(app.restarts.load(Relaxed), 0);
    assert_eq!(waiting(&u.state()), Some(("1.0.1".into(), "when you quit")));
    u.end();
    std::fs::remove_dir(pc.root.0.join("state.half")).unwrap();
    assert_eq!(pc.root.choose().unwrap(), Some(v("1.0.1")));
}

#[test]
fn setup_again_cut_off_between_its_two_steps() {
    let pc = Pc::new();
    let m = Manifest::at(&pc.dir.0.join("out-1.0.0")).unwrap();
    for state in [true, false] {
        stage(&m, &pc.root.incoming(m.version), &[], &mut OnDisk(pc.dir.0.join("out-1.0.0").join(&m.pack.name)), &Watch::default()).unwrap();
        std::fs::rename(pc.root.version(m.version), pc.root.0.join("incoming/old-1.0.0")).unwrap();
        if !state { std::fs::remove_file(pc.root.0.join("state.json")).unwrap() }
        assert_eq!(pc.root.choose().unwrap(), Some(v("1.0.0")));
        is_right(&pc.root, "1.0.0", &pc.dir.0);
        pc.root.tidy();
        assert!(!pc.root.0.join("incoming/old-1.0.0").exists());
    }
    // And whole: the same version goes over itself.
    stage(&m, &pc.root.incoming(m.version), &[], &mut OnDisk(pc.dir.0.join("out-1.0.0").join(&m.pack.name)), &Watch::default()).unwrap();
    pc.root.settle(&m).unwrap();
    is_right(&pc.root, "1.0.0", &pc.dir.0);
}

/// Windows: a file of it is open, so it can't step aside. Nothing is lost.
#[cfg(windows)]
#[test]
fn setup_again_over_a_file_in_use() {
    let pc = Pc::new();
    let m = Manifest::at(&pc.dir.0.join("out-1.0.0")).unwrap();
    stage(&m, &pc.root.incoming(m.version), &[], &mut OnDisk(pc.dir.0.join("out-1.0.0").join(&m.pack.name)), &Watch::default()).unwrap();
    let open = std::fs::File::open(pc.root.version(m.version).join("woke-app.exe")).unwrap();
    assert!(pc.root.settle(&m).is_err());
    drop(open);
    is_right(&pc.root, "1.0.0", &pc.dir.0);
}

// ---------- Each file once on the disk ----------

/// The same file on the disk under two names.
fn is_one(a: &Path, b: &Path) -> bool {
    // What is written through one name shows under the other. The bytes go back after.
    let had = std::fs::read(a).unwrap();
    let write = |b: &[u8]| { use std::io::Write; std::fs::File::options().write(true).open(a).unwrap().write_all(b).unwrap() };
    write(&[!had[0]]);
    let one = std::fs::read(b).unwrap()[0] == !had[0];
    write(&had[..1]);
    one
}
#[test]
fn a_file_is_on_the_disk_once_and_programs_are_not_shared() {
    let pc = updated();
    let at = |ver: &str, f: &str| pc.root.version(v(ver)).join(f);
    assert!(is_one(&at("1.0.1", "assets/same.bin"), &at("1.0.1", "assets/twice.bin")), "within a version");
    assert!(is_one(&at("1.0.0", "assets/same.bin"), &at("1.0.1", "assets/same.bin")), "between two");
    assert!(!is_one(&at("1.0.0", "woke-app.exe"), &at("1.0.1", "woke-app.exe")));
    // The same program in both: still two.
    let (m, into) = (Manifest::at(&pc.dir.0.join("out-1.0.1")).unwrap(), pc.dir.0.join("again"));
    stage(&m, &into, &[pc.root.version(v("1.0.1"))], &mut OnDisk(pc.dir.0.join("out-1.0.1").join(&m.pack.name)), &Watch::default()).unwrap();
    assert!(is_one(&into.join("assets/same.bin"), &at("1.0.1", "assets/same.bin")) && !is_one(&into.join("woke-app.exe"), &at("1.0.1", "woke-app.exe")));
    is_right(&pc.root, "1.0.0", &pc.dir.0);
    is_right(&pc.root, "1.0.1", &pc.dir.0);
}
#[test]
fn removing_the_old_version_leaves_the_shared_files_of_the_other() {
    let pc = updated();
    pc.root.change(|s| s.previous = None).unwrap();
    pc.root.tidy();
    assert!(!pc.root.version(v("1.0.0")).exists());
    is_right(&pc.root, "1.0.1", &pc.dir.0);
}
#[test]
fn going_back_with_no_connection_and_then_removing_the_newer_one() {
    let pc = updated();
    pc.server.files.lock().unwrap().clear();
    let (u, _) = pc.open(true);
    u.answer("rollback-start", &Value::Null);
    until("ready", || u.rollback_state()["phase"] == "ready");
    u.end();
    assert_eq!(pc.root.choose().unwrap(), Some(v("1.0.0")));
    pc.root.tidy();
    assert!(!pc.root.version(v("1.0.1")).exists());
    is_right(&pc.root, "1.0.0", &pc.dir.0);
    pc.data_is_whole();
}
/// A cleaner took a file of one version, or it was replaced: setup again repairs it.
#[test]
fn repairing_one_version_never_changes_the_other() {
    let pc = updated();
    let m = Manifest::at(&pc.dir.0.join("out-1.0.1")).unwrap();
    let own = pc.root.version(v("1.0.1"));
    std::fs::remove_file(own.join("assets/same.bin")).unwrap();
    std::fs::remove_file(own.join("assets/twice.bin")).unwrap();
    std::fs::write(own.join("assets/twice.bin"), b"not it").unwrap();
    is_right(&pc.root, "1.0.0", &pc.dir.0);
    stage(&m, &pc.root.incoming(m.version), &[own.clone()], &mut OnDisk(pc.dir.0.join("out-1.0.1").join(&m.pack.name)), &Watch::default()).unwrap();
    pc.root.settle(&m).unwrap();
    is_right(&pc.root, "1.0.1", &pc.dir.0);
    is_right(&pc.root, "1.0.0", &pc.dir.0);
}
/// Damage inside a shared file is in both. Setup again mends its own version,
/// from the pack, without writing through to the other; that one is seen as damaged when
/// going back, and takes the right file from this version.
#[test]
fn damage_in_a_shared_file_is_seen_in_both_and_mended() {
    let pc = updated();
    let m = Manifest::at(&pc.dir.0.join("out-1.0.1")).unwrap();
    let (new, old) = (pc.root.version(v("1.0.1")), pc.root.version(v("1.0.0")));
    { use std::io::Write; std::fs::File::options().write(true).open(new.join("assets/same.bin")).unwrap().write_all(b"broken").unwrap() }
    let broken = std::fs::read(old.join("assets/same.bin")).unwrap();
    assert!(broken.starts_with(b"broken"));
    stage(&m, &pc.root.incoming(m.version), &[new.clone()], &mut OnDisk(pc.dir.0.join("out-1.0.1").join(&m.pack.name)), &Watch::default()).unwrap();
    pc.root.settle(&m).unwrap();
    is_right(&pc.root, "1.0.1", &pc.dir.0);
    assert_eq!(std::fs::read(old.join("assets/same.bin")).unwrap(), broken, "nothing is written in place");
    // Also with no connection: this version has the right one again.
    pc.server.files.lock().unwrap().clear();
    let (u, _) = pc.open(true);
    u.answer("rollback-start", &Value::Null);
    until("ready", || u.rollback_state()["phase"] == "ready");
    u.end();
    is_right(&pc.root, "1.0.0", &pc.dir.0);
    is_right(&pc.root, "1.0.1", &pc.dir.0);
}
/// Cut off while a file was being written: what is left is never written into.
#[test]
fn a_half_file_that_is_a_link_is_not_written_into() {
    let pc = updated();
    let (old, into) = (pc.root.version(v("1.0.1")).join("assets/same.bin"), pc.root.incoming(v("1.0.2")));
    put(&into.join("page/x"), b"");
    std::fs::hard_link(&old, into.join("page/index.html.part")).unwrap();
    std::fs::hard_link(&old, into.join("page/index.html")).unwrap();
    pc.out("1.0.2", Some("1.0.1"));
    let (u, _) = pc.open(true);
    u.begin();
    reaches(&u, "update-downloaded");
    for one in ["1.0.0", "1.0.1", "1.0.2"] { is_right(&pc.root, one, &pc.dir.0) }
}
#[test]
fn a_disk_without_links_gets_copies() {
    let pc = updated();
    let m = Manifest::at(&pc.dir.0.join("out-1.0.1")).unwrap();
    let none = |_: &Path, _: &Path| Err(std::io::Error::from(std::io::ErrorKind::Unsupported));
    // From nothing, from the version in use, and gone on with.
    for have in [vec![], vec![pc.root.version(v("1.0.1"))]] {
        let into = pc.dir.0.join("copies");
        let _ = std::fs::remove_dir_all(&into);
        for _ in 0..2 {
            pack::stage_with(&m, &into, &have, &mut OnDisk(pc.dir.0.join("out-1.0.1").join(&m.pack.name)), &Watch::default(), none).unwrap();
            assert!(m.is_whole(&into));
        }
        assert!(!is_one(&into.join("assets/same.bin"), &into.join("assets/twice.bin")) && !is_one(&into.join("assets/same.bin"), &pc.root.version(v("1.0.1")).join("assets/same.bin")));
    }
}

#[test]
fn a_new_empty_file_asks_the_server_for_nothing() {
    let pc = Pc::new();
    let app = pc.dir.0.join("app-1.0.0");
    std::fs::remove_file(app.join("page/empty.txt")).unwrap();
    let _ = std::fs::remove_dir_all(&pc.root.0);
    pack::make(&app, v("1.0.0"), None, "woke-app.exe", &pc.dir.0.join("less")).unwrap();
    install(&pc.root, &pc.dir.0.join("less"));
    put(&app.join("page/empty.txt"), b"");
    let out = pc.dir.0.join("more");
    pack::make(&app, v("1.0.5"), None, "woke-app.exe", &out).unwrap();
    pc.server.publish(&out, "1.0.5", true);
    let (u, _) = pc.open(true);
    u.begin();
    reaches(&u, "update-downloaded");
    assert_eq!(std::fs::read(pc.root.version(v("1.0.5")).join("page/empty.txt")).unwrap(), b"");
    assert!(!pc.server.asked.lock().unwrap().iter().any(|p| p.ends_with(".pack")));
}

#[test]
fn a_lost_or_damaged_state_is_worked_out() {
    let pc = updated();
    for bad in [&b"{"[..], b"", b"\0\0\0\0", br#"{"current":"..\\.."}"#] {
        std::fs::write(pc.root.0.join("state.json"), bad).unwrap();
        assert_eq!(pc.root.choose().unwrap(), Some(v("1.0.1")));
        assert_eq!(pc.root.state().previous, Some(v("1.0.0")));
    }
    // The version in use is gone: the other one runs.
    std::fs::remove_dir_all(pc.root.version(v("1.0.1"))).unwrap();
    assert_eq!(pc.root.choose().unwrap(), Some(v("1.0.0")));
}

#[test]
fn removing_takes_the_program_and_nothing_else() {
    let pc = updated();
    put(&pc.root.0.join("mine.txt"), b"a player's own");
    put(&pc.root.0.join("install.json"), b"{}");
    pc.root.clear().unwrap();
    let left: Vec<_> = std::fs::read_dir(&pc.root.0).unwrap().flatten().map(|e| e.file_name()).collect();
    assert_eq!(left, ["mine.txt"]);
    pc.data_is_whole();
}

#[test]
fn two_at_once() {
    let pc = Pc::new();
    let _held = pc.root.hold_files().unwrap().unwrap();
    assert!(pc.root.hold_files().unwrap().is_none());
    let (u, _) = pc.open(true);
    u.begin();
    reaches(&u, "error");
    assert!(u.state()["why"].as_str().unwrap().contains("Another copy"));
}

#[test]
fn a_full_stop_in_the_middle() {
    let dir = Dir::new();
    let out = release(&dir.0, "1.0.0", None);
    let m = Manifest::at(&out).unwrap();
    let (stop, into) = (AtomicBool::new(false), dir.0.join("into"));
    let told = |got: u64, _: u64| if got > 100_000 { stop.store(true, Relaxed) };
    let mut from = OnDisk(out.join(&m.pack.name));
    assert_eq!(stage(&m, &into, &[], &mut from, &Watch { stop: Some(&stop), told: Some(&told) }), Err(Fail::Stopped));
    assert!(!into.join(LIST).exists());
    stage(&m, &into, &[], &mut from, &Watch::default()).unwrap();
    assert_eq!(Manifest::at(&into).unwrap(), m);
}

#[test]
fn a_setup_with_a_cut_pack_is_refused() {
    let dir = Dir::new();
    let out = release(&dir.0, "1.0.0", None);
    let m = Manifest::at(&out).unwrap();
    let pack = out.join(&m.pack.name);
    let bytes = std::fs::read(&pack).unwrap();
    std::fs::write(&pack, &bytes[..bytes.len() - 10]).unwrap();
    assert!(stage(&m, &dir.0.join("into"), &[], &mut OnDisk(pack), &Watch::default()).is_err());
}

// ---------- The player's own files under an earlier name ----------

#[test]
fn sign_in_and_browser_move_together() {
    let d = Dir::new();
    let who = who("http://127.0.0.1:1");
    put(&d.0.join("woke-native-spike/login.bin"), b"secret");
    put(&d.0.join("woke-native-spike/web/EBWebView/x"), b"cookies");
    // An empty new one is in the way of nothing.
    std::fs::create_dir_all(d.0.join("woke-test-data")).unwrap();
    let (at, said) = who.settle_data(&d.0);
    assert_eq!(at, d.0.join("woke-test-data"));
    assert!(said.unwrap().contains("moved"));
    assert_eq!((std::fs::read(at.join("login.bin")).unwrap(), std::fs::read(at.join("web/EBWebView/x")).unwrap()), (b"secret".to_vec(), b"cookies".to_vec()));
    assert!(!d.0.join("woke-native-spike").exists());
    assert_eq!(who.settle_data(&d.0), (at, None));
}

#[test]
fn a_new_folder_with_files_wins_and_the_old_one_stays() {
    let d = Dir::new();
    put(&d.0.join("woke-native-spike/login.bin"), b"old");
    put(&d.0.join("woke-test-data/login.bin"), b"new");
    let (at, _) = who("http://127.0.0.1:1").settle_data(&d.0);
    assert_eq!(std::fs::read(at.join("login.bin")).unwrap(), b"new");
    assert_eq!(std::fs::read(d.0.join("woke-native-spike/login.bin")).unwrap(), b"old");
}

/// The folder can't be moved: nothing is split, and this run uses the old place.
#[test]
fn a_refused_move_leaves_both_where_they_are() {
    let d = Dir::new();
    put(&d.0.join("woke-native-spike/login.bin"), b"secret");
    put(&d.0.join("woke-native-spike/web/x"), b"cookies");
    #[cfg(windows)]
    let _open = std::fs::File::open(d.0.join("woke-native-spike/login.bin")).unwrap();
    #[cfg(not(windows))]
    { use std::os::unix::fs::PermissionsExt; std::fs::set_permissions(&d.0, std::fs::Permissions::from_mode(0o555)).unwrap() }
    let (at, said) = who("http://127.0.0.1:1").settle_data(&d.0);
    #[cfg(not(windows))]
    { use std::os::unix::fs::PermissionsExt; std::fs::set_permissions(&d.0, std::fs::Permissions::from_mode(0o755)).unwrap() }
    assert_eq!(at, d.0.join("woke-native-spike"));
    assert!(said.unwrap().contains("couldn't move"));
    assert!(at.join("login.bin").exists() && at.join("web/x").exists() && !d.0.join("woke-test-data").exists());
}

#[test]
fn state_files_of_a_later_version_are_read() {
    let s: State = serde_json::from_str(r#"{"current":"1.0.0","something":1}"#).unwrap();
    assert_eq!(s.current, Some(v("1.0.0")));
}

#[test]
fn a_price_check_says_which_update_there_is() {
    let say = |v: Value| there_is(&v).map(|(there, then)| format!("{there}. {then}"));
    let all = [
        (json!({ "state": "update-downloaded", "version": "1.0.1", "whenClosed": true }), Some("Update available: 1.0.1. Installs when Path of Exile is closed, or when you quit")),
        (json!({ "state": "update-downloaded", "version": "1.0.1", "whenClosed": false }), Some("Update available: 1.0.1. Installs when you quit")),
        (json!({ "state": "update-downloaded", "version": "1.0.1", "blocked": true }), None),
        (json!({ "state": "update-available", "version": "1.0.1", "noDownloadReason": "disabled-by-flag" }), Some("Update available: 1.0.1. You have disabled automatic updates download")),
        (json!({ "state": "update-available", "version": "1.0.1", "noDownloadReason": null }), None),
        (json!({ "state": "initial" }), None),
    ];
    for (state, words) in all { assert_eq!(say(state.clone()).as_deref(), words, "{state}"); }
}
