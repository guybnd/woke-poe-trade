//! The two pages it reads, their addresses and scripts: the guide, and your
//! profile (challenges/widget.ts).
use serde::Deserialize;
use serde_json::{Value, json};
use woke_base::text::trim;
use woke_net::js::encode_uri_component;
use woke_pages::signed;

/// CraniumCarnage's guide. Another one can be set, in case it moves.
pub const GUIDE: &str = "https://craniumviolence.github.io/";
pub const PRIVACY: &str = "https://www.pathofexile.com/my-account/privacy";

/// A challenge as the guide shows it. `done` is the guide's own tick.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Told { pub n: i64, pub name: String, pub anchor: String, pub done: bool }
/// As your profile shows it. One has no count.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Reached { pub name: String, pub have: Option<i64>, pub need: Option<i64>, pub done: bool }

pub fn guide(own: &str) -> &str {
    let url = trim(own);
    if url.get(..8).is_some_and(|s| s.eq_ignore_ascii_case("https://")) { url } else { GUIDE }
}
/// Accounts are "Name#1234" in the game and "Name-1234" in profile links.
pub fn profile(account: &str) -> String { format!("https://www.pathofexile.com/account/view-profile/{}/challenges", encode_uri_component(&trim(account).replacen('#', "-", 1))) }

pub const READ_GUIDE: &str = r"Array.from(document.querySelectorAll('.complete')).filter((el) => el.closest('h1')).map((el) => {
  const h = el.closest('h1');
  const copy = h.cloneNode(true);
  copy.querySelector('.complete').remove();
  return {
    n: Number(el.dataset.challenge),
    name: copy.textContent.trim().replace(/^\d+\s+/, ''),
    anchor: h.id,
    done: el.dataset.complete === 'yes'
  };
})";
/// It runs on the site that has your login, where only listed scripts may.
pub const READ_PROFILE: &str = signed::PROFILE;

/// The site's own tick buttons, so its counts and what it keeps stay right.
pub fn toggle(n: i64) -> String { format!("document.querySelector('.complete[data-challenge=\"{n}\"]')?.click()") }
/// Ticks only: the button toggles, and what was read may be a moment old.
pub fn tick(n: i64) -> String { format!("(() => {{ const el = document.querySelector('.complete[data-challenge=\"{n}\"]'); if (el && el.dataset.complete !== 'yes') el.click() }})()") }
pub fn scroll_to(anchor: &str) -> String {
    format!("(() => {{\n    const el = document.getElementById({});\n    if (!el) return false;\n    el.scrollIntoView();\n    window.scrollBy(0, -8);\n    return true;\n  }})()", json!(anchor))
}
/// Fits the guide to the window: our list replaces its side list, and the site's
/// phone layout (very large text below 768px) stays off beside it.
pub fn skin(ground: &str) -> String {
    format!("
    html, body {{ background: {ground} !important; }}
    #navigation, #toggle, #togglecomplete, #footer, #disclaimer {{ display: none !important; }}
    #contents {{ max-width: none !important; padding: 4px 16px 0 !important; }}
    @media screen and (max-width: 768px) {{
      html {{ max-width: none !important; padding: 0 !important; }}
      p {{ font-size: inherit !important; }}
    }}
    ::-webkit-scrollbar {{ width: 8px; }}
    ::-webkit-scrollbar-thumb {{ background: rgba(255, 255, 255, .22); border-radius: 4px; }}
  ")
}

/// What `READ_GUIDE` answered; none while it isn't the guide's page.
pub fn told(answer: &Value) -> Option<Vec<Told>> { Some(all(answer.as_array()?)) }
fn all<'a, T: Deserialize<'a>>(rows: &'a [Value]) -> Vec<T> { rows.iter().filter_map(|r| T::deserialize(r).ok()).collect() }

#[derive(Clone, Debug, PartialEq)]
pub enum Read { Got(Vec<Reached>), /** There is no such account. */ Nobody, /** Its challenges aren't shown to others. */ Private, /** It loads, or checks that we're no robot. */ Waits }
/// `tries`: how many answers had no rows, this one too. A check can take a while,
/// so a page without any counts as private late.
pub fn read(answer: &Value, tries: u32) -> Read {
    let rows = answer["rows"].as_array().map(|r| all::<Reached>(r)).unwrap_or_default();
    if !rows.is_empty() { return Read::Got(rows) }
    if answer["notFound"] == true { return Read::Nobody }
    if tries >= 15 { Read::Private } else { Read::Waits }
}
