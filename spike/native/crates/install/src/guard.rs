//! The app's side of the starter that opened it. `join()` is the first line of
//! `main`: from then on a crash of any kind is written down by the starter,
//! from outside, so it doesn't matter how broken the app is or whether a panic
//! aborts or unwinds. Another process of the app calls `join()` too.
//!
//! In a copy the starter didn't open (a checkout, a test) all of this does nothing.
use crate::Version;
use crate::layout::Root;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicU8, Ordering::{Acquire, Relaxed, Release}};

/// Set by the starter.
pub const GUARD: &str = "WOKE_GUARD";
pub const ROOT: &str = "WOKE_ROOT";
pub const VERSION: &str = "WOKE_VERSION";
pub const APP_ID: &str = "WOKE_APP_ID";
/// Set when this start follows a crash.
pub const REOPENED: &str = "WOKE_REOPENED";
/// How long the app may take to quit, asked to or by itself: what was changed is
/// written (3 s), then its browsers get 4 s and are ended. Nobody ends it sooner,
/// and nothing of it is touched before it is gone.
pub const QUITS: std::time::Duration = std::time::Duration::from_secs(15);
/// The one `crates/app` reads for its own folder.
pub const KEPT: &str = "WOKE_NATIVE_KEPT";

pub(crate) const MAGIC: u32 = 0x574F_4B33;
pub(crate) const LOG: usize = 32 << 10;
pub(crate) const PANIC: usize = 4 << 10;
/// A slot asks for a dump, and is told it's done.
pub(crate) const ASKED: u32 = 1;
pub(crate) const DONE: u32 = 2;
/// A panic in another process of the app: the words are in `other`, there is nothing to dump.
pub(crate) const PANICKED: u32 = 3;
pub(crate) const UP: u32 = 1;
pub(crate) const ASKS: u32 = 2;
pub(crate) const WORKS: u32 = 3;

/// Memory both see. All zero to begin with; one for each run of the app.
#[repr(C)]
pub(crate) struct Shared {
    pub magic: AtomicU32,
    pub restart: AtomicU32,
    pub poe2: AtomicU32,
    pub panic_len: AtomicU32,
    pub panicked: AtomicU64,
    /// All bytes ever written; the last `LOG` of them are in `log`.
    pub logged: AtomicU64,
    pub slots: [Slot; 8],
    pub other_len: AtomicU32,
    pub panic: [AtomicU8; PANIC],
    pub other: [AtomicU8; PANIC],
    pub log: [AtomicU8; LOG],
    /// `UP`, `ASKS` or not yet.
    pub ready: AtomicU32,
}
#[repr(C)]
pub(crate) struct Slot { pub process: AtomicU32, pub thread: AtomicU32, pub state: AtomicU32, pub spare: AtomicU32, /** Where the crashing process has its EXCEPTION_POINTERS. */ pub pointers: AtomicU64 }

impl Shared {
    /// A line of the starter's own, before the app has said anything.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn note(&self, line: &str) { self.add_log(line) }
    /// One line after another: call with a lock held.
    fn add_log(&self, line: &str) {
        let line = &line.as_bytes()[line.len().saturating_sub(LOG / 4)..];
        let at = self.logged.load(Relaxed);
        for (i, b) in line.iter().chain(b"\n").enumerate() { self.log[(at as usize + i) % LOG].store(*b, Relaxed) }
        self.logged.store(at + line.len() as u64 + 1, Release);
    }
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn last_log(&self, lines: usize) -> String {
        let end = self.logged.load(Relaxed);
        let from = end.saturating_sub(LOG as u64);
        let bytes: Vec<u8> = (from..end).map(|i| self.log[i as usize % LOG].load(Relaxed)).collect();
        // The oldest line may be cut.
        let whole = if from > 0 { bytes.iter().position(|b| *b == b'\n').map_or(0, |i| i + 1) } else { 0 };
        let text = String::from_utf8_lossy(&bytes[whole..]).into_owned();
        let all: Vec<&str> = text.trim_end().split('\n').collect();
        all[all.len().saturating_sub(lines)..].join("\n")
    }
    fn put(text: &str, to: &[AtomicU8; PANIC], len: &AtomicU32) {
        let n = text.len().min(PANIC);
        for (i, b) in text.as_bytes()[..n].iter().enumerate() { to[i].store(*b, Relaxed) }
        len.store(n as u32, Release);
    }
    fn get(from: &[AtomicU8; PANIC], len: &AtomicU32) -> String {
        let n = (len.load(Relaxed) as usize).min(PANIC);
        String::from_utf8_lossy(&from[..n].iter().map(|b| b.load(Relaxed)).collect::<Vec<_>>()).into_owned()
    }
    fn set_panic(&self, text: &str) {
        Self::put(text, &self.panic, &self.panic_len);
        self.panicked.store(crate::now_ms(), Release);
    }
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn panic(&self) -> String { Self::get(&self.panic, &self.panic_len) }
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn other_panic(&self) -> String { Self::get(&self.other, &self.other_len) }
}

#[derive(Clone, Debug)]
pub struct Here { pub version: Version, pub root: Root, /** The player's own files. */ pub data: PathBuf, /** This start follows a crash. */ pub reopened: bool, /** False in another process of the app, such as the text reader's. */ pub main: bool }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asked { /** The player opened the app again. */ Show, /** Setup or the uninstaller needs it closed: save and quit, within `QUITS`. */ Quit }

static HERE: OnceLock<Option<Here>> = OnceLock::new();
static SHARED: OnceLock<&'static Shared> = OnceLock::new();

/// None: the starter didn't open this copy, so there are no updates and no crash reports.
pub fn join() -> Option<&'static Here> {
    HERE.get_or_init(|| {
        let var = |n| std::env::var_os(n);
        let mut here = Here { main: true, reopened: var(REOPENED).is_some(), version: Version::read(var(VERSION)?.to_str()?)?, root: Root(var(ROOT)?.into()), data: woke_made_up::pc().map_or(PathBuf::from(var(KEPT)?), |pc| pc.data.clone()) };
        // A program the player started from the app has these too, and isn't part of it.
        let exe = std::env::current_exe().ok()?;
        if !exe.starts_with(here.root.version(here.version)) { return None }
        #[cfg(windows)]
        { here.main = crate::win::guard::join() }
        #[cfg(not(windows))]
        { here.main = true }
        let main = here.main;
        if SHARED.get().is_some() {
            let usual = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                let thread = std::thread::current();
                let text = format!("{info}\nthread: {}\n{}", thread.name().unwrap_or("?"), stack());
                if let Some(s) = SHARED.get() {
                    if main { s.set_panic(&text) } else {
                        Shared::put(&text, &s.other, &s.other_len);
                        #[cfg(windows)]
                        crate::win::guard::tell_panic();
                    }
                }
                usual(info);
            }));
        }
        Some(here)
    }).as_ref()
}
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn _share(s: &'static Shared) { let _ = SHARED.set(s); }
#[cfg_attr(not(windows), allow(dead_code))]

/// Places in the program, for the symbols file of the release.
fn stack() -> String {
    #[cfg(windows)]
    return crate::win::guard::stack();
    #[cfg(not(windows))]
    String::new()
}

/// The app is up: its windows can open and it hears the player. A new version that
/// never says this is taken for one that hangs, and left.
pub fn ready() { if let Some(s) = SHARED.get() { s.ready.store(UP, Release) } }
/// While the app waits for an answer before it is up, that isn't hanging.
pub fn asks<T>(f: impl FnOnce() -> T) -> T { while_(ASKS, f) }
/// While it does something long before it is up: bringing over years of files from a slow disk.
pub fn works<T>(f: impl FnOnce() -> T) -> T { while_(WORKS, f) }
fn while_<T>(what: u32, f: impl FnOnce() -> T) -> T {
    let Some(s) = SHARED.get() else { return f() };
    let had = s.ready.swap(what, Release);
    let out = f();
    s.ready.store(had, Release);
    out
}

/// A line of the app's log. The last 32 KB go in a crash report.
pub fn log(line: &str) {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    if let Some(s) = SHARED.get() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        s.add_log(line);
    }
}
/// The game this run is for, for a crash report.
pub fn game(poe2: bool) { if let Some(s) = SHARED.get() { s.poe2.store(poe2 as u32, Relaxed) } }
/// When the app has quit, in whatever way it does, the starter opens it again,
/// on the version that is ready. False: this copy can't.
pub fn restart_after_quit() -> bool {
    let Some(s) = SHARED.get() else { return false };
    s.restart.store(1, Release);
    // Its starter was ended: a new one waits for this copy to go, and opens the app.
    #[cfg(windows)]
    if let Some(h) = join() && let Ok(who) = crate::identity::Identity::at(&h.root.0) && !crate::win::is_open(&who.id) {
        return std::process::Command::new(h.root.0.join(who.starter())).current_dir(&h.root.0).spawn().is_ok();
    }
    true
}
/// The app has begun to quit. Opened again from here on, there is no window
/// left to show: the starter opens it again once it is gone.
pub fn quitting() { QUITTING.store(1, Release) }
static QUITTING: AtomicU32 = AtomicU32::new(0);
/// The player opened the app again. True: it was on its way out, and comes back.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn comes_back() -> bool { QUITTING.load(Acquire) == 1 && restart_after_quit() }
/// `f` runs on a thread of its own.
pub fn on_ask(f: impl Fn(Asked) + Send + 'static) {
    #[cfg(windows)]
    if join().is_some() { crate::win::guard::on_ask(f) }
    #[cfg(not(windows))]
    drop(f);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fresh() -> Box<Shared> {
        // Zero is a right value for every field.
        unsafe { Box::<Shared>::new_zeroed().assume_init() }
    }
    #[test]
    fn the_log_keeps_its_end() {
        let s = fresh();
        assert_eq!(s.last_log(5), "");
        s.add_log("one");
        s.add_log("two");
        assert_eq!((s.last_log(5), s.last_log(1)), ("one\ntwo".into(), "two".into()));
        for i in 0..9000 { s.add_log(&format!("line {i} é")) }
        s.add_log(&"x".repeat(LOG));
        s.add_log("end");
        let all = s.last_log(100_000);
        assert!(all.starts_with("line ") && all.ends_with("\nend") && all.len() < LOG, "{}", &all[..40]);
    }
    #[test]
    fn a_long_panic_is_cut() {
        let s = fresh();
        s.set_panic(&"é".repeat(PANIC));
        assert!(s.panic().len() <= PANIC + 3 && s.panicked.load(Relaxed) > 0);
    }
}
