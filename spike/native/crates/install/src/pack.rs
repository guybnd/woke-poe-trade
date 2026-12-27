//! A release is two files. `native.json` lists every file of the app with its
//! size and SHA-256; the pack holds them one after the other, each squeezed by
//! itself, so an update fetches only the ones that changed. Setup carries the
//! same two files and goes the same way.
//!
//! Nothing gets its final name before its bytes match the list.
use crate::{Version, patient, said};
use flate2::{Compression, read::DeflateDecoder, write::DeflateEncoder};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// The list, in a version's folder too. It goes in last: a folder with it is whole.
pub const LIST: &str = "native.json";
/// No list of ours comes near this.
pub const LIST_MOST: u64 = 8 << 20;
const FORMAT: u32 = 1;
const FILE_MOST: u64 = 512 << 20;
const ALL_MOST: u64 = 2 << 30;
/// Blobs closer than this are fetched in one go.
const GAP: u64 = 64 << 10;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// With forward slashes, below the version's folder.
    pub path: String,
    pub size: u64,
    pub sha256: String,
    /// Where it is in the pack, and how long there. As long as `size`: not squeezed.
    pub at: u64,
    pub packed: u64,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PackFile { pub name: String, pub size: u64 }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub format: u32,
    pub version: Version,
    /// The release before this one, for going back when it isn't on the disk.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<Version>,
    pub exe: String,
    pub pack: PackFile,
    pub files: Vec<Entry>,
}

/// How many of 100 players get the newest release: `share` beside its list in the feed, and only
/// there. None in it: everybody. 0: nobody, which is how a bad one is stopped.
pub fn given_to(feed: &[u8]) -> Result<f64, String> {
    let all: serde_json::Value = serde_json::from_slice(feed).map_err(|e| format!("The release's list can't be read: {e}"))?;
    match all.get("share") {
        None => Ok(100.),
        Some(s) => s.as_f64().filter(|s| (0. ..=100.).contains(s)).ok_or_else(|| "The release's list is damaged: its share".into()),
    }
}

fn safe(path: &str) -> bool {
    const DEVICES: [&str; 6] = ["con", "prn", "aux", "nul", "conin$", "conout$"];
    !path.is_empty() && path.len() < 180 && path.split('/').all(|p| {
        let stem = p.split('.').next().unwrap_or("").to_ascii_lowercase();
        let port = stem.len() >= 4 && (stem.starts_with("com") || stem.starts_with("lpt")) && stem.chars().count() == 4;
        !p.is_empty() && !p.ends_with(['.', ' ']) && !p.starts_with(' ') && !p.contains(['\\', ':', '*', '?', '"', '<', '>', '|']) && !p.chars().any(char::is_control) && !DEVICES.contains(&stem.as_str()) && !port
    })
}

impl Manifest {
    /// Everything the rest relies on is checked here.
    pub fn read(text: &[u8]) -> Result<Manifest, String> {
        let bad = |why: &str| Err(format!("The release's list is damaged: {why}"));
        let head: serde_json::Value = serde_json::from_slice(text).map_err(|e| format!("The release's list can't be read: {e}"))?;
        if head["format"].as_u64().is_some_and(|f| f > FORMAT as u64) { return Err("This release needs a newer setup. Download it from the website.".into()) }
        let m: Manifest = serde_json::from_value(head).map_err(|e| format!("The release's list can't be read: {e}"))?;
        if m.format != FORMAT || m.files.is_empty() || m.files.len() > 50_000 { return bad("its form") }
        if !safe(&m.pack.name) || m.pack.name.contains('/') || !m.pack.name.ends_with(".pack") { return bad("the pack's name") }
        let (mut names, mut folders, mut blobs, mut all) = (HashSet::new(), HashSet::new(), HashMap::new(), 0u64);
        for f in &m.files {
            if !safe(&f.path) || f.path.eq_ignore_ascii_case(LIST) { return bad(&format!("a file called {}", f.path)) }
            let low = f.path.to_lowercase();
            for (i, _) in low.match_indices('/') { folders.insert(low[..i].to_string()); }
            if !names.insert(low) { return bad(&format!("{} is there twice", f.path)) }
            if f.sha256.len() != 64 || !f.sha256.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) { return bad(&format!("the checksum of {}", f.path)) }
            all = all.saturating_add(f.size);
            if (f.size == 0) != (f.packed == 0) || f.size > FILE_MOST || all > ALL_MOST || f.packed > f.size || f.at.checked_add(f.packed).is_none_or(|end| end > m.pack.size) { return bad(&format!("the size of {}", f.path)) }
            if *blobs.entry(&f.sha256).or_insert((f.at, f.packed, f.size)) != (f.at, f.packed, f.size) { return bad(&format!("the place of {}", f.path)) }
        }
        if names.iter().any(|n| folders.contains(n)) { return bad("a file and a folder share a name") }
        if !m.exe.ends_with(".exe") || m.exe.contains('/') || !m.files.iter().any(|f| f.path == m.exe) { return bad("the program") }
        Ok(m)
    }
    pub fn at(folder: &Path) -> Result<Manifest, String> {
        let file = folder.join(LIST);
        Manifest::read(&std::fs::read(&file).map_err(|e| said("Couldn't read", &file, e))?)
    }
    pub fn bytes(&self) -> u64 { self.files.iter().map(|f| f.size).sum() }
    /// What it takes on the disk: a shared file once.
    pub fn on_disk(&self) -> u64 {
        let mut seen = HashSet::new();
        self.files.iter().filter(|f| is_program(Path::new(&f.path)) || seen.insert(&f.sha256)).map(|f| f.size).sum()
    }
    /// Every file has the right bytes. Reads all of it: a second or so.
    pub fn is_right(&self, folder: &Path) -> bool { self.files.iter().all(|f| matches(&folder.join(&f.path), f)) }
    /// Every file is there with its size. No bytes are read.
    pub fn is_whole(&self, folder: &Path) -> bool { self.files.iter().all(|f| std::fs::metadata(folder.join(&f.path)).is_ok_and(|m| m.is_file() && m.len() == f.size)) }
}

fn hex(d: impl AsRef<[u8]>) -> String { d.as_ref().iter().map(|b| format!("{b:02x}")).collect() }

/// The size and checksum of a file, if it can be read.
fn sum(file: &Path) -> std::io::Result<(u64, String)> {
    let (mut f, mut h, mut buf, mut n) = (File::open(file)?, Sha256::new(), vec![0; 256 << 10], 0);
    loop {
        let got = f.read(&mut buf)?;
        if got == 0 { return Ok((n, hex(h.finalize()))) }
        h.update(&buf[..got]);
        n += got as u64;
    }
}
/// A file with that SHA-256.
pub fn is_file(file: &Path, sha256: &str) -> bool { sum(file).is_ok_and(|s| s.1 == sha256) }
pub fn sum_of(file: &Path) -> Option<String> { sum(file).ok().map(|s| s.1) }
fn matches(file: &Path, e: &Entry) -> bool { std::fs::metadata(file).is_ok_and(|m| m.is_file() && m.len() == e.size) && sum(file).is_ok_and(|s| s.1 == e.sha256) }

/// What gives a stretch of the pack.
pub trait Source {
    /// The bytes from `from` up to, not including, `to`. It may end early: the rest is asked for again.
    fn open(&mut self, from: u64, to: u64) -> Result<Box<dyn Read + '_>, String>;
    /// An error may pass: true to ask again, after waiting.
    fn again(&mut self, _tries: u32) -> bool { false }
}
/// A pack on the disk, as setup has it.
pub struct OnDisk(pub PathBuf);
impl Source for OnDisk {
    fn open(&mut self, from: u64, to: u64) -> Result<Box<dyn Read + '_>, String> {
        use std::io::{Seek, SeekFrom};
        let go = || { let mut f = File::open(&self.0)?; f.seek(SeekFrom::Start(from))?; Ok(f.take(to - from)) };
        patient(go).map(|r| Box::new(r) as Box<dyn Read>).map_err(|e| said("Couldn't read", &self.0, e))
    }
}

#[derive(Debug, PartialEq)]
pub enum Fail { Stopped, /** Bytes that don't match the list, twice. */ Damaged(String), /** The player's disk: full, or something holds a file. */ Disk(String), Other(String) }
impl std::fmt::Display for Fail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self { Fail::Stopped => f.write_str("Stopped"), Fail::Damaged(p) => write!(f, "The download is damaged ({p} doesn't match its checksum)"), Fail::Disk(e) | Fail::Other(e) => f.write_str(e) }
    }
}

/// How far a job is, and the way to stop it.
#[derive(Default)]
pub struct Watch<'a> { pub stop: Option<&'a AtomicBool>, /** Bytes fetched, and bytes to fetch. */ pub told: Option<&'a (dyn Fn(u64, u64) + Sync)> }
impl Watch<'_> {
    fn check(&self) -> Result<(), Fail> { if self.stop.is_some_and(|s| s.load(Relaxed)) { Err(Fail::Stopped) } else { Ok(()) } }
}

fn put(to: &Path, bytes: &[u8]) -> Result<(), Fail> {
    let half = to.with_file_name(format!("{}.part", to.file_name().and_then(|n| n.to_str()).unwrap_or("x")));
    // Never into a file that is there: it may be shared with another version.
    let write = || { let _ = std::fs::remove_file(&half); let mut f = File::create_new(&half)?; f.write_all(bytes)?; f.sync_all() };
    if let Some(dir) = to.parent() { std::fs::create_dir_all(dir).map_err(|e| Fail::Disk(said("Couldn't make", dir, e)))? }
    patient(write).and_then(|_| patient(|| std::fs::rename(&half, to))).map_err(|e| Fail::Disk(said("Couldn't write", to, e)))
}

/// Gives `to` the same file as `from`, once on the disk: a hard link. Removing or
/// replacing one leaves the other. A disk that has none (exFAT, too many already) gets a copy.
/// Programs are always copies: Windows doesn't let go of any name of one that runs.
fn share(from: &Path, to: &Path, bytes: &[u8], link: Link) -> Result<(), Fail> {
    if !bytes.is_empty() && !is_program(to) {
        if let Some(dir) = to.parent() { std::fs::create_dir_all(dir).map_err(|e| Fail::Disk(said("Couldn't make", dir, e)))? }
        let _ = std::fs::remove_file(to);
        if link(from, to).is_ok() { return Ok(()) }
    }
    put(to, bytes)
}
fn is_program(file: &Path) -> bool { file.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe") || e.eq_ignore_ascii_case("dll")) }
type Link = fn(&Path, &Path) -> std::io::Result<()>;

/// Reads one blob; None when its bytes are wrong.
fn unpack(raw: &[u8], e: &Entry) -> Option<Vec<u8>> {
    let bytes = if e.packed == e.size { raw.to_vec() } else {
        let mut out = Vec::with_capacity(e.size as usize);
        // One more than it should be, to see one that's too long.
        DeflateDecoder::new(raw).take(e.size + 1).read_to_end(&mut out).ok()?;
        out
    };
    (bytes.len() as u64 == e.size && hex(Sha256::digest(&bytes)) == e.sha256).then_some(bytes)
}

/// Fills `folder` with the files of `m`: those already there and right stay,
/// those a version in `have` has are shared with it, the rest comes from the
/// pack. The same file in two places is on the disk once.
/// Cut off at any point, the next try goes on from there. The list is written last.
pub fn stage(m: &Manifest, folder: &Path, have: &[PathBuf], source: &mut dyn Source, watch: &Watch) -> Result<(), Fail> { stage_with(m, folder, have, source, watch, |a, b| std::fs::hard_link(a, b)) }
/// `link`: for the tests of a disk that has no links.
#[doc(hidden)]
pub fn stage_with(m: &Manifest, folder: &Path, have: &[PathBuf], source: &mut dyn Source, watch: &Watch, link: Link) -> Result<(), Fail> {
    std::fs::create_dir_all(folder).map_err(|e| Fail::Disk(said("Couldn't make", folder, e)))?;
    let _ = std::fs::remove_file(folder.join(LIST));
    let lists: Vec<(&PathBuf, Manifest)> = have.iter().filter_map(|h| Some((h, Manifest::at(h).ok()?))).collect();
    // Every place it may be in: one of them may be damaged.
    let mut old: HashMap<&str, Vec<PathBuf>> = HashMap::new();
    for (h, m) in &lists { for f in &m.files { old.entry(&f.sha256).or_default().push(h.join(&f.path)) } }
    let mut wanted: HashMap<&str, Vec<&Entry>> = HashMap::new();
    for e in &m.files {
        watch.check()?;
        // Also a source for the same file elsewhere in this version.
        if matches(&folder.join(&e.path), e) { old.entry(&e.sha256).or_default().insert(0, folder.join(&e.path)); continue }
        // Read whole and checked before it is used: the old version's file may be damaged.
        let right = |p: &PathBuf| std::fs::read(p).ok().filter(|b| b.len() as u64 == e.size && hex(Sha256::digest(b)) == e.sha256);
        if let Some((from, bytes)) = old.get(e.sha256.as_str()).and_then(|all| all.iter().find_map(|p| Some((p, right(p)?)))) {
            share(from, &folder.join(&e.path), &bytes, link)?;
            continue;
        }
        // Nothing to ask a server for.
        if e.size == 0 {
            if unpack(&[], e).is_none() { return Err(Fail::Damaged(e.path.clone())) }
            put(&folder.join(&e.path), &[])?;
            continue;
        }
        wanted.entry(&e.sha256).or_default().push(e);
    }
    let mut blobs: Vec<Vec<&Entry>> = wanted.into_values().collect();
    blobs.sort_by_key(|b| b[0].at);
    let total: u64 = blobs.iter().map(|b| b[0].packed).sum();
    let (mut done, mut next, mut tries, mut damaged) = (0u64, 0usize, 0u32, None::<usize>);
    while next < blobs.len() {
        watch.check()?;
        let mut last = next;
        while last + 1 < blobs.len() && blobs[last + 1][0].at.checked_sub(blobs[last][0].at + blobs[last][0].packed).is_some_and(|gap| gap <= GAP) { last += 1 }
        let (from, to) = (blobs[next][0].at, blobs[last][0].at + blobs[last][0].packed);
        let before = next;
        let run = (|| -> Result<(), Result<Fail, String>> {
            let mut body = source.open(from, to).map_err(Err)?;
            let mut at = from;
            let mut buf = vec![0; 64 << 10];
            let mut take = |n: u64, keep: Option<&mut Vec<u8>>, done: u64| -> Result<(), Result<Fail, String>> {
                let (mut left, mut keep) = (n, keep);
                while left > 0 {
                    watch.check().map_err(Ok)?;
                    let part = buf.len().min(left as usize);
                    let got = body.read(&mut buf[..part]).map_err(|e| Err(format!("The download broke off: {e}")))?;
                    if got == 0 { return Err(Err("The download broke off".into())) }
                    if let Some(k) = &mut keep {
                        k.extend_from_slice(&buf[..got]);
                        if let Some(t) = watch.told { t(done + k.len() as u64, total) }
                    }
                    left -= got as u64;
                }
                Ok(())
            };
            while next <= last {
                let e = blobs[next][0];
                take(e.at - at, None, done)?;
                let mut raw = Vec::with_capacity(e.packed as usize);
                take(e.packed, Some(&mut raw), done)?;
                at = e.at + e.packed;
                let Some(bytes) = unpack(&raw, e) else {
                    // Once more from the start of it: a proxy or a bad line may have done it.
                    if damaged.replace(next) == Some(next) { return Err(Ok(Fail::Damaged(e.path.clone()))) }
                    return Err(Err(String::new()));
                };
                let first = folder.join(&e.path);
                put(&first, &bytes).map_err(Ok)?;
                for e in &blobs[next][1..] { share(&first, &folder.join(&e.path), &bytes, link).map_err(Ok)? }
                done += e.packed;
                next += 1;
            }
            Ok(())
        })();
        match run {
            Ok(()) => {}
            Err(Ok(fail)) => return Err(fail),
            Err(Err(why)) if why.is_empty() => {}
            Err(Err(why)) => {
                if next > before { tries = 0 }
                tries += 1;
                watch.check()?;
                if !source.again(tries) { return Err(Fail::Other(why)) }
            }
        }
    }
    let list = serde_json::to_vec(m).map_err(|e| Fail::Other(e.to_string()))?;
    put(&folder.join(LIST), &list)
}

/// Makes the pack and its list from a folder with the app's files.
pub fn make(from: &Path, version: Version, before: Option<Version>, exe: &str, out: &Path) -> Result<Manifest, String> {
    fn walk(dir: &Path, at: &str, all: &mut Vec<String>) -> Result<(), String> {
        for e in std::fs::read_dir(dir).map_err(|e| said("Couldn't read", dir, e))? {
            let e = e.map_err(|e| e.to_string())?;
            let name = e.file_name().into_string().map_err(|n| format!("A file name that can't be written down: {n:?}"))?;
            let path = if at.is_empty() { name } else { format!("{at}/{name}") };
            let kind = std::fs::metadata(e.path()).map_err(|x| said("Couldn't read", &e.path(), x))?;
            if kind.is_dir() { walk(&e.path(), &path, all)? } else { all.push(path) }
        }
        Ok(())
    }
    let mut paths = vec![];
    walk(from, "", &mut paths)?;
    // Never in the order the disk gives them: the same files make the same pack.
    paths.sort();
    std::fs::create_dir_all(out).map_err(|e| said("Couldn't make", out, e))?;
    let name = format!("woke-{version}.pack");
    let file = out.join(&name);
    let mut pack = std::io::BufWriter::new(File::create(&file).map_err(|e| said("Couldn't make", &file, e))?);
    let (mut files, mut seen, mut at) = (vec![], HashMap::<String, (u64, u64)>::new(), 0u64);
    for path in paths {
        let bytes = std::fs::read(from.join(&path)).map_err(|e| said("Couldn't read", &from.join(&path), e))?;
        let (size, sha256) = (bytes.len() as u64, hex(Sha256::digest(&bytes)));
        let (at, packed) = match seen.get(&sha256) {
            Some(p) => *p,
            None => {
                let mut z = DeflateEncoder::new(vec![], Compression::best());
                z.write_all(&bytes).map_err(|e| e.to_string())?;
                let small = z.finish().map_err(|e| e.to_string())?;
                let blob = if small.len() < bytes.len() { &small } else { &bytes };
                pack.write_all(blob).map_err(|e| said("Couldn't write", &file, e))?;
                let place = (at, blob.len() as u64);
                at += place.1;
                seen.insert(sha256.clone(), place);
                place
            }
        };
        files.push(Entry { path, size, sha256, at, packed });
    }
    pack.into_inner().map_err(|e| e.to_string())?.sync_all().map_err(|e| said("Couldn't write", &file, e))?;
    let m = Manifest { format: FORMAT, version, before, exe: exe.into(), pack: PackFile { name, size: at }, files };
    let text = serde_json::to_vec(&m).map_err(|e| e.to_string())?;
    let m = Manifest::read(&text)?;
    crate::write_whole(&out.join(LIST), &text)?;
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_list_is_not_believed() {
        let good = json!({ "format": 1, "version": "1.2.3", "exe": "a.exe", "pack": { "name": "w.pack", "size": 10 }, "files": [{ "path": "a.exe", "size": 5, "sha256": "0".repeat(64), "at": 0, "packed": 5 }] });
        let read = |f: &dyn Fn(&mut serde_json::Value)| { let mut v = good.clone(); f(&mut v); Manifest::read(v.to_string().as_bytes()) };
        assert!(read(&|_| {}).is_ok());
        for bad in ["../a.exe", "a/../b", "/a", "C:/a", "a\\b", "a:b", "con", "x/NUL.txt", "com1.log", "a.", "a ", "", "a//b", "native.json", "Native.JSON"] {
            assert!(read(&|v| { let mut f = v["files"][0].clone(); f["path"] = json!(bad); f["sha256"] = json!("1".repeat(64)); v["files"].as_array_mut().unwrap().push(f) }).is_err(), "{bad}");
        }
        assert!(read(&|v| v["files"][0]["at"] = json!(6)).is_err());
        assert!(read(&|v| v["files"][0]["at"] = json!(u64::MAX)).is_err());
        assert!(read(&|v| v["files"][0]["packed"] = json!(6)).is_err());
        assert!(read(&|v| v["files"][0]["size"] = json!(u64::MAX)).is_err());
        assert!(read(&|v| v["files"][0]["sha256"] = json!("xyz")).is_err());
        assert!(read(&|v| v["exe"] = json!("b.exe")).is_err());
        assert!(read(&|v| v["pack"]["name"] = json!("../w.pack")).is_err());
        assert!(read(&|v| v["version"] = json!("../..")).is_err());
        assert!(read(&|v| { let mut f = v["files"][0].clone(); f["path"] = json!("A.EXE"); v["files"].as_array_mut().unwrap().push(f) }).is_err());
        assert!(read(&|v| { let mut f = v["files"][0].clone(); f["path"] = json!("a.exe/b"); v["files"].as_array_mut().unwrap().push(f) }).is_err());
        assert!(read(&|v| v["format"] = json!(2)).unwrap_err().contains("newer setup"));
    }
}
