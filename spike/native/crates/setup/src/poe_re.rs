//! What poe.re itself kept in today's app: the filters saved on its page. Once,
//! while today's app is closed, from a copy, and only that one site's own
//! storage: no cookies, no other site. It goes into the page here the first
//! time poe.re opens in a tool, and only what that page doesn't have yet.
use crate::files::{make_dir, now_ms, parse, read_text, write_synced};
use crate::{import, storage};
use serde_json::{Map, Value, json};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const SITE: &str = "https://poe.re";
const FILE: &str = "poe-re.json";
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

/// Before any page is there. None: nothing to say of it.
pub fn once(kept: &Path, source: impl FnOnce() -> Option<PathBuf>) -> Option<String> {
    let before = read_text(&kept.join(FILE)).ok().and_then(|t| parse(&t)).unwrap_or_default();
    if before["done"] == true { return None }
    let from = source()?;
    import::apart(&from, kept).ok()?;
    if is_open(&from) { return Some("filters saved on poe.re: the app you had is open, so they come at a later start".into()) }
    let tries = before["tries"].as_i64().unwrap_or(0) + 1;
    let got = storage::bring_of(&from, &kept.join(COPY), SITE, &wanted);
    // Opened meanwhile: what was read may be half of a save.
    if is_open(&from) { return None }
    let done = got.problem.is_none() || tries >= TRIES;
    let n = got.values.len();
    let mut now = json!({ "done": done, "tries": tries });
    if done && n > 0 { (now["at"], now["values"]) = (now_ms().into(), got.values.into()) }
    if let Err(e) = make_dir(kept).and_then(|_| write_synced(&kept.join(FILE), now.to_string().as_bytes())) {
        return Some(format!("filters saved on poe.re: not kept, {}", e.said));
    }
    match (got.problem, n) {
        (None, 0) => None,
        (None, n) => Some(format!("filters saved on poe.re: {n} of its settings are ready for the page")),
        (Some(why), n) if done => Some(format!("filters saved on poe.re: {n} of its settings are ready for the page, not all could be read. {why}")),
        (Some(why), _) => Some(format!("filters saved on poe.re: couldn't be read, so the next start tries again. {why}")),
    }
}

/// JavaScript for the start of every page shown inside a tool; it does
/// something on poe.re alone, once. What the page has stays as it is.
pub fn script(kept: &Path) -> Option<String> {
    let v = parse(&read_text(&kept.join(FILE)).ok()?)?;
    let (at, values): (i64, &Map<String, Value>) = (v["at"].as_i64()?, v["values"].as_object().filter(|v| !v.is_empty())?);
    let json = Value::Object(values.clone()).to_string().replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029");
    Some(format!("try{{if(location.origin==='{SITE}'&&top===self&&localStorage.getItem('woke.broughtOver')!=='{at}'){{for(const [k,v] of Object.entries({json}))if(localStorage.getItem(k)===null)localStorage.setItem(k,v);localStorage.setItem('woke.broughtOver','{at}')}}}}catch{{}}"))
}
