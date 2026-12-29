//! Saved poe.ninja prices: a snapshot of every item about each half hour, kept
//! three days, and a row per item and day for good. Ported from
//! main/src/woke/market-store.ts and market-series.ts.
//!
//! Files are megabytes. An answer that is a whole file goes out as its text,
//! and the day rows are found by an index of 12 bytes a row in files the system
//! reads as they are needed, where today's app
//! keeps every row of the league in memory once any is asked for.
use super::{Turns, names, now_ms, read_strict, remove, safe_name, stems, write, write_by};
use crate::game::Game;
use crate::{scan, spread, spread_parts};
use crate::json::{Out, checked, fields, num, rows, shown, string, text, text_to, there, utf8};
use woke_base::time::{iso, utc_date};
use foldhash::quality::FixedState;
use memchr::memmem::Finder;
use memmap2::Mmap;
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Map, Value, json};
use std::borrow::Cow;
use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{File, Metadata};
use std::hash::{BuildHasher, Hash, Hasher};
use std::io::{self, Read, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};
use std::time::SystemTime;
use woke_base::sync::Anyway;

const HOUR: f64 = 3_600_000.;
const DAY: f64 = 24. * HOUR;
const KEEP: f64 = 3. * DAY;
/// A snapshot this near a moment has its prices.
const NEAR: f64 = 40. * 60_000.;
/// The short movers' spans, which compare the newest snapshot with older ones.
const MOVERS: [f64; 2] = [6. * HOUR, 24. * HOUR];

pub struct Market {
    root: PathBuf,
    game: Game,
    writing: Turns,
    /// The prices last saved per league, as a hash, and their UTC day.
    last: Mutex<HashMap<String, (Key, String)>>,
    /// The day last written per league.
    written: Mutex<HashMap<String, Written>>,
    /// Day rows by item name, per league and day. Read-locked while the files
    /// it points into are read.
    index: RwLock<HashMap<String, BTreeMap<String, Day>>>,
    lines: Mutex<HashMap<String, Prices>>,
    /// Histories lately asked for. Forgotten at every save.
    asked: Mutex<Asked>,
}

/// Prices as a hash, and how many.
type Key = (u64, usize);

/// A day as this app wrote it: what is in the file, without looking again.
struct Written {
    date: String,
    /// The file's length and time. Another's file is read.
    file: (u64, SystemTime),
    /// In the file's order, no item twice: its hash, its name's, place and length.
    rows: Vec<(u64, u32, u32, u32)>,
}

#[derive(Default)]
struct Asked {
    saves: u64,
    answers: HashMap<[String; 4], String>,
    /// The days each league has.
    dates: HashMap<String, Arc<Vec<String>>>,
}
const ASKED: usize = 100;

/// Rows by the hash of their name: hash, place in the file, length.
type Places = Vec<(u32, u32, u32)>;

/// A day's rows, and its file as memory: the system reads in only the parts
/// looked at, and may drop them again. Opening each day's file for each item
/// took longer than today's app, which has all of it in memory.
struct Day {
    rows: Places,
    text: DayText,
}

enum DayText {
    File(Mmap),
    /// The file couldn't be taken as memory: read each time.
    Read,
    /// Something in it isn't UTF-8. As today's app reads it, which makes it
    /// longer: only here are its rows where the index says.
    Mended(String),
}

impl DayText {
    fn here(&self) -> Option<&[u8]> {
        match self {
            DayText::File(m) => Some(m),
            DayText::Read => None,
            DayText::Mended(t) => Some(t.as_bytes()),
        }
    }
}

#[derive(Deserialize)]
struct Row<'a> {
    #[serde(borrow, default, deserialize_with = "there", rename = "type")]
    kind: Option<&'a RawValue>,
    #[serde(borrow, default, deserialize_with = "there")]
    name: Option<&'a RawValue>,
    #[serde(borrow, default, deserialize_with = "there")]
    variant: Option<&'a RawValue>,
    #[serde(borrow, default, deserialize_with = "there")]
    chaos: Option<&'a RawValue>,
    #[serde(borrow, default, deserialize_with = "there")]
    date: Option<&'a RawValue>,
}

impl Row<'_> {
    fn key(&self) -> String {
        format!("{}\0{}\0{}", shown(self.kind), shown(self.name), shown(self.variant))
    }
    fn id(&self) -> u64 {
        hash64(&[&shown(self.kind), &shown(self.name), &shown(self.variant)])
    }
}

/// `${row[k]}`.
fn word<'a>(row: &'a Value, k: &str) -> Cow<'a, str> {
    match row.get(k) {
        None => "undefined".into(),
        Some(Value::String(s)) => s.into(),
        Some(v) => woke_net::js::text(v).into(),
    }
}

/// A row on its way into a day's file.
struct Fresh<'a> {
    date: Cow<'a, str>,
    id: u64,
    name: u32,
    text: RowText<'a>,
}

enum RowText<'a> {
    Whole(String),
    /// The same start for every row, and then the item without its d1 and d7.
    Of(&'a str, Place<'a>),
}

impl<'a> RowText<'a> {
    fn each<E>(&self, mut put: impl FnMut(&str) -> Result<(), E>) -> Result<(), E> {
        match self {
            RowText::Whole(t) => put(t),
            RowText::Of(head, item) => {
                put(head)?;
                item.1.own(item.0).filter(|t| !t.is_empty()).try_for_each(|t| put(",").and_then(|_| put(t)))?;
                put("}")
            }
        }
    }
    fn len(&self) -> usize {
        let mut n = 0;
        let _ = self.each(|t| {
            n += t.len();
            Ok::<_, ()>(())
        });
        n
    }
}

impl<'a> Fresh<'a> {
    /// A usual item's. Its words are in the text beside each other, where those
    /// of the item itself are all over the memory.
    fn of(item: &Value, date: &'a str, head: &'a str, place: Place<'a>) -> Self {
        let plain = |w: &Range<usize>| place.0[w.clone()].strip_prefix('"')?.strip_suffix('"').filter(|t| !t.contains('\\'));
        let text = RowText::Of(head, place);
        match place.1.words.each_ref().map(plain) {
            [Some(kind), Some(name), Some(variant)] => Fresh { date: date.into(), id: hash64(&[kind, name, variant]), name: hash(name), text },
            _ => Fresh::new(item, date.into(), text),
        }
    }

    fn new(row: &Value, date: Cow<'a, str>, text: RowText<'a>) -> Self {
        let name = word(row, "name");
        Fresh { date, id: hash64(&[&word(row, "type"), &name, &word(row, "variant")]), name: hash(&name), text }
    }
}

/// The rows of a snapshot or a day: in one go, or one by one when something
/// among them isn't a row.
fn table(list: &str) -> Vec<Row<'_>> {
    serde_json::from_str(list).unwrap_or_else(|_| rows(list).unwrap_or_default().into_iter().filter_map(fields).collect())
}

/// Only for this run: nothing keeps a hash on disk.
fn hash64(words: &[&str]) -> u64 {
    let mut h = FixedState::with_seed(1).build_hasher();
    words.hash(&mut h);
    h.finish()
}

fn hash(s: &str) -> u32 {
    let mut h = FixedState::with_seed(2).build_hasher();
    s.hash(&mut h);
    (h.finish() >> 32) as u32
}

fn hash_text(text: &[u8]) -> u64 {
    let mut h = FixedState::with_seed(3).build_hasher();
    h.write(text);
    h.finish()
}

/// `items`: the hash of each one's text.
fn prices_key(divine: &str, items: impl Iterator<Item = u64>) -> Key {
    let mut h = FixedState::with_seed(3).build_hasher();
    divine.hash(&mut h);
    let mut n = 0;
    for i in items {
        h.write_u64(i);
        n += 1;
    }
    (h.finish(), n)
}

/// `times`: newest first.
fn newest_by(times: &[f64], at: f64) -> Option<f64> {
    times.iter().copied().find(|&t| t <= at)
}

fn window_start(before: &str, days: f64) -> String {
    let whole = days.floor();
    let n = if whole.is_nan() || whole == 0. { 14. } else { whole }.clamp(1., 60.);
    woke_net::js::date_parse(&format!("{before}T00:00:00Z")).map_or(before.to_string(), |t| utc_date(t - n * DAY))
}

/// Every row of a day file, by name.
fn index(text: &str) -> Option<Places> {
    #[derive(Deserialize)]
    struct Named<'a> {
        #[serde(borrow, default, deserialize_with = "there")]
        name: Option<&'a RawValue>,
    }
    let mut out: Places = Vec::with_capacity(text.len() / 150);
    let quick = scan::objects(text, |row: Named, at, len| out.push((hash(&shown(row.name)), at as u32, len as u32)));
    if quick.is_none() {
        // Something in it is odd, or no JSON at all.
        let base = text.as_ptr() as usize;
        let place = |r: &&RawValue| {
            let name = fields::<Row>(r).map_or(0, |row| hash(&shown(row.name)));
            (name, (r.get().as_ptr() as usize - base) as u32, r.get().len() as u32)
        };
        out = rows(text)?.iter().map(place).collect();
    }
    // Rows of one name stay in the file's order.
    out.sort_unstable();
    Some(out)
}

impl Day {
    /// Hashes are spread evenly: one is close to its share of the way.
    fn guess(&self, name: u32) -> usize {
        (u64::from(name) * self.rows.len() as u64 >> 32) as usize
    }

    /// Asks the processor for what `of` will look at, so that many days wait
    /// for memory together and not one after the other.
    fn soon(&self, name: u32) {
        let guess = self.guess(name);
        for i in (guess.saturating_sub(48)..(guess + 48).min(self.rows.len())).step_by(5) {
            prefetch(&self.rows[i]);
        }
    }

    /// The same for the row at a place.
    fn row_soon(&self, (from, len): (u32, u32)) {
        if let Some(row) = self.text.here().and_then(|m| m.get(from as usize..(from + len) as usize)) {
            row.iter().step_by(64).for_each(prefetch);
        }
    }

    /// Where the rows of a name are, by its hash.
    fn of(&self, name: u32) -> impl Iterator<Item = (u32, u32)> {
        let (n, guess) = (self.rows.len(), self.guess(name));
        let (a, b) = (guess.saturating_sub(128), (guess + 128).min(n));
        let near = (a == 0 || self.rows[a - 1].0 < name) && (b == n || self.rows[b].0 >= name);
        let (a, b) = if near { (a, b) } else { (0, n) };
        let from = a + self.rows[a..b].partition_point(|r| r.0 < name);
        self.rows[from..].iter().take_while(move |r| r.0 == name).map(|r| (r.1, r.2))
    }

    /// Calls `each` with the rows at these places, until it says something.
    fn find<T>(&self, file: impl FnOnce() -> PathBuf, at: impl Iterator<Item = (u32, u32)>, mut each: impl FnMut(&str) -> Option<T>) -> Option<T> {
        let mut at = at.peekable();
        at.peek()?;
        let read = if self.text.here().is_none() { std::fs::read(file()).ok() } else { None };
        let all = self.text.here().or(read.as_deref())?;
        at.find_map(|(from, len)| each(std::str::from_utf8(all.get(from as usize..(from + len) as usize)?).ok()?))
    }
}

/// An item in the text of its part of a snapshot, and there its d1 and d7,
/// which a day's row goes without.
struct ItemText {
    at: Range<usize>,
    cuts: [Range<usize>; 2],
    /// Its type, name and variant.
    words: [Range<usize>; 3],
    /// Not one that has a league, a date, a divine or a time of its own.
    usual: bool,
}

/// Some of a snapshot's items, one after the other with a comma behind each.
struct Part {
    text: String,
    items: Vec<ItemText>,
    /// Of each item's text.
    hash: Vec<u64>,
}

/// An item of a part, and the part's text.
#[derive(Clone, Copy)]
struct Place<'a>(&'a str, &'a ItemText);

impl<'a> ItemText {
    /// What is inside its brackets, in up to three pieces.
    fn own(&self, part: &'a str) -> impl Iterator<Item = &'a str> {
        let [a, b] = &self.cuts;
        let last = self.at.end - 1;
        let pieces = match (a.is_empty(), b.is_empty()) {
            (true, _) => [self.at.start + 1..last, last..last, last..last],
            (false, true) => [self.at.start + 1..a.start, a.end..last, last..last],
            (false, false) => [self.at.start + 1..a.start, a.end..b.start, b.end..last],
        };
        // Without the comma beside what was left out.
        pieces.into_iter().map(move |p| part[p].trim_matches(','))
    }
}

/// The text of a snapshot's items, by a few threads.
fn items_text(list: &[Value]) -> Vec<Part> {
    spread_parts(list, 1000, |part| {
        let mut out = Vec::with_capacity(part.len() * 180);
        let (mut items, mut hashes) = (Vec::with_capacity(part.len()), Vec::with_capacity(part.len()));
        for item in part {
            let from = out.len();
            let mut cuts = [0..0, 0..0];
            let mut words = [0..0, 0..0, 0..0];
            let mut usual = item.is_object();
            match item.as_object() {
                None => text_to(&mut out, item),
                Some(o) => {
                    out.push(b'{');
                    for (k, v) in o {
                        if out.len() > from + 1 {
                            out.push(b',');
                        }
                        let at = out.len();
                        text_to(&mut out, k);
                        out.push(b':');
                        let value = out.len();
                        text_to(&mut out, v);
                        match k.as_str() {
                            "type" => words[0] = value..out.len(),
                            "name" => words[1] = value..out.len(),
                            "variant" => words[2] = value..out.len(),
                            "d1" | "d7" => cuts[usize::from(!cuts[0].is_empty())] = at..out.len(),
                            k if HEAD.contains(&k) => usual = false,
                            _ => {}
                        }
                    }
                    out.push(b'}');
                }
            }
            hashes.push(hash_text(&out[from..]));
            items.push(ItemText { at: from..out.len(), cuts, words, usual });
            out.push(b',');
        }
        Part { text: String::from_utf8(out).expect("JSON is UTF-8"), items, hash: hashes }
    })
}

/// An item's hash and its name's, and where its row is.
type OldRows = Vec<(u64, u32, u32, u32)>;

fn stamp(m: &Metadata) -> Option<(u64, SystemTime)> {
    Some((m.len(), m.modified().ok()?))
}

/// A day file's rows, in its order.
fn old_rows(before: &str) -> OldRows {
    let list = scan::list(before).unwrap_or_else(|| rows(before).unwrap_or_default().iter().map(|r| r.get()).collect());
    let base = before.as_ptr() as usize;
    spread(&list, 2000, |r| {
        let row = serde_json::from_str::<&RawValue>(r).ok().and_then(fields::<Row>);
        let (id, name) = row.map_or((0, 0), |row| (row.id(), hash(&shown(row.name))));
        (id, name, (r.as_ptr() as usize - base) as u32, r.len() as u32)
    })
}

fn day_file(dir: &Path, date: &str) -> PathBuf {
    dir.join("daily").join(format!("{date}.json"))
}

fn prefetch<T>(at: &T) {
    #[cfg(target_arch = "x86_64")]
    // SAFETY: only a hint, and a place that is there.
    unsafe {
        std::arch::x86_64::_mm_prefetch(std::ptr::from_ref(at).cast(), std::arch::x86_64::_MM_HINT_T0)
    }
    #[cfg(not(target_arch = "x86_64"))]
    let _ = at;
}

/// What a save adds to: waited for while another program has it. An error is no
/// empty day, so nothing is ever written over one that couldn't be read.
fn read_kept(file: &Path) -> Result<Option<Vec<u8>>, String> {
    woke_base::file::read(file).map_err(|e| super::node::said(&e, "open", Some(file), None))
}

/// None is read the ordinary way.
fn map(file: &Path) -> Option<Mmap> {
    // SAFETY: a day's file is only ever replaced by a new one, never written
    // to or cut short, by this app and by today's.
    unsafe { Mmap::map(&File::open(file).ok()?) }.ok()
}

impl Market {
    pub fn new(root: PathBuf, game: Game) -> Self {
        Market { root, game, writing: Turns::default(), last: Mutex::default(), written: Mutex::default(), index: RwLock::default(), lines: Mutex::default(), asked: Mutex::default() }
    }

    fn league(&self, league: &Value) -> Result<(String, PathBuf), String> {
        let l = league.as_str().filter(|l| !l.is_empty()).ok_or("No league given.")?;
        Ok((l.to_string(), self.root.join(safe_name(l))))
    }

    /// Newest first.
    fn times(dir: &Path) -> Vec<f64> {
        let mut t: Vec<f64> = stems(&dir.join("snapshots"), ".json").iter().map(|n| woke_core::js::number(n)).filter(|n| n.is_finite()).collect();
        t.sort_by(|a, b| b.total_cmp(a));
        t
    }

    fn snapshot_file(dir: &Path, ts: f64) -> PathBuf {
        dir.join("snapshots").join(format!("{}.json", woke_net::js::num(ts)))
    }

    /// A snapshot as it was saved.
    fn snapshot(dir: &Path, ts: f64) -> Option<String> {
        checked(std::fs::read(Self::snapshot_file(dir, ts)).ok()?)
    }

    fn save(&self, snap: &Value, daily: Option<&Vec<Value>>) -> Result<(), String> {
        let _one = self.writing.wait();
        let (league, dir) = self.league(&snap["league"])?;
        let ts = snap["ts"].as_f64().ok_or("The prices have no time.")?;
        let day = utc_date(ts);
        // An odd one is written, and has no rows.
        let list = snap["items"].as_array();
        let parts = items_text(list.map_or(&[], |l| l));
        let key = prices_key(&text(&snap["divine"]), parts.iter().flat_map(|p| p.hash.iter().copied()));
        // Every start sends the prices it has again: those get their snapshot,
        // and the day's rows, which wouldn't change, are left alone.
        let last = self.last.lock().anyway().get(&league).cloned().or_else(|| {
            let prev = Self::snapshot(&dir, *Self::times(&dir).first()?)?;
            #[derive(Deserialize)]
            struct Snap<'a> {
                #[serde(borrow, default)]
                divine: Option<&'a RawValue>,
                #[serde(borrow)]
                items: &'a RawValue,
                ts: f64,
            }
            let s: Snap = serde_json::from_str(&prev).ok()?;
            let items = scan::list(s.items.get())?;
            Some((prices_key(s.divine.map_or("null", RawValue::get), items.iter().map(|i| hash_text(i.as_bytes()))), utc_date(s.ts)))
        });
        // Day rows first, so that a snapshot on disk always has its day's.
        if last != Some((key, day.clone())) {
            let head = row_head(snap, &day);
            let rows = match daily {
                Some(rows) => rows.iter().map(|r| Fresh::new(r, word(r, "date"), RowText::Whole(text(r)))).collect(),
                None => day_rows(snap, &day, &head, &parts),
            };
            self.save_days(&league, &dir, rows)?;
        }
        write_by(&Self::snapshot_file(&dir, ts), |f| {
            let mut before = "{";
            for (k, v) in snap.as_object().into_iter().flatten() {
                write!(f, "{before}{}:", text(k))?;
                before = ",";
                if k != "items" || list.is_none() {
                    f.write_all(text(v).as_bytes())?;
                    continue;
                }
                f.write_all(b"[")?;
                let last = parts.iter().rposition(|p| !p.text.is_empty());
                for (i, p) in parts.iter().enumerate() {
                    let end = p.text.len() - usize::from(Some(i) == last);
                    f.write_all(&p.text.as_bytes()[..end])?;
                }
                f.write_all(b"]")?;
            }
            f.write_all(b"}")
        })?;
        for name in stems(&dir.join("snapshots"), ".json") {
            if woke_core::js::number(&name) < ts - KEEP {
                remove(&dir.join("snapshots").join(format!("{name}.json")))?;
            }
        }
        self.last.lock().anyway().insert(league, (key, day));
        Ok(())
    }

    /// Puts rows into their days: the newest of an item counts.
    fn save_days(&self, league: &str, dir: &Path, fresh: Vec<Fresh>) -> Result<(), String> {
        let mut by_date: Vec<(String, Vec<Fresh>)> = vec![];
        if let Some(first) = fresh.first().filter(|f| fresh.iter().all(|r| r.date == f.date)) {
            by_date.push((first.date.to_string(), fresh));
        } else {
            for r in fresh {
                match by_date.iter_mut().find(|(d, _)| *d == r.date) {
                    Some((_, list)) => list.push(r),
                    None => by_date.push((r.date.to_string(), vec![r])),
                }
            }
        }
        for (date, fresh) in by_date {
            let file = dir.join("daily").join(format!("{}.json", safe_name(&date)));
            // Taken: a save that fails leaves nothing known.
            let known = self.written.lock().anyway().remove(league).filter(|w| w.date == date);
            let (before, old, all_new) = match known.and_then(|w| Self::still(&file, w, &fresh)) {
                Some(known) => known,
                None => {
                    // A day that can't be read right now is an error, not
                    // rewritten with only these rows.
                    let before = match read_kept(&file)? {
                        None => String::new(),
                        Some(b) => match checked(b) {
                            Some(t) => t,
                            None => {
                                read_strict(&file)?;
                                String::new()
                            }
                        },
                    };
                    let old = old_rows(&before);
                    (before, old, false)
                }
            };
            // Each row of the new file: one of `old`, or, behind those, of `fresh`.
            let mut out: Vec<u32> = Vec::with_capacity(old.len().max(fresh.len()));
            let id = |i: u32| old.get(i as usize).map_or_else(|| fresh[i as usize - old.len()].id, |r| r.0);
            if all_new {
                out.extend(0..fresh.len() as u32);
            } else {
                let mut at: HashMap<u64, usize, FixedState> = HashMap::with_capacity_and_hasher(old.len().max(fresh.len()), FixedState::with_seed(4));
                for i in 0..(old.len() + fresh.len()) as u32 {
                    match at.entry(id(i)) {
                        Entry::Occupied(e) => out[*e.get()] = i,
                        Entry::Vacant(e) => {
                            e.insert(out.len());
                            out.push(i);
                        }
                    }
                }
            }
            let mut rows: OldRows = Vec::with_capacity(out.len());
            let mut end = 0;
            for &i in &out {
                let (id, name, len) = match old.get(i as usize) {
                    Some(r) => (r.0, r.1, r.3),
                    None => {
                        let r = &fresh[i as usize - old.len()];
                        (r.id, r.name, r.text.len() as u32)
                    }
                };
                rows.push((id, name, end + 1, len));
                end += len + 1;
            }
            let len = u64::from(end.max(1)) + 1;
            let day = |f: &mut dyn Write| -> io::Result<()> {
                let mut between: &[u8] = b"[";
                for &i in &out {
                    f.write_all(between)?;
                    between = b",";
                    match old.get(i as usize) {
                        Some(&(_, _, from, len)) => f.write_all(&before.as_bytes()[from as usize..(from + len) as usize])?,
                        None => fresh[i as usize - old.len()].text.each(|t| f.write_all(t.as_bytes()))?,
                    }
                }
                f.write_all(if out.is_empty() { b"[]" } else { b"]" })
            };
            // Nobody reads rows by their old places meanwhile.
            let mut known = self.index.write().anyway();
            let mut held = known.get_mut(league).and_then(|l| l.get_mut(&date));
            // Windows won't replace a file that is mapped.
            let mended = held.as_ref().is_some_and(|d| matches!(d.text, DayText::Mended(_)));
            if let Some(d) = held.as_mut().filter(|_| !mended) {
                d.text = DayText::Read;
            }
            let written = write_by(&file, |f| day(f));
            // The old file still, and mended: its rows stay with that text.
            if let Some(d) = held.as_mut().filter(|_| !mended || written.is_ok()) {
                d.text = map(&file).map_or(DayText::Read, DayText::File);
            }
            written?;
            let mut asked = self.asked.lock().anyway();
            *asked = Asked { saves: asked.saves + 1, ..Asked::default() };
            drop(asked);
            if let Some(d) = held {
                d.rows = rows.iter().map(|r| (r.1, r.2, r.3)).collect();
                d.rows.sort_unstable();
            }
            drop(known);
            if let Some(stamp) = std::fs::metadata(&file).ok().and_then(|m| stamp(&m)).filter(|s| s.0 == len) {
                self.written.lock().anyway().insert(league.into(), Written { date, file: stamp, rows });
            }
        }
        Ok(())
    }

    /// The rows of the day this app wrote last, when its file is still that one
    /// and can be read. Its text too, unless (true) `fresh` has all of them anew.
    fn still(file: &Path, w: Written, fresh: &[Fresh]) -> Option<(String, OldRows, bool)> {
        let mut open = File::open(file).ok()?;
        let same = |f: &File| f.metadata().ok().and_then(|m| stamp(&m)) == Some(w.file);
        if !same(&open) {
            return None;
        }
        let replaced = w.rows.len() == fresh.len() && w.rows.iter().zip(fresh).all(|(a, b)| a.0 == b.id);
        if replaced {
            // One byte: a file that is locked says so only when read.
            open.read_exact(&mut [0]).ok()?;
            return Some((String::new(), vec![], true));
        }
        let mut before = String::with_capacity(w.file.0 as usize + 1);
        open.read_to_string(&mut before).ok()?;
        (before.len() as u64 == w.file.0).then_some((before, w.rows, false))
    }

    /// Knows where these days' rows are, then looks with that.
    fn days<T>(&self, league: &str, dir: &Path, dates: &[String], look: impl FnOnce(&BTreeMap<String, Day>) -> T) -> T {
        let missing: Vec<&String> = {
            let known = self.index.read().anyway();
            let days = known.get(league);
            dates.iter().filter(|d| !days.is_some_and(|l| l.contains_key(*d))).collect()
        };
        if !missing.is_empty() {
            // Held for reading, so no save changes a file between its reading
            // and its place in the index.
            let _one = self.writing.wait();
            let found = spread(&missing, 1, |d| {
                let file = day_file(dir, d);
                let map = map(&file);
                let day = match map.as_deref().and_then(|m| std::str::from_utf8(m).ok()) {
                    Some(text) => Day { rows: index(text)?, text: DayText::File(map?) },
                    None => {
                        let bytes = std::fs::read(&file).ok()?;
                        let whole = std::str::from_utf8(&bytes).is_ok();
                        let text = checked(bytes)?;
                        Day { rows: index(&text)?, text: if whole { DayText::Read } else { DayText::Mended(text) } }
                    }
                };
                Some(((*d).clone(), day))
            });
            self.index.write().anyway().entry(league.to_string()).or_default().extend(found.into_iter().flatten());
        }
        let known = self.index.read().anyway();
        look(known.get(league).unwrap_or(&BTreeMap::new()))
    }

    /// An item's row of every day, oldest first.
    fn item(&self, args: &Value) -> Result<Out, String> {
        let (league, dir) = self.league(&args["league"])?;
        let (Some(kind), Some(name), Some(variant)) = (args["type"].as_str(), args["name"].as_str(), args["variant"].as_str()) else {
            return Ok(json!([]).into());
        };
        let item = [&*league, kind, name, variant].map(str::to_string);
        let (saves, dates) = {
            let asked = self.asked.lock().anyway();
            if let Some(t) = asked.answers.get(&item) {
                return Ok(Out::Text(t.clone()));
            }
            (asked.saves, asked.dates.get(&league).cloned())
        };
        let dates = dates.unwrap_or_else(|| Arc::new(stems(&dir.join("daily"), ".json")));
        // As the app writes them: no need to take such a row apart.
        let plain = [("type", kind), ("name", name), ("variant", variant)].map(|(k, v)| format!("\"{k}\":{}", text(&v))).join(",");
        let (plain, date_key) = (Finder::new(&plain), Finder::new("\"date\":\""));
        let h = hash(name);
        // One text for all, and where each day's row is in it.
        let mut all = String::from("[");
        let mut found: Vec<(Cow<str>, Range<usize>)> = Vec::with_capacity(dates.len());
        self.days(&league, &dir, &dates, |days| {
            let days: Vec<(&String, &Day)> = dates.iter().filter_map(|d| Some((d, days.get(d)?))).collect();
            days.iter().for_each(|(_, day)| day.soon(h));
            days.iter().for_each(|(_, day)| day.of(h).take(4).for_each(|at| day.row_soon(at)));
            for (date, day) in days {
                let mut put = |date, t: &str| {
                    if !found.is_empty() {
                        all.push(',');
                    }
                    found.push((date, all.len()..all.len() + t.len()));
                    all.push_str(t);
                };
                day.find(|| day_file(&dir, date), day.of(h), |t| {
                    let dated = |at: usize| t[at..].strip_prefix(&**date).is_some_and(|d| d.starts_with('"'));
                    if plain.find(t.as_bytes()).is_some() && date_key.find(t.as_bytes()).is_some_and(|at| dated(at + date_key.needle().len())) {
                        put(Cow::Borrowed(date), t);
                        return Some(());
                    }
                    let row: Row = serde_json::from_str(t).ok()?;
                    let same = string(row.kind)? == kind && string(row.name)? == name && string(row.variant)? == variant;
                    same.then(|| put(Cow::Owned(shown(row.date).into_owned()), t))
                });
            }
        });
        all.push(']');
        if !found.is_sorted_by(|a, b| a.0 <= b.0) {
            found.sort_by(|a, b| a.0.cmp(&b.0));
            all = format!("[{}]", found.iter().map(|f| &all[f.1.clone()]).collect::<Vec<_>>().join(","));
        }
        let mut asked = self.asked.lock().anyway();
        if asked.saves == saves {
            if asked.answers.len() >= ASKED {
                asked.answers.clear();
            }
            asked.answers.insert(item, all.clone());
            asked.dates.insert(league, dates);
        }
        Ok(Out::Text(all))
    }

    /// The named items' chaos prices on the saved days of a window.
    fn daily_prices(&self, args: &Value) -> Result<Out, String> {
        let (league, dir) = self.league(&args["league"])?;
        let before = args["before"].as_str().unwrap_or("undefined");
        let from = window_start(before, crate::number(args.get("days")));
        let mut dates: Vec<String> = stems(&dir.join("daily"), ".json").into_iter().filter(|d| d.as_str() < before && *d >= from).collect();
        dates.sort();
        let asked = dates.clone();
        let want: HashSet<&str> = args["names"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        let mut out = Map::new();
        self.days(&league, &dir, &asked, |days| {
            // A day that can't be read is no day.
            dates.retain(|d| days.contains_key(d));
            let found = spread(&dates, 4, |date| {
                let day = &days[date];
                let mut places: Vec<(u32, u32)> = want.iter().flat_map(|name| day.of(hash(name))).collect();
                places.sort_unstable();
                places.dedup();
                let mut out = vec![];
                day.find(|| day_file(&dir, date), places.into_iter(), |t| -> Option<()> {
                    let row = serde_json::from_str::<Row>(t).ok()?;
                    let chaos = num(row.chaos).filter(|c| *c > 0.)?;
                    string(row.name).filter(|n| want.contains(&**n))?;
                    out.push((row.key(), chaos));
                    None
                });
                out
            });
            for (i, (key, chaos)) in found.into_iter().enumerate().flat_map(|(i, l)| l.into_iter().map(move |r| (i, r))) {
                let line = out.entry(key).or_insert_with(|| Value::Array(vec![Value::Null; dates.len()]));
                line[i] = json!(chaos);
            }
        });
        Ok(json!({ "dates": dates, "rows": out }).into())
    }

    fn day(&self, args: &Value) -> Result<Out, String> {
        let (league, dir) = self.league(&args["league"])?;
        let date = woke_net::js::text(&args["date"]);
        let bytes = std::fs::read(dir.join("daily").join(format!("{}.json", safe_name(&date)))).ok();
        // One in the index has been checked.
        let known = self.index.read().anyway().get(&league).is_some_and(|l| l.contains_key(&date));
        let text = bytes.and_then(|b| if known { String::from_utf8(b).ok() } else { checked(b) });
        Ok(Out::Text(text.filter(|t| t.trim_start().starts_with('[')).unwrap_or_else(|| "[]".into())))
    }

    fn series(&self, args: &Value) -> Result<Out, String> {
        let own = self.own_series(args)?;
        // Every price there is: also those of the hours the app was closed.
        let shared = (args["every"] == true).then(|| woke_net::prices::hours::kept(self.root.parent()?, self.game == Game::Poe2)).flatten();
        let Some(hours) = shared.filter(|h| args["league"] == h.league.as_str()) else { return Ok(own.into()) };
        let names: Option<Vec<&str>> = args["names"].as_array().filter(|n| !n.is_empty()).map(|n| n.iter().filter_map(Value::as_str).collect());
        let now = now_ms() as f64;
        Ok(hours.fill(own, args["type"].as_str().unwrap_or(""), names.as_deref(), now - crate::number(args.get("span")) - NEAR, now).into())
    }
    fn own_series(&self, args: &Value) -> Result<Value, String> {
        let (league, dir) = self.league(&args["league"])?;
        let (times, now, span) = (Self::times(&dir), now_ms() as f64, crate::number(args.get("span")));
        let wanted = if args["every"] == true {
            times.into_iter().rev().filter(|t| *t >= now - span - NEAR && *t <= now).collect()
        } else {
            pick_times(&times, now, span, args.get("points").filter(|p| !p.is_null()).map(|p| crate::number(Some(p))))
        };
        if wanted.is_empty() {
            return Ok(json!({ "times": [], "rows": {} }));
        }
        let mut lines = self.lines.lock().anyway();
        let prices = lines.entry(league).or_default();
        let missing: Vec<i64> = wanted.iter().map(|t| *t as i64).filter(|t| !prices.snaps.contains_key(t)).collect();
        let read = spread(&missing, 1, |&ts| {
            let bytes = std::fs::read(Self::snapshot_file(&dir, ts as f64)).ok()?;
            let text = utf8(bytes);
            let list = Prices::read(&text)?;
            Some((text, list))
        });
        for (ts, (text, list)) in missing.into_iter().zip(read).filter_map(|(ts, r)| Some((ts, r?))) {
            prices.add(ts, &text, list);
        }
        prices.trim(&wanted);
        let names: Option<HashSet<&str>> = args["names"].as_array().filter(|n| !n.is_empty()).map(|n| n.iter().filter_map(Value::as_str).collect());
        Ok(prices.series(args["type"].as_str().unwrap_or(""), &wanted, names))
    }

    /// Down to the day rows, for every league: one no longer played kept
    /// hundreds of files. The newest snapshot stays, those the movers compare
    /// it with, and a day's last when that day has no rows.
    pub fn trim(&self, now: i64) -> usize {
        let mut removed = 0;
        for folder in names(&self.root) {
            let dir = self.root.join(folder);
            if !dir.is_dir() {
                continue;
            }
            let _one = self.writing.wait();
            let times = Self::times(&dir);
            let Some(&newest) = times.first() else { continue };
            let days: HashSet<String> = stems(&dir.join("daily"), ".json").into_iter().collect();
            let mut points = HashSet::from([utc_date(newest)]);
            let movers = MOVERS.map(|span| newest_by(&times, newest - span));
            for &ts in &times[1..] {
                let day = utc_date(ts);
                if ts >= now as f64 - KEEP || movers.contains(&Some(ts)) {
                    points.insert(day);
                } else if !days.contains(&day) && points.insert(day) {
                    // Newest first: the first one met is the day's last.
                } else if remove(&Self::snapshot_file(&dir, ts)).is_ok() {
                    removed += 1;
                }
            }
        }
        removed
    }

    fn import(&self, args: &Value) -> Result<(), String> {
        let mut by_league: Vec<(&Value, Vec<&Value>)> = vec![];
        for r in args["daily"].as_array().into_iter().flatten() {
            match by_league.iter_mut().find(|(l, _)| **l == r["league"]) {
                Some((_, list)) => list.push(r),
                None => by_league.push((&r["league"], vec![r])),
            }
        }
        for (league, list) in by_league {
            let _one = self.writing.wait();
            let (league, dir) = self.league(league)?;
            // Rows already in files are newer: they stay.
            let mut known: HashMap<String, HashSet<u64>> = HashMap::new();
            let mut fresh: Vec<Fresh> = vec![];
            for r in list {
                let r = Fresh::new(r, word(r, "date"), RowText::Whole(text(r)));
                let ids = match known.entry(r.date.to_string()) {
                    Entry::Occupied(e) => e.into_mut(),
                    Entry::Vacant(e) => {
                        // One that can't be read now ends the import, which is done again later.
                        let text = read_kept(&day_file(&dir, &safe_name(&r.date)))?.and_then(checked).unwrap_or_default();
                        e.insert(table(&text).iter().map(Row::id).collect())
                    }
                };
                if !ids.contains(&r.id) { fresh.push(r) }
            }
            if !fresh.is_empty() {
                self.save_days(&league, &dir, fresh)?;
            }
        }
        for s in args["snapshots"].as_array().into_iter().flatten() {
            let (_, dir) = self.league(&s["league"])?;
            let file = Self::snapshot_file(&dir, s["ts"].as_f64().ok_or("The prices have no time.")?);
            if !file.exists() {
                write(&file, &text(s))?;
            }
        }
        Ok(())
    }

    pub fn answer(&self, op: &str, args: &Value) -> Option<Result<Out, String>> {
        let mark = self.root.join("imported-from-indexeddb");
        let yes = |r: Result<(), String>| r.map(|_| json!(true).into());
        Some(match op {
            "market-save" => yes(self.save(&args["snapshot"], args["daily"].as_array())),
            "market-latest" => self.league(&args["league"]).map(|(_, dir)| {
                let count = crate::number(args.get("count"));
                let count = if count.is_nan() || count == 0. { 1. } else { count.max(1.) };
                let list: Vec<String> = Self::times(&dir).into_iter().take(count as usize).filter_map(|t| Self::snapshot(&dir, t)).collect();
                Out::Text(format!("[{}]", list.join(",")))
            }),
            "market-at" => self.league(&args["league"]).map(|(_, dir)| {
                let at = newest_by(&Self::times(&dir), crate::number(args.get("ts")));
                Out::Text(at.and_then(|t| Self::snapshot(&dir, t)).unwrap_or_else(|| "null".into()))
            }),
            "market-series" => self.series(args),
            "market-daily-date" => self.day(args),
            "market-daily-item" => self.item(args),
            "market-daily-prices" => self.daily_prices(args),
            "market-daily-all" => self.league(&args["league"]).map(|(_, dir)| {
                let days = stems(&dir.join("daily"), ".json").into_iter().filter_map(|d| checked(std::fs::read(dir.join("daily").join(format!("{d}.json"))).ok()?));
                let inside: Vec<String> = days.filter_map(|t| Some(t.trim().strip_prefix('[')?.strip_suffix(']')?.trim().to_string())).filter(|t| !t.is_empty()).collect();
                Out::Text(format!("[{}]", inside.join(",")))
            }),
            // The old history is PoE 1's: PoE 2's market starts empty.
            "market-import-status" => Ok(json!({ "imported": self.game != Game::Poe1 || mark.exists() }).into()),
            "market-import" => yes(self.import(args)),
            "market-import-done" => yes(write(&mark, &iso(now_ms()))),
            _ => return None,
        })
    }
}

/// What a day's row starts with.
const HEAD: [&str; 4] = ["league", "date", "divine", "ts"];

/// The fields that the item, or else the snapshot, has of `HEAD`. One that isn't
/// there isn't written.
fn head_fields(snap: &Value, date: &str, item: &Value) -> Vec<String> {
    let day = json!(date);
    let of = |k: &&str| item.get(*k).or(if *k == "date" { Some(&day) } else { snap.get(*k) }).map(|v| format!("{}:{}", text(k), text(v)));
    HEAD.iter().filter_map(of).collect()
}

/// What the usual item's row starts with.
fn row_head(snap: &Value, date: &str) -> String {
    format!("{{{}", head_fields(snap, date, &Value::Null).join(","))
}

/// A row per item for the snapshot's UTC day: `{ league, date, divine, ts,
/// ...item }` without d1 and d7. Most of it is the item's text as it stands.
fn day_rows<'a>(snap: &Value, date: &'a str, head: &'a str, parts: &'a [Part]) -> Vec<Fresh<'a>> {
    let places = parts.iter().flat_map(|p| p.items.iter().map(|i| Place(&p.text, i)));
    let list: Vec<(&Value, Place)> = snap["items"].as_array().map_or(&[][..], |l| l).iter().zip(places).collect();
    spread(&list, 2000, |(item, place)| {
        if place.1.usual {
            return Fresh::of(item, date, head, *place);
        }
        let own = item.as_object().into_iter().flatten().filter(|(k, _)| !HEAD.contains(&k.as_str()) && !matches!(k.as_str(), "d1" | "d7"));
        let all: Vec<String> = head_fields(snap, date, item).into_iter().chain(own.map(|(k, v)| format!("{}:{}", text(k), text(v)))).collect();
        let date = item.get("date").map_or(date.into(), |_| Cow::Owned(word(item, "date").into_owned()));
        Fresh::new(item, date, RowText::Whole(format!("{{{}}}", all.join(","))))
    })
}

/// The snapshots a line over the last `span` ms is drawn from: the nearest to
/// each evenly spaced moment. None when no snapshot is near the start.
fn pick_times(times: &[f64], now: f64, span: f64, points: Option<f64>) -> Vec<f64> {
    if !span.is_finite() {
        return vec![];
    }
    let tol = NEAR.min(span / 6.);
    let n = woke_core::js::round(points.unwrap_or(woke_core::js::round(span / (HOUR / 2.)) + 1.)).clamp(2., 13.);
    let mut out: Vec<f64> = vec![];
    for i in 0..if n.is_nan() { 0 } else { n as usize } {
        let target = now - span + (span * i as f64) / (n - 1.);
        let mut best: Option<f64> = None;
        for &t in times.iter().rev() {
            if (t - target).abs() <= tol && best.is_none_or(|b| (t - target).abs() < (b - target).abs()) {
                best = Some(t);
            }
        }
        match best {
            None if i == 0 => return vec![],
            Some(b) if out.last().is_none_or(|&l| b > l) => out.push(b),
            _ => {}
        }
    }
    out
}

/// A league's prices per snapshot, as numbers only.
#[derive(Default)]
struct Prices {
    /// Where an item's price is, by the hash of its type, name and variant.
    at: HashMap<u64, usize>,
    by_type: HashMap<String, Vec<(String, usize)>>,
    snaps: BTreeMap<i64, Vec<f32>>,
}

/// Three days of half hours.
const KEPT_SNAPS: usize = 160;

impl Prices {
    /// A snapshot's prices, by what they are of.
    fn read(snapshot: &str) -> Option<Vec<(u64, f32)>> {
        Some(Self::items(snapshot)?.iter().filter_map(|it| {
            let (id, _, _, chaos) = Self::item(it)?;
            Some((id, chaos))
        }).collect())
    }

    fn items(snapshot: &str) -> Option<Vec<Row<'_>>> {
        #[derive(Deserialize)]
        struct Snap<'a> {
            #[serde(borrow, default)]
            items: Option<&'a RawValue>,
        }
        #[derive(Deserialize)]
        struct Usual<'a> {
            #[serde(borrow)]
            items: Vec<Row<'a>>,
        }
        if let Ok(s) = serde_json::from_str::<Usual>(snapshot) {
            return Some(s.items);
        }
        serde_json::from_str::<Snap>(snapshot).ok()?.items.map(RawValue::get).filter(|l| l.starts_with('[')).map(table)
    }

    /// Its id, type, "name\0variant" and price.
    fn item<'a>(it: &Row<'a>) -> Option<(u64, Cow<'a, str>, [Cow<'a, str>; 2], f32)> {
        let (kind, name, chaos) = (string(it.kind)?, string(it.name)?, num(it.chaos)?);
        let variant = string(it.variant).unwrap_or_default();
        Some((hash64(&[&kind, &name, &variant]), kind, [name, variant], chaos as f32))
    }

    fn add(&mut self, ts: i64, snapshot: &str, list: Vec<(u64, f32)>) {
        // Items not seen before: their names, in the snapshot's order.
        if list.iter().any(|(id, _)| !self.at.contains_key(id)) {
            for (id, kind, names, _) in Self::items(snapshot).iter().flatten().filter_map(Self::item) {
                let next = self.at.len();
                if let Entry::Vacant(e) = self.at.entry(id) {
                    e.insert(next);
                    self.by_type.entry(kind.into_owned()).or_default().push((names.join("\0"), next));
                }
            }
        }
        let mut prices = vec![f32::NAN; self.at.len()];
        for (id, chaos) in list {
            prices[self.at[&id]] = chaos;
        }
        self.snaps.insert(ts, prices);
    }

    /// The oldest go that the line being drawn doesn't use.
    fn trim(&mut self, in_use: &[f64]) {
        let over = self.snaps.len().saturating_sub(KEPT_SNAPS);
        let spare: Vec<i64> = self.snaps.keys().copied().filter(|t| !in_use.contains(&(*t as f64))).take(over).collect();
        for t in spare {
            self.snaps.remove(&t);
        }
    }

    fn series(&self, kind: &str, times: &[f64], names: Option<HashSet<&str>>) -> Value {
        let used: Vec<i64> = times.iter().map(|t| *t as i64).filter(|t| self.snaps.contains_key(t)).collect();
        let snaps: Vec<&Vec<f32>> = used.iter().map(|t| &self.snaps[t]).collect();
        let mut out = Map::new();
        for (key, at) in self.by_type.get(kind).into_iter().flatten() {
            if names.as_ref().is_some_and(|n| !n.contains(key.split('\0').next().unwrap_or(""))) {
                continue;
            }
            let line: Vec<Option<f32>> = snaps.iter().map(|s| s.get(*at).copied().filter(|v| !v.is_nan())).collect();
            if line.iter().any(Option::is_some) {
                out.insert(key.clone(), line.into_iter().map(|v| v.map_or(Value::Null, |v| json!(f64::from(v)))).collect());
            }
        }
        json!({ "times": used, "rows": out })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// testing/main/market-store.test.ts: what is left of an old league.
    #[test]
    fn old_snapshots_go_but_for_the_points_that_count() {
        let kept = std::env::temp_dir().join(format!("woke-market-{}", std::process::id()));
        let m = Market::new(kept.clone(), Game::Poe1);
        let (h, d0) = (3_600_000i64, 1_794_009_600_000i64);
        let times: Vec<i64> = (0..3).flat_map(|d| [1, 6, 12, 20].map(|x| d0 + d * 24 * h + x * h)).collect();
        for t in &times {
            write(&kept.join(format!("Old/snapshots/{t}.json")), "{}").unwrap();
        }
        for d in [0, 2] {
            write(&kept.join(format!("Old/daily/{}.json", utc_date((d0 + d * 24 * h) as f64))), "[]").unwrap();
        }
        assert_eq!(m.trim(d0 + 11 * 24 * h), times.len() - 3);
        let mut left = Market::times(&kept.join("Old"));
        left.reverse();
        assert_eq!(left, [times[7], times[10], times[11]].map(|t| t as f64));
        let _ = std::fs::remove_dir_all(kept);
    }

    /// A price line asks for every one there is, also when none is a whole day old.
    #[test]
    fn every_saved_time_of_the_span_is_in_the_line() {
        let kept = std::env::temp_dir().join(format!("woke-market-every-{}", std::process::id()));
        let m = Market::new(kept.clone(), Game::Poe2);
        let now = now_ms() as i64;
        let ago = [80, 30, 20, 19, 2, 1].map(|h| now - h * 3_600_000);
        for (i, ts) in ago.iter().enumerate() {
            let snap = json!({ "league": "L", "ts": ts, "divine": 1, "items": [{ "type": "T", "name": "a", "variant": "", "chaos": i }] });
            m.answer("market-save", &json!({ "snapshot": snap })).unwrap().unwrap();
        }
        let said: Value = serde_json::from_str(&m.answer("market-series", &json!({ "league": "L", "type": "T", "span": DAY, "names": ["a"], "every": true })).unwrap().unwrap().text()).unwrap();
        assert_eq!(said, json!({ "times": ago[2..], "rows": { "a\0": [2, 3, 4, 5] } }));
        let _ = std::fs::remove_dir_all(kept);
    }

    /// Saves one after the other write the days that an app started anew for
    /// each would, also when somebody else changed the file in between.
    #[test]
    fn what_it_wrote_last_is_no_shortcut_past_the_file() {
        let base = std::env::temp_dir().join(format!("woke-market-days-{}", std::process::id()));
        let day = |k: &Path| k.join("L/daily/2026-11-07.json");
        let item = |name: &str, chaos: f64| json!({ "type": "T", "name": name, "variant": "", "d1": 1, "chaos": chaos, "d7": 2, "x": "a,b" });
        let snap = |n: i64, items: Value| json!({ "snapshot": { "league": "L", "ts": 1_794_009_600_000i64 + n, "divine": 100 + n, "items": items } });
        let odd = json!({ "type": "T", "name": "own", "variant": "", "ts": 5, "chaos": 1 });
        let steps: Vec<(Value, Option<&str>)> = vec![
            (json!([item("a", 1.), item("b", 2.), item("c", 3.)]), None),
            (json!([item("a", 1.5), item("b", 2.5), item("c", 3.5)]), None),
            (json!([item("c", 4.), item("a", 4.), item("d", 4.), item("d", 5.)]), None),
            (json!([item("b", 6.), odd, "x"]), None),
            (json!([item("a", 7.)]), Some(r#"[{"type":"T","name":"theirs","variant":""},{"type":"T","name":"a","variant":""},{"type":"T","name":"a","variant":""}]"#)),
            (json!([item("a", 8.), item("b", 8.)]), Some("{half")),
            (json!([]), None),
            (json!([item("b", 9.)]), Some("[]")),
        ];
        let kept = ["one", "anew"].map(|n| base.join(n));
        let one = Market::new(kept[0].clone(), Game::Poe1);
        for (n, (items, theirs)) in steps.into_iter().enumerate() {
            if let Some(t) = theirs {
                std::thread::sleep(std::time::Duration::from_millis(20));
                kept.iter().for_each(|k| std::fs::write(day(k), t).unwrap());
            }
            let args = snap(n as i64, items);
            assert_eq!(one.answer("market-save", &args).unwrap().map(Out::text), Ok("true".into()));
            Market::new(kept[1].clone(), Game::Poe1).answer("market-save", &args).unwrap().unwrap();
            let [a, b] = [&kept[0], &kept[1]].map(|k| std::fs::read_to_string(day(k)).unwrap());
            assert_eq!(a, b, "save {n}");
            if n == 2 {
                let rows: Vec<Value> = serde_json::from_str(&a).unwrap();
                let shown: Vec<_> = rows.iter().map(|r| format!("{}{}", r["name"].as_str().unwrap(), r["chaos"])).collect();
                assert_eq!(shown, ["a4", "b2.5", "c4", "d5"]);
                assert_eq!(rows[0], json!({ "league": "L", "date": "2026-11-07", "divine": 102, "ts": 1_794_009_600_002i64, "type": "T", "name": "a", "variant": "", "chaos": 4, "x": "a,b" }));
            }
        }
        // A day that can't be read is left as it is, also one just written.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let before = std::fs::read(day(&kept[0])).unwrap();
            let may = |mode| std::fs::set_permissions(day(&kept[0]), std::fs::Permissions::from_mode(mode)).unwrap();
            may(0);
            // Root may read anything.
            if File::open(day(&kept[0])).is_err() {
                assert!(one.answer("market-save", &snap(50, json!([item("b", 10.)]))).unwrap().is_err());
                let old = json!({ "daily": [{ "league": "L", "date": "2026-11-07", "type": "T", "name": "b", "variant": "", "chaos": 0 }] });
                assert!(one.answer("market-import", &old).unwrap().is_err());
                may(0o600);
                assert_eq!(std::fs::read(day(&kept[0])).unwrap(), before);
            }
        }
        let _ = std::fs::remove_dir_all(base);
    }

    /// A byte that isn't UTF-8 before a row doesn't move the row.
    #[test]
    fn a_day_with_a_bad_byte_keeps_its_rows() {
        let kept = std::env::temp_dir().join(format!("woke-market-byte-{}", std::process::id()));
        let row = |name: &str| format!(r#"{{"type":"T","name":"{name}","variant":"","date":"2026-11-07","chaos":5}}"#);
        let mut file = format!("[{},", row("caf")).into_bytes();
        let at = file.iter().rposition(|b| *b == b'f').unwrap();
        file.insert(at + 1, 0xe9);
        file.extend(format!("{}]", row("after")).bytes());
        std::fs::create_dir_all(kept.join("L/daily")).unwrap();
        std::fs::write(kept.join("L/daily/2026-11-07.json"), file).unwrap();
        let m = Market::new(kept.clone(), Game::Poe1);
        let args = json!({ "league": "L", "type": "T", "name": "after", "variant": "" });
        assert_eq!(m.answer("market-daily-item", &args).unwrap().map(Out::text), Ok(format!("[{}]", row("after"))));
        let prices = m.answer("market-daily-prices", &json!({ "league": "L", "before": "2026-11-08", "days": 3, "names": ["after"] })).unwrap().unwrap();
        assert_eq!(prices.value().unwrap()["rows"].as_object().unwrap().len(), 1);
        let _ = std::fs::remove_dir_all(kept);
    }
}
