//! Newer item and stat data without a new version of the app, each file checked
//! against its hash in the version file. The page decides whether to use it.
//! Ported from main/src/woke/live-data.ts.
use crate::web::{Fetch, within};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;
use woke_net::http::Request;

const HOST: &str = "raw.githubusercontent.com";
const ROOT: &str = "/guybnd/woke-poe-trade/master/renderer/public/data";
const FORMAT: i64 = 1;
const POE2_FORMAT: i64 = 1;
const ITEMS: [&str; 2] = ["items", "stats"];
/// Only these names are ever fetched. The same lists as today's app
/// (goldens/pages/calls.mjs compares them).
pub const SHARED: &[&str] = &[
    "tips/bases.json", "tips/base-extras.json", "tips/drops.json", "tips/gems.json", "tips/items.json", "tips/uniques.json", "tips/unique-extras.json",
    "tips/vestigial.json", "tips/essences.json", "tips/corpses.json", "tips/unique-drop-tiers.json", "tree/passive-tree.json", "tree/timeless.json",
    "league/viscera.json", "mod-tiers.json", "craft-mods.json", "corrupted-implicits.json", "league/ninja-icons.json", "league/vaults.json", "map-bonuses.json",
    "league/patches.json", "tips/keywords.json",
];
pub const POE2: &[&str] = &[
    "poe2/affinities.json", "poe2/bespoke-pools.json", "poe2/areas.json", "poe2/base-drops.json", "poe2/bosses.json", "poe2/campaign-route.json", "poe2/corruption.json",
    "poe2/forgemarks.json", "poe2/emotions.json", "poe2/corruption-special.json", "poe2/expedition-mods.json", "poe2/filter-names.json", "poe2/gem-levels.json",
    "poe2/item-text.json", "poe2/maps.json", "poe2/mod-tiers.json", "poe2/explicit-pools.json", "poe2/passive-tree.json", "poe2/trials.json", "poe2/uniques.json",
    "poe2/waystone-mods.json", "league/patches.json", "poe2/day1-prices.json", "poe2/exchange-groups.json", "poe2/unique-no-trade.json", "poe2/quest-items.json",
    "poe2/keywords.json",
];
/// Downloads of older versions of the app.
const OLD: [&str; 4] = ["all-games", "ru", "cmn-Hant", "ko"];
/// The version file a download was made from, kept beside it.
pub const SHEET: &str = "sheet.json";
const MOST: usize = 32 * 1024 * 1024;
const WAIT: Duration = Duration::from_secs(90);

struct Source { dir: &'static str, items: &'static str, names: &'static [&'static str], poe2: bool }
fn source(args: &Value) -> Source {
    if args["game"] == "poe2" { Source { dir: "poe2", items: "poe2/en", names: POE2, poe2: true } } else { Source { dir: "en", items: "en", names: SHARED, poe2: false } }
}

type Found = Result<Option<i64>, String>;
/// A check under way; others who ask meanwhile get its answer.
#[derive(Default)]
struct Check { done: Mutex<Option<Found>>, told: Condvar }

type Checks = Mutex<HashMap<&'static str, Arc<Check>>>;
/// The native windows and every page ask for the same folder: one check at a time for all of them.
fn checks(root: &Path) -> Arc<Checks> {
    static ALL: Mutex<Option<HashMap<PathBuf, Arc<Checks>>>> = Mutex::new(None);
    ALL.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default().entry(root.into()).or_default().clone()
}

pub struct LiveData { root: PathBuf, fetch: Fetch, checking: Arc<Checks> }

/// Without carriage returns, as the version file's hashes are made.
pub fn hash(text: &str) -> String { Sha256::digest(text.replace("\r\n", "\n").as_bytes()).iter().map(|b| format!("{b:02x}")).collect() }
fn gone(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_dir_all(path) { Err(e) if e.kind() != ErrorKind::NotFound => Err(e), _ => Ok(()) }
}
/// Windows won't move a folder while antivirus reads the files just written in it.
fn shift(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut wait = 50;
    loop {
        match std::fs::rename(from, to) {
            Err(e) if wait <= 800 && (e.kind() == ErrorKind::PermissionDenied || matches!(e.raw_os_error(), Some(32 | 33)) && cfg!(windows)) => std::thread::sleep(Duration::from_millis(wait)),
            r => return r,
        }
        wait *= 2;
    }
}
/// Anything failing leaves the old set whole.
fn swap(fresh: &Path, target: &Path) -> std::io::Result<()> {
    let old = target.with_extension("old");
    let _ = gone(&old);
    let had = match shift(target, &old) { Ok(()) => true, Err(e) if e.kind() == ErrorKind::NotFound => false, Err(e) => return Err(e) };
    if let Err(e) = shift(fresh, target) {
        if had { let _ = shift(&old, target); }
        return Err(e);
    }
    let _ = gone(&old);
    Ok(())
}
fn has(file: &Path, want: &str) -> Option<String> { std::fs::read_to_string(file).ok().filter(|t| hash(t) == want) }
fn write(e: impl std::fmt::Display) -> String { e.to_string() }

impl LiveData {
    pub fn new(kept: &Path, fetch: Fetch) -> LiveData {
        let root = kept.join("live-data");
        LiveData { checking: checks(&root), root, fetch }
    }
    pub fn root(&self) -> &Path { &self.root }

    fn version(&self, dir: &str) -> Option<i64> {
        // Without it (an older download) the native windows can't tell whether it's whole.
        if !self.root.join(dir).join(SHEET).is_file() { return None }
        serde_json::from_slice::<Value>(&std::fs::read(self.root.join(dir).join("version.json")).ok()?).ok()?["version"].as_i64()
    }
    fn get(&self, path: String) -> Result<String, String> {
        let got = within(&self.fetch, Request::get(HOST, path), WAIT).ok_or("GitHub stopped answering")??;
        if !got.ok() { return Err(format!("GitHub answered {}", got.status)) }
        if got.body.len() > MOST { return Err("Download too large".into()) }
        // The replacement character can't match a hash either.
        Ok(String::from_utf8_lossy(&got.body).trim_start_matches('\u{feff}').to_string())
    }

    /// The version to use for this game when it's newer than the app's own. An
    /// app update can bring newer data than the download, which then goes.
    fn cached(&self, s: &Source, own: i64) -> Found {
        for dir in OLD { let _ = gone(&self.root.join(dir)); }
        match self.version(s.dir) {
            None => Ok(None),
            Some(v) if v > own => Ok(Some(v)),
            Some(_) => gone(&self.root.join(s.dir)).map(|_| None).map_err(write),
        }
    }

    fn download(&self, s: &Source, args: &Value) -> Found {
        let own = args["bundled"].as_i64().unwrap_or(0);
        let sheet: Value = serde_json::from_str(&self.get(format!("{ROOT}/data-version.json"))?).map_err(|_| "The version file is not usable")?;
        let hashes = &sheet["files"][s.items];
        let (Some(format), Some(version), true) = (sheet["format"].as_i64(), sheet["version"].as_i64(), ITEMS.iter().all(|n| hashes[n].is_string())) else { return Err("The version file is not usable".into()) };
        let have = own.max(self.version(s.dir).unwrap_or(0));
        // A new format needs a new app.
        let readable = format == FORMAT && (!s.poe2 || sheet["formats"]["poe2"].as_i64().unwrap_or(POE2_FORMAT) == POE2_FORMAT);
        if !readable || version <= have { return self.cached(s, own) }

        // Only files that differ from the app's own; from the last download where it has them.
        let target = self.root.join(s.dir);
        let mut wanted: Vec<(String, String, String)> = vec![];
        for n in ITEMS { if args["bundledFiles"][n] != hashes[n] { wanted.push((format!("{n}.ndjson"), format!("{ROOT}/{}/{n}.ndjson", s.items), hashes[n].as_str().unwrap_or("").into())) } }
        let items = wanted.len();
        for n in s.names {
            let Some(want) = sheet["shared"][n].as_str() else { continue };
            if args["bundledShared"][n] != want { wanted.push((n.to_string(), format!("{ROOT}/{n}"), want.into())) }
        }
        let one = |(name, path, want): &(String, String, String)| -> Result<String, String> {
            if let Some(text) = has(&target.join(name), want) { return Ok(text) }
            let text = self.get(path.clone())?;
            if hash(&text) == *want { Ok(text) } else { Err(format!("{name} doesn't match its hash")) }
        };
        let texts: Vec<Result<String, String>> = std::thread::scope(|scope| {
            // A few at a time.
            let mut out = vec![];
            for part in wanted.chunks(6) {
                let all: Vec<_> = part.iter().map(|w| scope.spawn(|| one(w))).collect();
                out.extend(all.into_iter().map(|t| t.join().unwrap_or_else(|_| Err("The download failed".into()))));
                if out.iter().any(Result::is_err) { break }
            }
            out
        });
        let texts = texts.into_iter().collect::<Result<Vec<_>, _>>()?;

        let fresh = self.root.join(format!("{}.new", s.dir));
        gone(&fresh).map_err(write)?;
        std::fs::create_dir_all(&fresh).map_err(write)?;
        let put = |name: &str, text: &str| -> Result<(), String> {
            let file = fresh.join(name);
            if let Some(dir) = file.parent() { std::fs::create_dir_all(dir).map_err(write)? }
            std::fs::write(file, text).map_err(write)
        };
        for ((name, ..), text) in wanted.iter().zip(&texts) { put(name, text)? }
        // The page reloads item data only when these change.
        put("files.json", &Value::Object(wanted[..items].iter().map(|(n, _, h)| (n.trim_end_matches(".ndjson").to_string(), json!(h))).collect::<Map<_, _>>()).to_string())?;
        put("shared.json", &json!(wanted[items..].iter().map(|w| &w.0).collect::<Vec<_>>()).to_string())?;
        put(SHEET, &sheet.to_string())?;
        put("version.json", &json!({ "version": version }).to_string())?;
        swap(&fresh, &target).map_err(write)?;
        Ok(Some(version))
    }

    fn check(&self, args: &Value) -> Found {
        let s = source(args);
        let (check, first) = {
            let mut all = self.checking.lock().unwrap_or_else(|e| e.into_inner());
            match all.get(s.dir) { Some(c) => (c.clone(), false), None => (all.entry(s.dir).or_default().clone(), true) }
        };
        if !first {
            let done = check.done.lock().unwrap_or_else(|e| e.into_inner());
            return check.told.wait_while(done, |d| d.is_none()).unwrap_or_else(|e| e.into_inner()).clone().unwrap_or(Ok(None));
        }
        let found = self.download(&s, args);
        self.checking.lock().unwrap_or_else(|e| e.into_inner()).remove(s.dir);
        *check.done.lock().unwrap_or_else(|e| e.into_inner()) = Some(found.clone());
        check.told.notify_all();
        found
    }

    pub fn answer(&self, op: &str, args: &Value) -> Option<Result<Value, String>> {
        Some(match op {
            "live-data-cached" => self.cached(&source(args), args["bundled"].as_i64().unwrap_or(0)),
            "live-data-check" => self.check(args),
            _ => return None,
        }.map(|v| json!(v)))
    }
}
