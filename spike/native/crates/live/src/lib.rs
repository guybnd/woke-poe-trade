//! New league items without a new version of the app: the data the native
//! windows read, when master has newer than what the app came with.
//!
//! The pages' downloader (woke_pages::live_data, today's rules) puts the
//! changed files in one folder. Here they are laid over a copy of the app's own
//! data as a whole set in a folder of its own, tried out, and only then used. A
//! set never changes once made: what reads a file late still reads its own
//! version. See README.md.
mod try_out;
pub use try_out::{SAMPLES, try_out};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use woke_core::Game;
use woke_pages::live_data::{LiveData, POE2, SHARED, SHEET, hash};
use woke_pages::web::Fetch;

const HOUR: f64 = 3_600_000.;
/// A look at what is on disk, once the first check of an item can't be in its way.
pub const FIRST_LOOK_MS: f64 = 5_000.;
pub const FIRST_CHECK_MS: f64 = 60_000.;
/// When to ask next, after asking at `last`: every 6 hours, every 30 minutes in
/// a league's first two weeks, and as a league opens. All in ms since 1970.
pub fn next_check(league_start: Option<f64>, last: f64) -> f64 {
    let wait = match league_start {
        Some(start) if start > last => (start - last).clamp(FIRST_CHECK_MS, 6. * HOUR),
        Some(start) if last - start < 14. * 24. * HOUR => HOUR / 2.,
        _ => 6. * HOUR,
    };
    last + wait
}

/// A whole set of data. `root` stands for the app's own "public" folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Set { pub root: PathBuf, pub version: i64, dir: PathBuf }

/// What is in a set, written last. `own`: the app's files it was made from.
#[derive(Serialize, Deserialize)]
struct Made { version: i64, own: Vec<(String, u64, u64)>, files: Vec<(String, u64, String)> }

pub struct Sets {
    /// The app's own "public" folder.
    own: PathBuf,
    dir: PathBuf,
    live: LiveData,
    /// Versions this app can't use; not tried again until it starts anew.
    refused: Mutex<HashMap<&'static str, i64>>,
    making: Mutex<()>,
    /// Each game once a run.
    tidied: [AtomicBool; 2],
}

fn name(game: Game) -> &'static str { if game == Game::Poe2 { "poe2" } else { "poe1" } }
/// The game's download: its folder, its items in the version file, its other files.
fn parts(game: Game) -> (&'static str, &'static str, &'static [&'static str]) { if game == Game::Poe2 { ("poe2", "poe2/en", POE2) } else { ("en", "en", SHARED) } }
fn sha(bytes: &[u8]) -> String { Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect() }
fn say(e: impl std::fmt::Display) -> String { e.to_string() }
fn read(file: &Path) -> Option<Value> { serde_json::from_slice(&fs::read(file).ok()?).ok() }

/// Languages the app no longer has, the text reader's models and indexes of the items: never read natively.
const LEFT_OUT: [&str; 4] = ["public/data/ru", "public/data/ko", "public/data/cmn-Hant", "public/data/ocr"];
/// What the native windows read beside items and stats, from the folder with "public" in it.
const FROM: [&str; 4] = ["public/data", "public/images/poe2-art/files.json", "public/sounds", "src/web/woke/loot-filter"];

/// Every file below, as its path, size and time. One look at each folder, none at each file.
fn list(base: &Path) -> io::Result<Vec<(String, u64, u64)>> {
    fn into(path: &Path, at: &str, src: bool, out: &mut Vec<(String, u64, u64)>) -> io::Result<()> {
        for f in fs::read_dir(path)? {
            let f = f?;
            let name = format!("{at}/{}", f.file_name().to_string_lossy());
            if LEFT_OUT.contains(&name.as_str()) { continue }
            if f.file_type()?.is_dir() { into(&f.path(), &name, src, out)?; continue }
            // The app's source beside it, in a checkout: only its tables.
            if name.ends_with(".bin") || src && !name.ends_with(".json") { continue }
            out.push(sized(name, &f.metadata()?));
        }
        Ok(())
    }
    fn sized(name: String, m: &fs::Metadata) -> (String, u64, u64) {
        (name, m.len(), m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64))
    }
    let mut out = vec![];
    for from in FROM {
        let path = base.join(from);
        match fs::metadata(&path) {
            Ok(m) if m.is_dir() => into(&path, from, from.starts_with("src"), &mut out)?,
            Ok(m) => out.push(sized(from.into(), &m)),
            // Only the data itself has to be there.
            Err(e) if from == FROM[0] => return Err(e),
            Err(_) => {}
        }
    }
    out.sort();
    Ok(out)
}

impl Sets {
    /// `own`: the app's folder of that name, "public", with `src` beside it. `kept`: where the app keeps its things.
    pub fn new(own: &Path, kept: &Path, fetch: Fetch) -> Sets {
        Sets { own: own.into(), dir: kept.join("data-sets"), live: LiveData::new(kept, fetch), refused: Mutex::default(), making: Mutex::default(), tidied: Default::default() }
    }
    fn base(&self) -> &Path { self.own.parent().unwrap_or(&self.own) }
    fn sheet(&self) -> Value { read(&self.own.join("data/data-version.json")).unwrap_or_default() }
    /// The version of the data the app came with.
    pub fn own_version(&self) -> i64 { self.sheet()["version"].as_i64().unwrap_or(0) }

    /// The newest whole set on disk, if it's newer than the app's own data.
    /// Quick, for the start: names, sizes and times, not what is in the files.
    /// The first call of a run also takes away what no longer serves.
    pub fn now(&self, game: Game) -> Option<Set> {
        let mut found = self.found(game);
        // A set made from other files of the app is out of date: its app was updated.
        let own = if found.is_empty() { vec![] } else { list(self.base()).ok()? };
        let least = if found.is_empty() { 0 } else { self.own_version() };
        found.retain(|(set, made)| set.version > least && made.own == own && whole(set, made));
        let best = found.into_iter().map(|f| f.0).max_by(|a, b| (a.version, &a.dir).cmp(&(b.version, &b.dir)));
        // Only now: later in a run an open window can still read from an older set.
        if !self.tidied[usize::from(game == Game::Poe2)].swap(true, Ordering::Relaxed) { self.tidy(game, best.as_ref()) }
        best
    }
    fn found(&self, game: Game) -> Vec<(Set, Made)> {
        let start = format!("{}-", name(game));
        fs::read_dir(&self.dir).into_iter().flatten().flatten().filter(|f| f.file_name().to_string_lossy().starts_with(&start)).filter_map(|f| {
            let dir = f.path();
            let made: Made = serde_json::from_slice(&fs::read(dir.join("set.json")).ok()?).ok()?;
            Some((Set { root: dir.join("public"), version: made.version, dir }, made))
        }).collect()
    }
    fn tidy(&self, game: Game, best: Option<&Set>) {
        let start = format!("{}-", name(game));
        for f in fs::read_dir(&self.dir).into_iter().flatten().flatten() {
            let name = f.file_name().to_string_lossy().into_owned();
            // The other game's are looked at when it is played; a set half made serves nobody.
            if name.ends_with(".new") || name.starts_with(&start) && best.is_none_or(|b| b.dir != f.path()) { let _ = fs::remove_dir_all(f.path()); }
        }
    }

    /// Every file of a set read again: false when the disk gives back something else.
    pub fn is_sound(&self, set: &Set) -> bool {
        let Some(made) = fs::read(set.dir.join("set.json")).ok().and_then(|b| serde_json::from_slice::<Made>(&b).ok()) else { return false };
        made.files.iter().all(|(name, _, want)| fs::read(set.dir.join(name)).is_ok_and(|b| sha(&b) == *want))
    }
    /// Never used again: it's damaged, or didn't work.
    pub fn drop_set(&self, set: &Set) { let _ = fs::remove_file(set.dir.join("set.json")); }
    /// Its version isn't tried again in this run.
    pub fn refuse(&self, game: Game, set: &Set) {
        self.refused.lock().unwrap_or_else(|e| e.into_inner()).insert(name(game), set.version);
        self.drop_set(set);
    }

    /// Asks GitHub, and downloads what is newer. `Ok` when there's nothing new too.
    pub fn download(&self, game: Game) -> Result<(), String> {
        let sheet = self.sheet();
        let args = json!({ "game": name(game), "bundled": sheet["version"].as_i64().unwrap_or(0), "bundledShared": sheet["shared"], "bundledFiles": sheet["files"][parts(game).1] });
        self.live.answer("live-data-check", &args).unwrap_or(Ok(Value::Null)).map(|_| ())
    }

    /// The download as a whole set, tried out, when it's newer than `in_use`
    /// (the set's version; none for the app's own data).
    pub fn fresh(&self, game: Game, in_use: Option<i64>) -> Result<Option<Set>, String> {
        let _one = self.making.lock().unwrap_or_else(|e| e.into_inner());
        let (folder, items, names) = parts(game);
        let from = self.live.root().join(folder);
        let Some(sheet) = read(&from.join(SHEET)) else {
            return if from.join(SHEET).exists() { Err(self.bad(&from, "its version file is damaged")) } else { Ok(None) };
        };
        let Some(version) = sheet["version"].as_i64() else { return Err(self.bad(&from, "its version file is damaged")) };
        if version <= in_use.unwrap_or(0).max(self.own_version()) || self.refused.lock().unwrap_or_else(|e| e.into_inner()).get(name(game)) == Some(&version) { return Ok(None) }

        let mut wanted: Vec<(String, String, &str)> = vec![];
        for n in ["items", "stats"] {
            let Some(want) = sheet["files"][items][n].as_str() else { return Err(self.bad(&from, "its version file is damaged")) };
            wanted.push((format!("public/data/{items}/{n}.ndjson"), format!("{n}.ndjson"), want));
        }
        for n in names { if let Some(want) = sheet["shared"][n].as_str() { wanted.push((format!("public/data/{n}"), n.to_string(), want)) } }
        // The app's own file where it's the same, else the downloaded one.
        let mut newer: HashMap<String, Vec<u8>> = HashMap::new();
        for (name, file, want) in &wanted {
            let is = |b: &[u8]| std::str::from_utf8(b).is_ok_and(|t| hash(t) == **want);
            if fs::read(self.base().join(name)).is_ok_and(|b| is(&b)) { continue }
            match fs::read(from.join(file)) {
                Ok(b) if is(&b) => { newer.insert(name.clone(), b); }
                _ => return Err(self.bad(&from, &format!("{file} is damaged or missing"))),
            }
        }
        // A newer version where only the other game's files changed.
        if newer.is_empty() && in_use.is_none() { return Ok(None) }
        newer.insert("public/data/data-version.json".into(), sheet.to_string().into_bytes());

        let id = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis());
        let made = self.dir.join(format!("{}-{version}-{id}", name(game)));
        let new = made.with_extension("new");
        let set = Set { root: new.join("public"), version, dir: new.clone() };
        let done = self.make(&set, &newer).and_then(|_| {
            if let Err(why) = try_out(&set.root, &self.own, game) {
                // The same files would fail again; a newer version may not.
                self.refused.lock().unwrap_or_else(|e| e.into_inner()).insert(name(game), version);
                return Err(format!("data {version} isn't used: {why}"));
            }
            fs::rename(&new, &made).or_else(|_| {
                // Antivirus reads files just written, for a moment.
                std::thread::sleep(std::time::Duration::from_millis(1500));
                fs::rename(&new, &made)
            }).map_err(say)
        });
        if let Err(e) = done { let _ = fs::remove_dir_all(&new); return Err(e) }
        Ok(Some(Set { root: made.join("public"), version, dir: made }))
    }
    /// A damaged download goes, so the next check brings it whole.
    fn bad(&self, from: &Path, why: &str) -> String {
        let _ = fs::remove_dir_all(from);
        format!("the download is given up: {why}")
    }

    fn make(&self, set: &Set, newer: &HashMap<String, Vec<u8>>) -> Result<(), String> {
        let base = self.base();
        let own = list(base).map_err(say)?;
        let put = |name: &str, bytes: &[u8]| -> io::Result<()> {
            use std::io::Write;
            let file = set.dir.join(name);
            if let Some(dir) = file.parent() { fs::create_dir_all(dir)? }
            let mut f = fs::File::create(file)?;
            f.write_all(bytes)?;
            // On the disk before the set counts, or a power cut leaves empty files of the right size.
            f.sync_data()
        };
        let mut files = vec![];
        let mut names: Vec<&str> = own.iter().map(|f| f.0.as_str()).collect();
        names.extend(newer.keys().map(String::as_str).filter(|n| !own.iter().any(|f| f.0 == **n)));
        for name in names {
            let read;
            let bytes = match newer.get(name) { Some(b) => b, None => { read = fs::read(base.join(name)).map_err(say)?; &read } };
            put(name, bytes).map_err(say)?;
            files.push((name.to_string(), bytes.len() as u64, sha(bytes)));
        }
        // An update that ran meanwhile would have left some old and some new.
        if list(base).map_err(say)? != own { return Err("the app's own data changed meanwhile".into()) }
        files.sort();
        put("set.json", &serde_json::to_vec(&Made { version: set.version, own, files }).map_err(say)?).map_err(say)
    }
}

/// All its files are there, each of its size.
fn whole(set: &Set, made: &Made) -> bool {
    list(&set.dir).is_ok_and(|have| have.len() == made.files.len() && have.iter().zip(&made.files).all(|(h, m)| h.0 == m.0 && h.1 == m.1))
}
