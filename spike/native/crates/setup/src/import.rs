//! Bringing over what today's app saved. The folder it comes from is only read:
//! no file in it is made, changed, moved or removed.
//!
//! Everything is copied to a folder beside this app's own files first and
//! checked there. Only then is it moved into place, and what was there is kept
//! in `before-import-<time>`. A crash or a power cut in between is made good at
//! the next start (`finish`).
//!
//! Left behind on purpose: the pathofexile.com login. Today's app keeps it only
//! in Chromium's own store (Cookies, Network, Local State), which is never
//! opened here, and the copy starts signed out. Of the browser's files only
//! `Local Storage/leveldb` is copied, for the page's looks (`storage`).
use crate::files::{Fail, is_json, make_dir, now_ms, parse, read_text, rename, write_synced};
use crate::game::{self, Game};
use crate::prefs::AppPrefs;
use crate::storage;
use crate::store::is_config;
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;
use woke_settings::upgrade::{self, CONFIG_VERSION, WOKE_VERSION};

/// What comes over: only these. The first two are read and checked by themselves.
pub(crate) const CONFIG: &str = "apt-data/config.json";
const PREFS: &str = "apt-data/woke-app.json";
const OTHER: &[&str] = &["apt-data/woke-new-filters.json", "apt-data/cv-ocr"];
/// Each game's own; PoE 2's end in "-poe2".
pub(crate) const PER_GAME: &[&str] = &["woke-market", "woke-sessions", "woke-deck-sessions", "woke-trades", "woke-offer-history", "woke-death-recap", "woke-personal"];
pub(crate) const SHARED: &[&str] = &["woke-docs", "woke-character"];

/// The page's looks and small state, for `Setup::page_script`.
pub const LOOKS: &str = "apt-data/page-storage.json";
/// This app's own that must not stay beside newly brought settings.
const CLEAR: &[&str] = &["apt-data/config.backup.json", "apt-data/config.unsaved.json", LOOKS];

const LIST: &str = "import-running.json";

/// What a folder holds, before anything is copied.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    /// Setup was done there.
    pub setup_done: bool,
    /// Windows and tools set up.
    pub widgets: usize,
    pub poe2: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Brought {
    pub files: usize,
    pub bytes: u64,
    /// Files that couldn't be read just now, by their path in the old folder.
    /// The settings themselves are never among them.
    pub left: Vec<String>,
    /// How many of the page's looks and small state came over.
    pub looks: usize,
    /// Why some or all of those are missing. Everything else is there.
    pub looks_problem: Option<String>,
    /// Where this app's earlier files went, if it had any.
    pub kept_aside: Option<PathBuf>,
}

/// A short time for a program that is writing the file or has it open.
pub(crate) fn patient<T>(mut f: impl FnMut() -> Result<T, Fail>) -> Result<T, Fail> {
    for ms in [100, 250, 500] {
        match f() {
            Err(e) if !e.missing() => std::thread::sleep(Duration::from_millis(ms)),
            r => return r,
        }
    }
    f()
}

pub(crate) struct Source {
    pub text: String,
    pub config: Value,
}

pub(crate) fn settings_of(from: &Path) -> Result<Source, String> {
    let file = from.join(CONFIG);
    let mut last = String::new();
    // Today's app may be saving this moment.
    for ms in [100, 250, 500, 0] {
        match read_text(&file) {
            Ok(t) if is_config(&t) => return check(t),
            Ok(_) => last = "The settings file there is damaged. Start the app you had once: it puts its own copy back.".into(),
            Err(e) if e.missing() => return Err("There are no settings in that folder.".into()),
            Err(e) => last = format!("Couldn't read the settings there: {}", e.said),
        }
        std::thread::sleep(Duration::from_millis(ms));
    }
    Err(last)
}

pub(crate) fn check(text: String) -> Result<Source, String> {
    let config = parse(&text).ok_or("The settings file there is damaged.")?;
    let is = |v: &Value, n: i64| v.as_f64() == Some(n as f64);
    let old = "Those settings are from an older version. Update the app you had, start it once and try again.";
    let new = "Those settings are from a newer version than this app knows.";
    let compare = |v: &Value, n: i64| if v.as_f64().is_some_and(|v| v > n as f64) { new } else { old };
    if !is(&config["configVersion"], CONFIG_VERSION) {
        return Err(compare(&config["configVersion"], CONFIG_VERSION).into());
    }
    // Not there before the first setup is finished.
    if config["woke"]["version"].as_f64().is_some_and(|v| v > WOKE_VERSION as f64) { return Err(new.into()) }
    // The file comes over as it is and is brought up to date like this app's own (store.rs).
    // What is taken from the settings here is as they are then. Which game doesn't matter for that.
    match upgrade::read(Game::Poe1, config, now_ms()) {
        upgrade::Found::Now { value: config, .. } => Ok(Source { text, config }),
        upgrade::Found::Newer(_) => Err(new.into()),
        upgrade::Found::Unusable(_) => Err("The settings file there is damaged.".into()),
    }
}

/// Whether `from` can be brought over, and what is in it. Only reads.
pub fn look(from: &Path) -> Result<Found, String> {
    let s = settings_of(from)?;
    Ok(Found {
        setup_done: s.config["woke"]["setupDone"] == true,
        widgets: parse(&s.text).and_then(|v| Some(v["widgets"].as_array()?.len())).unwrap_or(0),
        poe2: PER_GAME.iter().any(|d| from.join(format!("{d}-poe2")).is_dir()),
    })
}

/// Neither folder may be, or lie in, the other.
pub(crate) fn apart(from: &Path, kept: &Path) -> Result<(), String> {
    let real = |p: &Path| std::fs::canonicalize(p).map_err(|e| Fail::new(e, "realpath", Some(p), None).said);
    let (a, b) = (real(from)?, real(kept)?);
    if a.starts_with(&b) || b.starts_with(&a) {
        return Err("That is this app's own folder. Pick the one of the app you had.".into());
    }
    Ok(())
}

/// A save of today's app that isn't finished, or a damaged file it set aside.
pub(crate) fn unfinished_file(name: &str) -> bool {
    name.ends_with(".tmp") || name.ends_with(".writing") || name.contains(".broken-")
}

struct Copy<'a> {
    from: &'a Path,
    to: &'a Path,
    out: Brought,
}

impl Copy<'_> {
    fn put(&mut self, at: &str, bytes: &[u8]) -> Result<(), String> {
        let to = self.to.join(at);
        make_dir(to.parent().expect("inside the copy")).and_then(|_| write_synced(&to, bytes)).map_err(|e| e.said)?;
        self.out.files += 1;
        self.out.bytes += bytes.len() as u64;
        Ok(())
    }

    /// A file or a whole folder. Links are left: they could lead anywhere.
    fn take(&mut self, at: &str) -> Result<(), String> {
        let from = self.from.join(at);
        let kind = match std::fs::symlink_metadata(&from) {
            Ok(m) => m.file_type(),
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
            Err(_) => return Ok(self.out.left.push(at.into())),
        };
        if kind.is_dir() {
            let Ok(list) = std::fs::read_dir(&from) else { return Ok(self.out.left.push(at.into())) };
            for e in list.flatten() {
                match e.file_name().to_str() {
                    Some(name) if unfinished_file(name) => {}
                    Some(name) => self.take(&format!("{at}/{name}"))?,
                    None => self.out.left.push(format!("{at}/{}", e.file_name().to_string_lossy())),
                }
            }
            return Ok(());
        }
        if !kind.is_file() {
            return Ok(());
        }
        // Read whole, so a file being swapped meanwhile is the old or the new one.
        match patient(|| std::fs::read(&from).map_err(|e| Fail::new(e, "open", Some(&from), None))) {
            Ok(bytes) => self.put(at, &bytes),
            Err(e) if e.missing() => Ok(()),
            Err(_) => Ok(self.out.left.push(at.into())),
        }
    }
}

// loot-filter/game-fields.ts, without the undo steps of old versions.
const FILTER_FIELDS: &[&str] = &[
    "folder", "sourceName", "sourceOnline", "sourceTitle", "saveMode", "edits", "fallbackAreaLevel", "buildRules", "savedBuildSig", "savedExtraSig", "savedLootSig",
    "savedDefaultsSig", "savedUserSig", "savedPricesAt", "savedPricesLeague", "noApp", "savedSettings", "savedStepTs", "savedLevel", "priceTiers", "safetyNet", "neversink", "ownBase",
    "ownBaseSavePending", "strictAuto", "rules", "presets", "netDismissed", "noticesOff", "noticesSeen", "profiles", "activeProfile", "lastProfileId", "lootFresh",
];
/// In the filter's window, and kept in its own files here.
pub(crate) fn is_filter_field(name: &str) -> bool {
    FILTER_FIELDS.contains(&name) || ["byGame", "fieldsGame", "native", "history", "timeline"].contains(&name)
}

/// The loot filter's settings of one game, which this app keeps in files of its
/// own. The tool's window holds one game's at the top and the other's under
/// `byGame` (shared/swap-game-fields.ts). None: never used in that game.
pub(crate) fn filter_of(config: &Value, game: Game) -> Option<Value> {
    let w = config["widgets"].as_array()?.iter().find(|w| w["wmType"] == "woke-loot-filter")?;
    let top = w["fieldsGame"].as_str().and_then(game::of_id).unwrap_or(Game::Poe1);
    let own = if top == game { w } else { &w["byGame"][game::id(game)] };
    // Without these it was never opened, and a new player's settings are right. Bringing older
    // settings up to date gives every filter its presets: alone they say nothing.
    if !own["presets"].is_object() || !FILTER_FIELDS.iter().any(|k| *k != "presets" && own.get(*k).is_some()) {
        return None;
    }
    let mut own = Value::Object(FILTER_FIELDS.iter().filter_map(|k| Some((k.to_string(), own.get(*k)?.clone()))).collect::<Map<_, _>>());
    // An older version of that app may have been the last to run.
    woke_loot::profiles::undrop(&mut own, if game == Game::Poe2 { woke_loot::tuning::Game::Poe2 } else { woke_loot::tuning::Game::Poe1 });
    woke_loot::profiles::on_unless_off(&mut own);
    Some(own)
}

fn filters(copy: &mut Copy, config: &Value) -> Result<(), String> {
    for game in [Game::Poe1, Game::Poe2] {
        let Some(mut own) = filter_of(config, game) else { continue };
        woke_loot::profiles::never_mend(&mut own);
        let to = format!("loot/{}", game::id(game));
        copy.put(&format!("{to}/settings.json"), own.to_string().as_bytes())?;
        let docs = copy.to.join(if game == Game::Poe2 { "woke-docs/loot-filter-poe2" } else { "woke-docs/loot-filter" });
        for e in std::fs::read_dir(&docs).into_iter().flatten().flatten() {
            let Some(name) = e.file_name().to_str().map(str::to_string) else { continue };
            let new = match name.as_str() {
                "step-hold.json" => "hold.json",
                n if n == "history.json" || n.starts_with("history-") || n.starts_with("move-log") => n,
                _ => continue,
            };
            let Ok(text) = read_text(&e.path()) else { continue };
            if is_json(&text) {
                copy.put(&format!("{to}/{new}"), text.as_bytes())?;
            }
        }
    }
    Ok(())
}

/// Only the loot filters, into `to/loot/<game>`, from a copy of what they need.
pub(crate) fn filters_of(from: &Path, to: &Path) -> Result<(), String> {
    // Settings that can't come over have no filter that can.
    let Ok(source) = settings_of(from) else { return Ok(()) };
    let mut copy = Copy { from, to, out: Brought { files: 0, bytes: 0, left: vec![], looks: 0, looks_problem: None, kept_aside: None } };
    copy.take("woke-docs/loot-filter")?;
    copy.take("woke-docs/loot-filter-poe2")?;
    filters(&mut copy, &source.config)
}

/// Copies today's settings and data from `from` into `kept`.
pub fn run(from: &Path, kept: &Path) -> Result<Brought, String> {
    let source = settings_of(from)?;
    make_dir(kept).map_err(|e| e.said)?;
    apart(from, kept)?;
    finish(kept)?;
    unfinished(kept);

    let time = now_ms();
    let staged = kept.join(format!("import-{time}"));
    let done = stage(from, kept, &staged, &source).and_then(|out| {
        let aside = format!("before-import-{time}");
        // From here on a crash is finished, not undone.
        let list = json!({ "staged": staged.file_name().and_then(|n| n.to_str()), "aside": aside, "items": tops(&staged)?, "clear": CLEAR });
        write_synced(&kept.join("import-list.tmp"), list.to_string().as_bytes()).and_then(|_| rename(&kept.join("import-list.tmp"), &kept.join(LIST))).map_err(|e| e.said)?;
        Ok((out, kept.join(aside)))
    });
    let (mut out, aside) = match done {
        Ok(d) => d,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&staged);
            return Err(e);
        }
    };
    finish(kept)?;
    out.kept_aside = aside.is_dir().then_some(aside);
    Ok(out)
}

fn stage(from: &Path, kept: &Path, staged: &Path, source: &Source) -> Result<Brought, String> {
    make_dir(staged).map_err(|e| e.said)?;
    let mut copy = Copy { from, to: staged, out: Brought { files: 0, bytes: 0, left: vec![], looks: 0, looks_problem: None, kept_aside: None } };
    copy.put(CONFIG, source.text.as_bytes())?;

    let prefs = match patient(|| read_text(&from.join(PREFS))) {
        Ok(t) => parse(&t).unwrap_or(Value::Null),
        Err(e) if e.missing() => Value::Null,
        Err(e) => return Err(format!("Couldn't read the app's preferences there: {}", e.said)),
    };
    // As this version reads them, from beside the settings just copied.
    let mut prefs = if prefs.is_object() { AppPrefs::of_file(&prefs, &staged.join(CONFIG)).0 } else { AppPrefs::default() };
    // The login stays behind, so nothing may ask the site before a new one. One
    // made in this app is left alone and still good, as is what was picked here.
    let here = kept.join(PREFS);
    let own = read_text(&here).ok().and_then(|t| parse(&t)).filter(Value::is_object).map(|v| AppPrefs::of_file(&v, &kept.join(CONFIG)).0).unwrap_or_default();
    prefs.with_picks_of(&own);
    // A file by hand that keeps the stash reader on. It would also let it ask
    // the site signed out, so here it is the switch.
    if from.join("personal.flag").is_file() {
        (prefs.stash_reader, prefs.stash_reader_chosen) = (true, true);
    }
    copy.put(PREFS, serde_json::to_string_pretty(&prefs).expect("preferences are JSON").as_bytes())?;

    for at in OTHER.iter().chain(SHARED).chain(PER_GAME) {
        copy.take(at)?;
    }
    for at in PER_GAME {
        copy.take(&format!("{at}-poe2"))?;
    }
    filters(&mut copy, &source.config)?;

    let looks = storage::bring(from, &staged.join("storage-copy"));
    copy.out.looks = looks.values.len();
    copy.out.looks_problem = looks.problem;
    if !looks.values.is_empty() {
        copy.put(LOOKS, json!({ "at": now_ms(), "values": looks.values }).to_string().as_bytes())?;
    }
    // The settings must be there as they were read.
    match read_text(&staged.join(CONFIG)) {
        Ok(t) if t == source.text => Ok(copy.out),
        _ => Err("The copy of the settings didn't read back the same.".into()),
    }
}

/// Copies that a crash cut short before anything was moved: ours, and of no use.
fn unfinished(kept: &Path) {
    for e in std::fs::read_dir(kept).into_iter().flatten().flatten() {
        let name = e.file_name();
        let ours = name.to_str().and_then(|n| n.strip_prefix("import-")).is_some_and(|n| n.len() == 13 && n.bytes().all(|b| b.is_ascii_digit()));
        if ours && e.file_type().is_ok_and(|t| t.is_dir()) {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

/// What moves into place, each as one step: whole folders, and the files in
/// `apt-data`, which may hold others of this app's.
fn tops(staged: &Path) -> Result<Vec<String>, String> {
    let names = |dir: &Path| -> Result<Vec<String>, String> {
        let list = std::fs::read_dir(dir).map_err(|e| Fail::new(e, "scandir", Some(dir), None).said)?;
        Ok(list.flatten().filter_map(|e| e.file_name().into_string().ok()).collect())
    };
    let mut out = vec![];
    for name in names(staged)? {
        if name == "apt-data" || name == "loot" {
            out.extend(names(&staged.join(&name))?.into_iter().map(|n| format!("{name}/{n}")));
        } else {
            out.push(name);
        }
    }
    out.sort();
    Ok(out)
}

/// Moves a checked copy into place, also one that a crash left half moved.
/// Every step can be done again. Nothing to do costs one look for a file.
pub fn finish(kept: &Path) -> Result<(), String> {
    let list = kept.join(LIST);
    let text = match read_text(&list) {
        Err(e) if e.missing() => return Ok(()),
        r => r.map_err(|e| e.said)?,
    };
    // woke-app.json is among them.
    let _file = woke_prefs_lock::hold();
    let v = parse(&text).unwrap_or_default();
    // Names in this folder, never a path out of it.
    let inside = |v: &Value| v.as_str().filter(|n| !n.is_empty() && Path::new(n).components().all(|c| matches!(c, Component::Normal(_)))).map(str::to_string);
    let (Some(staged), Some(aside), Some(items)) = (inside(&v["staged"]), inside(&v["aside"]), v["items"].as_array()) else {
        return Err("The list of files to bring over is damaged.".into());
    };
    let (staged, aside) = (kept.join(staged), kept.join(aside));
    let there = |p: &Path| std::fs::symlink_metadata(p).is_ok();
    let shift = |from: &Path, to: &Path| patient(|| make_dir(to.parent().expect("a folder")).and_then(|_| rename(from, to))).map_err(|e| e.said);
    let items: Vec<String> = items.iter().filter_map(inside).collect();
    for item in v["clear"].as_array().into_iter().flatten().filter_map(inside).filter(|c| !items.contains(c)) {
        let (now, old) = (kept.join(&item), aside.join(&item));
        if there(&now) && !there(&old) {
            shift(&now, &old)?;
        }
    }
    for item in items {
        let (new, now, old) = (staged.join(&item), kept.join(&item), aside.join(&item));
        // Gone from the copy, it is in place already.
        if !there(&new) {
            continue;
        }
        if there(&now) && !there(&old) {
            shift(&now, &old)?;
        }
        shift(&new, &now)?;
    }
    std::fs::remove_file(&list).map_err(|e| Fail::new(e, "unlink", Some(&list), None).said)?;
    // Only folders are left of it.
    let _ = std::fs::remove_dir_all(&staged);
    Ok(())
}
