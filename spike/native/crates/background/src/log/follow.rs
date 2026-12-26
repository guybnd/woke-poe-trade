//! Follows the log as the game writes it. Ported from
//! main/src/host-files/GameLogWatcher.ts.
//!
//! Today's app asks for the file's times every 450 ms. This looks at the size
//! of the file it holds open, a call of a few millionths of a second: Windows
//! doesn't tell a program about writes to a file the writer keeps open, so
//! there is nothing to wait on. It looks every 220 ms, together with the look at
//! who is in front (`woke_base::pulse`), and twice as often for some seconds
//! after a line came or while a chat line of ours is on its way; once a second
//! while no game runs. The log's own thread sleeps until there is something to
//! read, or it's time to see whether another file has taken the name: that opens
//! it, which costs far more.
use super::find::{find_logs, running_game_log};
use super::tail::lines_of;
use crate::Events;
use crate::game::Game;
use memchr::memrchr;
use serde_json::json;
use std::fs::File;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use woke_base::pulse;
use woke_base::sync::Anyway;

const LOOK: Duration = Duration::from_millis(220);
const SOON: Duration = Duration::from_millis(110);
const NO_GAME: Duration = Duration::from_secs(1);
/// How long it looks more often.
const SOON_FOR: Duration = Duration::from_secs(5);
/// Whether another file has the name, and whether one that wasn't there has come.
const NAME_EVERY: Duration = Duration::from_secs(2);
/// The first of them once nothing has come for `QUIET`: a file that is swapped is swapped as the game
/// starts, and opening one costs more than all the looks between two of these.
const NAME_SELDOM: Duration = Duration::from_secs(10);
const QUIET: Duration = Duration::from_secs(60);
const WAIT_EVERY: Duration = Duration::from_millis(400);
/// What the look is called.
const NAME: &str = "log look";
const CHUNK: usize = 64 * 1024;

/// A log the game just started is tiny. A big "new" file is the old one seen
/// wrongly or a restored copy, and playing it again would feed the tools months
/// of old events as if live.
const NEW_LOG_MAX: u64 = 1024 * 1024;

/// Where to read a file from that may not be the one read last. `last`: its id
/// and how far it was read; None when none was, and then its lines aren't new.
pub fn start_offset(id: u64, size: u64, last: Option<(u64, u64)>) -> u64 {
    match last {
        None => size,
        Some((last, offset)) if id == last && size >= offset => offset,
        _ if size > NEW_LOG_MAX => size,
        _ => 0,
    }
}

struct Info {
    id: u64,
    size: u64,
    deleted: bool,
}

#[cfg(unix)]
fn info(f: &File) -> std::io::Result<Info> {
    use std::os::unix::fs::MetadataExt;
    let m = f.metadata()?;
    Ok(Info { id: m.ino(), size: m.len(), deleted: m.nlink() == 0 })
}

#[cfg(windows)]
fn info(f: &File) -> std::io::Result<Info> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::*;
    unsafe {
        let mut i: BY_HANDLE_FILE_INFORMATION = std::mem::zeroed();
        if GetFileInformationByHandle(f.as_raw_handle(), &mut i) == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(Info {
            id: (i.nFileIndexHigh as u64) << 32 | i.nFileIndexLow as u64,
            size: (i.nFileSizeHigh as u64) << 32 | i.nFileSizeLow as u64,
            deleted: i.nNumberOfLinks == 0,
        })
    }
}

/// Its size alone, none once it is deleted: all that a look needs. `info` asks for the drive, the name and the
/// times too, which is several times the work.
#[cfg(unix)]
fn size(f: &File) -> Option<u64> { info(f).ok().filter(|i| !i.deleted).map(|i| i.size) }
#[cfg(windows)]
fn size(f: &File) -> Option<u64> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::*;
    // SAFETY: a plain struct to fill in, whose size is given.
    unsafe {
        let mut i: FILE_STANDARD_INFO = std::mem::zeroed();
        if GetFileInformationByHandleEx(f.as_raw_handle(), FileStandardInfo, (&raw mut i).cast(), size_of::<FILE_STANDARD_INFO>() as u32) == 0 {
            // Some drives don't know that question.
            return info(f).ok().filter(|i| !i.deleted).map(|i| i.size);
        }
        (i.NumberOfLinks != 0).then_some(i.EndOfFile as u64)
    }
}

#[cfg(unix)]
fn read_at(f: &File, buf: &mut [u8], at: u64) -> std::io::Result<usize> {
    std::os::unix::fs::FileExt::read_at(f, buf, at)
}
#[cfg(windows)]
fn read_at(f: &File, buf: &mut [u8], at: u64) -> std::io::Result<usize> {
    std::os::windows::fs::FileExt::seek_read(f, buf, at)
}

/// Opened so that the game and others can still write, rename and delete it.
/// Where the line at `at` begins: the game may be half way through writing one.
fn line_start(f: &File, at: u64) -> u64 {
    let mut buf = [0; 4096];
    let from = at.saturating_sub(buf.len() as u64);
    let part = &mut buf[..(at - from) as usize];
    match read_at(f, part, from) { Ok(n) if n == part.len() => memrchr(b'\n', part).map_or(at, |i| from + i as u64 + 1), _ => at }
}

fn open(path: &str) -> std::io::Result<(File, Info)> {
    let f = File::open(path)?;
    let i = info(&f)?;
    Ok((f, i))
}

/// No game runs: only the app says so.
static NO_GAME_RUNS: AtomicBool = AtomicBool::new(false);
/// Until when it looks more often.
static SOON_UNTIL: Mutex<Option<Instant>> = Mutex::new(None);
fn soon_until() -> std::sync::MutexGuard<'static, Option<Instant>> { SOON_UNTIL.lock().unwrap_or_else(|e| e.into_inner()) }
/// Whether a game runs. Until this is called, one may.
pub fn game_runs(on: bool) {
    NO_GAME_RUNS.store(!on, SeqCst);
    if on { soon() }
}
/// Something of ours is on its way to the game, whose log will tell.
pub fn soon() {
    *soon_until() = Some(Instant::now() + SOON_FOR);
    pulse::again(NAME);
}
fn wait(now: Instant) -> Duration {
    if soon_until().is_some_and(|t| now < t) { SOON } else if NO_GAME_RUNS.load(SeqCst) { NO_GAME } else { LOOK }
}

/// What the look goes by.
#[derive(Default)]
struct Watch {
    /// A log is wanted.
    on: bool,
    /// None: it isn't there.
    file: Option<Arc<File>>,
    size: u64,
    /// When the name was looked at last.
    named: Option<Instant>,
    /// When something last came, or was about to.
    lively: Option<Instant>,
}
impl Watch {
    /// What the log's thread is to do, if anything. `told`: it hasn't begun with the last yet, and
    /// begins by looking anew.
    fn see(&mut self, now: Instant, told: &AtomicBool) -> Option<Ask> {
        if self.lively.is_none() || soon_until().is_some_and(|t| now < t) { self.lively = Some(now) }
        let quiet = self.lively.is_some_and(|t| now.saturating_duration_since(t) >= QUIET);
        let every = if self.file.is_none() { WAIT_EVERY } else if quiet { NAME_SELDOM } else { NAME_EVERY };
        let name = self.named.is_none_or(|t| now.saturating_duration_since(t) >= every);
        let size = self.file.as_deref().map(size);
        let changed = size.is_some_and(|s| s != Some(self.size));
        if !(name || changed) || told.swap(true, SeqCst) { return None }
        if let Some(Some(size)) = size { self.size = size }
        if name { self.named = Some(now) }
        if changed { (*soon_until(), self.lively) = (Some(now + SOON_FOR), Some(now)) }
        woke_base::wakes::count(if name { "log's name looked up" } else { "log read" });
        Some(Ask::Look { name })
    }
}

type Listener = Box<dyn Fn(&[String]) + Send>;

struct Shared {
    game: Game,
    events: Arc<dyn Events>,
    /// The file being followed or waited for.
    path: Mutex<Option<String>>,
    /// Counts what was asked for, so a slow search notices it is out of date.
    asked: AtomicU64,
    lines: Mutex<Option<Listener>>,
    watch: Mutex<Watch>,
    /// An `Ask::Look` waits for the thread.
    told: AtomicBool,
}

enum Ask {
    /// "" finds the log by itself.
    Follow(String, u64),
    Stop,
    GameStarted,
    /// `name`: also whether another file has it.
    Look { name: bool },
    Quit,
}
struct Runs { tell: Sender<Ask>, thread: JoinHandle<()>, look: pulse::Look }

pub struct Follower {
    shared: Arc<Shared>,
    thread: Mutex<Option<Runs>>,
}

impl Follower {
    /// Starts nothing yet.
    pub fn new(game: Game, events: Arc<dyn Events>) -> Self {
        let shared = Shared { game, events, path: Mutex::default(), asked: AtomicU64::new(0), lines: Mutex::default(), watch: Mutex::default(), told: AtomicBool::new(false) };
        Follower { shared: Arc::new(shared), thread: Mutex::default() }
    }

    /// The log in use, also while it isn't written yet.
    pub fn path(&self) -> Option<String> {
        self.shared.path.lock().anyway().clone()
    }

    /// For the parts here that read the lines too. Called on the log's thread.
    pub fn on_lines(&self, each: Option<Listener>) {
        *self.shared.lines.lock().anyway() = each;
    }

    /// Asking again for the same path changes nothing.
    pub fn follow(&self, path: &str) {
        let mut thread = self.thread.lock().anyway();
        let n = self.shared.asked.fetch_add(1, SeqCst) + 1;
        let runs = thread.get_or_insert_with(|| {
            let (tell, asked) = channel();
            let shared = self.shared.clone();
            let run = move || Run { shared, wanted: None, running: false, dropped: false, at: None, buf: vec![0; CHUNK] }.run(&asked);
            let thread = std::thread::Builder::new().name("game log".into()).spawn(run).expect("a thread");
            let (shared, to) = (self.shared.clone(), tell.clone());
            let look = pulse::look(NAME, move || {
                let mut watch = shared.watch.lock().unwrap_or_else(|e| e.into_inner());
                if !watch.on { return None }
                let now = Instant::now();
                if let Some(ask) = watch.see(now, &shared.told) { let _ = to.send(ask); }
                Some(wait(now))
            });
            Runs { tell, thread, look }
        });
        let _ = runs.tell.send(Ask::Follow(path.to_string(), n));
    }

    pub fn stop(&self) {
        self.shared.asked.fetch_add(1, SeqCst);
        self.tell(Ask::Stop);
    }

    /// The game's window appeared: with no path set, its own log is the one.
    pub fn game_started(&self) {
        self.tell(Ask::GameStarted);
    }

    fn tell(&self, ask: Ask) {
        if let Some(runs) = &*self.thread.lock().anyway() {
            let _ = runs.tell.send(ask);
        }
    }

    pub fn running(&self) -> bool {
        self.thread.lock().anyway().is_some()
    }
}

impl Drop for Follower {
    fn drop(&mut self) {
        self.shared.asked.fetch_add(1, SeqCst);
        if let Some(Runs { tell, thread, look }) = self.thread.lock().anyway().take() {
            drop(look);
            let _ = tell.send(Ask::Quit);
            // Dropped from its own listener, it can't wait for itself.
            if thread.thread().id() != std::thread::current().id() {
                let _ = thread.join();
            }
        }
    }
}

struct At {
    path: String,
    /// None: not there, or deleted, and waited for.
    file: Option<Arc<File>>,
    /// The file's id and how far it is read. None: never read.
    read: Option<(u64, u64)>,
}

struct Run {
    shared: Arc<Shared>,
    wanted: Option<String>,
    /// The running game chose the log, which beats a guess.
    running: bool,
    /// What the last search found was dropped: another call came in meanwhile.
    dropped: bool,
    at: Option<At>,
    buf: Vec<u8>,
}

impl Run {
    fn run(mut self, asked: &Receiver<Ask>) {
        loop {
            match asked.recv() {
                Ok(Ask::Follow(path, n)) => self.follow(path, n),
                Ok(Ask::Stop) => {
                    self.wanted = None;
                    self.close();
                }
                Ok(Ask::GameStarted) => self.game_started(),
                Ok(Ask::Look { name }) => {
                    // Before it looks: what comes from here on is told anew.
                    self.shared.told.store(false, SeqCst);
                    self.look(name);
                }
                Ok(Ask::Quit) | Err(_) => return,
            }
        }
    }

    fn follow(&mut self, path: String, n: u64) {
        // The same again, for which that search was dropped, has to search itself.
        if self.wanted.as_ref() == Some(&path) && !std::mem::take(&mut self.dropped) {
            return;
        }
        self.dropped = false;
        self.wanted = Some(path.clone());
        self.running = false;
        self.close();
        if !path.is_empty() {
            return self.open(path);
        }
        // The newest log on this PC only stands in until the game starts.
        let game = self.shared.game;
        let running = running_game_log(game);
        self.running = running.is_some();
        let found = running.or_else(|| find_logs(true, game, game).into_iter().next().map(|f| f.path));
        // Something else was asked for during the search.
        self.dropped = self.shared.asked.load(SeqCst) != n;
        if !self.dropped
            && let Some(path) = found
        {
            self.open(path);
        }
    }

    fn game_started(&mut self) {
        if self.wanted.as_deref() != Some("") {
            return;
        }
        let Some(found) = running_game_log(self.shared.game) else { return };
        if self.at.as_ref().is_some_and(|a| a.path == found) {
            return;
        }
        // Not written yet is fine (a fresh install): it is waited for.
        self.running = true;
        self.close();
        self.open(found);
    }

    /// For whoever wonders why a tool stopped hearing of the game.
    fn say(&self, what: &str) { self.shared.events.log(&format!("info [game log] PoE {}: {what}", if self.shared.game == Game::Poe2 { 2 } else { 1 })) }

    fn close(&mut self) {
        if let Some(at) = self.at.take() { self.say(&format!("left {}", at.path)) }
        *self.shared.path.lock().anyway() = None;
        self.watch();
    }

    /// The look goes by the file held now.
    fn watch(&self) {
        let on = self.at.is_some();
        *self.shared.watch.lock().unwrap_or_else(|e| e.into_inner()) = Watch {
            on,
            file: self.at.as_ref().and_then(|a| a.file.clone()),
            // Of what is there and not read yet it says so by itself.
            size: self.at.as_ref().and_then(|a| a.read).map_or(0, |r| r.1),
            named: on.then(Instant::now),
            lively: None,
        };
        if on { pulse::again(NAME) }
    }

    fn open(&mut self, path: String) {
        *self.shared.path.lock().anyway() = Some(path.clone());
        let (file, read) = match open(&path) {
            Ok((f, i)) => { let at = line_start(&f, i.size); (Some(Arc::new(f)), Some((i.id, at))) }
            Err(_) => (None, None),
        };
        self.say(&match read { Some((_, at)) => format!("follows {path} from {at}"), None => format!("waits for {path}") });
        if let Some((id, at)) = read {
            self.announce(&path, id, at);
        }
        self.at = Some(At { path, file, read });
        self.watch();
    }

    /// Before any lines from it.
    fn announce(&self, path: &str, id: u64, at: u64) {
        self.shared.events.log_opened(path, id, at);
        self.shared.events.send("MAIN->CLIENT::game-log-opened", json!({ "path": path }));
    }

    fn look(&mut self, name: bool) {
        let Some(at) = &mut self.at else { return };
        if let Some(file) = &at.file {
            match info(file) {
                // A held file that is gone reads nothing for ever: let go of it,
                // so that the game can make a new one.
                Err(_) => at.file = None,
                Ok(i) if i.deleted => {
                    at.file = None;
                    // The new one may get the same id (ext4 gives it out again at once), and its first line may be as long.
                    if let Some((id, _)) = &mut at.read { *id = !*id }
                }
                Ok(i) => {
                    let (_, offset) = at.read.unwrap_or_default();
                    if i.size > offset {
                        self.read();
                    } else if i.size < offset {
                        return self.reopen();
                    }
                }
            }
        }
        let Some(at) = &mut self.at else { return };
        if at.file.is_none() {
            return self.reopen();
        }
        if !name {
            return;
        }
        match open(&at.path) {
            Err(_) => self.let_go(),
            // Some drives have no ids.
            Ok((_, i)) if i.id != 0 && at.read.is_some_and(|(id, _)| id != 0 && id != i.id) => self.reopen(),
            Ok(_) => {}
        }
    }

    /// The look lets go of it too: held open, a deleted file keeps its name from the game.
    fn let_go(&mut self) {
        if let Some(at) = &mut self.at { at.file = None }
        let held = self.shared.watch.lock().unwrap_or_else(|e| e.into_inner()).file.is_some();
        if held { self.watch() }
    }

    /// Cleared, swapped or back again.
    fn reopen(&mut self) {
        let Some(at) = &mut self.at else { return };
        // Not there: the next look tries again.
        let Ok((file, i)) = open(&at.path) else {
            return self.let_go();
        };
        let from = line_start(&file, start_offset(i.id, i.size, at.read));
        at.read = Some((i.id, from));
        at.file = Some(Arc::new(file));
        let path = at.path.clone();
        self.watch();
        self.say(&format!("follows {path} from {from}, opened anew"));
        self.announce(&path, i.id, from);
        self.read();
    }

    fn read(&mut self) {
        while let Some(At { path, file: Some(file), read: Some((_, offset)) }) = &mut self.at {
            let Ok(n) = read_at(file, &mut self.buf, *offset) else { return };
            // Only whole lines: the rest comes with the next piece.
            let used = match memrchr(b'\n', &self.buf[..n]) {
                Some(i) => i + 1,
                None if n == self.buf.len() => n,
                None => return,
            };
            let lines = lines_of(&self.buf[..used]);
            *offset += used as u64;
            if let Some(each) = &*self.shared.lines.lock().anyway() {
                each(&lines);
            }
            self.shared.events.log_lines(path, &lines, *offset);
            self.shared.events.send("MAIN->CLIENT::game-log", json!({ "lines": lines }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_look_with_nothing_new_asks_for_nothing() {
        let path = std::env::temp_dir().join(format!("woke-watch-{}", std::process::id()));
        std::fs::write(&path, "one\n").unwrap();
        let (now, told) = (Instant::now(), AtomicBool::new(false));
        let mut w = Watch { on: true, file: Some(Arc::new(File::open(&path).unwrap())), size: 4, named: Some(now), lively: Some(now) };
        let name = |a: Option<Ask>| a.map(|a| matches!(a, Ask::Look { name: true }));
        assert_eq!(name(w.see(now, &told)), None);
        std::fs::write(&path, "one\ntwo\n").unwrap();
        assert_eq!(name(w.see(now, &told)), Some(false));
        // Not told twice while the thread hasn't begun, and not lost either.
        std::fs::write(&path, "one\ntwo\nthree\n").unwrap();
        assert_eq!(name(w.see(now, &told)), None);
        told.store(false, SeqCst);
        assert_eq!(name(w.see(now, &told)), Some(false));
        told.store(false, SeqCst);
        assert_eq!(name(w.see(now, &told)), None);
        assert_eq!(name(w.see(now + NAME_EVERY, &told)), Some(true));
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn a_quiet_log_is_opened_seldom_and_a_new_line_seen_at_once() {
        let path = std::env::temp_dir().join(format!("woke-quiet-{}", std::process::id()));
        std::fs::write(&path, "one\n").unwrap();
        // Another test's line or game start may make it lively too: far from now none does.
        let (from, told) = (Instant::now() + Duration::from_secs(3600), AtomicBool::new(false));
        let mut w = Watch { on: true, file: Some(Arc::new(File::open(&path).unwrap())), size: 4, named: Some(from), lively: Some(from) };
        let opened = |w: &mut Watch, from: Instant| (1..=600).filter(|i| { told.store(false, SeqCst); matches!(w.see(from + LOOK * *i, &told), Some(Ask::Look { name: true })) }).count();
        // 132 s: a lively minute, then a quiet one.
        let n = opened(&mut w, from);
        assert!((34..=38).contains(&n), "{n}");
        let later = from + Duration::from_secs(200);
        std::fs::write(&path, "one\ntwo\n").unwrap();
        let told = AtomicBool::new(false);
        w.named = Some(later);
        assert!(matches!(w.see(later, &told), Some(Ask::Look { name: false })));
        assert_eq!(w.lively, Some(later));
        std::fs::remove_file(path).unwrap();
    }

    struct Heard(Mutex<Sender<String>>);
    impl Events for Heard {
        fn send(&self, name: &str, payload: serde_json::Value) {
            for l in payload["lines"].as_array().into_iter().flatten() { let _ = self.0.lock().unwrap().send(l.as_str().unwrap().into()); }
            if name.ends_with("opened") { let _ = self.0.lock().unwrap().send("opened".into()); }
        }
    }
    /// Written, cleared, deleted and swapped: every new line comes, soon, and once.
    #[test]
    fn new_lines_come_soon_whatever_becomes_of_the_file() {
        use std::io::Write;
        let path = std::env::temp_dir().join(format!("woke-follow-{}", std::process::id()));
        let add = |s: &str| std::fs::OpenOptions::new().append(true).create(true).open(&path).unwrap().write_all(s.as_bytes()).unwrap();
        let _ = std::fs::remove_file(&path);
        let (tell, heard) = channel();
        let f = Follower::new(Game::Poe1, Arc::new(Heard(Mutex::new(tell))));
        let next = |most: u64| { let from = Instant::now(); let l = heard.recv_timeout(Duration::from_secs(10)).unwrap(); assert!(from.elapsed() < Duration::from_millis(most), "{l} after {:?}", from.elapsed()); l };
        add("old\n");
        f.follow(path.to_str().unwrap());
        assert_eq!(next(1500), "opened");
        add("a\n");
        assert_eq!(next(500), "a");
        add("b\nhal");
        assert_eq!(next(500), "b");
        add("f\n");
        assert_eq!(next(500), "half");
        std::fs::write(&path, "c\n").unwrap();
        assert_eq!((next(500), next(500)), ("opened".into(), "c".into()));
        std::fs::remove_file(&path).unwrap();
        std::thread::sleep(Duration::from_millis(300));
        add("d\n");
        assert_eq!((next(1500), next(500)), ("opened".into(), "d".into()));
        // Renamed, as a copy put back is: the held file is still there.
        let old = path.with_extension("old");
        std::fs::rename(&path, &old).unwrap();
        std::fs::write(&path, "e\n").unwrap();
        assert_eq!((next(4000), next(500)), ("opened".into(), "e".into()));
        assert!(heard.recv_timeout(Duration::from_millis(300)).is_err());
        drop(f);
        for p in [path, old] { std::fs::remove_file(p).unwrap() }
    }
    /// What was there on opening and what is told after it make up the file, with no line twice or cut.
    #[test]
    fn it_says_how_far_it_is() {
        struct Told(Mutex<Sender<(Vec<String>, u64)>>);
        impl Events for Told {
            fn send(&self, _: &str, _: serde_json::Value) {}
            fn log_opened(&self, _: &str, _: u64, at: u64) { let _ = self.0.lock().unwrap().send((vec![], at)); }
            fn log_lines(&self, _: &str, lines: &[String], to: u64) { let _ = self.0.lock().unwrap().send((lines.to_vec(), to)); }
        }
        let path = std::env::temp_dir().join(format!("woke-far-{}", std::process::id()));
        let add = |s: &str| std::io::Write::write_all(&mut std::fs::OpenOptions::new().append(true).create(true).open(&path).unwrap(), s.as_bytes()).unwrap();
        let _ = std::fs::remove_file(&path);
        let (tell, heard) = channel();
        let f = Follower::new(Game::Poe2, Arc::new(Told(Mutex::new(tell))));
        let next = || heard.recv_timeout(Duration::from_secs(10)).unwrap();
        // The game is half way through a line.
        add("old\nhal");
        f.follow(path.to_str().unwrap());
        assert_eq!(next(), (vec![], 4));
        add("f\n");
        assert_eq!(next(), (vec!["half".into()], 9));
        f.stop();
        std::thread::sleep(Duration::from_millis(100));
        add("meanwhile\n");
        f.follow(path.to_str().unwrap());
        assert_eq!(next(), (vec![], 19));
        assert_eq!(crate::read_between(path.to_str().unwrap(), None, 9, 19), [("meanwhile".into(), None)]);
        drop(f);
        std::fs::remove_file(path).unwrap();
    }
    /// The cases of testing/main/game-log-watcher.test.ts.
    #[test]
    fn where_reading_starts() {
        assert_eq!(start_offset(7, 5000, Some((7, 4000))), 4000);
        assert_eq!(start_offset(7, 4000, Some((7, 4000))), 4000);
        assert_eq!(start_offset(8, 100, Some((7, 4000))), 0);
        assert_eq!(start_offset(7, 100, Some((7, 4000))), 0);
        assert_eq!(start_offset(8, 2_000_000_000, Some((7, 4000))), 2_000_000_000);
        assert_eq!(start_offset(7, 2_000_000, Some((7, 3_000_000))), 2_000_000);
        assert_eq!(start_offset(9, 50, None), 50);
    }
}
