//! The app this one took the place of: how it steps aside, and how it comes back.
//!
//! ```text
//! Programs\<folder>              the app: shortcuts, pins and start with Windows lead here
//! Programs\<folder>-before       today's app, whole, for `KEPT_DAYS`
//! Programs\<folder>-new, -left   for the moment one goes in and the other out
//! Programs\<folder>-moving.json  there only while files move: what is found then goes back
//! ```
//! The folder itself is never renamed: a program that today's app opened may
//! still work in it, and Windows would refuse. What is in it moves, name by name,
//! after a list of it was written; `undo` puts every name back, also after a power cut.
//!
//! In today's data folder one file is written, by going back: `woke-rollback.json`,
//! with which today's app leaves updates alone.
use crate::fetch::{Remote, Web, read};
use crate::identity::Identity;
use crate::layout::Root;
use crate::pack::{Fail, Source, is_file};
use crate::{Version, now_ms, patient, said, write_whole};
use serde::{Deserialize, Serialize};
use sha2::Digest;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// Today's app, in install.json: what it is called on a player's PC.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Over {
    /// Its key in Windows' list of apps, which this app takes over: one entry, also when its
    /// setup is run by hand later (that asks the uninstaller named there to make room).
    pub entry: String,
    /// Its data, below `%APPDATA%`.
    pub data: String,
    /// Its updater's folder, below `%LOCALAPPDATA%`, with the setup it was installed by.
    pub cache: String,
    /// `latest.yml`, which it goes by.
    pub feed: String,
    /// The folder of one of its releases, with `{version}` in it.
    pub releases: String,
    /// Its setup's name, the same.
    pub setup: String,
    /// The first that can leave updates alone. Who had an older one goes back to `newest`.
    pub oldest: Version,
    pub newest: Version,
    /// What it is told to skip: above every version this app will have, or the next one would
    /// come in by itself.
    pub skip: Version,
}
impl Over {
    pub fn all_there(&self) -> bool { self.releases.contains("{version}") && self.setup.contains("{version}") && self.setup.ends_with(".exe") && self.oldest <= self.newest && self.newest < self.skip }
    pub fn setup_of(&self, v: Version) -> String { self.setup.replace("{version}", &v.to_string()) }
    /// The one to go back to.
    pub fn goes_to(&self, had: Option<Version>) -> Version { had.filter(|v| *v >= self.oldest).unwrap_or(self.newest) }
}

/// What this app knows of the one before it: `before.json` in its folder.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    pub version: Option<Version>,
    /// When it stepped aside.
    pub at: u64,
    /// What it was, to see whether all of it is still there.
    pub files: u64,
    pub bytes: u64,
    /// The setup in its updater's folder.
    pub setup: Option<String>,
}
const RECORD: &str = "before.json";
/// Its setup, checked, when its folder is gone.
pub const SETUP: &str = "before-setup.exe";
/// So long the whole of it stays; after that its setup does.
pub const KEPT_DAYS: u64 = 14;

/// The folders beside the program's.
#[derive(Clone, Debug)]
pub struct Beside { pub root: PathBuf, pub before: PathBuf, pub new: PathBuf, pub left: PathBuf, pub moving: PathBuf, /** The starter, for a power cut. */ pub mend: PathBuf }
impl Beside {
    pub fn of(who: &Identity, local: &Path) -> Beside {
        let at = |end: &str| local.join("Programs").join(format!("{}{end}", who.folder));
        Beside { root: at(""), before: at("-before"), new: at("-new"), left: at("-left"), moving: at("-moving.json"), mend: at("-mend.exe") }
    }
    /// Today's app is in the place of this one.
    pub fn has_todays(&self, who: &Identity) -> bool { self.root.join(who.starter()).is_file() && self.root.join("resources").join("app.asar").is_file() && !self.root.join("state.json").exists() }
}

pub fn record(root: &Root) -> Option<Record> { serde_json::from_slice(&std::fs::read(root.0.join(RECORD)).ok()?).ok() }
pub fn write_record(dir: &Path, r: &Record) -> Result<(), String> { write_whole(&dir.join(RECORD), &serde_json::to_vec_pretty(r).map_err(|e| e.to_string())?) }

/// How many files a folder has, and their sizes together. A link in it counts as nothing.
pub fn size_of(dir: &Path) -> std::io::Result<(u64, u64)> {
    let (mut n, mut b) = (0, 0);
    for e in std::fs::read_dir(dir)? {
        let e = e?;
        let t = e.file_type()?;
        if t.is_dir() { let (x, y) = size_of(&e.path())?; n += x; b += y } else if t.is_file() { n += 1; b += e.metadata()?.len() }
    }
    Ok((n, b))
}
fn is_whole(r: &Record, b: &Beside) -> bool { r.files > 0 && size_of(&b.before).is_ok_and(|s| s == (r.files, r.bytes)) }

// ---------- Moving ----------

/// Being moved: what was in the folder goes to `out`, what is in `into` comes in.
#[derive(Debug, Serialize, Deserialize)]
struct Moving { out: PathBuf, into: Option<PathBuf>, old: Vec<String>, new: Vec<String> }

fn names(dir: &Path) -> Result<Vec<String>, String> {
    let mut all = vec![];
    for e in std::fs::read_dir(dir).map_err(|e| said("Couldn't read", dir, e))? {
        let name = e.map_err(|e| said("Couldn't read", dir, e))?.file_name();
        all.push(name.into_string().map_err(|n| format!("A name in {} can't be read: {}", dir.display(), n.to_string_lossy()))?);
    }
    all.sort();
    Ok(all)
}
fn there(p: &Path) -> bool { std::fs::symlink_metadata(p).is_ok() }
fn shift(from: &Path, to: &Path) -> Result<(), String> { patient(|| std::fs::rename(from, to)).map_err(|e| said("Something still uses", from, e)) }

/// The folder's files go to `out` and those of `into` take their place. All of
/// it or nothing: on an error every file is where it was.
pub fn exchange(b: &Beside, out: &Path, into: Option<&Path>) -> Result<(), String> { exchange_with(b, out, into, &mut shift) }
/// `shift`: for the tests of one that fails.
#[doc(hidden)]
pub fn exchange_with(b: &Beside, out: &Path, into: Option<&Path>, shift: &mut dyn FnMut(&Path, &Path) -> Result<(), String>) -> Result<(), String> {
    clear(out)?;
    std::fs::create_dir_all(out).and_then(|_| std::fs::create_dir_all(&b.root)).map_err(|e| said("Couldn't make", out, e))?;
    let m = Moving { out: out.into(), into: into.map(Path::to_path_buf), old: names(&b.root)?, new: into.map(names).transpose()?.unwrap_or_default() };
    write_whole(&b.moving, &serde_json::to_vec(&m).map_err(|e| e.to_string())?)?;
    let go = (|| {
        for n in &m.old { shift(&b.root.join(n), &out.join(n))? }
        if let Some(into) = into { for n in &m.new { shift(&into.join(n), &b.root.join(n))? } }
        Ok(())
    })();
    match go {
        Ok(()) if into.is_some() => { settled(b)?; let _ = std::fs::remove_dir_all(m.into.as_deref().unwrap_or(out)); Ok(()) }
        // What comes in is a program's to put there: the list stays until that has worked.
        Ok(()) => Ok(()),
        Err(e) => match undo(b) { Ok(_) => Err(e), Err(u) => Err(format!("{e}\n{u}")) },
    }
}
/// It stays as it is now. An error leaves the old state to be put back.
pub fn settled(b: &Beside) -> Result<(), String> {
    match patient(|| std::fs::remove_file(&b.moving)) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => { let e = said("Couldn't remove", &b.moving, e); undo(b)?; Err(e) } _ => Ok(()) }
}
/// Puts everything back that a move which didn't end has moved. False: there was none.
pub fn undo(b: &Beside) -> Result<bool, String> {
    let text = match patient(|| std::fs::read(&b.moving)) { Ok(t) => t, Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false), Err(e) => return Err(said("Couldn't read", &b.moving, e)) };
    let m: Moving = serde_json::from_slice(&text).map_err(|e| format!("The list of files being moved is damaged: {e}"))?;
    std::fs::create_dir_all(&b.root).map_err(|e| said("Couldn't make", &b.root, e))?;
    // In the folder now, and not one that never left it.
    for n in names(&b.root)? {
        if m.old.contains(&n) && !there(&m.out.join(&n)) { continue }
        match &m.into {
            Some(into) if m.new.contains(&n) => { std::fs::create_dir_all(into).map_err(|e| said("Couldn't make", into, e))?; shift(&b.root.join(&n), &into.join(&n))? }
            // What a setup left there that didn't end well.
            _ => { let at = b.root.join(&n); let is_dir = std::fs::symlink_metadata(&at).is_ok_and(|m| m.is_dir()); patient(|| if is_dir { std::fs::remove_dir_all(&at) } else { std::fs::remove_file(&at) }).map_err(|e| said("Couldn't remove", &at, e))? }
        }
    }
    for n in &m.old { if there(&m.out.join(n)) { shift(&m.out.join(n), &b.root.join(n))? } }
    let _ = std::fs::remove_dir(&m.out);
    patient(|| std::fs::remove_file(&b.moving)).map_err(|e| said("Couldn't remove", &b.moving, e))?;
    Ok(true)
}
pub fn clear(dir: &Path) -> Result<(), String> {
    if !there(dir) { return Ok(()) }
    patient(|| std::fs::remove_dir_all(dir)).map_err(|e| said("Couldn't remove", dir, e))
}

// ---------- May it come? ----------

/// The value of a plain `key: value` line of today's `latest.yml`.
fn line<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(':')).map(|v| v.trim().trim_matches(['\'', '"']))
}
/// Asked once more right before anything of today's app is touched: it may have had
/// this version for hours. An error leaves today's app as it is.
pub fn may_come(web: &dyn Web, over: &Over, v: Version) -> Result<(), String> {
    let text = read(web, &over.feed, 1 << 20).map_err(|e| format!("Couldn't ask whether this version is still offered. It is tried again another time.\n{e}"))?;
    let text = String::from_utf8_lossy(&text);
    let newest = line(&text, "version").and_then(Version::read).ok_or("The list of releases can't be read. It is tried again another time.")?;
    if newest < v { return Err("This version isn't offered any more.".into()) }
    // As today's updater reads it: no number is no limit.
    if line(&text, "stagingPercentage").and_then(|s| s.parse::<f64>().ok()).is_some_and(|p| p <= 0.) { return Err("This version isn't being given out for now.".into()) }
    Ok(())
}

// ---------- Back ----------

/// The version to go back to. `data`: `%APPDATA%`. Who had today's app as one file
/// (portable) has its data, and gets the usual one.
pub fn offered(root: &Root, who: &Identity, data: Option<&Path>) -> Option<Version> {
    let over = who.over.as_ref()?;
    match record(root) {
        Some(r) => Some(over.goes_to(r.version)),
        None => data.is_some_and(|d| d.join(&over.data).join("apt-data").join("config.json").is_file()).then_some(over.newest),
    }
}
#[derive(Debug, PartialEq)]
pub enum Way { /** Its own files. */ Folder, /** Its setup, checked. */ Setup(PathBuf) }
/// How it can come back right now.
pub fn way(root: &Root, who: &Identity, b: &Beside) -> Option<Way> {
    let over = who.over.as_ref()?;
    let r = record(root).unwrap_or_default();
    if r.version == Some(over.goes_to(r.version)) && is_whole(&r, b) { return Some(Way::Folder) }
    Some(root.0.join(SETUP)).filter(|s| s.is_file()).map(Way::Setup)
}
/// Sees to it that there is a way, and fetches today's setup only when there is no other.
pub fn prepare(root: &Root, who: &Identity, local: &Path, web: &dyn Web, stop: &Arc<AtomicBool>, told: &dyn Fn(u64, u64)) -> Result<(), Fail> {
    let over = who.over.as_ref().ok_or_else(|| Fail::Other("There is no app to go back to".into()))?;
    let b = Beside::of(who, local);
    if way(root, who, &b).is_some() { return Ok(()) }
    let r = record(root).unwrap_or_default();
    let v = over.goes_to(r.version);
    let (to, half) = (root.0.join(SETUP), root.0.join("before-setup.half"));
    let cached = local.join(&over.cache).join("installer.exe");
    if r.version == Some(v) && r.setup.as_ref().is_some_and(|s| is_file(&cached, s)) {
        std::fs::copy(&cached, &half).map_err(|e| Fail::Disk(said("Couldn't copy", &cached, e)))?;
        if r.setup.as_ref().is_some_and(|s| is_file(&half, s)) { return patient(|| std::fs::rename(&half, &to)).map_err(|e| Fail::Disk(said("Couldn't save", &to, e))) }
    }
    let from = over.releases.replace("{version}", &v.to_string());
    let from = from.trim_end_matches('/');
    let text = read(web, &format!("{from}/latest.yml"), 1 << 20).map_err(Fail::Other)?;
    let text = String::from_utf8_lossy(&text).into_owned();
    let name = over.setup_of(v);
    let size = text.lines().find_map(|l| l.trim().strip_prefix("size:")?.trim().parse::<u64>().ok());
    let (Some(sum), Some(size), true) = (line(&text, "sha512"), size, line(&text, "path") == Some(&name)) else { return Err(Fail::Other(format!("The release of {v} can't be read"))) };
    let done = bring(web, &format!("{from}/{name}"), size, sum, &half, stop, told);
    if let Err(e) = done { let _ = std::fs::remove_file(&half); return Err(e) }
    patient(|| std::fs::rename(&half, &to)).map_err(|e| Fail::Disk(said("Couldn't save", &to, e)))
}
fn bring(web: &dyn Web, url: &str, size: u64, sum: &str, to: &Path, stop: &Arc<AtomicBool>, told: &dyn Fn(u64, u64)) -> Result<(), Fail> {
    let disk = |e| Fail::Disk(said("Couldn't write", to, e));
    let mut from = Remote::new(web, url.into(), size, Some(stop.clone()));
    let mut f = std::fs::File::create(to).map_err(disk)?;
    let (mut h, mut got, mut tries, mut buf) = (sha2::Sha512::new(), 0u64, 0, vec![0; 256 << 10]);
    while got < size {
        if stop.load(Relaxed) { return Err(Fail::Stopped) }
        let before = got;
        let broke = match from.open(got, size) {
            Err(e) => Some(e),
            Ok(mut body) => loop {
                if stop.load(Relaxed) { return Err(Fail::Stopped) }
                match body.read(&mut buf) {
                    Ok(0) => break None,
                    Ok(n) => { f.write_all(&buf[..n]).map_err(disk)?; h.update(&buf[..n]); got += n as u64; told(got, size) }
                    Err(e) => break Some(e.to_string()),
                }
            },
        };
        if got > before { tries = 0 }
        if got < size { tries += 1; if !from.again(tries) { return Err(Fail::Other(format!("The download broke off: {}", broke.unwrap_or_default()))) } }
    }
    f.sync_all().map_err(disk)?;
    if woke_base::text::base64(&h.finalize()) != sum { return Err(Fail::Damaged(url.rsplit('/').next().unwrap_or(url).into())) }
    Ok(())
}

/// Today's `woke-rollback.json` with updates left alone. What else is in it stays,
/// and so does a skip that reaches further.
pub fn skipping(had: Option<&str>, skip: Version) -> String {
    let mut v = had.and_then(|t| serde_json::from_str::<serde_json::Value>(t).ok()).filter(|v| v.is_object()).unwrap_or_else(|| serde_json::json!({}));
    let old = v["skip"].as_str().and_then(Version::read);
    v["skip"] = serde_json::json!(old.max(Some(skip)));
    serde_json::to_string_pretty(&v).unwrap_or_default()
}
/// The one file of today's data that is written. What it held before, to put back.
pub struct Skip { file: PathBuf, had: Option<Vec<u8>> }
impl Skip {
    pub fn write(app_data: &Path, over: &Over) -> Result<Skip, String> {
        let file = app_data.join(&over.data).join("apt-data").join("woke-rollback.json");
        let had = match patient(|| std::fs::read(&file)) { Ok(b) => Some(b), Err(e) if e.kind() == std::io::ErrorKind::NotFound => None, Err(e) => return Err(said("Couldn't read", &file, e)) };
        let dir = file.parent().expect("a folder");
        std::fs::create_dir_all(dir).map_err(|e| said("Couldn't make", dir, e))?;
        write_whole(&file, skipping(had.as_deref().and_then(|b| std::str::from_utf8(b).ok()), over.skip).as_bytes())?;
        Ok(Skip { file, had })
    }
    pub fn take_back(self) { let _ = match &self.had { Some(b) => write_whole(&self.file, b), None => std::fs::remove_file(&self.file).map_err(|e| e.to_string()) }; }
}
/// Whoever comes to this app again brings over today's app as it is then: what was
/// done there meanwhile is newer (crates/setup, takeover.rs).
pub fn comes_again(kept: &Path) -> Result<(), String> {
    if !kept.join("apt-data").is_dir() { return Ok(()) }
    let file = kept.join("takeover.json");
    // One that hasn't ended yet goes on with this one.
    let since = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).and_then(|v| v["since"].as_u64()).unwrap_or_else(now_ms);
    write_whole(&file, serde_json::json!({ "again": true, "back": true, "since": since }).to_string().as_bytes())
}

/// After this app has worked for a while.
pub fn tidy(root: &Root, who: &Identity, local: &Path) {
    let (Some(over), Some(r)) = (&who.over, record(root)) else { return };
    let b = Beside::of(who, local);
    let _ = std::fs::remove_file(&b.mend);
    if there(&b.moving) { return }
    for d in [&b.new, &b.left] { let _ = clear(d); }
    if now_ms().saturating_sub(r.at) < KEPT_DAYS * 24 * 3600 * 1000 { return }
    let _ = clear(&b.before);
    // This app's own setup, which today's updater fetched.
    let _ = clear(&local.join(&over.cache).join("pending"));
}
