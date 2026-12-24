//! Nothing starts by itself, and nothing is left when it is dropped.
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use woke_background::{Background, Game};

/// Threads of this program with a name of ours. The tests here run one after
/// another for that: each takes the same lock.
#[cfg(target_os = "linux")]
fn threads() -> Vec<String> {
    let names = std::fs::read_dir("/proc/self/task").unwrap().flatten().filter_map(|t| std::fs::read_to_string(t.path().join("comm")).ok());
    names.map(|n| n.trim().to_string()).filter(|n| n == "game log").collect()
}
#[cfg(windows)]
fn threads() -> Vec<String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
    let me = std::process::id();
    let mut n = 0;
    unsafe {
        let all = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        let mut t: THREADENTRY32 = std::mem::zeroed();
        t.dwSize = size_of::<THREADENTRY32>() as u32;
        let mut more = Thread32First(all, &mut t);
        while more != 0 {
            n += usize::from(t.th32OwnerProcessID == me);
            more = Thread32Next(all, &mut t);
        }
        CloseHandle(all);
    }
    vec!["any".into(); n]
}

static ONE: Mutex<()> = Mutex::new(());
type Heard = Arc<Mutex<Vec<(String, Value)>>>;

fn app(name: &str, game: Game) -> (Background, Heard, PathBuf) {
    let dir = std::env::temp_dir().join(format!("woke-background-{name}-{}", std::process::id()));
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
        assert_eq!(app.answer("game-log-tail", &Value::Null), Some(Ok(json!({ "path": null, "lines": [] }))));
        assert_eq!(app.answer("pob-list", &Value::Null), None);
        // Neither do these, with no log followed.
        app.stop_log();
        app.game_started();
        app.config(&json!({ "wokeGameLog": false }));
        assert_eq!(threads(), before);
        assert!(!dir.exists(), "nothing is written");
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
        app.follow_log(log.to_str());
        wait("the log opens", || !heard.lock().unwrap().is_empty());
        assert_eq!(threads().len(), before.len() + 1);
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
