//! Game patches on a price chart: which fall in its time (today's
//! shared/patch-marks.ts). Their words are placed by woke_ui's chart.
//! One that list doesn't have stands at your first game start on it, by the game's log
//! (shared/game-version.ts): each start writes the game's version there.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use woke_base::lock;
use woke_net::js::date_parse;

#[derive(Deserialize)]
struct Patch { v: String, at: String, #[serde(default)] title: Option<String> }
/// `league/patches.json`.
#[derive(Deserialize)]
pub(crate) struct Patches { #[serde(default)] poe1: Vec<Patch>, #[serde(default)] poe2: Vec<Patch> }

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Mark { pub at: f64, pub label: String, pub title: String, /** Known only by your own first start on it. */ pub seen: bool }

impl Patches {
    /// Inside the range, first to last. One on the axis itself says nothing.
    pub fn within(&self, poe2: bool, from: f64, to: f64, seen: &[Version]) -> Vec<Mark> {
        let list = if poe2 { &self.poe2 } else { &self.poe1 };
        let known = |v: &str| list.iter().any(|p| p.v.eq_ignore_ascii_case(v) && date_parse(&p.at).is_some());
        let mut out: Vec<Mark> = list.iter().filter_map(|p| {
            let at = date_parse(&p.at)?;
            Some(Mark { at, label: p.v.clone(), title: p.title.clone().filter(|t| !t.is_empty()).unwrap_or_else(|| format!("{} Patch Notes", p.v)), seen: false })
        }).chain(seen.iter().filter(|s| !known(&s.v)).map(|s| Mark { at: s.at, label: format!("seen {}", s.v), title: format!("Patch {}", s.v), seen: true })).collect();
        out.retain(|m| m.at > from && m.at <= to);
        out.sort_by(|a, b| a.at.total_cmp(&b.at));
        out
    }
}

/// A version of the game, and when this PC first ran it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Version { pub v: String, pub at: f64 }
/// As today's page kept them (`woke.seenVersions`).
#[derive(Default, Serialize, Deserialize)]
struct Seen { #[serde(default)] poe1: Vec<Version>, #[serde(default)] poe2: Vec<Version>, #[serde(skip)] file: PathBuf }
static SEEN: Mutex<Option<Seen>> = Mutex::new(None);
/// In the app's own folder.
pub const SEEN_FILE: &str = "seen-versions.json";
const MOST: usize = 40;

/// A version of this game, not of the other one: PoE 1's are 3.x and up, PoE 2's 0.x, and 1.x one day.
fn fits(v: &str, poe2: bool) -> bool {
    let mut n = v.split('.').map(|n| n.trim_end_matches(|c: char| c.is_ascii_lowercase()).parse::<u32>().unwrap_or(0));
    let (major, minor) = (n.next().unwrap_or(0), n.next().unwrap_or(0));
    // PoE 2's 0.x patches were 4.1 to 4.5 once, and could be kept as PoE 1's.
    if poe2 { major < 3 } else { major >= 3 && !(major == 4 && (1..=5).contains(&minor)) }
}
/// "[HTTP2] User agent: PoE release/tags/3.30.0e Windows x64": the version in it. The game is the one whose log it is.
fn version_in(line: &str, poe2: bool) -> Option<String> {
    let agent = line.split_once("User agent: PoE ")?.1.split_whitespace().next()?;
    let (branch, v) = agent.split_once("/tags/")?;
    if !poe2 && branch == "poe2_production" { return None }
    let parts: Vec<&str> = v.split('.').collect();
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let [major, minor, last] = parts[..] else { return None };
    if !digits(major) || !digits(minor) || !digits(last.strip_suffix(|c: char| c.is_ascii_lowercase()).unwrap_or(last)) { return None }
    let v = format!("{}.{minor}.{last}", if poe2 && major == "4" { "0" } else { major });
    fits(&v, poe2).then_some(v)
}
/// Keeps the first time of each, and the newest of too many. False: nothing new.
fn add(list: &mut Vec<Version>, v: String, at: f64) -> bool {
    if list.iter().any(|s| s.v == v && s.at <= at) { return false }
    let mut next: Vec<Version> = list.iter().filter(|s| s.v != v).cloned().collect();
    next.push(Version { v: v.clone(), at });
    next.sort_by(|a, b| a.at.total_cmp(&b.at));
    next.drain(..next.len().saturating_sub(MOST));
    if !next.iter().any(|s| s.v == v) { return false }
    *list = next;
    true
}
/// Reads those of the runs before. `kept`: the app's own folder.
pub fn open_seen(kept: &Path) {
    let file = kept.join(SEEN_FILE);
    let mut s: Seen = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    s.poe1.retain(|x| fits(&x.v, false));
    s.poe2.retain(|x| fits(&x.v, true));
    s.file = file;
    *lock(&SEEN) = Some(s);
}
/// A line of the game's log, and when it was written.
pub fn heard(line: &str, poe2: bool, at: impl FnOnce() -> Option<i64>) {
    let Some(v) = version_in(line, poe2) else { return };
    let Some(at) = at() else { return };
    let mut seen = lock(&SEEN);
    let Some(s) = seen.as_mut() else { return };
    if add(if poe2 { &mut s.poe2 } else { &mut s.poe1 }, v, at as f64) { let _ = serde_json::to_vec(s).map(|b| woke_base::file::cache(&s.file, &b)); }
}
pub(crate) fn seen(poe2: bool) -> Vec<Version> {
    lock(&SEEN).as_ref().map(|s| if poe2 { s.poe2.clone() } else { s.poe1.clone() }).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_from_the_games_log() {
        let line = |tag: &str| format!("2026/12/20 10:00:00 1 abc [INFO Client 1] [HTTP2] User agent: PoE {tag} Windows x64");
        for (tag, one, two) in [
            ("release/tags/3.30.0e", Some("3.30.0e"), None), ("poe2_production/tags/0.5.5h", None, Some("0.5.5h")),
            ("poe2_production/tags/4.5.5b", None, Some("0.5.5b")), ("release/tags/1.0.0", None, Some("1.0.0")), ("release/tags/4.0.0", Some("4.0.0"), Some("0.0.0")), ("release/tags/x", None, None),
        ] {
            assert_eq!((version_in(&line(tag), false).as_deref(), version_in(&line(tag), true).as_deref()), (one, two), "{tag}");
        }
        let mut l = vec![];
        assert!(add(&mut l, "3.30.0".into(), 50.) && !add(&mut l, "3.30.0".into(), 60.) && add(&mut l, "3.30.0".into(), 40.));
        for n in 0..MOST { add(&mut l, format!("3.31.{n}"), 100. + n as f64); }
        assert!(l.len() == MOST && l[0].v == "3.31.0" && !add(&mut l, "3.29.0".into(), 1.));
    }
    #[test]
    fn a_patch_the_list_lacks_stands_where_you_first_ran_it() {
        let p: Patches = serde_json::from_str(r#"{"poe1":[{"v":"3.30.0B","at":"2026-12-02T00:00:00Z"}]}"#).unwrap();
        let at = date_parse("2026-12-04T00:00:00Z").unwrap();
        let seen = [Version { v: "3.30.0b".into(), at }, Version { v: "3.30.0c".into(), at }];
        let all = p.within(false, 0., f64::MAX, &seen);
        assert_eq!(all.iter().map(|m| (m.label.as_str(), m.seen)).collect::<Vec<_>>(), [("3.30.0B", false), ("seen 3.30.0c", true)]);
    }

    #[test]
    fn only_patches_inside_the_range() {
        let p: Patches = serde_json::from_str(r#"{"about":"x","poe1":[{"v":"3.30.0b","at":"2026-12-02T00:00:00Z"},{"v":"3.30.0","at":"2026-12-01T00:00:00Z","title":"3.30.0 Notes"}]}"#).unwrap();
        let at = |s: &str| date_parse(s).unwrap();
        let all = p.within(false, at("2026-11-30T00:00:00Z"), at("2026-12-03T00:00:00Z"), &[]);
        assert_eq!(all.iter().map(|m| (m.label.as_str(), m.title.as_str())).collect::<Vec<_>>(), [("3.30.0", "3.30.0 Notes"), ("3.30.0b", "3.30.0b Patch Notes")]);
        assert_eq!(p.within(false, at("2026-12-01T00:00:00Z"), at("2026-12-03T00:00:00Z"), &[]).len(), 1);
        assert!(p.within(true, 0., f64::MAX, &[]).is_empty());
    }
}
