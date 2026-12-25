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
//! The settings are joined too (`join`): what was here goes to the same folder
//! first, and `note` says what came and what stayed.
//!
//! Not touched: a login, the app's own switches, and a loot filter that was used here.
use crate::files::{is_json, make_dir, now_ms, parse, read_text, rename, write_synced};
use crate::import::{self, CONFIG, PER_GAME, SHARED};
use crate::{join, storage};
use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const DONE: &str = "caught-up.json";
const COPY: &str = "catch-up-copy";
/// A file another program holds is tried at this many starts.
pub(crate) const TRIES: i64 = 3;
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

pub(crate) fn state(kept: &Path) -> Value {
    read_text(&kept.join(DONE)).ok().and_then(|t| parse(&t)).filter(Value::is_object).unwrap_or_else(|| json!({}))
}
pub(crate) fn change(kept: &Path, f: impl FnOnce(&mut Value)) -> Result<(), crate::files::Fail> {
    let mut v = state(kept);
    f(&mut v);
    let new = kept.join(format!("{DONE}.new"));
    make_dir(kept).and_then(|_| write_synced(&new, v.to_string().as_bytes())).and_then(|_| rename(&new, &kept.join(DONE)))
}

/// Nothing more to add: everything has just come over.
pub fn done(kept: &Path) {
    let _ = change(kept, |v| (v["at"], v["done"], v["settings"]) = (now_ms().into(), true.into(), true.into()));
}

/// Before anything has read the files. None: nothing to do, or done before.
pub fn once(kept: &Path, source: impl FnOnce() -> Option<PathBuf>) -> Option<Added> {
    let before = state(kept);
    let (lists, settings) = (before["done"] != true, before["settings"] != true);
    // Nothing came over yet: the first start does that, and one that failed is offered again.
    if !(lists || settings) || !kept.join(CONFIG).is_file() || crate::takeover::problem(kept).is_some_and(|p| !p.partly) {
        return None;
    }
    let from = source()?;
    import::apart(&from, kept).ok()?;
    let tries = before["tries"].as_i64().unwrap_or(0) + 1;
    let copy = kept.join(COPY);
    let _ = std::fs::remove_dir_all(&copy);
    make_dir(&copy).ok()?;
    let mut run = Run { from: &from, kept, copy: &copy, aside: kept.join(format!("before-import-{}", now_ms())), apart: false, out: Added::default() };
    if lists {
        for at in SHARED.iter().chain(PER_GAME) {
            run.walk(at);
        }
        for at in PER_GAME {
            run.walk(&format!("{at}-poe2"));
        }
        run.filters();
        run.out.days = storage::bring(&from, &copy.join("storage")).values.into_iter().filter(|(k, _)| k.starts_with(storage::DAYS)).collect();
    }
    let lists_left = !run.out.left.is_empty();
    let mut settings_left = false;
    if settings && let Err(why) = import::settings_of(&from).and_then(|theirs| with_settings(kept, &run.aside, None, &theirs.config)) {
        run.out.left.push(format!("the settings ({why})"));
        settings_left = true;
    }
    let out = run.out;
    let _ = std::fs::remove_dir_all(&copy);
    let _ = change(kept, |v| {
        let last = tries >= TRIES;
        (v["at"], v["tries"]) = (now_ms().into(), tries.into());
        (v["done"], v["settings"]) = ((!lists_left || last).into(), (!settings_left || last).into());
        if lists {
            (v["files"], v["entries"]) = (out.files.into(), out.entries.into());
        }
        v["left"] = json!(out.left);
    });
    Some(out)
}

/// The saved lists and files of this app's own earlier folder, put back into what
/// today's app brought: runs, sales and prices that only this one has seen.
pub(crate) fn lists_of(aside: &Path, kept: &Path) -> Added {
    let copy = kept.join(COPY);
    let _ = std::fs::remove_dir_all(&copy);
    if make_dir(&copy).is_err() { return Added::default() }
    let mut run = Run { from: aside, kept, copy: &copy, aside: aside.join("joined"), apart: true, out: Added::default() };
    for at in SHARED.iter().chain(PER_GAME) {
        run.walk(at);
        if PER_GAME.contains(at) { run.walk(&format!("{at}-poe2")) }
    }
    let out = run.out;
    let _ = std::fs::remove_dir_all(&copy);
    out
}

// ---- the settings ----

/// Where builds from before the settings pages kept them.
const OLDER: &str = "settings.json";

/// Before the first takeover: settings of such a build wait to be joined with
/// what comes over. Written down first, so a start cut short still does it.
pub(crate) fn older_waits(kept: &Path) {
    let there = |at: &str| read_text(&kept.join(at)).is_ok_and(|t| crate::store::is_config(&t));
    if there(OLDER) && !there(CONFIG) {
        let _ = change(kept, |v| v["older"] = "waiting".into());
    }
}
/// After it, before anything has read the settings: what was set in the older
/// build stays, with today's added. That file is only read.
pub fn older(kept: &Path) {
    if state(kept)["older"] != "waiting" || !kept.join(CONFIG).is_file() {
        return;
    }
    let aside = kept.join(format!("before-import-{}", now_ms()));
    let ours = read_text(&kept.join(OLDER)).ok().and_then(|t| parse(&t));
    let theirs = read_text(&kept.join(CONFIG)).ok().and_then(|t| Some(import::check(t).ok()?.config));
    if let (Some(ours), Some(theirs)) = (ours, theirs)
        && let Err(why) = with_settings(kept, &aside, Some(ours), &theirs)
    {
        let _ = change(kept, |v| v["why"] = why.into());
    }
    let _ = change(kept, |v| v["older"] = "done".into());
}

/// `ours`: None for the settings as they are here now.
fn with_settings(kept: &Path, aside: &Path, ours: Option<Value>, theirs: &Value) -> Result<(), String> {
    let file = kept.join(CONFIG);
    let older = ours.is_some();
    let text = if older { ours.expect("just looked").to_string() } else { import::patient(|| read_text(&file)).map_err(|e| e.said)? };
    let ours = import::check(text.clone()).map_err(|_| "the ones here are from another version of the app")?.config;
    let (now, joined) = join::join(&ours, theirs, !older && never_saved(kept));
    if now == ours && joined.kept.is_empty() && !older {
        return Ok(());
    }
    // What was here first, then what is said of it, then the settings in one
    // step. Cut short in between, the same again adds nothing twice.
    let old = aside.join(if older { OLDER } else { CONFIG });
    make_dir(old.parent().expect("inside the folder")).and_then(|_| write_synced(&old, text.as_bytes())).map_err(|e| e.said)?;
    let said = json!({ "added": joined.added, "settings": joined.settings, "kept": joined.kept, "folder": aside.file_name().and_then(|n| n.to_str()) });
    change(kept, |v| {
        // The start before was cut short right after the settings: it has more to say.
        if now != ours || v["said"].is_null() {
            v["said"] = said;
        }
    })
    .map_err(|e| e.said)?;
    if now != ours || older {
        let new = kept.join(format!("{CONFIG}.joined"));
        write_synced(&new, now.to_string().as_bytes()).and_then(|_| import::patient(|| rename(&new, &file))).map_err(|e| e.said)?;
    }
    Ok(())
}

/// The looks are the last thing a takeover writes, and nothing else writes
/// them: settings not newer than those are still what came over.
fn never_saved(kept: &Path) -> bool {
    let time = |at: &str| std::fs::metadata(kept.join(at)).and_then(|m| m.modified()).ok();
    matches!((time(CONFIG), time(import::LOOKS)), (Some(a), Some(b)) if a <= b)
}

/// What the player hears after the settings were joined, until they close it.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub short: String,
    pub long: String,
    /// The settings as they were here before.
    pub folder: PathBuf,
}
pub fn note(kept: &Path) -> Option<Note> {
    let v = state(kept);
    if v["closed"] == true {
        return None;
    }
    // The filters' own (filter_again.rs), beside the settings'.
    let filter = v["filterSaid"].as_array().map(|l| l.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" ")).filter(|t| !t.is_empty());
    let (settings, Some(more)) = (settings_note(kept, &v), filter) else { return settings_note(kept, &v) };
    let kept_in = v["filterFolder"].as_str().and_then(|n| Path::new(n).file_name()).map(|n| kept.join(n));
    let folder = settings.as_ref().map(|n| n.folder.clone()).or_else(|| kept_in.clone()).unwrap_or_else(|| kept.into());
    let mut long: Vec<String> = settings.iter().map(|n| n.long.clone()).collect();
    long.extend(kept_in.map(|f| format!("Your filter settings from before this are in {}", f.display())));
    Some(Note { short: settings.iter().map(|n| n.short.clone()).chain([more]).collect::<Vec<_>>().join(" "), long: long.join("\n"), folder })
}
fn settings_note(kept: &Path, v: &Value) -> Option<Note> {
    let said = v.get("said").filter(|s| s.is_object())?;
    let folder = kept.join(Path::new(said["folder"].as_str()?).file_name()?);
    let some = |n: usize, one: &str, more: &str| format!("{n} {}", if n == 1 { one } else { more });
    let added: Vec<(&String, usize)> = said["added"].as_object()?.iter().map(|(k, n)| (k, n.as_u64().unwrap_or(0) as usize)).collect();
    let things: usize = added.iter().map(|a| a.1).sum();
    let settings = said["settings"].as_u64().unwrap_or(0) as usize;
    let stayed: Vec<String> = said["kept"].as_array()?.iter().filter_map(|k| Some(plain(k.as_str()?))).collect();
    let came = match (things, settings) {
        (0, 0) => None,
        (n, 0) => Some(some(n, "saved thing", "saved things")),
        (0, m) => Some(some(m, "setting", "settings")),
        (n, m) => Some(format!("{} and {}", some(n, "saved thing", "saved things"), some(m, "setting", "settings"))),
    };
    let stay = (!stayed.is_empty()).then(|| format!("{} you have different here stayed", some(stayed.len(), "setting", "settings")));
    let short = match (&came, &stay) {
        (Some(c), Some(s)) => format!("Added {c} from the app you had. {s}."),
        (Some(c), None) => format!("Added {c} from the app you had."),
        (None, Some(s)) => format!("Nothing new in the app you had. {s}."),
        (None, None) => return None,
    };
    let mut long = vec![];
    if !added.is_empty() {
        long.push(format!("Added: {}.", added.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", ")));
    }
    if !stayed.is_empty() {
        let more = if stayed.len() > NAMED { format!(" and {} more", stayed.len() - NAMED) } else { String::new() };
        long.push(format!("Different in the app you had, and left as they are here: {}{more}.", stayed.iter().take(NAMED).cloned().collect::<Vec<_>>().join("; ")));
    }
    long.push(format!("Your settings from before this are in {}", folder.display()));
    Some(Note { short, long: long.join("\n"), folder })
}
const NAMED: usize = 12;
/// "Map mods: poe2.waystone.regexText" as words: "Map mods: regex text".
fn plain(at: &str) -> String {
    let (tool, path) = at.split_once(": ").unwrap_or(("", at));
    // An entry's own name may have dots in it.
    let field = path.rsplit_once(", ").map_or(path.rsplit('.').next().unwrap_or(path), |(_, e)| e);
    let mut words = String::new();
    for c in field.chars() {
        if c.is_ascii_uppercase() && words.ends_with(|p: char| p.is_ascii_lowercase()) {
            words.push(' ');
            words.push(c.to_ascii_lowercase());
        } else {
            words.push(c);
        }
    }
    format!("{tool}: {words}")
}
pub fn close_note(kept: &Path) {
    let _ = change(kept, |v| v["closed"] = true.into());
}

struct Run<'a> {
    from: &'a Path,
    kept: &'a Path,
    copy: &'a Path,
    aside: PathBuf,
    /// The two were never used in the same hours: one stood in the place of the other.
    apart: bool,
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
            let how = joins(at, self.apart);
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
fn joins(at: &str, apart: bool) -> Option<Join> {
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
        "net-worth" if apart && name.ends_with("-ledger") => |a, b| part(a, b, "points", |a, b| list(a, b, &["at"], "at")) + part(a, b, "diffs", |a, b| list(a, b, &["at"], "at")),
        "net-worth" if apart && name.ends_with("-gains") => |a, b| list(a, b, &["at"], "at"),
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
