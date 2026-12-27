//! What other sites themselves kept in today's app: the filters saved on poe.re and
//! poe2.re, and the challenges ticked by hand in the challenge guide. Once for each,
//! while today's app is closed, from a copy, and only the site's own storage: no
//! cookies, no other site. It goes into the site's page here the first time that opens
//! in a tool, and only what the page doesn't have yet.
use crate::files::{make_dir, now_ms, parse, read_text, write_synced};
use crate::{import, storage};
use serde_json::{Map, Value, json};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Each site's name, and what it kept, here. The guide is the one `woke_challenges::pages::GUIDE` names:
/// the ticks of a guide at another address, set by the player, don't come along.
const SITES: [(&str, &str); 3] = [("poe.re", "poe-re.json"), ("poe2.re", "poe2-re.json"), ("craniumviolence.github.io", "challenge-guide.json")];
const COPY: &str = "poe-re-copy";
const TRIES: i64 = 3;

/// The page has no login today. Should it get one, that stays behind.
fn wanted(key: &str) -> bool {
    let k = key.to_ascii_lowercase();
    !["token", "password", "secret", "login", "oauth", "jwt", "cookie"].iter().any(|w| k.contains(w))
}

/// Today's app has this file open for itself alone as long as it runs, and
/// Windows removes it after. One left by a power cut can be read.
fn is_open(from: &Path) -> bool {
    std::fs::File::open(from.join("lockfile")).is_err_and(|e| e.kind() != ErrorKind::NotFound)
}

/// Before any page is there. What there is to say of it.
pub fn once(kept: &Path, source: impl FnOnce() -> Option<PathBuf>) -> Vec<String> {
    once_with(kept, source, &storage::WAITS)
}
/// For tests: with waits of their own.
#[doc(hidden)]
pub fn once_with(kept: &Path, source: impl FnOnce() -> Option<PathBuf>, waits: &[u64]) -> Vec<String> {
    let had = |file: &str| read_text(&kept.join(file)).ok().and_then(|t| parse(&t)).unwrap_or_default();
    let todo: Vec<_> = SITES.into_iter().map(|(site, file)| (site, file, had(file))).filter(|(.., had)| had["done"] != true).collect();
    if todo.is_empty() { return vec![] }
    let Some(from) = source() else { return vec![] };
    if import::apart(&from, kept).is_err() { return vec![] }
    if is_open(&from) { return vec!["filters saved on poe.re and poe2.re, and ticks in the challenge guide: the app you had is open, so they come at a later start".into()] }
    todo.into_iter().filter_map(|(site, file, had)| one(kept, &from, site, file, had["tries"].as_i64().unwrap_or(0) + 1, waits)).collect()
}
fn one(kept: &Path, from: &Path, site: &str, file: &str, tries: i64, waits: &[u64]) -> Option<String> {
    let got = storage::bring_of(from, &kept.join(COPY), &format!("https://{site}"), &wanted, waits);
    // Opened meanwhile: what was read may be half of a save.
    if is_open(from) { return None }
    let done = got.problem.is_none() || tries >= TRIES;
    let n = got.values.len();
    let mut now = json!({ "done": done, "tries": tries });
    if done && n > 0 { (now["at"], now["values"]) = (now_ms().into(), got.values.into()) }
    if let Err(e) = make_dir(kept).and_then(|_| write_synced(&kept.join(file), now.to_string().as_bytes())) {
        return Some(format!("saved on {site}: not kept, {}", e.said));
    }
    match (got.problem, n) {
        (None, 0) => None,
        (None, n) => Some(format!("saved on {site}: {n} of its settings are ready for the page")),
        (Some(why), n) if done => Some(format!("saved on {site}: {n} of its settings are ready for the page, not all could be read. {why}")),
        (Some(why), _) => Some(format!("saved on {site}: couldn't be read, so the next start tries again. {why}")),
    }
}

/// JavaScript for the start of every page shown inside a tool; it does something
/// on these sites alone, once on each. What the page has stays as it is.
pub fn script(kept: &Path) -> Option<String> {
    let all: Vec<String> = SITES.into_iter().filter_map(|(site, file)| {
        let v = parse(&read_text(&kept.join(file)).ok()?)?;
        let (at, values): (i64, &Map<String, Value>) = (v["at"].as_i64()?, v["values"].as_object().filter(|v| !v.is_empty())?);
        let json = Value::Object(values.clone()).to_string().replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029");
        Some(format!("try{{if(location.origin==='https://{site}'&&top===self&&localStorage.getItem('woke.broughtOver')!=='{at}'){{for(const [k,v] of Object.entries({json}))if(localStorage.getItem(k)===null)localStorage.setItem(k,v);localStorage.setItem('woke.broughtOver','{at}')}}}}catch{{}}"))
    }).collect();
    (!all.is_empty()).then(|| all.join("\n"))
}
