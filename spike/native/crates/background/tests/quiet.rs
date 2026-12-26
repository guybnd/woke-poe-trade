//! Nothing starts by itself, and nothing is left when it is dropped.
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_background::{Background, Game, Login, PcClock, SignIn, Signed};
use woke_net::http::{Headers, Request, Response, Transport};

/// Threads of this program with a name of ours: the test runner's own come and go.
/// The tests here run one after another for that: each takes the same lock.
fn threads() -> Vec<String> {
    names().into_iter().filter(|n| ["game log", "old prices", "character", "sales", "stash", "PoE 2 stash"].contains(&n.as_str())).collect()
}
#[cfg(target_os = "linux")]
fn names() -> Vec<String> {
    std::fs::read_dir("/proc/self/task").unwrap().flatten().filter_map(|t| std::fs::read_to_string(t.path().join("comm")).ok()).map(|n| n.trim().to_string()).collect()
}
#[cfg(windows)]
fn names() -> Vec<String> {
    use windows_sys::Win32::Foundation::{CloseHandle, LocalFree};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
    use windows_sys::Win32::System::Threading::{GetThreadDescription, OpenThread, THREAD_QUERY_LIMITED_INFORMATION};
    let me = std::process::id();
    let mut out = vec![];
    unsafe {
        let all = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        let mut t: THREADENTRY32 = std::mem::zeroed();
        t.dwSize = size_of::<THREADENTRY32>() as u32;
        let mut more = Thread32First(all, &mut t);
        while more != 0 {
            if t.th32OwnerProcessID == me {
                let thread = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, 0, t.th32ThreadID);
                let mut name = std::ptr::null_mut();
                if !thread.is_null() && GetThreadDescription(thread, &mut name) >= 0 {
                    let long = (0..).take_while(|i| *name.add(*i) != 0).count();
                    out.push(String::from_utf16_lossy(std::slice::from_raw_parts(name, long)));
                    LocalFree(name.cast());
                }
                CloseHandle(thread);
            }
            more = Thread32Next(all, &mut t);
        }
        CloseHandle(all);
    }
    out
}

static ONE: Mutex<()> = Mutex::new(());
type Heard = Arc<Mutex<Vec<(String, Value)>>>;

fn app(name: &str, game: Game) -> (Background, Heard, PathBuf) {
    let dir = std::env::temp_dir().join(format!("woke-background-{name}-{game:?}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let heard = Heard::default();
    let to = heard.clone();
    let events = move |name: &str, payload: Value| to.lock().unwrap().push((name.to_string(), payload));
    (Background::new(dir.clone(), game, Arc::new(events)), heard, dir)
}

fn wait(what: &str, ok: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(10);
    while !ok() {
        assert!(Instant::now() < end, "{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn making_one_and_asking_it_starts_nothing() {
    let _one = ONE.lock().unwrap();
    for game in [Game::Poe1, Game::Poe2] {
        let before = threads();
        let (app, heard, dir) = app("still", game);
        assert_eq!(app.answer("sessions-list", &json!({})), Some(Ok(json!([]))));
        assert_eq!(app.answer("game-log-tail", &Value::Null), Some(Ok(json!({ "path": null, "lines": [] }))));
        assert_eq!(app.answer("pob-list", &Value::Null), None);
        // Neither do these, with no log followed.
        app.stop_log();
        app.game_started();
        app.config(&json!({ "wokeGameLog": false }));
        assert_eq!(threads(), before);
        assert!(!dir.exists(), "nothing is written before something is saved");
        assert!(heard.lock().unwrap().is_empty());
    }
}

#[test]
fn dropping_it_stops_everything() {
    let _one = ONE.lock().unwrap();
    for game in [Game::Poe1, Game::Poe2] {
        let before = threads();
        let (app, heard, dir) = app("drop", game);
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("Client.txt");
        std::fs::write(&log, "old\n").unwrap();
        app.start();
        app.follow_log(log.to_str());
        wait("the log opens", || !heard.lock().unwrap().is_empty());
        assert_eq!(threads().len(), before.len() + 2);
        let add = |line: &str| {
            use std::io::Write;
            std::fs::OpenOptions::new().append(true).open(&log).unwrap().write_all(line.as_bytes()).unwrap();
        };
        add("new\n");
        wait("the line arrives", || heard.lock().unwrap().len() == 2);
        assert_eq!(heard.lock().unwrap()[1], ("MAIN->CLIENT::game-log".to_string(), json!({ "lines": ["new"] })));
        let from = Instant::now();
        drop(app);
        assert!(from.elapsed() < Duration::from_secs(2), "it doesn't wait out its timers");
        wait("the threads end", || threads().len() <= before.len());
        add("after\n");
        std::thread::sleep(Duration::from_millis(600));
        assert_eq!(heard.lock().unwrap().len(), 2);
        // Nothing holds the file: Windows would refuse this.
        std::fs::remove_file(&log).unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[test]
fn quitting_waits_for_a_save() {
    let _one = ONE.lock().unwrap();
    let (app, _, dir) = app("flush", Game::Poe2);
    let app = Arc::new(app);
    let session = json!({ "id": "a", "league": "Standard", "maps": vec!["x"; 200_000] });
    let saving = { let app = app.clone(); std::thread::spawn(move || app.answer("sessions-save", &json!({ "session": session }))) };
    while !saving.is_finished() && !dir.exists() {
        std::thread::yield_now();
    }
    assert!(app.flush(Duration::from_secs(10)));
    assert!(dir.join("woke-sessions-poe2/Standard/a.json").exists());
    assert_eq!(saving.join().unwrap(), Some(Ok(json!(true))));
    let _ = std::fs::remove_dir_all(dir);
}

/// A made-up site: every search finds nothing. No call leaves the PC.
#[derive(Default)]
struct Site(Mutex<Vec<String>>);
impl Transport for Site {
    fn send(&self, req: &Request) -> Result<Response, String> {
        self.0.lock().unwrap().push(req.path.clone());
        Ok(Response { status: 200, headers: Headers::default(), body: r#"{"id":"q","total":0,"result":[]}"#.into() })
    }
}
impl Login for Site {
    fn sign_in(&self) -> SignIn {
        SignIn::Closed
    }
    fn close(&self) {}
    fn sign_out(&self) {}
}

#[test]
fn it_asks_the_site_nothing_before_you_sign_in() {
    let _one = ONE.lock().unwrap();
    for game in [Game::Poe1, Game::Poe2] {
        let before = threads();
        let (app, heard, dir) = app("signed-out", game);
        let site = Arc::new(Site::default());
        let app = app.signed(Signed { transport: site.clone(), login: site.clone(), clock: Arc::new(PcClock) });
        assert!(!dir.exists() && heard.lock().unwrap().is_empty(), "making it does nothing");
        app.answer("personal-set", &json!({ "on": true })).unwrap().unwrap();
        app.lines(&[r#"2026/12/20 17:00:00 1 abc [DEBUG Client 1] Generating level 75 area "HideoutFelled" with seed 1"#.into()]);
        for (op, args) in [
            ("stash-auth-status", json!({ "verify": true })),
            ("stash-reader-config", json!({ "league": "Standard" })),
            ("stash-reader-read", Value::Null),
            ("stash-tab-list", Value::Null),
            ("character-sync", json!({ "read": "now", "auto": true })),
            ("trade-history", json!({ "league": "Standard", "read": "manual" })),
            ("poe2-stash", json!({ "league": "Standard", "read": "manual" })),
        ] {
            assert!(app.answer(op, &args).is_some(), "{op}");
        }
        assert_eq!(threads(), before);
        assert!(site.0.lock().unwrap().is_empty());
        drop(app);
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[test]
fn dropping_it_ends_a_sync() {
    let _one = ONE.lock().unwrap();
    for game in [Game::Poe1, Game::Poe2] {
        let before = threads();
        let (app, _, dir) = app("sync", game);
        std::fs::create_dir_all(dir.join("woke-personal")).unwrap();
        std::fs::create_dir_all(dir.join("apt-data")).unwrap();
        std::fs::write(dir.join("woke-personal/account.json"), r#"{"account":"exile0#1000"}"#).unwrap();
        std::fs::write(dir.join("apt-data/woke-app.json"), r#"{"stashReader":true,"stashReaderChosen":true,"poe2StashSync":true}"#).unwrap();
        let site = Arc::new(Site::default());
        let app = app.signed(Signed { transport: site.clone(), login: site.clone(), clock: Arc::new(PcClock) });
        app.answer("poe2-stash", &json!({ "league": "Standard", "read": "manual" })).unwrap().unwrap();
        // Between two calls it waits seconds: dropped there.
        wait("the sync asks", || !site.0.lock().unwrap().is_empty());
        let from = Instant::now();
        drop(app);
        wait("its thread ends", || threads().len() <= before.len());
        assert!(from.elapsed() < Duration::from_secs(2), "it doesn't wait out its wait");
        let asked = site.0.lock().unwrap().len();
        std::thread::sleep(Duration::from_millis(500));
        assert_eq!(site.0.lock().unwrap().len(), asked);
        let _ = std::fs::remove_dir_all(dir);
    }
}
