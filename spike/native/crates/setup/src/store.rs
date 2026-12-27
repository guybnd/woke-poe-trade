//! The settings file, `apt-data/config.json`. The page owns what is in it, this
//! keeps it safe on disk. Ported from main/src/host-files/ConfigStore.ts.
//!
//! The text goes to disk as the page sent it, but for "Log keys", which is
//! never on there. Beside it is `now`: the same
//! settings as a value, for native's own parts, new the moment a save comes in
//! and before anything is written.
//!
//! What it gives is brought up to date (`woke_settings::upgrade`), before any page sees it: this
//! is the one place that does, and a page doing it again finds nothing to do. The file itself
//! changes with the next save, and a copy of it is made right before that.
use crate::Events;
use crate::Game;
use crate::files::{self, Fail, beside, is_json, now_ms, parse, read_text, rename, write_plain, write_synced};
use serde::Deserialize;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use woke_base::sync::{Anyway, on_panic};
use woke_settings::upgrade::{self, Found};

/// The last good copy is made anew at a run's first write (so it holds the
/// settings from before any upgrade), then at most this often.
const BACKUP_EVERY_MS: i64 = 30 * 60 * 1000;
const READ_RETRY_MS: &[u64] = &[250, 250, 250];
/// A save the disk refused is tried again after this long, the last for as long as it takes.
const SAVE_RETRY_MS: &[u64] = &[250, 500, 1000, 2000, 5000];
/// While the app waits to end.
const HURRY_MS: u64 = 100;
/// Settings that couldn't go into the file yet, so an end of the app doesn't lose them.
pub(crate) const UNSAVED: &str = "config.unsaved.json";
/// The file as it was before it was first brought up to date, with the time. Never removed.
const BEFORE: &str = "config.before-upgrade-";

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
    /// A thread is there for the writes. It stays while one is refused.
    worker: bool,
    /// How often in a row the disk refused. `pending` then holds what isn't in the file.
    refused: usize,
    /// Nor could it be kept beside it.
    lost: bool,
    /// The app ends: the next tries come at once.
    hurry: bool,
    now: Option<Arc<Value>>,
    /// Something was saved in this run: from here on the file isn't older than `now`.
    saved: bool,
    /// The file is an older version's: it is copied before anything is written over it.
    older: bool,
}

pub struct Store {
    dir: PathBuf,
    /// Which tools there are to bring up to date.
    game: Mutex<Game>,
    events: Arc<dyn Events>,
    state: Mutex<State>,
    /// What the run's first load gave.
    first: Mutex<Option<Option<String>>>,
    idle: Condvar,
    /// For a thread that waits to try again.
    again: Condvar,
}

/// Where the settings are when the app ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    Saved,
    /// The file couldn't be written: they wait beside it, for the next start.
    Beside,
    /// Nor could that: only what the file has is left.
    Lost,
}

/// The last run ended before its settings were in the file: they go in now, before anything reads it.
/// Settings saved into the file since are newer, and stay. A word for the log.
pub(crate) fn settle(kept: &Path) -> Option<String> {
    let dir = kept.join("apt-data");
    let (text, at) = left_over(&dir)?;
    // Still held: `load_first` takes them from where they are.
    let file = dir.join("config.json");
    // The last run may have been the first of this version, and never have got to its copy.
    // The same for one that is damaged, newer, or can't be read now: then these wait.
    let current = read_text(&file).ok().and_then(|t| parse(&t)).is_some_and(|v| matches!(upgrade::read(Game::Poe1, v, now_ms()), Found::Now { moved: false, .. }));
    let put = if current { Ok(()) } else { keep_older(&dir) };
    Some(match put.and_then(|_| write_swapped(&file, &text)) {
        Ok(()) => {
            let _ = std::fs::remove_file(at);
            "info [ConfigStore] The last run couldn't save its settings. They are in the file now.".into()
        }
        Err(e) => format!("error [ConfigStore] The settings of the last run still can't be saved: Error: {}", e.said),
    })
}
/// A copy of the file beside it, once. Of the backup, when that couldn't be put in the file's place.
fn keep_older(dir: &Path) -> Result<(), Fail> {
    let there = |name: &str| match read_text(&dir.join(name)) {
        Err(e) if e.missing() => Ok(None),
        r => r.map(Some),
    };
    let text = match there("config.json")? {
        Some(t) => t,
        None => match there("config.backup.json")? { Some(t) => t, None => return Ok(()) },
    };
    let copies = std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.file_name().to_str().is_some_and(|n| n.starts_with(BEFORE)));
    if copies.filter_map(|e| read_text(&e.path()).ok()).any(|t| t == text) { return Ok(()) }
    // Two copies in one millisecond are two files.
    let at = (now_ms()..).map(|ms| dir.join(format!("{BEFORE}{ms}.json"))).find(|p| !p.exists());
    at.map_or(Ok(()), |at| write_swapped(&at, &text))
}
/// Settings that never reached the file, unless it was written since.
fn left_over(dir: &Path) -> Option<(String, PathBuf)> {
    let at = dir.join(UNSAVED);
    let when = |f: &Path| std::fs::metadata(f).and_then(|m| m.modified()).ok();
    let kept = when(&at)?;
    if when(&dir.join("config.json")).is_some_and(|file| file > kept) {
        let _ = std::fs::remove_file(&at);
        return None;
    }
    let text = read_text(&at).ok().filter(|t| is_config(t))?;
    Some((text, at))
}

impl Store {
    pub fn new(kept: &Path, events: Arc<dyn Events>) -> Self {
        Store { dir: kept.join("apt-data"), game: Mutex::new(Game::Poe1), events, state: Mutex::default(), first: Mutex::default(), idle: Condvar::new(), again: Condvar::new() }
    }

    fn path(&self, temp: bool) -> PathBuf {
        self.dir.join(if temp { "config.json.tmp" } else { "config.json" })
    }
    fn backup(&self) -> PathBuf {
        self.dir.join("config.backup.json")
    }
    /// This run saves beside the file, which it couldn't read or be sure of.
    fn temp(&self) -> bool {
        self.state.lock().anyway().temp
    }
    fn log(&self, text: String) {
        self.events.log(&format!("error [ConfigStore] {text}"));
    }

    /// The game whose tools the settings are for, from here on. New ones, when that game had steps
    /// to do that the other hasn't.
    pub fn play(&self, game: Game) -> Option<Value> {
        *self.game.lock().anyway() = game;
        let have = || self.state.lock().anyway().now.clone();
        // A first load that is under way may have looked at the game before this: it ends first.
        // Not a later one, which waits for the disk.
        let now = have().or_else(|| {
            drop(self.first.lock().anyway());
            have()
        })?;
        match upgrade::read(game, (*now).clone(), now_ms()) {
            Found::Now { value, moved: true } => Some(value),
            _ => None,
        }
    }

    /// Why the settings aren't simply the file's: "restored", "reset", "unreadable", "newer" or
    /// "upgrade-failed".
    pub fn notice(&self) -> Option<&'static str> {
        self.state.lock().anyway().notice
    }

    /// The settings' text, None for a new player. A file that can't be used is
    /// never a reason to lose settings: a damaged one is moved aside and the
    /// backup takes over; one that can't be read right now is left alone.
    pub fn load(&self) -> Option<String> {
        let mut first = self.first.lock().anyway();
        if let Some(first) = &*first {
            // A page that loads again in this run gets what the file holds now.
            let first = first.clone();
            self.flushed(None);
            let s = self.state.lock().anyway();
            // Nothing was saved yet: the file is still as it was before it was brought up to date.
            if !s.saved { return first }
            // What the disk refused is newer than the file.
            let (temp, unsaved) = (s.temp, s.pending.clone());
            let on = s.now.as_ref().is_some_and(|v| v["logKeys"] == true);
            drop(s);
            let text = unsaved.or_else(|| read_text(&self.path(temp)).ok()).or(first);
            return text.map(|t| keys(t, on));
        }
        // A file of an older version, a backup or today's app may have it on.
        let text = self.load_first().and_then(|t| self.up_to_date(t)).map(|t| keys(t, false));
        *first = Some(text.clone());
        let mut s = self.state.lock().anyway();
        // A save that came in meanwhile is newer.
        if s.now.is_none() {
            s.now = text.as_deref().and_then(parse).map(Arc::new);
        }
        text
    }

    /// The same as a value, for native's own parts. No disk after the first time.
    pub fn now(&self) -> Option<Arc<Value>> {
        let have = |s: &Self| s.state.lock().anyway().now.clone();
        if let Some(v) = have(self) {
            return Some(v);
        }
        if self.first.lock().anyway().is_none() {
            self.load();
        }
        have(self)
    }

    /// Something has read or saved the settings in this run.
    pub fn started(&self) -> bool {
        self.first.lock().anyway().is_some() || self.state.lock().anyway().now.is_some()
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
        let mut s = self.state.lock().anyway();
        s.temp = true;
        s.notice = Some("unreadable");
        None
    }

    /// The text as this version has it. One from a newer version, or that no step can be sure of,
    /// stays where it is, and this run saves elsewhere.
    fn up_to_date(&self, text: String) -> Option<String> {
        let game = *self.game.lock().anyway();
        let mut s = self.state.lock().anyway();
        // One that a page could read and this can't, such as a list in a list a hundred deep.
        let before = parse(&text).unwrap_or_default();
        match upgrade::read(game, before.clone(), now_ms()) {
            Found::Now { value, moved } => {
                s.older |= moved;
                Some(if value == before { text } else { value.to_string() })
            }
            Found::Newer(value) => {
                (s.temp, s.notice) = (true, Some("newer"));
                Some(value.to_string())
            }
            Found::Unusable(why) => {
                (s.temp, s.notice) = (true, Some("upgrade-failed"));
                drop(s);
                self.log(format!("The settings couldn't be brought up to date: {why}. The file stays as it is."));
                None
            }
        }
    }

    fn load_first(&self) -> Option<String> {
        // The last run's, when `settle` couldn't put them into the file either. What the file has
        // isn't known then: it is copied before these go over it.
        if let Some((text, _)) = left_over(&self.dir).filter(|_| !self.temp()) {
            self.state.lock().anyway().older = true;
            return Some(text);
        }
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
                    self.state.lock().anyway().temp = true;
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
            self.state.lock().anyway().notice = Some("restored");
            // Back in place now: a crash before the first save must still find it.
            if !self.temp()
                && let Err(e) = files::make_dir(&self.dir).and_then(|_| write_swapped(&self.path(false), good))
            {
                self.log(format!("Couldn't restore the settings file: Error: {}", e.said));
            }
            self.state.lock().anyway().last_backup = now_ms();
        } else if !missing {
            // Missing with no backup is simply a first run.
            self.state.lock().anyway().notice = Some("reset");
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
        let mut s = self.state.lock().anyway();
        s.temp |= temporary;
        s.saved = true;
        s.pending = Some(contents);
        if value.is_some() {
            s.now = value;
        }
        s.writing = true;
        if s.worker {
            self.again.notify_all();
            return;
        }
        s.worker = true;
        drop(s);
        let me = self.clone();
        if std::thread::Builder::new().name("settings".into()).spawn(move || me.write()).is_err() {
            self.write();
        }
    }

    fn write(&self) {
        // Or no save would ever be written again, and the end of the app would wait for this one.
        let under_way = Mutex::new(None::<String>);
        let _ended = on_panic(|| {
            let mut s = self.state.lock().anyway();
            s.pending = s.pending.take().or(under_way.lock().anyway().take());
            (s.writing, s.worker) = (false, false);
            drop(s);
            self.idle.notify_all();
        });
        loop {
            let mut s = self.state.lock().anyway();
            let Some(contents) = s.pending.take() else {
                (s.writing, s.worker) = (false, false);
                self.idle.notify_all();
                return;
            };
            let (temp, refused) = (s.temp, s.refused);
            drop(s);
            *under_way.lock().anyway() = Some(contents.clone());
            let target = self.path(temp);
            let put = files::make_dir(&self.dir).and_then(|_| {
                if !temp && self.state.lock().anyway().older {
                    keep_older(&self.dir)?;
                    self.state.lock().anyway().older = false;
                }
                self.back_up(&target, temp);
                write_swapped(&target, &contents)
            });
            let Err(e) = put else {
                if !temp && refused > 0 {
                    let _ = std::fs::remove_file(self.dir.join(UNSAVED));
                    self.events.log("info [ConfigStore] The settings are saved now.");
                }
                self.state.lock().anyway().refused = 0;
                continue;
            };
            if refused == 0 {
                self.log(format!("Couldn't save settings: Error: {}", e.said));
            }
            // The app may be ended while it waits.
            let beside = self.dir.join(UNSAVED);
            let kept = if temp { false } else { read_text(&beside).ok().as_ref() == Some(&contents) || write_swapped(&beside, &contents).is_ok() };
            let mut s = self.state.lock().anyway();
            s.lost = !kept;
            s.refused += 1;
            if s.pending.is_some() {
                // A newer save came in: that one now.
                continue;
            }
            s.pending = Some(contents);
            // Nobody waits longer than for one try.
            s.writing = false;
            self.idle.notify_all();
            let wait = Duration::from_millis(if s.hurry { HURRY_MS } else { SAVE_RETRY_MS[(s.refused - 1).min(SAVE_RETRY_MS.len() - 1)] });
            let mut s = self.again.wait_timeout_while(s, wait, |s| !s.writing).anyway().0;
            s.writing = true;
        }
    }

    /// Before the app ends: tries for as long as `within`.
    pub fn last_try(&self, within: Duration) -> End {
        let until = Instant::now() + within;
        let mut s = self.state.lock().anyway();
        s.hurry = true;
        // Left by a write that broke off: nobody else is at it.
        if let Some(contents) = s.pending.clone().filter(|_| !s.worker) {
            if (s.temp || !s.older || keep_older(&self.dir).is_ok()) && write_swapped(&self.path(s.temp), &contents).is_ok() {
                (s.pending, s.refused) = (None, 0);
                // What waits there is for the file itself, which a temporary save isn't.
                if !s.temp {
                    let _ = std::fs::remove_file(self.dir.join(UNSAVED));
                }
            } else {
                s.refused += 1;
                s.lost = s.temp || write_swapped(&self.dir.join(UNSAVED), &contents).is_err();
            }
        }
        // Without a thread nobody would ever say that it ended.
        if s.worker && s.refused > 0 && s.pending.is_some() {
            s.writing = true;
            self.again.notify_all();
        }
        while s.worker {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            s = self.idle.wait_timeout(s, left).anyway().0;
        }
        s.hurry = false;
        match (s.worker || s.pending.is_some(), s.refused > 0 && !s.lost) {
            (false, _) => End::Saved,
            (_, true) => End::Beside,
            _ => End::Lost,
        }
    }

    fn back_up(&self, target: &Path, temp: bool) {
        if temp || now_ms() - self.state.lock().anyway().last_backup < BACKUP_EVERY_MS {
            return;
        }
        // Nothing there yet, or it's locked: the next write tries again.
        let Some(current) = read_text(target).ok().filter(|t| is_config(t)) else { return };
        if write_swapped(&self.backup(), &current).is_ok() {
            self.state.lock().anyway().last_backup = now_ms();
        }
    }

    /// Every save asked for so far was tried: it's on disk, unless the disk refused it.
    /// False if it took longer than `within`.
    pub fn flushed(&self, within: Option<Duration>) -> bool {
        let until = within.map(|w| Instant::now() + w);
        let mut s = self.state.lock().anyway();
        while s.writing {
            s = match until {
                None => self.idle.wait(s).anyway(),
                Some(until) => {
                    let left = until.saturating_duration_since(Instant::now());
                    if left.is_zero() {
                        return false;
                    }
                    self.idle.wait_timeout(s, left).anyway().0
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
