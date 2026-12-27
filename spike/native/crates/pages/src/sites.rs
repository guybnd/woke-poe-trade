//! Other sites shown inside a tool (<webview> in today's app): what the page
//! asks of them, and what it hears back. `windows.rs` shows them; the rules
//! here are today's (main/src/woke/web-guard.ts).
use crate::desk::is_web;
use serde_json::{Value, json};
use std::sync::Mutex;
use std::time::Duration;
use woke_base::sync::Anyway;

#[derive(Clone, Debug, PartialEq)]
pub struct Site { pub id: u64, pub ask: Ask, /** With `Open`: the tool it is in, by its number in the settings. */ pub tool: Option<i64> }
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    /// A new one, on its first address.
    Open(String),
    Go(String),
    Reload,
    Back,
    Forward,
    /// None hides it.
    Place(Option<Placed>),
    /// Runs a script on it; answer with `value` or `failed`.
    Run { call: u64, code: String },
    Shut,
    /// Keys that are the window's it is in, besides the app's own. Only of the app's own windows.
    Keys(Vec<String>),
}

/// Left, top, width and height in real pixels from the page's corner.
pub type Spot = [i32; 4];
/// `cuts`: what of the page lies over it (a window in front, a menu), so it doesn't show there.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed { pub at: Spot, pub cuts: Vec<Spot> }

fn spot(v: &Value) -> Option<Spot> { v.as_array()?.iter().map(|n| n.as_i64().map(|n| n as i32)).collect::<Option<Vec<_>>>()?.try_into().ok() }

/// Where a page belongs that is in the middle of opening: `waits` is what was
/// asked of it since, `now` where it stood before.
pub fn place_of(waits: &[Ask], now: Option<&Placed>) -> Option<Placed> {
    waits.iter().rev().find_map(|a| if let Ask::Place(p) = a { Some(p.clone()) } else { None }).unwrap_or_else(|| now.cloned())
}

/// JavaScript for the start of each page of a new site: what a site kept in the app you had (woke-setup, `poe_re`).
static KEPT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
/// Once, before any site shows.
pub fn start_with(script: String) { let _ = KEPT.set(script); }
pub fn starts_with() -> Option<&'static str> { KEPT.get().map(String::as_str) }

/// Whether a site out of sight this long gives its memory back (44 MB for poe.re),
/// to open again at the same place when it is looked at. One the player clicked
/// on may hold something half done: it stays longer, and as long as its tool is open.
pub fn is_over(hidden: Duration, tool_open: bool, touched: bool) -> bool {
    let minutes = match (touched, tool_open) { (false, false) => 1, (false, true) => 5, (true, false) => 10, (true, true) => return false };
    hidden >= Duration::from_secs(minutes * 60)
}

/// Which site has the keyboard, in either browser. With two on screen the one that gets it may say so before the
/// other says that it lost it, and one that is closed out of sight never had it: only its holder gives it back.
pub struct Holder(Mutex<Option<u64>>);
pub static HOLDER: Holder = Holder(Mutex::new(None));
impl Holder {
    /// `tell`: what changes by it. In the order it happened, also for sites of two threads.
    pub fn heard(&self, id: u64, on: bool, tell: impl FnOnce()) {
        let mut now = self.0.lock().anyway();
        if on { *now = Some(id) } else if now.take_if(|n| *n == id).is_none() { return }
        tell()
    }
}

/// A web address, or the blank page one starts on.
pub fn may_show(url: &str) -> bool { url.is_empty() || url == "about:blank" || is_web(url) }

pub fn read(v: &Value) -> Option<Site> {
    let id = v["id"].as_u64()?;
    let text = |k: &str| v[k].as_str().map(str::to_string);
    let safe = |url: String| if may_show(&url) { url } else { "about:blank".into() };
    let call = v["call"].as_u64().unwrap_or(0);
    let ask = if let Some(url) = text("open") { Ask::Open(safe(url)) }
        else if let Some(url) = text("go") { Ask::Go(safe(url)) }
        else if let Some(code) = text("run") { Ask::Run { call, code } }
        else if let Some(css) = text("css") { Ask::Run { call, code: styles(&css) } }
        else if v["reload"] == true { Ask::Reload }
        else if v["shut"] == true { Ask::Shut }
        else if let Some(p) = v.get("place") { Ask::Place(spot(p).map(|at| Placed { at, cuts: v["cuts"].as_array().into_iter().flatten().filter_map(spot).collect() })) }
        else { return None };
    Some(Site { id, ask, tool: v["tool"].as_i64() })
}
/// A sheet of its own: a site's rules for inline styles don't stop it.
pub fn styles(css: &str) -> String {
    format!("(() => {{ const s = new CSSStyleSheet(); s.replaceSync({}); document.adoptedStyleSheets = [...document.adoptedStyleSheets, s]; return '' }})()", json!(css))
}

/// Not one of Electron's: the site is gone for good, and what read it stops
/// (Trade searches' live search, with its dock icon).
pub const OVER: &str = "woke-over";
fn line(v: Value) -> String { format!("!{}", json!({ "site": v })) }
/// Electron's own event names: did-start-loading, did-navigate, dom-ready,
/// did-finish-load, did-stop-loading, did-fail-load, did-navigate-in-page.
pub fn event(id: u64, name: &str, url: &str, title: &str, mut detail: Value) -> String {
    if !detail.is_object() { detail = json!({}) }
    if name.starts_with("did-navigate") { detail["url"] = json!(url) }
    line(json!({ "id": id, "event": name, "url": url, "title": title, "detail": detail }))
}
pub fn title(id: u64, title: &str) -> String { line(json!({ "id": id, "title": title })) }
/// A key pressed on a site that is the app's: the page acts on it (shim.js `pressed`),
/// or the window it is in.
pub fn key(id: u64, code: &str) -> String {
    if id >= OURS { return line(json!({ "id": id, "key": code })) }
    format!("!{}", json!({ "key": code }))
}
/// What only a window of our own hears: it has the keyboard, and where Back and Forward lead.
pub fn held(id: u64, on: bool) -> Option<String> { (id >= OURS).then(|| line(json!({ "id": id, "held": on }))) }
pub fn history(id: u64, back: bool, forward: bool) -> Option<String> { (id >= OURS).then(|| line(json!({ "id": id, "back": back, "forward": forward }))) }
/// The browser it was in is gone, and the site with it.
pub fn gone(id: u64) -> Option<String> { (id >= OURS).then(|| line(json!({ "id": id, "gone": true }))) }

/// Sites in the native windows (crates/window, `site.rs`) are numbered from here,
/// those in today's pages from 1.
pub const OURS: u64 = 1 << 40;
/// What a site in a native window tells it.
#[derive(Clone, Debug, PartialEq)]
pub enum Heard {
    /// It shows this address now. No title until it has one.
    At { url: String, title: String },
    Loads(bool),
    /// It can be read.
    Ready,
    /// No page came. `Loads(false)` follows.
    Failed,
    History { back: bool, forward: bool },
    /// What a script answered, or why it didn't.
    Answer(u64, Result<Value, String>),
    /// Nothing reads it any more: signed out, or it broke too often.
    Over,
    /// It is gone with its browser.
    Gone,
    Held(bool),
    Key(String),
}
/// Words for a native window, out of those for the page; none: they are the page's.
/// Some say nothing it needs.
pub fn ours(words: &str) -> Option<(u64, Option<Heard>)> {
    let mut v = serde_json::from_str::<Value>(words.strip_prefix('!')?).ok()?["site"].take();
    let id = v["id"].as_u64().filter(|id| *id >= OURS)?;
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    if let Some(call) = v["call"].as_u64() {
        let answer = if v["error"].is_null() { Ok(v["value"].take()) } else { Err(text(&v["error"])) };
        return Some((id, Some(Heard::Answer(call, answer))))
    }
    let is = |k: &str| v[k] == true;
    let heard = match v["event"].as_str() {
        None if is("gone") => Heard::Gone,
        None if v["key"].is_string() => Heard::Key(text(&v["key"])),
        None if v["held"].is_boolean() => Heard::Held(is("held")),
        None if v["back"].is_boolean() => Heard::History { back: is("back"), forward: is("forward") },
        Some("did-navigate" | "did-navigate-in-page" | "page-title-updated") => Heard::At { url: text(&v["url"]), title: text(&v["title"]) },
        Some("did-start-loading") => Heard::Loads(true),
        Some("did-stop-loading") => Heard::Loads(false),
        Some("dom-ready") => Heard::Ready,
        // One that another address replaced didn't fail.
        Some("did-fail-load") if v["detail"]["errorCode"] != -3 => Heard::Failed,
        Some(OVER) => Heard::Over,
        _ => return Some((id, None)),
    };
    Some((id, Some(heard)))
}
/// `result`: the script's own, as JSON.
pub fn value(id: u64, call: u64, result: &str) -> String { line(json!({ "id": id, "call": call, "value": serde_json::from_str::<Value>(result).unwrap_or_default() })) }
pub fn failed(id: u64, call: u64, why: &str) -> String { line(json!({ "id": id, "call": call, "error": why })) }

/// A script's answer of two whole numbers.
pub fn two(json: &str) -> Option<[i32; 2]> { serde_json::from_str(json).ok() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_site_that_has_the_keyboard_gives_it_back() {
        let keys = Holder(Mutex::new(None));
        let told = |id, on| { let mut told = false; keys.heard(id, on, || told = true); told };
        // A click in the first, then one in the second: either may speak first.
        assert!(told(1, true) && told(2, true) && !told(1, false), "the second has it");
        assert!(told(2, false) && !told(2, false));
        assert!(told(1, true) && told(1, false) && told(2, true));
        // The first is closed while you type in the second; then the second is, with the keyboard on it.
        assert!(!told(1, false) && told(2, false));
        // And back to the first.
        assert!(told(2, true) && told(1, true) && !told(2, false) && told(1, false));
    }
    #[test]
    fn a_site_out_of_sight_goes() {
        let over = |minutes: u64, open, touched| is_over(Duration::from_secs(minutes * 60), open, touched);
        assert!(!is_over(Duration::from_secs(59), false, false) && over(1, false, false));
        assert!(!over(4, true, false) && over(5, true, false));
        assert!(!over(9, false, true) && over(10, false, true) && !over(600, true, true));
    }
    #[test]
    fn the_last_place_counts() {
        let at = |x| Placed { at: [x, 0, 10, 10], cuts: vec![] };
        assert_eq!(place_of(&[], Some(&at(1))), Some(at(1)));
        assert_eq!(place_of(&[Ask::Reload], None), None);
        assert_eq!(place_of(&[Ask::Place(Some(at(2))), Ask::Place(Some(at(3))), Ask::Reload], Some(&at(1))), Some(at(3)));
        assert_eq!(place_of(&[Ask::Place(Some(at(2))), Ask::Place(None)], Some(&at(1))), None);
    }
    #[test]
    fn a_window_of_our_own_hears_only_its_sites() {
        let (id, url) = (OURS + 2, "https://poe.re/");
        let heard = |words: String| ours(&words).expect("ours").1;
        assert_eq!(heard(event(id, "did-navigate", url, "poe.re", json!({}))), Some(Heard::At { url: url.into(), title: "poe.re".into() }));
        assert_eq!(heard(event(id, "did-start-loading", url, "", json!({}))), Some(Heard::Loads(true)));
        assert_eq!(heard(event(id, "did-fail-load", url, "", json!({ "errorCode": -3 }))), None);
        assert_eq!(heard(event(id, "did-fail-load", url, "", json!({ "errorCode": -2 }))), Some(Heard::Failed));
        assert_eq!(heard(event(id, OVER, url, "", json!({}))), Some(Heard::Over));
        assert_eq!(heard(value(id, 7, "[1]")), Some(Heard::Answer(7, Ok(json!([1])))));
        assert_eq!(heard(failed(id, 7, "no")), Some(Heard::Answer(7, Err("no".into()))));
        assert_eq!(heard(key(id, "Escape")), Some(Heard::Key("Escape".into())));
        assert_eq!(heard(held(id, false).unwrap()), Some(Heard::Held(false)));
        assert_eq!(heard(history(id, true, false).unwrap()), Some(Heard::History { back: true, forward: false }));
        assert_eq!(heard(gone(id).unwrap()), Some(Heard::Gone));
        // The page's own stay the page's, to the letter.
        for words in [event(1, "did-navigate", url, "", json!({})), value(1, 7, "1"), key(1, "Escape"), "{\"name\":\"x\"}".into()] { assert_eq!(ours(&words), None, "{words}") }
        assert_eq!(key(1, "Escape"), r#"!{"key":"Escape"}"#);
        assert!(held(1, true).is_none() && history(1, true, true).is_none() && gone(1).is_none());
    }
    #[test]
    fn reads_what_the_page_asks() {
        let r = |v: Value| read(&v).unwrap().ask;
        assert_eq!(r(json!({ "id": 1, "open": "https://poe.re/" })), Ask::Open("https://poe.re/".into()));
        assert_eq!(r(json!({ "id": 1, "go": "file:///c:/x" })), Ask::Go("about:blank".into()));
        assert_eq!(r(json!({ "id": 1, "place": [1, 2, 3, 4] })), Ask::Place(Some(Placed { at: [1, 2, 3, 4], cuts: vec![] })));
        assert_eq!(r(json!({ "id": 1, "place": [1, 2, 3, 4], "cuts": [[2, 2, 1, 1], "no"] })), Ask::Place(Some(Placed { at: [1, 2, 3, 4], cuts: vec![[2, 2, 1, 1]] })));
        assert_eq!(r(json!({ "id": 1, "place": null })), Ask::Place(None));
        assert!(matches!(r(json!({ "id": 1, "call": 4, "css": "a{\"b\"}" })), Ask::Run { call: 4, code } if code.contains(r#"replaceSync("a{\"b\"}")"#)));
        assert_eq!(read(&json!({ "id": 1, "open": "", "tool": 12 })), Some(Site { id: 1, ask: Ask::Open(String::new()), tool: Some(12) }));
        assert_eq!(read(&json!({ "id": 1 })), None);
    }
}
