//! Other sites shown inside a tool (<webview> in today's app): what the page
//! asks of them, and what it hears back. `windows.rs` shows them; the rules
//! here are today's (main/src/woke/web-guard.ts).
use crate::desk::is_web;
use serde_json::{Value, json};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub struct Site { pub id: u64, pub ask: Ask, /** With `Open`: the tool it is in, by its number in the settings. */ pub tool: Option<i64> }
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    /// A new one, on its first address.
    Open(String),
    Go(String),
    Reload,
    /// None hides it.
    Place(Option<Placed>),
    /// Runs a script on it; answer with `value` or `failed`.
    Run { call: u64, code: String },
    Shut,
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
fn styles(css: &str) -> String {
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
/// A key pressed on a site that is the app's: the page acts on it (shim.js `pressed`).
pub fn key(code: &str) -> String { format!("!{}", json!({ "key": code })) }
/// `result`: the script's own, as JSON.
pub fn value(id: u64, call: u64, result: &str) -> String { line(json!({ "id": id, "call": call, "value": serde_json::from_str::<Value>(result).unwrap_or_default() })) }
pub fn failed(id: u64, call: u64, why: &str) -> String { line(json!({ "id": id, "call": call, "error": why })) }

/// A script's answer of two whole numbers.
pub fn two(json: &str) -> Option<[i32; 2]> { serde_json::from_str(json).ok() }

#[cfg(test)]
mod tests {
    use super::*;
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
