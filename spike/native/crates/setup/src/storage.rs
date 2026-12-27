//! What today's page keeps in the browser's own storage: text size, panel
//! opacity, pins, which parts are folded. Chromium has it in a LevelDB folder
//! (`Local Storage/leveldb`), read here from a copy, without opening it as a
//! database: nothing is written, not even to the copy.
//!
//! Only `KEYS` of the app's own page are taken. The same files hold the
//! storage of every site a tool showed, so the copy is gone again as soon as it
//! is read, and nothing else in it is looked at. The only sites whose own
//! things are asked for too are the three of `poe_re`.
use crate::files::{Fail, make_dir};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The page's address. On the rare run where another program had the port, it
/// kept things under another one: those are left.
const ORIGIN: &str = "http://localhost:8585";

/// Looks, places and small page state. Not here: prices and tables it can load
/// again (but see `DAYS`), and measured heights.
pub const KEYS: &[&str] = &[
    "woke.uiSize", "woke.textScale", "woke.uiScale", "woke.density", "woke.panelOpacity", "woke.panelSolidOnHover", "woke.appColors", "woke.uiArt", "woke.uiArt.poe2",
    // Older looks: the page turns it into the one above itself.
    "woke.theme",
    "woke.pins", "woke.pinScale", "woke.settings.size", "woke.reportDialog.spot", "woke.sizeFineTune", "woke.perfAdvanced", "woke.uniqueSideFolds", "woke.uniqueTierOpen", "woke.ninjaCardOpen",
    "woke.instantRange", "woke.gemVersionsFolded", "woke-loot-all-open", "woke-loot-ground-open", "woke-tree-overlay-seen", "woke-tree-overlay-tip",
    // The mods you follow, and when each game version was first seen here.
    "woke.priceDriverSeed", "woke.seenVersions",
];
/// Each part that folds has its own key.
pub const PREFIX: &str = "woke.fold.";
/// PoE 2's own record of prices, one a day for 7 days, with the league behind
/// it: poe.ninja has no history there, so it can't be loaded again.
pub const DAYS: &str = "woke.poe2.priceDays.";
pub const DAYS_LAST: i64 = 7 * 24 * 3600 * 1000;

fn wanted(key: &str) -> bool {
    KEYS.contains(&key) || key.starts_with(PREFIX) || key.starts_with(DAYS)
}

/// What was read. `problem`: why some or all of it is missing.
#[derive(Debug, Default, PartialEq)]
pub struct Looks {
    pub values: Map<String, Value>,
    pub problem: Option<String>,
}

/// Whose things are read, and which of them.
struct Site<'a> { origin: &'a str, wanted: &'a dyn Fn(&str) -> bool }

struct Gone(PathBuf);
impl Drop for Gone {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Copies today's storage to `copy`, reads it there and removes the copy.
/// `from`: today's folder. No storage at all is nothing to bring, not a problem.
pub fn bring(from: &Path, copy: &Path) -> Looks {
    bring_of(from, copy, ORIGIN, &wanted, &WAITS)
}
/// How long it waits after each try, in ms.
pub(crate) const WAITS: [u64; 4] = [100, 300, 600, 0];
/// The same of another page's things: `origin` is its address, with no "/" after it.
pub(crate) fn bring_of(from: &Path, copy: &Path, origin: &str, wanted: &dyn Fn(&str) -> bool, waits: &[u64]) -> Looks {
    let site = Site { origin, wanted };
    let dir = from.join("Local Storage/leveldb");
    // A link could lead anywhere.
    let real = |p: &Path| std::fs::symlink_metadata(p).map(|m| m.is_dir());
    match real(&from.join("Local Storage")).and_then(|a| Ok(a && real(&dir)?)) {
        Ok(true) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Looks::default(),
        Ok(false) => return Looks { problem: Some("It isn't a plain folder.".into()), ..Looks::default() },
        Err(e) => return Looks { problem: Some(Fail::new(e, "stat", Some(&dir), None).said), ..Looks::default() },
    }
    let _gone = Gone(copy.into());
    let mut out = Looks::default();
    // Today's app may be running and tidying its files: a copy that lacks one
    // is taken again.
    for &wait in waits {
        out = match take(&dir, copy) {
            Ok(()) => read(copy, &site),
            Err(e) => Looks { problem: Some(e.said), ..Looks::default() },
        };
        if out.problem.is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(wait));
    }
    out
}

fn is_data(name: &str) -> bool {
    name == "CURRENT" || name.starts_with("MANIFEST-") || [".ldb", ".sst", ".log"].iter().any(|e| name.ends_with(e))
}

fn take(dir: &Path, copy: &Path) -> Result<(), Fail> {
    let _ = std::fs::remove_dir_all(copy);
    make_dir(copy)?;
    let mut failed = None;
    for e in std::fs::read_dir(dir).map_err(|e| Fail::new(e, "scandir", Some(dir), None))?.flatten() {
        let name = e.file_name();
        if !name.to_str().is_some_and(is_data) || !e.file_type().is_ok_and(|t| t.is_file()) {
            continue;
        }
        let done = std::fs::read(e.path()).and_then(|b| std::fs::write(copy.join(&name), b));
        if let Err(err) = done
            && err.kind() != std::io::ErrorKind::NotFound
        {
            failed = Some(Fail::new(err, "open", Some(&e.path()), None));
        }
    }
    // The others are still worth reading: `read` says what it misses. Nothing at all is this.
    match failed {
        Some(f) if !copy.join("CURRENT").is_file() => Err(f),
        _ => Ok(()),
    }
}

// ---- LevelDB, as far as reading needs it ----

/// Newest by its number; None is a key that was removed.
type Found = HashMap<String, (u64, Option<String>)>;

/// What the storage in `dir` says now.
fn read(dir: &Path, site: &Site) -> Looks {
    let mut problem = None;
    let mut trouble = |what: String| {
        problem.get_or_insert(what);
    };
    let files: BTreeMap<u64, String> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()).filter_map(|n| Some((n.split_once('.')?.0.parse().ok()?, n))).collect();
    let is_log = |n: &str| n.ends_with(".log");
    // The list of files in use. Without it all of them are read: the newest
    // value of a key wins, and only something removed could come back.
    let use_now: Vec<u64> = match live(dir) {
        Some(l) => {
            let logs = files.iter().filter(|(n, f)| is_log(f) && (**n >= l.log || **n == l.previous)).map(|(n, _)| *n);
            if l.tables.iter().any(|t| !files.contains_key(t)) || !files.iter().any(|(n, f)| is_log(f) && *n >= l.log) {
                trouble("A file of it is missing.".into());
            }
            l.tables.iter().copied().filter(|t| files.contains_key(t)).chain(logs).collect()
        }
        None => {
            trouble("Its list of files is damaged.".into());
            files.keys().copied().collect()
        }
    };
    let mut found = Found::new();
    for n in use_now {
        let name = &files[&n];
        let whole = std::fs::read(dir.join(name)).is_ok_and(|b| if is_log(name) { log(&b, site, &mut found) } else { table(&b, site, &mut found) });
        if !whole {
            trouble(format!("{name} is damaged."));
        }
    }
    let values: BTreeMap<_, _> = found.into_iter().filter_map(|(k, (_, v))| Some((k, v?))).collect();
    Looks { values: values.into_iter().map(|(k, v)| (k, v.into())).collect(), problem }
}

struct Bytes<'a>(&'a [u8]);
impl<'a> Bytes<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        Some(a)
    }
    fn byte(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }
    fn varint(&mut self) -> Option<u64> {
        let mut out = 0;
        for shift in (0..64).step_by(7) {
            let b = self.byte()?;
            out |= u64::from(b & 127) << shift;
            if b < 128 {
                return Some(out);
            }
        }
        None
    }
    fn size(&mut self) -> Option<usize> {
        self.varint()?.try_into().ok()
    }
    fn piece(&mut self) -> Option<&'a [u8]> {
        let n = self.size()?;
        self.take(n)
    }
    fn u32(&mut self) -> Option<u32> {
        self.take(4).map(|b| u32::from_le_bytes(b.try_into().unwrap()))
    }
    fn u64(&mut self) -> Option<u64> {
        self.take(8).map(|b| u64::from_le_bytes(b.try_into().unwrap()))
    }
}

/// CRC-32C, stored turned and shifted.
fn sum_fits(stored: u32, parts: [&[u8]; 2]) -> bool {
    const TABLE: [u32; 256] = {
        let (mut t, mut i) = ([0u32; 256], 0);
        while i < 256 {
            let (mut c, mut k) = (i as u32, 0);
            while k < 8 {
                c = if c & 1 == 1 { (c >> 1) ^ 0x82f6_3b78 } else { c >> 1 };
                k += 1;
            }
            t[i] = c;
            i += 1;
        }
        t
    };
    let crc = !parts.iter().flat_map(|p| p.iter()).fold(!0u32, |c, b| TABLE[((c ^ u32::from(*b)) & 255) as usize] ^ (c >> 8));
    crc.rotate_right(15).wrapping_add(0xa282_ead8) == stored
}

/// A log's records, and whether all of it was sound. A last record that isn't
/// finished is a save that was under way: LevelDB drops it too.
fn records(file: &[u8]) -> (Vec<Vec<u8>>, bool) {
    let (mut out, mut part, mut whole): (Vec<Vec<u8>>, Option<Vec<u8>>, bool) = (vec![], None, true);
    'blocks: for block in file.chunks(32768) {
        let last = block.len() < 32768;
        let mut b = Bytes(block);
        while b.0.len() >= 7 {
            let sum = b.u32().unwrap();
            let head = b.take(3).unwrap();
            let (size, kind) = (usize::from(u16::from_le_bytes([head[0], head[1]])), head[2]);
            if kind == 0 && size == 0 {
                // Space set aside for later.
                continue 'blocks;
            }
            let Some(data) = b.take(size) else {
                whole &= last && (1..=4).contains(&kind);
                part = None;
                continue 'blocks;
            };
            if !sum_fits(sum, [&[kind], data]) {
                whole = false;
                part = None;
                continue 'blocks;
            }
            match (kind, part.take()) {
                (1, _) => out.push(data.into()),
                (2, _) => part = Some(data.into()),
                (3 | 4, Some(mut p)) => {
                    p.extend_from_slice(data);
                    if kind == 4 { out.push(p) } else { part = Some(p) }
                }
                _ => whole = false,
            }
        }
    }
    (out, whole)
}

struct Live {
    tables: BTreeSet<u64>,
    log: u64,
    previous: u64,
}

/// Which files are in use, from CURRENT and the MANIFEST it names.
fn live(dir: &Path) -> Option<Live> {
    let name = std::fs::read_to_string(dir.join("CURRENT")).ok()?;
    let name = name.trim_end();
    if !name.strip_prefix("MANIFEST-")?.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (edits, whole) = records(&std::fs::read(dir.join(name)).ok()?);
    let mut out = Live { tables: BTreeSet::new(), log: 0, previous: 0 };
    for e in &edits {
        let mut b = Bytes(e);
        while !b.0.is_empty() {
            match b.varint()? {
                1 => drop(b.piece()?),
                2 => out.log = b.varint()?,
                9 => out.previous = b.varint()?,
                3 | 4 => drop(b.varint()?),
                5 => {
                    b.varint()?;
                    b.piece()?;
                }
                6 => {
                    b.varint()?;
                    out.tables.remove(&b.varint()?);
                }
                7 => {
                    b.varint()?;
                    out.tables.insert(b.varint()?);
                    b.varint()?;
                    b.piece()?;
                    b.piece()?;
                }
                _ => return None,
            }
        }
    }
    (whole && !edits.is_empty()).then_some(out)
}

/// One stored thing, kept if it is one of the site's we want and newer than what is there.
fn keep(found: &mut Found, site: &Site, key: &[u8], number: u64, value: Option<&[u8]>) -> Option<()> {
    let Some(key) = key.strip_prefix(b"_").and_then(|k| k.strip_prefix(site.origin.as_bytes())).and_then(|k| k.strip_prefix(b"\0")) else { return Some(()) };
    let key = text(key)?;
    if !(site.wanted)(&key) || found.get(&key).is_some_and(|(n, _)| *n >= number) {
        return Some(());
    }
    let value = match value {
        Some(v) => Some(text(v)?),
        None => None,
    };
    found.insert(key, (number, value));
    Some(())
}

/// Chromium's text: a mark, then Latin-1 or UTF-16.
fn text(b: &[u8]) -> Option<String> {
    match b.split_first()? {
        (1, b) => Some(b.iter().map(|b| char::from(*b)).collect()),
        (0, b) if b.len() % 2 == 0 => Some(String::from_utf16_lossy(&b.chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>())),
        _ => None,
    }
}

fn log(file: &[u8], site: &Site, found: &mut Found) -> bool {
    let (batches, mut whole) = records(file);
    for batch in &batches {
        let mut b = Bytes(batch);
        whole &= (|| {
            let (first, count) = (b.u64()?, b.u32()?);
            for n in 0..u64::from(count) {
                let kind = b.byte()?;
                let key = b.piece()?;
                let value = match kind {
                    0 => None,
                    1 => Some(b.piece()?),
                    _ => return None,
                };
                keep(found, site, key, first.checked_add(n)?, value)?;
            }
            Some(())
        })()
        .is_some();
    }
    whole
}

fn table(file: &[u8], site: &Site, found: &mut Found) -> bool {
    let index = (|| {
        let mut foot = Bytes(file.get(file.len().checked_sub(48)?..)?);
        if foot.0[40..] != 0xdb47_7524_8b80_fb57_u64.to_le_bytes() {
            return None;
        }
        foot.varint()?;
        foot.varint()?;
        block(file, foot.size()?, foot.size()?)
    })();
    let Some(index) = index else { return false };
    let mut whole = true;
    let listed = entries(&index, |_, at| {
        let mut at = Bytes(at);
        let read = (|| {
            let data = block(file, at.size()?, at.size()?)?;
            entries(&data, |key, value| {
                let (key, tail) = key.split_at_checked(key.len().checked_sub(8)?)?;
                let tail = u64::from_le_bytes(tail.try_into().unwrap());
                keep(found, site, key, tail >> 8, (tail & 255 == 1).then_some(value))
            })
        })();
        // The other blocks are still good.
        whole &= read.is_some();
        Some(())
    });
    whole && listed.is_some()
}

fn block(file: &[u8], at: usize, size: usize) -> Option<Vec<u8>> {
    let mut b = Bytes(file.get(at..)?);
    let (data, kind, sum) = (b.take(size)?, b.byte()?, b.u32()?);
    if !sum_fits(sum, [data, &[kind]]) {
        return None;
    }
    match kind {
        0 => Some(data.into()),
        1 => unsnap(data),
        _ => None,
    }
}

/// A block's keys and values. Each key leaves out what it shares with the one before.
fn entries(block: &[u8], mut each: impl FnMut(&[u8], &[u8]) -> Option<()>) -> Option<()> {
    let count = u32::from_le_bytes(block.get(block.len().checked_sub(4)?..)?.try_into().unwrap()) as usize;
    let mut b = Bytes(block.get(..block.len().checked_sub(count.checked_mul(4)?.checked_add(4)?)?)?);
    let mut key: Vec<u8> = vec![];
    while !b.0.is_empty() {
        let (shared, own, size) = (b.size()?, b.size()?, b.size()?);
        if shared > key.len() {
            return None;
        }
        key.truncate(shared);
        key.extend_from_slice(b.take(own)?);
        each(&key, b.take(size)?)?;
    }
    Some(())
}

/// Snappy, which Chromium packs blocks with.
fn unsnap(data: &[u8]) -> Option<Vec<u8>> {
    let mut b = Bytes(data);
    let size = b.size()?;
    // Far more than the page may store.
    if size > 64 << 20 {
        return None;
    }
    let mut out = Vec::with_capacity(size);
    while !b.0.is_empty() {
        let tag = usize::from(b.byte()?);
        let mut number = |n: usize| Some(b.take(n)?.iter().rev().fold(0usize, |v, x| v << 8 | usize::from(*x)));
        let (len, back) = match tag & 3 {
            0 => {
                let len = match tag >> 2 {
                    n @ 60.. => number(n - 59)?,
                    n => n,
                } + 1;
                out.extend_from_slice(b.take(len)?);
                continue;
            }
            1 => ((tag >> 2 & 7) + 4, (tag >> 5) << 8 | number(1)?),
            2 => ((tag >> 2) + 1, number(2)?),
            _ => ((tag >> 2) + 1, number(4)?),
        };
        let from = out.len().checked_sub(back).filter(|_| back > 0)?;
        if out.len() + len > size {
            return None;
        }
        // It may run into what it is writing.
        (from..from + len).for_each(|i| out.push(out[i]));
    }
    (out.len() == size).then_some(out)
}

// ---- for the page ----

/// JavaScript that puts them into the page's own storage, once: what the page
/// changes or removes later stays so. To run before the page's own code.
pub fn script(saved: &Value) -> Option<String> {
    let (at, values) = (saved["at"].as_i64()?, saved["values"].as_object().filter(|v| !v.is_empty())?);
    // Safe inside a <script> too.
    let json = Value::Object(values.clone()).to_string().replace('<', "\\u003c").replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029");
    Some(format!("try{{if(localStorage.getItem('woke.broughtOver')!=='{at}'){{for(const [k,v] of Object.entries({json}))localStorage.setItem(k,v);localStorage.setItem('woke.broughtOver','{at}')}}}}catch{{}}"))
}
