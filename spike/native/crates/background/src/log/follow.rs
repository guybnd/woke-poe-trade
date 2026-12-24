//! Follows the log as the game writes it. Ported from
//! main/src/host-files/GameLogWatcher.ts.
//!
//! Today's app asks for the file's times every 450 ms. This looks at the size
//! of the file it holds open, a call of a few millionths of a second, ten times
//! a second: Windows doesn't tell a program about writes to a file the writer
//! keeps open, so there is nothing to wait on. Whether another file has taken
//! the name is looked at every fourth time. With no log wanted the thread sleeps.
use super::find::{find_logs, running_game_log};
use super::tail::lines_of;
use crate::Events;
use crate::game::Game;
use memchr::memrchr;
use serde_json::json;
use std::fs::File;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

const LOOK: Duration = Duration::from_millis(100);
const NAME_EVERY: u32 = 4;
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

#[cfg(unix)]
fn read_at(f: &File, buf: &mut [u8], at: u64) -> std::io::Result<usize> {
    std::os::unix::fs::FileExt::read_at(f, buf, at)
}
#[cfg(windows)]
fn read_at(f: &File, buf: &mut [u8], at: u64) -> std::io::Result<usize> {
    std::os::windows::fs::FileExt::seek_read(f, buf, at)
}

/// Opened so that the game and others can still write, rename and delete it.
fn open(path: &str) -> std::io::Result<(File, Info)> {
    let f = File::open(path)?;
    let i = info(&f)?;
    Ok((f, i))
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
}

enum Ask {
    /// "" finds the log by itself.
    Follow(String, u64),
    Stop,
    GameStarted,
    Quit,
}

pub struct Follower {
    shared: Arc<Shared>,
    thread: Mutex<Option<(Sender<Ask>, JoinHandle<()>)>>,
}

impl Follower {
    /// Starts nothing yet.
    pub fn new(game: Game, events: Arc<dyn Events>) -> Self {
        let shared = Shared { game, events, path: Mutex::default(), asked: AtomicU64::new(0), lines: Mutex::default() };
        Follower { shared: Arc::new(shared), thread: Mutex::default() }
    }

    /// The log in use, also while it isn't written yet.
    pub fn path(&self) -> Option<String> {
        self.shared.path.lock().unwrap().clone()
    }

    /// For the parts here that read the lines too. Called on the log's thread.
    pub fn on_lines(&self, each: Option<Listener>) {
        *self.shared.lines.lock().unwrap() = each;
    }

    /// Asking again for the same path changes nothing.
    pub fn follow(&self, path: &str) {
        let mut thread = self.thread.lock().unwrap();
        let n = self.shared.asked.fetch_add(1, SeqCst) + 1;
        let (tell, _) = thread.get_or_insert_with(|| {
            let (tell, asked) = channel();
            let shared = self.shared.clone();
            let run = move || Run { shared, wanted: None, running: false, at: None, buf: vec![0; CHUNK] }.run(&asked);
            (tell, std::thread::Builder::new().name("game log".into()).spawn(run).expect("a thread"))
        });
        let _ = tell.send(Ask::Follow(path.to_string(), n));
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
        if let Some((tell, _)) = &*self.thread.lock().unwrap() {
            let _ = tell.send(ask);
        }
    }

    pub fn running(&self) -> bool {
        self.thread.lock().unwrap().is_some()
    }
}

impl Drop for Follower {
    fn drop(&mut self) {
        self.shared.asked.fetch_add(1, SeqCst);
        if let Some((tell, thread)) = self.thread.lock().unwrap().take() {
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
    file: Option<File>,
    /// The file's id and how far it is read. None: never read.
    read: Option<(u64, u64)>,
    looks: u32,
}

struct Run {
    shared: Arc<Shared>,
    wanted: Option<String>,
    /// The running game chose the log, which beats a guess.
    running: bool,
    at: Option<At>,
    buf: Vec<u8>,
}

impl Run {
    fn run(mut self, asked: &Receiver<Ask>) {
        loop {
            let ask = if self.at.is_some() { asked.recv_timeout(LOOK) } else { asked.recv().map_err(|_| RecvTimeoutError::Disconnected) };
            match ask {
                Ok(Ask::Follow(path, n)) => self.follow(path, n),
                Ok(Ask::Stop) => {
                    self.wanted = None;
                    self.close();
                }
                Ok(Ask::GameStarted) => self.game_started(),
                Err(RecvTimeoutError::Timeout) => self.look(),
                Ok(Ask::Quit) | Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    fn follow(&mut self, path: String, n: u64) {
        if self.wanted.as_ref() == Some(&path) {
            return;
        }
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
        if self.shared.asked.load(SeqCst) == n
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

    fn close(&mut self) {
        self.at = None;
        *self.shared.path.lock().unwrap() = None;
    }

    fn open(&mut self, path: String) {
        *self.shared.path.lock().unwrap() = Some(path.clone());
        let (file, read) = match open(&path) {
            Ok((f, i)) => (Some(f), Some((i.id, i.size))),
            Err(_) => (None, None),
        };
        if file.is_some() {
            self.announce(&path);
        }
        self.at = Some(At { path, file, read, looks: 0 });
    }

    /// Before any lines from it.
    fn announce(&self, path: &str) {
        self.shared.events.send("MAIN->CLIENT::game-log-opened", json!({ "path": path }));
    }

    fn look(&mut self) {
        woke_base::wakes::count("log look");
        let Some(at) = &mut self.at else { return };
        at.looks = (at.looks + 1) % NAME_EVERY;
        if let Some(file) = &at.file {
            match info(file) {
                // A held file that is gone reads nothing for ever: let go of it,
                // so that the game can make a new one.
                Err(_) => at.file = None,
                Ok(i) if i.deleted => at.file = None,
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
        if at.looks != 0 {
            return;
        }
        if at.file.is_none() {
            return self.reopen();
        }
        match open(&at.path) {
            Err(_) => at.file = None,
            // Some drives have no ids.
            Ok((_, i)) if i.id != 0 && at.read.is_some_and(|(id, _)| id != 0 && id != i.id) => self.reopen(),
            Ok(_) => {}
        }
    }

    /// Cleared, swapped or back again.
    fn reopen(&mut self) {
        let Some(at) = &mut self.at else { return };
        at.file = None;
        // Not there: the next look tries again.
        let Ok((file, i)) = open(&at.path) else { return };
        at.read = Some((i.id, start_offset(i.id, i.size, at.read)));
        at.file = Some(file);
        let path = at.path.clone();
        self.announce(&path);
        self.read();
    }

    fn read(&mut self) {
        while let Some(At { file: Some(file), read: Some((_, offset)), .. }) = &mut self.at {
            let Ok(n) = read_at(file, &mut self.buf, *offset) else { return };
            // Only whole lines: the rest comes with the next piece.
            let used = match memrchr(b'\n', &self.buf[..n]) {
                Some(i) => i + 1,
                None if n == self.buf.len() => n,
                None => return,
            };
            let lines = lines_of(&self.buf[..used]);
            *offset += used as u64;
            if let Some(each) = &*self.shared.lines.lock().unwrap() {
                each(&lines);
            }
            self.shared.events.send("MAIN->CLIENT::game-log", json!({ "lines": lines }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
