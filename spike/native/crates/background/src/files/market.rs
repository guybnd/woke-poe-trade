//! Saved poe.ninja prices: a snapshot of every item about each half hour, kept
//! three days, and a row per item and day for good. Ported from
//! main/src/woke/market-store.ts and market-series.ts.
//!
//! Files are megabytes. An answer that is a whole file goes out as its text,
//! and the day rows are found by an index of 12 bytes a row in files the system
//! reads as they are needed, where today's app
//! keeps every row of the league in memory once any is asked for.
use super::{names, now_ms, read_strict, remove, safe_name, stems, write};
use crate::game::Game;
use crate::spread;
use crate::json::{Out, checked, fields, num, rows, shown, string, text, text_to, there};
use crate::time::{iso, utc_date};
use memchr::memmem::Finder;
use memmap2::Mmap;
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Map, Value, json};
use std::borrow::Cow;
use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};

const HOUR: f64 = 3_600_000.;
const DAY: f64 = 24. * HOUR;
const KEEP: f64 = 3. * DAY;
/// The short movers' spans, which compare the newest snapshot with older ones.
const MOVERS: [f64; 2] = [6. * HOUR, 24. * HOUR];

pub struct Market {
    root: PathBuf,
    game: Game,
    writing: Mutex<()>,
    /// The prices last saved per league, as a hash, and their UTC day.
    last: Mutex<HashMap<String, (u128, String)>>,
    /// Day rows by item name, per league and day. Read-locked while the files
    /// it points into are read.
    index: RwLock<HashMap<String, BTreeMap<String, Day>>>,
    lines: Mutex<HashMap<String, Prices>>,
    /// Histories lately asked for. Forgotten at every save.
    asked: Mutex<Asked>,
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
    map: Option<Mmap>,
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
struct Fresh {
    date: String,
    id: u64,
    name: u32,
    text: String,
}

impl Fresh {
    fn new(row: &Value, date: String, text: String) -> Self {
        let name = word(row, "name");
        Fresh { date, id: hash64(&[&word(row, "type"), &name, &word(row, "variant")]), name: hash(&name), text }
    }
}

/// The rows of a snapshot or a day: in one go, or one by one when something
/// among them isn't a row.
fn table(list: &str) -> Vec<Row<'_>> {
    serde_json::from_str(list).unwrap_or_else(|_| rows(list).unwrap_or_default().into_iter().filter_map(fields).collect())
}

fn hash64(words: &[&str]) -> u64 {
    let mut h = DefaultHasher::new();
    words.hash(&mut h);
    h.finish()
}

fn hash(s: &str) -> u32 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish() as u32
}

fn hash128(s: &[u8]) -> u128 {
    let half = |seed: u8| {
        let mut h = DefaultHasher::new();
        (seed, s).hash(&mut h);
        u128::from(h.finish())
    };
    half(1) << 64 | half(2)
}

fn prices_key(divine: &str, items: &str) -> u128 {
    // Megabytes: a few threads take a piece each.
    let pieces: Vec<&[u8]> = items.as_bytes().chunks(items.len() / 4 + 1).collect();
    let parts = spread(&pieces, 1, |p| hash128(p));
    hash128(format!("{divine}\0{parts:?}").as_bytes())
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
    let base = text.as_ptr() as usize;
    let mut out: Places = rows(text)?
        .iter()
        .map(|r| {
            let name = fields::<Row>(r).map_or(0, |row| hash(&shown(row.name)));
            (name, (r.get().as_ptr() as usize - base) as u32, r.get().len() as u32)
        })
        .collect();
    // Rows of one name stay in the file's order.
    out.sort_unstable();
    Some(out)
}

impl Day {
    fn new(rows: Places, file: &Path) -> Self {
        Day { rows, map: map(file) }
    }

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
        if let Some(row) = self.map.as_deref().and_then(|m| m.get(from as usize..(from + len) as usize)) {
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
        let read = if self.map.is_none() { std::fs::read(file()).ok() } else { None };
        let all = self.map.as_deref().or(read.as_deref())?;
        at.find_map(|(from, len)| each(std::str::from_utf8(all.get(from as usize..(from + len) as usize)?).ok()?))
    }
}

/// The text of a long list, by a few threads.
fn long(v: &Value) -> String {
    let Some(list) = v.as_array().filter(|l| l.len() > 1000) else { return text(v) };
    let parts: Vec<&[Value]> = list.chunks(list.len() / 4 + 1).collect();
    let parts = spread(&parts, 1, |p| text(p));
    let mut out = String::with_capacity(parts.iter().map(String::len).sum::<usize>() + 2);
    for p in &parts {
        out.push(if out.is_empty() { '[' } else { ',' });
        out.push_str(&p[1..p.len() - 1]);
    }
    out.push(']');
    out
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

/// None is read the ordinary way.
fn map(file: &Path) -> Option<Mmap> {
    // SAFETY: a day's file is only ever replaced by a new one, never written
    // to or cut short, by this app and by today's.
    unsafe { Mmap::map(&File::open(file).ok()?) }.ok()
}

impl Market {
    pub fn new(root: PathBuf, game: Game) -> Self {
        Market { root, game, writing: Mutex::default(), last: Mutex::default(), index: RwLock::default(), lines: Mutex::default(), asked: Mutex::default() }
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
        let _one = self.writing.lock().unwrap();
        let (league, dir) = self.league(&snap["league"])?;
        let ts = snap["ts"].as_f64().ok_or("The prices have no time.")?;
        let day = utc_date(ts);
        // Written once: megabytes.
        let items = long(&snap["items"]);
        let key = prices_key(&text(&snap["divine"]), &items);
        // Every start sends the prices it has again: those get their snapshot,
        // and the day's rows, which wouldn't change, are left alone.
        let last = self.last.lock().unwrap().get(&league).cloned().or_else(|| {
            let prev = Self::snapshot(&dir, *Self::times(&dir).first()?)?;
            #[derive(Deserialize)]
            struct Snap<'a> {
                #[serde(borrow, default)]
                divine: Option<&'a RawValue>,
                #[serde(borrow, default)]
                items: Option<&'a RawValue>,
                ts: f64,
            }
            let s: Snap = serde_json::from_str(&prev).ok()?;
            let raw = |r: Option<&RawValue>| r.map_or("null".to_string(), |r| r.get().to_string());
            Some((prices_key(&raw(s.divine), &raw(s.items)), utc_date(s.ts)))
        });
        // Day rows first, so that a snapshot on disk always has its day's.
        if last != Some((key, day.clone())) {
            let rows = match daily {
                Some(rows) => rows.iter().map(|r| Fresh::new(r, word(r, "date").into(), text(r))).collect(),
                None => day_rows(snap, &day),
            };
            self.save_days(&league, &dir, rows)?;
        }
        let mut whole = String::with_capacity(items.len() + 200);
        for (k, v) in snap.as_object().into_iter().flatten() {
            whole.push(if whole.is_empty() { '{' } else { ',' });
            whole.push_str(&text(&json!(k)));
            whole.push(':');
            if k == "items" { whole.push_str(&items) } else { whole.push_str(&text(v)) }
        }
        whole.push('}');
        write(&Self::snapshot_file(&dir, ts), &whole)?;
        for name in stems(&dir.join("snapshots"), ".json") {
            if woke_core::js::number(&name) < ts - KEEP {
                remove(&dir.join("snapshots").join(format!("{name}.json")))?;
            }
        }
        self.last.lock().unwrap().insert(league, (key, day));
        Ok(())
    }

    /// Puts rows into their days: the newest of an item counts.
    fn save_days(&self, league: &str, dir: &Path, fresh: Vec<Fresh>) -> Result<(), String> {
        let mut by_date: Vec<(String, Vec<Fresh>)> = vec![];
        for r in fresh {
            match by_date.iter_mut().find(|(d, _)| *d == r.date) {
                Some((_, list)) => list.push(r),
                None => by_date.push((r.date.clone(), vec![r])),
            }
        }
        for (date, fresh) in by_date {
            let file = dir.join("daily").join(format!("{}.json", safe_name(&date)));
            // A day that can't be read right now is an error, not rewritten
            // with only these rows.
            let before = match super::node::read(&file)? {
                None => String::new(),
                Some(b) => match checked(b) {
                    Some(t) => t,
                    None => {
                        read_strict(&file)?;
                        String::new()
                    }
                },
            };
            let old = rows(&before).unwrap_or_default();
            let ids = spread(&old, 2000, |r| fields::<Row>(r).map_or((0, 0), |row| (row.id(), hash(&shown(row.name)))));
            let new = fresh.iter().map(|r| ((r.id, r.name), &*r.text));
            let mut out: Vec<(u32, &str)> = Vec::with_capacity(old.len());
            let mut at: HashMap<u64, usize> = HashMap::with_capacity(old.len());
            for ((id, name), row) in ids.into_iter().zip(old.iter().map(|r| r.get())).chain(new) {
                match at.entry(id) {
                    Entry::Occupied(i) => out[*i.get()] = (name, row),
                    Entry::Vacant(e) => {
                        e.insert(out.len());
                        out.push((name, row));
                    }
                }
            }
            let mut day = String::with_capacity(out.iter().map(|r| r.1.len() + 1).sum::<usize>() + 2);
            let mut places: Places = Vec::with_capacity(out.len());
            for (name, row) in out {
                day.push(if day.is_empty() { '[' } else { ',' });
                places.push((name, day.len() as u32, row.len() as u32));
                day.push_str(row);
            }
            day.push_str(if day.is_empty() { "[]" } else { "]" });
            places.sort_unstable();
            // Nobody reads rows by their old places meanwhile.
            let mut known = self.index.write().unwrap();
            let mut held = known.get_mut(league).and_then(|l| l.get_mut(&date));
            // Windows won't replace a file that is mapped.
            if let Some(d) = &mut held {
                d.map = None;
            }
            let written = write(&file, &day);
            if let Some(d) = &mut held {
                d.map = map(&file);
            }
            written?;
            let mut asked = self.asked.lock().unwrap();
            *asked = Asked { saves: asked.saves + 1, ..Asked::default() };
            drop(asked);
            if let Some(d) = held {
                d.rows = places;
            }
        }
        Ok(())
    }

    /// Knows where these days' rows are, then looks with that.
    fn days<T>(&self, league: &str, dir: &Path, dates: &[String], look: impl FnOnce(&BTreeMap<String, Day>) -> T) -> T {
        let missing: Vec<&String> = {
            let known = self.index.read().unwrap();
            let days = known.get(league);
            dates.iter().filter(|d| !days.is_some_and(|l| l.contains_key(*d))).collect()
        };
        if !missing.is_empty() {
            // Held for reading, so no save changes a file between its reading
            // and its place in the index.
            let _one = self.writing.lock().unwrap();
            let found = spread(&missing, 1, |d| {
                let file = day_file(dir, d);
                let rows = index(&checked(std::fs::read(&file).ok()?)?)?;
                Some(((*d).clone(), Day::new(rows, &file)))
            });
            self.index.write().unwrap().entry(league.to_string()).or_default().extend(found.into_iter().flatten());
        }
        let known = self.index.read().unwrap();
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
            let asked = self.asked.lock().unwrap();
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
        let mut found: Vec<(Cow<str>, std::ops::Range<usize>)> = Vec::with_capacity(dates.len());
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
        let mut asked = self.asked.lock().unwrap();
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
        let known = self.index.read().unwrap().get(&league).is_some_and(|l| l.contains_key(&date));
        let text = bytes.and_then(|b| if known { String::from_utf8(b).ok() } else { checked(b) });
        Ok(Out::Text(text.filter(|t| t.trim_start().starts_with('[')).unwrap_or_else(|| "[]".into())))
    }

    fn series(&self, args: &Value) -> Result<Out, String> {
        let (league, dir) = self.league(&args["league"])?;
        let points = args.get("points").filter(|p| !p.is_null()).map(|p| crate::number(Some(p)));
        let wanted = pick_times(&Self::times(&dir), now_ms() as f64, crate::number(args.get("span")), points);
        if wanted.is_empty() {
            return Ok(json!({ "times": [], "rows": {} }).into());
        }
        let mut lines = self.lines.lock().unwrap();
        let prices = lines.entry(league).or_default();
        let missing: Vec<i64> = wanted.iter().map(|t| *t as i64).filter(|t| !prices.snaps.contains_key(t)).collect();
        let read = spread(&missing, 1, |&ts| {
            let bytes = std::fs::read(Self::snapshot_file(&dir, ts as f64)).ok()?;
            let text = String::from_utf8(bytes).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned());
            let list = Prices::read(&text)?;
            Some((text, list))
        });
        for (ts, (text, list)) in missing.into_iter().zip(read).filter_map(|(ts, r)| Some((ts, r?))) {
            prices.add(ts, &text, list);
        }
        prices.trim(&wanted);
        let names: Option<HashSet<&str>> = args["names"].as_array().filter(|n| !n.is_empty()).map(|n| n.iter().filter_map(Value::as_str).collect());
        Ok(prices.series(args["type"].as_str().unwrap_or(""), &wanted, names).into())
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
            let _one = self.writing.lock().unwrap();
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
            let _one = self.writing.lock().unwrap();
            let (league, dir) = self.league(league)?;
            // Rows already in files are newer: they stay.
            let mut known: HashMap<String, HashSet<u64>> = HashMap::new();
            let fresh: Vec<Fresh> = list.into_iter().map(|r| Fresh::new(r, word(r, "date").into(), text(r))).filter(|r| {
                let date = &r.date;
                !known.entry(date.clone()).or_insert_with(|| {
                    let text = std::fs::read(dir.join("daily").join(format!("{}.json", safe_name(date)))).ok().and_then(checked).unwrap_or_default();
                    table(&text).iter().map(Row::id).collect()
                }).contains(&r.id)
            }).collect();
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

/// A row per item for the snapshot's UTC day: `{ league, date, divine, ts,
/// ...item }` without d1 and d7.
fn day_rows(snap: &Value, date: &str) -> Vec<Fresh> {
    const HEAD: [&str; 4] = ["league", "date", "divine", "ts"];
    let date = json!(date);
    let list = snap["items"].as_array().map_or(&[][..], |l| l);
    spread(list, 2000, |item| {
        let mut out = Vec::with_capacity(256);
        let mut put = |k: &str, v: &Value| {
            out.push(if out.is_empty() { b'{' } else { b',' });
            text_to(&mut out, &k);
            out.push(b':');
            text_to(&mut out, v);
        };
        for k in HEAD {
            // One that isn't there isn't written.
            if let Some(v) = item.get(k).or(if k == "date" { Some(&date) } else { snap.get(k) }) {
                put(k, v);
            }
        }
        for (k, v) in item.as_object().into_iter().flatten().filter(|(k, _)| !HEAD.contains(&k.as_str()) && !matches!(k.as_str(), "d1" | "d7")) {
            put(k, v);
        }
        out.push(b'}');
        let day = item.get("date").map_or_else(|| woke_net::js::text(&date), |_| word(item, "date").into());
        Fresh::new(item, day, String::from_utf8(out).expect("JSON is UTF-8"))
    })
}

/// The snapshots a line over the last `span` ms is drawn from: the nearest to
/// each evenly spaced moment. None when no snapshot is near the start.
fn pick_times(times: &[f64], now: f64, span: f64, points: Option<f64>) -> Vec<f64> {
    if !span.is_finite() {
        return vec![];
    }
    let tol = (40. * 60_000f64).min(span / 6.);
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

    #[test]
    fn a_line_needs_a_price_near_its_start() {
        let now = 1e12;
        let half = HOUR / 2.;
        let times: Vec<f64> = (0..12).map(|i| now - half * f64::from(i)).collect();
        assert_eq!(pick_times(&times, now, 3. * HOUR, None).len(), 7);
        assert!(pick_times(&times, now, 24. * HOUR, None).is_empty());
        assert!(pick_times(&times, now, f64::NAN, None).is_empty());
    }
}
