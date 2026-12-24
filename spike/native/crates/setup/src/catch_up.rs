//! For a player who used this app before it could take everything over, or
//! went on in today's app after that: once, what today's app has and this one
//! lacks is added. Nothing here is replaced or removed.
//!
//! Today's folder is only read, each file into a copy beside ours first. A
//! whole file that is missing here moves in. Lists both have (trades, deaths,
//! own price checks...) are joined, and what was here goes to
//! `before-import-<time>` first. Each step can be done again, so a start that
//! was cut short just does it once more.
//!
//! Not touched: the settings, and a loot filter that was used here.
use crate::files::{is_json, make_dir, now_ms, parse, read_text, rename, write_synced};
use crate::import::{self, PER_GAME, SHARED};
use crate::storage;
use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const DONE: &str = "caught-up.json";
const COPY: &str = "catch-up-copy";
/// A file another program holds is tried at this many starts.
const TRIES: i64 = 3;
/// price-log.ts, MAX_ENTRIES.
const CHECKS: usize = 2000;

#[derive(Debug, Default, PartialEq)]
pub struct Added {
    /// Files that were missing here.
    pub files: usize,
    /// Entries put into lists both have.
    pub entries: usize,
    /// Files that couldn't be read or written just now.
    pub left: Vec<String>,
    /// PoE 2's prices a day, by the page's own key (`storage::DAYS`).
    pub days: Map<String, Value>,
}

/// Nothing more to add: everything has just come over.
pub fn done(kept: &Path) {
    let _ = write_synced(&kept.join(DONE), json!({ "at": now_ms(), "done": true }).to_string().as_bytes());
}

/// Before anything has read the files. None: nothing to do, or done before.
pub fn once(kept: &Path, source: impl FnOnce() -> Option<PathBuf>) -> Option<Added> {
    let before = read_text(&kept.join(DONE)).ok().and_then(|t| parse(&t)).unwrap_or_default();
    // Nothing came over yet: the first start does that, and one that failed is offered again.
    if before["done"] == true || !kept.join("apt-data/config.json").is_file() || crate::takeover::problem(kept).is_some_and(|p| !p.partly) {
        return None;
    }
    let from = source()?;
    import::apart(&from, kept).ok()?;
    let tries = before["tries"].as_i64().unwrap_or(0) + 1;
    let copy = kept.join(COPY);
    let _ = std::fs::remove_dir_all(&copy);
    make_dir(&copy).ok()?;
    let mut run = Run { from: &from, kept, copy: &copy, aside: kept.join(format!("before-import-{}", now_ms())), out: Added::default() };
    for at in SHARED.iter().chain(PER_GAME) {
        run.walk(at);
    }
    for at in PER_GAME {
        run.walk(&format!("{at}-poe2"));
    }
    run.filters();
    run.out.days = storage::bring(&from, &copy.join("storage")).values.into_iter().filter(|(k, _)| k.starts_with(storage::DAYS)).collect();
    let out = run.out;
    let _ = std::fs::remove_dir_all(&copy);
    let state = json!({ "at": now_ms(), "done": out.left.is_empty() || tries >= TRIES, "tries": tries, "files": out.files, "entries": out.entries, "left": out.left });
    let _ = write_synced(&kept.join(DONE), state.to_string().as_bytes());
    Some(out)
}

struct Run<'a> {
    from: &'a Path,
    kept: &'a Path,
    copy: &'a Path,
    aside: PathBuf,
    out: Added,
}

impl Run<'_> {
    fn walk(&mut self, at: &str) {
        // The filter has files of its own here (`filters`).
        if at.starts_with("woke-docs/loot-filter") {
            return;
        }
        let from = self.from.join(at);
        // Links are left: they could lead anywhere.
        let Ok(kind) = std::fs::symlink_metadata(&from).map(|m| m.file_type()) else { return };
        if kind.is_dir() {
            let Ok(list) = std::fs::read_dir(&from) else { return self.out.left.push(at.into()) };
            let mut names: Vec<String> = list.flatten().filter_map(|e| e.file_name().into_string().ok()).collect();
            names.sort();
            for name in names.iter().filter(|n| !import::unfinished_file(n)) {
                self.walk(&format!("{at}/{name}"));
            }
        } else if kind.is_file() {
            let here = std::fs::symlink_metadata(self.kept.join(at));
            let how = joins(at);
            let done = match here {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => self.add(at),
                Ok(m) if m.is_file() && how.is_some() => self.join(at, how.expect("just looked")),
                Ok(_) => Ok(()),
                Err(_) => Err(()),
            };
            if done.is_err() {
                self.out.left.push(at.into());
            }
        }
    }

    /// Today's file, from a copy of it. None: it's gone, or damaged.
    fn copied(&self, at: &str) -> Result<Option<String>, ()> {
        let to = self.copy.join("file");
        match import::patient(|| std::fs::read(self.from.join(at)).map_err(|e| crate::files::Fail::new(e, "open", None, None))) {
            Ok(bytes) => write_synced(&to, &bytes).map_err(|_| ())?,
            Err(e) if e.missing() => return Ok(None),
            Err(_) => return Err(()),
        }
        let text = read_text(&to).map_err(|_| ())?;
        Ok((!at.ends_with(".json") || is_json(&text)).then_some(text))
    }
    fn place(&self, at: &str) -> Result<(), ()> {
        let to = self.kept.join(at);
        make_dir(to.parent().expect("inside the folder")).and_then(|_| import::patient(|| rename(&self.copy.join("file"), &to))).map_err(|_| ())
    }

    fn add(&mut self, at: &str) -> Result<(), ()> {
        if self.copied(at)?.is_some() {
            self.place(at)?;
            self.out.files += 1;
        }
        Ok(())
    }

    fn join(&mut self, at: &str, how: Join) -> Result<(), ()> {
        let mine = import::patient(|| read_text(&self.kept.join(at))).map_err(|_| ())?;
        // A damaged one of ours is its tool's to set aside.
        let (Some(theirs), Some(mut now)) = (self.copied(at)?.and_then(|t| parse(&t)), parse(&mine)) else { return Ok(()) };
        let n = how(&mut now, &theirs);
        if n > 0 {
            let old = self.aside.join(at);
            make_dir(old.parent().expect("inside the folder")).and_then(|_| write_synced(&old, mine.as_bytes())).map_err(|_| ())?;
            write_synced(&self.copy.join("file"), now.to_string().as_bytes()).map_err(|_| ())?;
            self.place(at)?;
            self.out.entries += n;
        }
        Ok(())
    }

    /// A game's filter that was never used here.
    fn filters(&mut self) {
        let staged = self.copy.join("filters");
        let made = import::filters_of(self.from, &staged);
        for game in ["poe1", "poe2"].map(|g| format!("loot/{g}")) {
            let (new, here) = (staged.join(&game), self.kept.join(&game));
            if !new.is_dir() || here.join("settings.json").exists() {
                continue;
            }
            let names: Vec<_> = std::fs::read_dir(&new).into_iter().flatten().flatten().map(|e| e.file_name()).collect();
            // The settings last: with them it counts as used.
            let (last, first): (Vec<_>, Vec<_>) = names.into_iter().partition(|n| n == "settings.json");
            let moved = make_dir(&here).and_then(|_| first.iter().chain(&last).filter(|n| !here.join(n).exists()).try_for_each(|n| rename(&new.join(n), &here.join(n))));
            match moved {
                Ok(()) => self.out.files += 1,
                Err(_) => self.out.left.push(game),
            }
        }
        if made.is_err() {
            self.out.left.push("loot".into());
        }
    }
}

// ---- lists both have ----

/// Adds to the first what only the second has: how many entries.
type Join = fn(&mut Value, &Value) -> usize;

/// How two copies of a file are joined. None: ours stays as it is.
fn joins(at: &str) -> Option<Join> {
    let mut parts = at.split('/');
    let mut top = parts.next()?;
    if top == "woke-docs" {
        top = parts.next()?;
    }
    let name = at.rsplit('/').next()?.strip_suffix(".json")?;
    Some(match top.strip_suffix("-poe2").unwrap_or(top) {
        "woke-trades" | "woke-offer-history" => |a, b| list(a, b, &["id"], "at"),
        "woke-death-recap" => |a, b| part(a, b, "deaths", |a, b| list(a, b, &["id"], "at")) + part(a, b, "runs", |a, b| list(a, b, &["key"], "at")),
        "woke-market" if at.contains("/daily/") => |a, b| list(a, b, &["type", "name", "variant"], ""),
        "woke-personal" if at.contains("/sales/") => |a, b| part(a, b, "sales", |a, b| list(a, b, &["id", "at"], "at")),
        "price-log" => |a, b| {
            let n = list(a, b, &["key", "ts"], "ts");
            if let Some(all) = a.as_array_mut() {
                all.drain(..all.len().saturating_sub(CHECKS));
            }
            n
        },
        "map-history" => |a, b| list(a, b, &["key"], "enteredAt"),
        "session-story" if name == "nights" => nights,
        "net-worth" if name.ends_with("-ledger") => |a, b| part(a, b, "points", earlier) + part(a, b, "diffs", earlier),
        "net-worth" if name.ends_with("-gains") => earlier,
        "net-worth" if name.ends_with("-runs") => |a, b| part(a, b, "done", |a, b| list(a, b, &["id"], "")),
        "net-worth" if name.ends_with("-prices") => |a, b| part(a, b, "prices", keys),
        // The league's own file: a value a day.
        "net-worth" => |a, b| part(a, b, "days", keys),
        _ => return None,
    })
}

/// A list or a map inside both.
fn part(a: &mut Value, b: &Value, key: &str, how: impl Fn(&mut Value, &Value) -> usize) -> usize {
    a.get_mut(key).map_or(0, |a| how(a, &b[key]))
}

fn same(e: &Value, by: &[&str]) -> Option<String> {
    let all: Vec<&Value> = by.iter().map(|k| &e[*k]).collect();
    (!all[0].is_null()).then(|| json!(all).to_string())
}

/// `by`: what makes two entries the same one. `at`: the time they are sorted
/// by, the way ours are; empty: ours first, then what came in.
fn list(mine: &mut Value, theirs: &Value, by: &[&str], at: &str) -> usize {
    let (Some(mine), Some(theirs)) = (mine.as_array_mut(), theirs.as_array()) else { return 0 };
    let mut have: HashSet<String> = mine.iter().filter_map(|e| same(e, by)).collect();
    let new: Vec<Value> = theirs.iter().filter(|e| same(e, by).is_some_and(|k| have.insert(k))).cloned().collect();
    put(mine, new, theirs, at)
}

fn put(mine: &mut Vec<Value>, new: Vec<Value>, theirs: &[Value], at: &str) -> usize {
    let n = new.len();
    if n == 0 {
        return 0;
    }
    let time = |e: &Value| e[at].as_f64();
    let falls = |l: &[Value]| l.first().and_then(time) > l.last().and_then(time);
    let down = falls(mine) || (mine.len() < 2 && falls(theirs));
    mine.extend(new);
    if mine.iter().all(|e| time(e).is_some()) {
        mine.sort_by(|a, b| {
            let o = time(a).unwrap_or(0.).total_cmp(&time(b).unwrap_or(0.));
            if down { o.reverse() } else { o }
        });
    }
    n
}

/// What each read of the stash changed. Reads of both apps over the same hours
/// would count the same loot twice, so only those from before our first.
fn earlier(mine: &mut Value, theirs: &Value) -> usize {
    let (Some(mine), Some(theirs)) = (mine.as_array_mut(), theirs.as_array()) else { return 0 };
    let first = mine.iter().filter_map(|e| e["at"].as_f64()).fold(f64::INFINITY, f64::min);
    let new = theirs.iter().filter(|e| e["at"].as_f64().is_some_and(|at| at < first)).cloned().collect();
    put(mine, new, theirs, "at")
}

/// A night that both saw is ours.
fn nights(mine: &mut Value, theirs: &Value) -> usize {
    let (Some(mine), Some(theirs)) = (mine.as_array_mut(), theirs.as_array()) else { return 0 };
    let span = |e: &Value| Some((e["startedAt"].as_f64()?, e["endedAt"].as_f64()?));
    let ours: Vec<_> = mine.iter().filter_map(span).collect();
    let new = theirs.iter().filter(|e| span(e).is_some_and(|(a, b)| ours.iter().all(|(x, y)| b < *x || a > *y))).cloned().collect();
    put(mine, new, theirs, "startedAt")
}

fn keys(mine: &mut Value, theirs: &Value) -> usize {
    let (Some(mine), Some(theirs)) = (mine.as_object_mut(), theirs.as_object()) else { return 0 };
    let before = mine.len();
    for (k, v) in theirs {
        mine.entry(k).or_insert_with(|| v.clone());
    }
    mine.len() - before
}
