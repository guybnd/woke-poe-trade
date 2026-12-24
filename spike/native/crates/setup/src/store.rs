//! The settings file, `apt-data/config.json`. The page owns what is in it, this
//! keeps it safe on disk. Ported from main/src/host-files/ConfigStore.ts.
//!
//! The text goes to disk as the page sent it, but for "Log keys", which is
//! never on there. Beside it is `now`: the same
//! settings as a value, for native's own parts, new the moment a save comes in
//! and before anything is written.
use crate::Events;
use crate::files::{self, Fail, beside, is_json, now_ms, parse, read_text, rename, write_plain, write_synced};
use serde::Deserialize;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// The last good copy is made anew at a run's first write (so it holds the
/// settings from before any upgrade), then at most this often.
const BACKUP_EVERY_MS: i64 = 30 * 60 * 1000;
const READ_RETRY_MS: &[u64] = &[250, 250, 250];

/// `config.json`'s text: an object with a list of windows.
pub fn is_config(text: &str) -> bool {
    #[derive(Deserialize)]
    struct Shape {
        #[serde(rename = "widgets")]
        _widgets: Vec<serde::de::IgnoredAny>,
    }
    if !text.trim_start().starts_with('{') || !is_json(text) {
        return false;
    }
    // serde refuses a key that is there twice, or named with half an emoji.
    serde_json::from_str::<Shape>(text).is_ok() || parse(text).is_some_and(|v| v["widgets"].is_array())
}

/// The settings' text with "Log keys" on or off. It hears every program's keys, so it lasts
/// as long as the run that it was turned on in.
fn keys(text: String, on: bool) -> String {
    match parse(&text) {
        Some(mut v) if (v["logKeys"] == true) != on && v.is_object() => {
            v["logKeys"] = on.into();
            v.to_string()
        }
        _ => text,
    }
}

#[derive(Default)]
struct State {
    /// The file can't be used this run: saves go to `config.json.tmp`.
    temp: bool,
    last_backup: i64,
    notice: Option<&'static str>,
    pending: Option<String>,
    writing: bool,
    now: Option<Arc<Value>>,
}

pub struct Store {
    dir: PathBuf,
    events: Arc<dyn Events>,
    state: Mutex<State>,
    /// What the run's first load gave.
    first: Mutex<Option<Option<String>>>,
    idle: Condvar,
}

impl Store {
    pub fn new(kept: &Path, events: Arc<dyn Events>) -> Self {
        Store { dir: kept.join("apt-data"), events, state: Mutex::default(), first: Mutex::default(), idle: Condvar::new() }
    }

    fn path(&self, temp: bool) -> PathBuf {
        self.dir.join(if temp { "config.json.tmp" } else { "config.json" })
    }
    fn backup(&self) -> PathBuf {
        self.dir.join("config.backup.json")
    }
    fn temp(&self) -> bool {
        self.state.lock().unwrap().temp
    }
    fn log(&self, text: String) {
        self.events.log(&format!("error [ConfigStore] {text}"));
    }

    /// Why the settings aren't simply the file's: "restored", "reset" or "unreadable".
    pub fn notice(&self) -> Option<&'static str> {
        self.state.lock().unwrap().notice
    }

    /// The settings' text, None for a new player. A file that can't be used is
    /// never a reason to lose settings: a damaged one is moved aside and the
    /// backup takes over; one that can't be read right now is left alone.
    pub fn load(&self) -> Option<String> {
        let mut first = self.first.lock().unwrap();
        if let Some(first) = &*first {
            // A page that loads again in this run gets what the file holds now.
            let first = first.clone();
            self.flushed(None);
            let text = read_text(&self.path(self.temp())).ok().or(first);
            let on = self.state.lock().unwrap().now.as_ref().is_some_and(|v| v["logKeys"] == true);
            // Before this run's first save the file is still the older one.
            return text.map(|t| keys(t, on));
        }
        // A file of an older version, a backup or today's app may have it on.
        let text = self.load_first().map(|t| keys(t, false));
        *first = Some(text.clone());
        let mut s = self.state.lock().unwrap();
        // A save that came in meanwhile is newer.
        if s.now.is_none() {
            s.now = text.as_deref().and_then(parse).map(Arc::new);
        }
        text
    }

    /// The same as a value, for native's own parts. No disk after the first time.
    pub fn now(&self) -> Option<Arc<Value>> {
        let have = |s: &Self| s.state.lock().unwrap().now.clone();
        if let Some(v) = have(self) {
            return Some(v);
        }
        if self.first.lock().unwrap().is_none() {
            self.load();
        }
        have(self)
    }

    /// Something has read or saved the settings in this run.
    pub fn started(&self) -> bool {
        self.first.lock().unwrap().is_some() || self.state.lock().unwrap().now.is_some()
    }

    /// None when there is no such file. An error if it stays unreadable.
    fn read(&self, file: &Path) -> Result<Option<String>, Fail> {
        let mut waits = READ_RETRY_MS.iter();
        loop {
            match read_text(file) {
                Ok(t) => return Ok(Some(t)),
                Err(e) if e.missing() => return Ok(None),
                Err(e) => match waits.next() {
                    Some(ms) => std::thread::sleep(Duration::from_millis(*ms)),
                    None => return Err(e),
                },
            }
        }
    }

    fn cant_read(&self, e: Fail) -> Option<String> {
        self.log(format!("Can't read the settings file: Error: {}", e.said));
        let mut s = self.state.lock().unwrap();
        s.temp = true;
        s.notice = Some("unreadable");
        None
    }

    fn load_first(&self) -> Option<String> {
        let file = self.path(self.temp());
        let text = match self.read(&file) {
            Ok(t) => t,
            Err(e) => return self.cant_read(e),
        };
        let missing = text.is_none();
        if let Some(t) = text.filter(|t| is_config(t)) {
            return Some(t);
        }
        if !missing {
            let aside = format!("config.broken-{}.json", now_ms());
            match rename(&file, &self.dir.join(&aside)) {
                Ok(()) => self.log(format!("The settings file was damaged. Kept it as {aside}.")),
                Err(e) => {
                    self.log(format!("Couldn't move the damaged settings file: Error: {}", e.said));
                    self.state.lock().unwrap().temp = true;
                }
            }
        }
        // The backup may be good: when it can't be read, nothing may replace it this run.
        let saved = match self.read(&self.backup()) {
            Ok(t) => t,
            Err(e) => return self.cant_read(e),
        };
        let backup = saved.filter(|t| is_config(t));
        if let Some(good) = &backup {
            self.state.lock().unwrap().notice = Some("restored");
            // Back in place now: a crash before the first save must still find it.
            if !self.temp()
                && let Err(e) = files::make_dir(&self.dir).and_then(|_| write_swapped(&self.path(false), good))
            {
                self.log(format!("Couldn't restore the settings file: Error: {}", e.said));
            }
            self.state.lock().unwrap().last_backup = now_ms();
        } else if !missing {
            // Missing with no backup is simply a first run.
            self.state.lock().unwrap().notice = Some("reset");
        }
        backup
    }

    /// Returns at once: the write is on a thread of its own, which ends with it.
    /// Saves come in bursts, so only the newest is written, one at a time.
    pub fn save(self: &Arc<Self>, contents: &str, temporary: bool) {
        self.put(contents.to_string(), parse(contents).map(Arc::new), temporary);
    }
    /// The same for settings that are a value already.
    pub fn save_value(self: &Arc<Self>, now: Arc<Value>) {
        self.put(now.to_string(), Some(now), false);
    }
    fn put(self: &Arc<Self>, contents: String, value: Option<Arc<Value>>, temporary: bool) {
        // Never on in the file, so no start has it on, also after a crash.
        let on = value.as_ref().is_some_and(|v| v["logKeys"] == true);
        let contents = if on { keys(contents, false) } else { contents };
        let mut s = self.state.lock().unwrap();
        s.temp |= temporary;
        s.pending = Some(contents);
        if value.is_some() {
            s.now = value;
        }
        if s.writing {
            return;
        }
        s.writing = true;
        drop(s);
        let me = self.clone();
        if std::thread::Builder::new().name("settings".into()).spawn(move || me.write()).is_err() {
            self.write();
        }
    }

    fn write(&self) {
        loop {
            let mut s = self.state.lock().unwrap();
            let Some(contents) = s.pending.take() else {
                s.writing = false;
                self.idle.notify_all();
                return;
            };
            let temp = s.temp;
            drop(s);
            let target = self.path(temp);
            let put = files::make_dir(&self.dir).and_then(|_| {
                self.back_up(&target, temp);
                write_swapped(&target, &contents)
            });
            if let Err(e) = put {
                // The next save tries again.
                self.log(format!("Couldn't save settings: Error: {}", e.said));
            }
        }
    }

    fn back_up(&self, target: &Path, temp: bool) {
        if temp || now_ms() - self.state.lock().unwrap().last_backup < BACKUP_EVERY_MS {
            return;
        }
        // Nothing there yet, or it's locked: the next write tries again.
        let Some(current) = read_text(target).ok().filter(|t| is_config(t)) else { return };
        if write_swapped(&self.backup(), &current).is_ok() {
            self.state.lock().unwrap().last_backup = now_ms();
        }
    }

    /// Every save asked for so far is on disk. False if it took longer than `within`.
    pub fn flushed(&self, within: Option<Duration>) -> bool {
        let until = within.map(|w| Instant::now() + w);
        let mut s = self.state.lock().unwrap();
        while s.writing {
            s = match until {
                None => self.idle.wait(s).unwrap(),
                Some(until) => {
                    let left = until.saturating_duration_since(Instant::now());
                    if left.is_zero() {
                        return false;
                    }
                    self.idle.wait_timeout(s, left).unwrap().0
                }
            };
        }
        true
    }
}

/// Written beside, flushed to disk, swapped in: a power cut can't leave an
/// empty file behind.
fn write_swapped(target: &Path, contents: &str) -> Result<(), Fail> {
    let partial = beside(target, ".writing");
    write_synced(&partial, contents.as_bytes())?;
    if rename(&partial, target).is_err() {
        // Something (antivirus, backup) has the file open. Only here: on a full
        // disk the write above fails and the real file is never touched.
        write_plain(target, contents)?;
        std::fs::remove_file(&partial).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(Fail::new(e, "rm", Some(&partial), None)) })?;
    }
    Ok(())
}
