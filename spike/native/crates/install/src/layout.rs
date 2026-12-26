//! The program's folder and which version is in use.
//!
//! ```text
//! <name>.exe      the starter: shortcuts and pins lead here, and it stays
//! install.json    which app this is (identity)
//! state.json      which version is in use, and what comes next
//! versions/1.2.3  a whole version; its list (native.json) went in last
//! incoming/1.2.4  one being filled
//! ```
//! A version in use is never written to. Switching is one small file swapped
//! in one step, so a crash or a power cut leaves the old version or the new
//! one, never a mix.
use crate::pack::{LIST, Manifest};
use crate::{Version, patient, said, write_whole};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// A new version that ends badly this many times in its first minute is left again.
pub const TRIES: u32 = 3;

/// What the app tells the player once after a switch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Note {
    /// Installed by itself.
    Updated { version: Version },
    /// The new one didn't start, so this one is back.
    WentBack { from: Version, to: Version },
}
/// Downloaded whole; the next start uses it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ready { pub version: Version, /** The player goes back to it. */ pub back: bool }
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trying { pub version: Version, pub starts: u32 }

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub current: Option<Version>,
    /// Kept on the disk, to go back to.
    pub previous: Option<Version>,
    pub ready: Option<Ready>,
    /// Went back from this one: updates leave it, and older ones, alone.
    pub skip: Option<Version>,
    /// New here, and hasn't run for a minute yet.
    pub trying: Option<Trying>,
    pub note: Option<Note>,
    /// It was ready and then not whole any more at the start, as when antivirus takes a file:
    /// the app never restarts by itself for this one, or it would do so for ever.
    pub lost: Option<Version>,
    /// The next start goes back to the app this one took the place of (before.rs).
    pub leave: bool,
    /// This player's place in the line, from 0 up to 100: a release given to 20 of 100 goes to
    /// places below 20. Drawn once, so who has a release keeps it as the share grows.
    pub place: Option<f64>,
    /// The last time the feed said that this version is given to this player.
    pub asked: Option<(Version, u64)>,
    /// Since when the feed can't be asked. Gone with the next answer, whatever it is.
    pub unasked: Option<u64>,
}
/// An answer of the feed holds this long; after that it is asked again before a version goes in.
pub const FRESH: std::time::Duration = std::time::Duration::from_secs(600);
/// A version that is ready waits this long for a feed that can't be asked. A rollout is over by
/// then, so a stop would have come; and who can never reach the feed isn't left behind for ever.
pub const WAITS: std::time::Duration = std::time::Duration::from_secs(3 * 24 * 3600);
impl State {
    /// May it go in without asking (again)?
    pub fn may_go(&self, v: Version, now: u64, fresh: std::time::Duration) -> bool {
        let within = |at: u64, d: std::time::Duration| at <= now && now - at < d.as_millis() as u64;
        self.asked.is_some_and(|(a, at)| a == v && within(at, fresh)) || self.unasked.is_some_and(|at| at <= now && !within(at, WAITS))
    }
    pub fn was_told(&mut self, v: Version, now: u64) { (self.asked, self.unasked) = (Some((v, now)), None) }
    /// A clock that was set back starts the wait anew.
    pub fn was_not_told(&mut self, now: u64) { self.unasked = Some(self.unasked.filter(|at| *at <= now).unwrap_or(now)) }
}

#[derive(Clone, Debug)]
pub struct Root(pub PathBuf);

/// Only one program changes the folder at a time. Let go when dropped, also by a crash.
pub struct Held(#[allow(dead_code)] std::fs::File);

impl Root {
    pub fn version(&self, v: Version) -> PathBuf { self.0.join("versions").join(v.to_string()) }
    pub fn incoming(&self, v: Version) -> PathBuf { self.0.join("incoming").join(v.to_string()) }
    fn file(&self) -> PathBuf { self.0.join("state.json") }

    fn hold(&self, name: &str, wait: bool) -> Result<Option<Held>, String> {
        let at = self.0.join(name);
        std::fs::create_dir_all(&self.0).map_err(|e| said("Couldn't make", &self.0, e))?;
        let f = patient(|| std::fs::File::options().create(true).truncate(false).write(true).open(&at)).map_err(|e| said("Couldn't open", &at, e))?;
        if wait { return f.lock().map(|_| Some(Held(f))).map_err(|e| said("Couldn't lock", &at, e)) }
        match f.try_lock() {
            Ok(()) => Ok(Some(Held(f))),
            Err(std::fs::TryLockError::WouldBlock) => Ok(None),
            Err(std::fs::TryLockError::Error(e)) => Err(said("Couldn't lock", &at, e)),
        }
    }
    /// Held while a version is being filled or removed. None: another program is at it.
    pub fn hold_files(&self) -> Result<Option<Held>, String> {
        // Tidying takes a moment, a download takes long.
        for _ in 0..20 {
            if let Some(h) = self.hold("files.lock", false)? { return Ok(Some(h)) }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        Ok(None)
    }

    /// A state that is missing or damaged is worked out from the versions there.
    pub fn state(&self) -> State {
        if let Ok(s) = patient(|| std::fs::read(self.file())).map_err(|_| ()).and_then(|t| serde_json::from_slice::<State>(&t).map_err(|_| ())) { return s }
        let mut all = self.usable();
        State { current: all.pop(), previous: all.pop(), ..Default::default() }
    }
    /// Reads, changes and writes the state; nobody else can in between.
    pub fn change<T>(&self, f: impl FnOnce(&mut State) -> T) -> Result<T, String> {
        let _held = self.hold("state.lock", true)?;
        let mut s = self.state();
        let before = s.clone();
        let out = f(&mut s);
        if s != before || !self.file().exists() { write_whole(&self.file(), &serde_json::to_vec_pretty(&s).map_err(|e| e.to_string())?)? }
        Ok(out)
    }

    /// Is this player among the first `share` of 100? One whose place can't be kept waits for everybody's turn.
    pub fn is_given(&self, share: f64) -> bool {
        if share >= 100. { return true }
        if share <= 0. { return false }
        self.change(|s| *s.place.get_or_insert_with(|| {
            use std::hash::{BuildHasher, Hasher};
            (std::hash::RandomState::new().build_hasher().finish() % 10_000) as f64 / 100.
        })).is_ok_and(|p| p < share)
    }

    /// A test build only ever runs versions that keep to the made-up PC too: an
    /// older one may still be here from an earlier try.
    pub fn may_run(exe: &Path) -> bool {
        let mark = if woke_made_up::WINE { woke_made_up::WINE_MARK } else { woke_made_up::MARK };
        mark.is_empty() || std::fs::read(exe).is_ok_and(|b| b.windows(mark.len()).any(|w| w == mark.as_bytes()))
    }
    /// Whole, by its list and its program.
    pub fn is_usable(&self, v: Version) -> bool {
        let dir = self.version(v);
        Manifest::at(&dir).is_ok_and(|m| m.version == v && m.files.iter().find(|f| f.path == m.exe).is_some_and(|f| std::fs::metadata(dir.join(&f.path)).is_ok_and(|d| d.len() == f.size) && Self::may_run(&dir.join(&f.path))))
    }
    /// Every file with its size: before a switch to it.
    pub fn is_whole(&self, v: Version) -> bool { let dir = self.version(v); Manifest::at(&dir).is_ok_and(|m| m.version == v && m.is_whole(&dir) && Self::may_run(&dir.join(&m.exe))) }
    /// Oldest first.
    pub fn usable(&self) -> Vec<Version> {
        let mut all: Vec<Version> = std::fs::read_dir(self.0.join("versions")).into_iter().flatten().flatten().filter_map(|e| Version::read(e.file_name().to_str()?)).filter(|v| self.is_usable(*v)).collect();
        all.sort();
        all
    }

    /// A filled folder becomes a version. Call with `hold_files`.
    pub fn settle(&self, m: &Manifest) -> Result<(), String> {
        let (from, to) = (self.incoming(m.version), self.version(m.version));
        if !m.is_whole(&from) { return Err("The new version isn't whole".into()) }
        let up = to.parent().expect("has a folder");
        std::fs::create_dir_all(up).map_err(|e| said("Couldn't make", up, e))?;
        // The same version again: the old one steps aside whole, and back when the new one can't go in.
        let aside = self.0.join("incoming").join(format!("old-{}", m.version));
        if to.exists() {
            if aside.exists() { std::fs::remove_dir_all(&aside).map_err(|e| said("Couldn't remove", &aside, e))? }
            patient(|| std::fs::rename(&to, &aside)).map_err(|e| said("Something still uses", &to, e))?;
        }
        patient(|| std::fs::rename(&from, &to)).map_err(|e| { let _ = patient(|| std::fs::rename(&aside, &to)); said("Couldn't put in place", &to, e) })?;
        let _ = std::fs::remove_dir_all(&aside);
        Ok(())
    }
    /// Cut off between the two steps of `settle`: the new one is whole, and goes in now.
    fn mend(&self, v: Version) -> bool {
        let (from, to) = (self.incoming(v), self.version(v));
        !self.is_usable(v) && Manifest::at(&from).is_ok_and(|m| m.version == v && m.is_whole(&from)) && !to.exists() && std::fs::rename(&from, &to).is_ok()
    }
    /// Its list goes first, so a half removed one is never taken for a whole one.
    fn remove(&self, v: Version) -> Result<(), String> {
        let dir = self.version(v);
        match patient(|| std::fs::remove_file(dir.join(LIST))) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(said("Couldn't remove", &dir, e)),
            _ => {}
        }
        std::fs::remove_dir_all(&dir).map_err(|e| said("Couldn't remove", &dir, e))
    }

    /// Before a start: takes the version that is ready, and says which one to run.
    pub fn choose(&self) -> Result<Option<Version>, String> { self.choose_now(false) }
    /// `waits`: what is ready stays ready, and the version in use is run (`update::waits`).
    pub fn choose_now(&self, waits: bool) -> Result<Option<Version>, String> {
        let kept = self.change(|s| {
            let ready = if waits { s.ready.take() } else { None };
            let v = self.next(s);
            // Not one it had to fall back on.
            if waits { s.ready = ready.filter(|r| s.current != Some(r.version)) }
            v
        });
        if let Err(e) = kept {
            // The state can't be written (a full disk): no switch then, but what works still opens.
            let mut s = self.state();
            (s.ready, s.trying) = (None, None);
            return self.next(&mut s).map(Some).ok_or(e);
        }
        kept
    }
    fn next(&self, s: &mut State) -> Option<Version> {
        if let Some(c) = s.current { self.mend(c); }
        let ready = s.ready.take();
        let whole = ready.filter(|r| self.is_whole(r.version));
        if let Some(r) = ready { s.lost = whole.is_none().then_some(r.version) }
        if let Some(r) = whole && s.current != Some(r.version) {
            let old = s.current.replace(r.version);
            if r.back {
                // Going back twice must not bring the first bad one back.
                s.skip = s.skip.max(old);
                (s.previous, s.trying, s.note) = (None, None, None);
            } else {
                s.previous = old.filter(|o| self.is_usable(*o));
                s.trying = Some(Trying { version: r.version, starts: 0 });
                s.note = Some(Note::Updated { version: r.version });
            }
        }
        // A new one that keeps ending at once.
        if let Some(t) = s.trying && t.starts >= TRIES && s.current == Some(t.version) {
            s.trying = None;
            // With nothing to go back to, it is a version like any other from here on.
            if let Some(p) = s.previous.filter(|p| self.is_whole(*p)) {
                s.skip = s.skip.max(Some(t.version));
                (s.current, s.previous) = (Some(p), None);
                s.note = Some(Note::WentBack { from: t.version, to: p });
            }
        }
        // Files gone (antivirus, a cleaner): any whole one beats none.
        if !s.current.is_some_and(|c| self.is_usable(c)) {
            let left = s.previous.filter(|p| self.is_usable(*p)).or_else(|| self.usable().pop()).or_else(|| {
                let mut all: Vec<Version> = std::fs::read_dir(self.0.join("incoming")).into_iter().flatten().flatten().filter_map(|e| Version::read(e.file_name().to_str()?)).filter(|v| self.mend(*v)).collect();
                all.sort();
                all.pop()
            });
            if left == s.previous { s.previous = None }
            (s.current, s.trying) = (left, None);
        }
        if s.trying.is_some_and(|t| s.current != Some(t.version)) { s.trying = None }
        if s.current.is_some() && s.current >= s.skip { s.skip = None }
        s.current
    }
    /// Counted before a new version starts, so a start that takes the whole PC down counts too.
    pub fn starting(&self, v: Version) -> Result<(), String> { self.change(|s| if let Some(t) = &mut s.trying && t.version == v { t.starts += 1 }) }
    /// It ended by itself, in order.
    pub fn ended_well(&self, v: Version) -> Result<(), String> { self.change(|s| if let Some(t) = &mut s.trying && t.version == v { t.starts = t.starts.saturating_sub(1) }) }
    /// It never got ready: once is enough to leave it.
    pub fn never_ready(&self, v: Version) -> Result<(), String> { self.change(|s| if let Some(t) = &mut s.trying && t.version == v { t.starts = TRIES }) }
    /// A new one that keeps ending at once, and no version of this app to go back to.
    pub fn is_stuck(&self) -> bool { let s = self.state(); s.trying.is_some_and(|t| t.starts >= TRIES && s.current == Some(t.version)) && !s.previous.is_some_and(|p| self.is_whole(p)) }
    /// It has run for a while.
    pub fn runs_well(&self, v: Version) -> Result<(), String> { self.change(|s| if s.trying.is_some_and(|t| t.version == v) { s.trying = None }) }

    /// Removes versions nobody goes back to. One still in use stays for the next time.
    pub fn tidy(&self) {
        let Ok(Some(_held)) = self.hold_files() else { return };
        let s = self.state();
        let keep = [s.current, s.previous, s.ready.map(|r| r.version)];
        for e in std::fs::read_dir(self.0.join("versions")).into_iter().flatten().flatten() {
            if let Some(v) = e.file_name().to_str().and_then(Version::read) && !keep.contains(&Some(v)) { let _ = self.remove(v); }
        }
        // Another download goes on from what is there; anything older is of no use.
        for e in std::fs::read_dir(self.0.join("incoming")).into_iter().flatten().flatten() {
            let v = e.file_name().to_str().and_then(Version::read);
            if v.is_none_or(|v| Some(v) <= s.current || Some(v) <= s.skip) { let _ = std::fs::remove_dir_all(e.path()); }
        }
    }
    /// Takes the program away, and nothing else that may lie in the folder.
    /// The starter and the folder itself are the uninstaller's to remove.
    pub fn clear(&self) -> Result<(), String> {
        let _held = self.hold_files()?.ok_or("An update is being installed. Try again in a moment.")?;
        for v in self.usable() { let _ = std::fs::remove_file(self.version(v).join(LIST)); }
        for dir in ["versions", "incoming"] {
            let at = self.0.join(dir);
            if at.exists() { patient(|| std::fs::remove_dir_all(&at)).map_err(|e| said("Couldn't remove", &at, e))? }
        }
        drop(_held);
        for f in ["state.json", "state.half", "install.json", "state.lock", "files.lock", "before.json", "before-setup.exe", "before-setup.half"] { let _ = std::fs::remove_file(self.0.join(f)); }
        Ok(())
    }
}
