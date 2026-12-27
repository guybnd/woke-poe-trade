//! Your deaths, and the mods of the maps they were in. Ported from
//! death-recap/death-log.ts, store.ts and poe2/rules.ts.
//!
//! The game logs "<name> has been slain." and nothing else: no killer, no
//! damage, no mods. Mods are known when the map was checked before it was
//! opened, or read off the game's own list; a match says how sure it is.
use crate::saved::{More, each, no, num_or, soft, whole, whole_or};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;
use woke_play::areas::{Rules, is_league_run};
use woke_play::line::{self, Said};
use woke_play::runs::{self, Counts, MapRuns, Step};

const MOST_DEATHS: usize = 1000;
const MOST_RUNS: usize = 3000;
const MOST_CHECKS: usize = 200;
/// Rerolled in place: the mouse comes back to within a slot of where it was.
const SLOT: f64 = 30.;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mod {
    #[serde(deserialize_with = "soft")]
    pub matcher: String,
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub roll: Option<f64>,
}
/// A map whose mods were read from its text.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Check {
    pub at: i64,
    pub name: String,
    pub tier: Option<i64>,
    pub mods: Vec<Mod>,
    /// Lines the stat data can't read.
    pub unknown: Vec<String>,
    /// Where the mouse was.
    pub position: Option<(f64, f64)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Match { /** From the game's own list, in the map. */ Screen, Exact, Likely }

/// A map entered with mods known for it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Run {
    #[serde(deserialize_with = "soft")]
    pub key: String,
    #[serde(deserialize_with = "soft")]
    pub name: String,
    #[serde(deserialize_with = "whole")]
    pub level: i64,
    #[serde(deserialize_with = "whole")]
    pub at: i64,
    #[serde(deserialize_with = "whole_or", skip_serializing_if = "Option::is_none")]
    pub tier: Option<i64>,
    #[serde(deserialize_with = "each")]
    pub mods: Vec<Mod>,
    #[serde(deserialize_with = "soft")]
    pub unknown: Vec<String>,
    #[serde(rename = "match", deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub matched: Option<Match>,
    /// How many checks could have been this map.
    #[serde(deserialize_with = "whole_or", skip_serializing_if = "Option::is_none")]
    pub candidates: Option<i64>,
    #[serde(deserialize_with = "whole_or", skip_serializing_if = "Option::is_none")]
    pub checked_at: Option<i64>,
    /// By tier alone: the copied map had no area's name.
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub by_tier: bool,
    #[serde(flatten)]
    pub more: More,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Voice { #[serde(deserialize_with = "soft")] pub name: String, #[serde(deserialize_with = "whole")] pub ms_before: i64 }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Death {
    #[serde(deserialize_with = "soft")]
    pub id: String,
    #[serde(deserialize_with = "whole")]
    pub at: i64,
    #[serde(deserialize_with = "soft")]
    pub character: String,
    #[serde(deserialize_with = "soft")]
    pub area_id: String,
    #[serde(deserialize_with = "soft")]
    pub key: String,
    /// The map it happened in, side areas included.
    #[serde(deserialize_with = "soft")]
    pub run_key: Option<String>,
    /// Its row in Sessions when that's neither: a side area of a logbook.
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub row_key: Option<String>,
    #[serde(deserialize_with = "soft")]
    pub name: String,
    #[serde(deserialize_with = "whole")]
    pub level: i64,
    /// Which one in that map.
    #[serde(deserialize_with = "whole")]
    pub nth: i64,
    #[serde(deserialize_with = "whole")]
    pub since_enter_ms: i64,
    /// The time above is since coming back.
    #[serde(deserialize_with = "soft")]
    pub returned: bool,
    /// The last to speak: a clue, not the killer.
    #[serde(deserialize_with = "soft")]
    pub voice: Option<Voice>,
    #[serde(flatten)]
    pub more: More,
}
impl Death {
    /// Counted together for "2nd death in this map".
    fn group(&self) -> (&str, &str) { (self.run_key.as_deref().unwrap_or(&self.key), &self.character) }
}

// ---- which check was this map ----

fn area_name(name: &str) -> String {
    let n = name.strip_prefix("Blighted ").or_else(|| name.strip_prefix("Blight-ravaged ")).unwrap_or(name);
    woke_base::text::trim(n.strip_suffix(" Map").unwrap_or(n)).to_lowercase()
}
const HALF_HOUR: i64 = 30 * 60_000;
/// T15 and below: tier + 67. T16 and up vary, 83 to 85.
fn fits_poe1(tier: Option<i64>, level: i64) -> bool { tier.is_none_or(|t| if t >= 16 { level >= 83 } else { level == t + 67 }) }
/// A waystone sets its map's level: tier + 64.
fn fits_poe2(tier: i64, level: i64) -> bool { if tier >= 16 { level >= 80 } else { level == 64 + tier } }

/// The check it was, how sure, among how many, and whether by tier alone.
fn matching(r: &Rules, checks: &[Check], map: &Entry) -> Option<(usize, Match, usize, bool)> {
    let find = |within: i64, fits: &dyn Fn(&Check) -> bool| {
        let all: Vec<usize> = (0..checks.len()).filter(|i| { let c = &checks[*i]; c.at <= map.at + 1000 && map.at - c.at <= within && fits(c) }).collect();
        // The newest; of two at once, the later.
        all.iter().copied().reduce(|a, b| if checks[b].at >= checks[a].at { b } else { a }).map(|i| (i, all.len()))
    };
    if r.in_poe2() {
        // A castle takes no waystone.
        if is_league_run(&map.key) { return None }
        return find(HALF_HOUR, &|c| c.tier.is_some_and(|t| fits_poe2(t, map.level))).map(|(i, n)| (i, Match::Likely, n, true))
    }
    let name = area_name(&map.name);
    if let Some((i, n)) = find(12 * 60 * 60_000, &|c| area_name(&c.name) == name && fits_poe1(c.tier, map.level)) {
        let sure = n == 1 && map.at - checks[i].at <= HALF_HOUR;
        return Some((i, if sure { Match::Exact } else { Match::Likely }, n, false))
    }
    // Maps of 3.30 copy without an area's name.
    find(HALF_HOUR, &|c| c.tier.is_some() && matches!(area_name(&c.name).as_str(), "" | "map") && fits_poe1(c.tier, map.level)).map(|(i, n)| (i, Match::Likely, n, true))
}
/// Without the copy's roll range: "+26(26-30)% to" -> "+26% to".
pub fn clean(text: &str) -> String {
    static RANGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"((?-u:\d)+(?:\.(?-u:\d)+)?)\((?-u:\d)+(?:\.(?-u:\d)+)?-(?-u:\d)+(?:\.(?-u:\d)+)?\)").unwrap());
    let t = RANGE.replace_all(text, "$1");
    t.strip_suffix(" — Unscalable Value").unwrap_or(&t).into()
}

// ---- the log ----

/// A map entered, or come back to.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry { pub key: String, pub name: String, pub level: i64, pub at: i64, pub returned: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum Event { Map(Entry), Death(Death) }

pub struct Tracker {
    area: String,
    level: i64,
    key: String,
    name: String,
    entered_at: i64,
    returned: bool,
    run: Option<String>,
    row: Option<String>,
    /// PoE 2 names the zone again each time its world map closes.
    told: bool,
    voices: Vec<(String, i64)>,
    /// Areas other than maps been in before.
    visited: HashSet<String>,
    runs: MapRuns,
    /// The same with logbooks as runs, as Sessions lists them.
    rows: MapRuns,
}
impl Default for Tracker {
    fn default() -> Tracker { Tracker { area: String::new(), level: 0, key: String::new(), name: String::new(), entered_at: 0, returned: false, run: None, row: None, told: false, voices: vec![], visited: HashSet::new(), runs: MapRuns::new(Counts::Deaths), rows: MapRuns::new(Counts::Story) } }
}
impl Tracker {
    /// The instance you're in.
    pub fn here(&self) -> &str { &self.key }

    /// Lines can come again: a death saved already is dropped by [`Deaths`].
    pub fn feed(&mut self, r: &Rules, text: &str, at: i64, said: Option<&Said>) -> Option<Event> {
        match said {
            Some(Said::Area { id, level, seed }) => {
                (self.area, self.level, self.key) = (id.clone(), i64::from(*level), runs::key(id, seed));
                (self.name, self.told, self.entered_at) = (String::new(), false, at);
                self.voices.clear();
                let step = self.runs.enter(r, id, seed);
                self.returned = match &step { Step::Map { new, .. } => !new, _ => !self.visited.insert(self.key.clone()) };
                self.run = step.run().map(Into::into);
                let row = self.rows.enter(r, id, seed);
                self.row = match row { Step::Side { run, .. } if self.run.is_none() => run, _ => None };
                None
            }
            Some(Said::Zone(name)) => {
                self.name = name.clone();
                if self.told || !Counts::Deaths.is_map(r, &self.area) || Counts::Deaths.stays(r, &self.area) { return None }
                self.told = true;
                Some(Event::Map(Entry { key: self.key.clone(), name: name.clone(), level: self.level, at, returned: self.returned }))
            }
            Some(Said::Death(who)) => {
                if self.area.is_empty() { return None }
                // Your own skills speak too, under your name.
                let heard = self.voices.iter().rfind(|(n, t)| n != who && at - t <= 60_000);
                let name = if self.name.is_empty() { r.table_name(&self.area).unwrap_or(&self.area).into() } else { self.name.clone() };
                Some(Event::Death(Death {
                    id: format!("{at}:{who}"), at, character: who.clone(), area_id: self.area.clone(), key: self.key.clone(), run_key: self.run.clone(), row_key: self.row.clone(), name, level: self.level,
                    nth: 0, since_enter_ms: (at - self.entered_at).max(0), returned: self.returned, voice: heard.map(|(n, t)| Voice { name: n.clone(), ms_before: at - t }), more: More::new(),
                }))
            }
            Some(_) => None,
            None => {
                // Capitalised names on INFO lines: others hold "Word: value" too.
                static VOICE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[INFO Client (?-u:\d)+\] ([A-Z](?:(?-u:\w)|[ ,'-]){1,40}: )").unwrap());
                if VOICE.captures_iter(text).any(|c| !c[1].starts_with("Successfully ")) && let Some(who) = line::speaker(text) {
                    if self.voices.len() > 5 { self.voices.remove(0); }
                    self.voices.push((who.into(), at));
                }
                None
            }
        }
    }
}

// ---- what is kept ----

/// deaths.json, newest first, and the checks waiting for their map.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Deaths {
    #[serde(deserialize_with = "each")]
    pub deaths: Vec<Death>,
    #[serde(deserialize_with = "each")]
    pub runs: Vec<Run>,
    #[serde(skip)]
    checks: Vec<Check>,
}
fn newest<T>(list: &mut Vec<T>, most: usize, at: impl Fn(&T) -> i64) {
    list.sort_by_key(|x| std::cmp::Reverse(at(x)));
    list.truncate(most);
}
impl Deaths {
    pub fn run(&self, key: &str) -> Option<&Run> { self.runs.iter().find(|r| r.key == key) }
    /// What the file held goes under what the log gave meanwhile.
    pub fn load(&mut self, saved: Deaths) {
        let known: HashSet<String> = saved.deaths.iter().map(|d| d.id.clone()).collect();
        self.deaths.retain(|d| !known.contains(&d.id));
        let heard = !self.deaths.is_empty();
        self.deaths.extend(saved.deaths);
        newest(&mut self.deaths, MOST_DEATHS, |d| d.at);
        if heard { self.recount() }
        let known: HashSet<String> = saved.runs.iter().map(|r| r.key.clone()).collect();
        self.runs.retain(|r| !known.contains(&r.key));
        self.runs.extend(saved.runs);
        newest(&mut self.runs, MOST_RUNS, |r| r.at);
        self.prune();
    }
    fn recount(&mut self) {
        let mut seen: HashMap<(String, String), i64> = HashMap::new();
        for d in self.deaths.iter_mut().rev() {
            let (run, who) = d.group();
            let n = seen.entry((run.into(), who.into())).or_default();
            *n += 1;
            d.nth = *n;
        }
    }
    /// Once old deaths drop off, maps from before them would count as none.
    fn prune(&mut self) { if self.deaths.len() >= MOST_DEATHS && let Some(oldest) = self.deaths.last().map(|d| d.at) { self.runs.retain(|r| r.at >= oldest) } }

    /// False: it's there already.
    pub fn died(&mut self, mut d: Death) -> bool {
        if self.deaths.iter().any(|x| x.id == d.id) { return false }
        d.nth = self.deaths.iter().filter(|x| x.group() == d.group()).count() as i64 + 1;
        self.deaths.insert(0, d);
        newest(&mut self.deaths, MOST_DEATHS, |d| d.at);
        self.prune();
        true
    }
    pub fn check(&mut self, c: Check) {
        let near = |a: Option<(f64, f64)>, b: Option<(f64, f64)>| a.zip(b).is_some_and(|(a, b)| (a.0 - b.0).abs() <= SLOT && (a.1 - b.1).abs() <= SLOT);
        self.checks.retain(|x| x.name != c.name || x.tier != c.tier || !(x.mods == c.mods && x.unknown == c.unknown || near(x.position, c.position)));
        self.checks.push(c);
        self.checks.drain(..self.checks.len().saturating_sub(MOST_CHECKS));
    }
    /// A map opened while you play. Lines read back use up no checks: one made
    /// now says nothing about a map from before. True: there is something to save.
    pub fn entered(&mut self, r: &Rules, map: &Entry) -> bool {
        if map.returned || self.run(&map.key).is_some() { return false }
        let Some((i, how, n, by_tier)) = matching(r, &self.checks, map) else { return false };
        let c = self.checks.remove(i);
        self.runs.insert(0, Run { key: map.key.clone(), name: map.name.clone(), level: map.level, at: map.at, tier: c.tier, mods: c.mods, unknown: c.unknown, matched: Some(how), candidates: Some(n as i64), checked_at: Some(c.at), by_tier, more: More::new() });
        self.runs.truncate(MOST_RUNS);
        true
    }
    /// Read off the screen in this map: they beat a check, which was a guess,
    /// unless part of the list was hidden.
    pub fn on_screen(&mut self, map: &Entry, mods: Vec<Mod>, unknown: Vec<String>) -> bool {
        let before = self.run(&map.key);
        if before.is_some_and(|b| mods.len() + unknown.len() < b.mods.len() + b.unknown.len()) { return false }
        let (at, tier) = before.map_or((map.at, None), |b| (b.at, b.tier));
        self.runs.retain(|r| r.key != map.key);
        self.runs.insert(0, Run { key: map.key.clone(), name: map.name.clone(), level: map.level, at, tier, mods, unknown, matched: Some(Match::Screen), ..Run::default() });
        self.runs.truncate(MOST_RUNS);
        true
    }
}

/// "2nd".
pub fn ordinal(n: i64) -> String {
    let end = match (n % 100, n % 10) { (11..=13, _) => "th", (_, 1) => "st", (_, 2) => "nd", (_, 3) => "rd", _ => "th" };
    format!("{n}{end}")
}
/// "5s", "1:57", "1h 02m".
pub fn short_time(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    if s < 60 { format!("{s}s") } else if s < 3600 { format!("{}:{:02}", s / 60, s % 60) } else { format!("{}h {:02}m", s / 3600, s % 3600 / 60) }
}
