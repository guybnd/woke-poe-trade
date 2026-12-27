//! poe.re (poe2.re in PoE 2), where a search is put together: its page, and what
//! is read there to save it.
use crate::starters::most;
use serde_json::Value;
use woke_base::text::trim;

/// What it is called.
pub fn name(poe2: bool) -> &'static str { if poe2 { "poe2.re" } else { "poe.re" } }
/// PoE 2's root leads to your favourites, which are empty for someone new.
pub fn url(poe2: bool) -> &'static str { if poe2 { "https://poe2.re/waystone" } else { "https://poe.re/" } }

/// Reads the search the page has built, and which page it is.
pub fn script(poe2: bool) -> &'static str { if poe2 { POE2 } else { POE1 } }
const POE1: &str = "(() => {
  const t = document.querySelector('.rrb-result-text')
  const h = document.querySelector('h1.page-header')
  return { found: !!t, text: t ? t.textContent : '', page: h ? h.textContent : '', path: location.pathname }
})()";
/// While it works one out the box holds a spinner, and the search in a hidden part.
const POE2: &str = "(() => {
  const t = document.querySelector('.rrb-result-text')
  const busy = t && t.classList.contains('rrb-result-loading') ? t.querySelector('.rrb-result-hidden') : null
  const h = document.querySelector('h1.page-header')
  const text = busy ? busy.textContent : (t ? t.textContent : '')
  return { found: !!t, text: text || '', page: h ? h.textContent : '', path: location.pathname }
})()";

/// `found`: its box for the result is there, empty as long as nothing is picked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Built { pub found: bool, pub text: String, pub page: String, pub path: String }
impl Built {
    pub fn read(v: &Value) -> Built {
        let s = |k: &str| v[k].as_str().unwrap_or("");
        Built { found: v["found"] == true, text: trim(s("text")).into(), page: trim(s("page")).into(), path: s("path").into() }
    }
}
/// The folder for a search of that page.
pub fn folder(path: &str, poe2: bool) -> &'static str {
    let page = path.trim_start_matches('/').split(['/', '?', '#']).next().unwrap_or("").to_lowercase();
    match (poe2, page.as_str()) {
        (true, "waystone") => "PoE 2/Waystones", (true, "tablet") => "PoE 2/Tablets", (true, "relic") => "PoE 2/Relics", (true, "vendor") => "PoE 2/Vendor", (true, "item") => "PoE 2/Items", (true, _) => "PoE 2",
        (_, "maps") => "Maps", (_, "vendor") => "Vendor", (_, "gems") => "Gems", (_, "items") => "Items", (_, "boat") => "Boat", (_, "expedition") => "Expedition", (_, "heist") => "Heist",
        (_, "beast") => "Bestiary", (_, "tattoo") => "Tattoo", (_, "runegraft") => "Runegraft", (_, "scarab") => "Scarab", _ => "poe.re",
    }
}
/// A name to start from: the page's heading without the "Regex" at its end.
pub fn suggested(page: &str, path: &str, poe2: bool) -> String {
    let t = trim(page);
    let cut = t.len().checked_sub(5).filter(|n| t.is_char_boundary(*n) && t[*n..].eq_ignore_ascii_case("regex")).map_or(t, |n| trim(&t[..n]));
    if cut.is_empty() { woke_tree::paths::leaf(folder(path, poe2)).into() } else { cut.into() }
}
/// What is on the clipboard, if it could be a search: one line, no longer than the game takes.
pub fn on_clipboard(text: &str) -> Option<&str> {
    let t = trim(text);
    (!t.is_empty() && !t.contains(['\r', '\n']) && woke_base::text::utf16(t) <= most()).then_some(t)
}
