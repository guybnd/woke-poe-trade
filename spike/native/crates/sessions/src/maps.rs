//! Each map you run: time inside, deaths, level-ups, who spoke, and the
//! character. Ported from session-story/map-log.ts, shared/map-history.ts and
//! session-story/usual.ts.
//!
//! The log names no character on a zone line: the first death or level-up after
//! the game starts decides. Kills, XP and loot aren't logged.
use crate::glance::Going;
use crate::night::GAP;
use crate::saved::{More, each, soft, whole, whole_or};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;
use woke_play::areas::{Rules, known_name};
use woke_play::line::{self, Said};
use woke_play::me::Me;
use woke_play::runs::{Counts, Step};
use woke_play::stretch::{PlayLog, State as Where, Stretch};

/// One day's file holds this many, a lot more than a day of play.
pub const MOST: usize = 1000;
/// Kept in memory and in their own small file.
pub const RECENT: usize = 20;
/// Your usual time is over this many.
const USUAL_OF: usize = 10;
/// A quick look in counts for no average.
pub const QUICK: i64 = 30_000;

/// One map instance, as saved.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapRun {
    /// "MapWorldsStrand:12".
    pub key: String,
    #[serde(default, deserialize_with = "soft")]
    pub name: String,
    #[serde(default, deserialize_with = "whole")]
    pub area_level: i64,
    #[serde(deserialize_with = "whole")]
    pub entered_at: i64,
    /// When you last came out of it.
    #[serde(default, deserialize_with = "whole")]
    pub left_at: i64,
    #[serde(deserialize_with = "whole")]
    pub map_ms: i64,
    #[serde(default, deserialize_with = "whole")]
    pub deaths: i64,
    /// Mechanics seen in it.
    #[serde(default, deserialize_with = "each")]
    pub npcs: Vec<String>,
    #[serde(default, deserialize_with = "soft")]
    pub char: Option<String>,
    #[serde(default, deserialize_with = "soft")]
    pub class_name: Option<String>,
    /// As you entered.
    #[serde(default, deserialize_with = "whole_or")]
    pub char_level: Option<i64>,
    #[serde(default, deserialize_with = "whole")]
    pub levels_gained: i64,
    #[serde(default, deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub league: Option<String>,
    #[serde(flatten)]
    pub more: More,
}

/// Class and level come with a level-up, not with a death.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Character { pub name: String, pub class: Option<String>, pub level: Option<i64> }

pub const MIRAGE: &str = "Mirage";
pub const STARFALL: &str = "Starfall Crater";
/// Who speaks, and the mechanic it means.
const NPCS: [(&str, &str); 13] = [
    ("Einhar", "Einhar"), ("Alva", "Alva"), ("Niko", "Niko"), ("Jun", "Jun"), ("=The Envoy", "Envoy"), ("=Strange Voice", "Delirium"), ("=Sister Cassia", "Blight"),
    ("Zana", "Zana"), ("=Oshabi", "Harvest"), ("Tujen", "Expedition"), ("Rog", "Expedition"), ("Dannig", "Expedition"), ("Gwennen", "Expedition"),
];
fn npc(speaker: &str) -> Option<&'static str> {
    NPCS.iter().find(|(name, _)| match name.strip_prefix('=') {
        Some(whole) => speaker == whole,
        None => speaker.strip_prefix(name).is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')),
    }).map(|n| n.1)
}
/// Every name the log can put on a map.
pub fn labels() -> impl Iterator<Item = &'static str> { NPCS.iter().map(|n| n.1).chain([MIRAGE, STARFALL]) }
/// Only the loading screen tells: the map's instance is the same.
fn is_mirage(line: &str) -> bool {
    static MIRAGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[INFO Client (?-u:\d)+\] \[LOADING SCREEN\] \(Mirage of [^)]+\)").unwrap());
    line.contains("(Mirage of ") && MIRAGE.is_match(line)
}

pub struct MapLog {
    pub current: Option<MapRun>,
    pub char: Option<Character>,
    in_map: bool,
    /// The last line took you out of it, to somewhere that is no part of a map.
    out: bool,
    /// The next "You have entered" names the map just generated.
    naming: bool,
    log: PlayLog,
    who: Me,
}
impl Default for MapLog { fn default() -> MapLog { MapLog { current: None, char: None, in_map: false, out: false, naming: false, log: PlayLog::new(Counts::Story), who: Me::default() } } }
impl MapLog {
    /// Time of the last line read.
    pub fn last_at(&self) -> i64 { self.log.last_at.unwrap_or(0) }

    /// One line. The maps that ended with it (one after a long gap, one as the next began).
    pub fn feed(&mut self, r: &Rules, text: &str, at: i64, said: Option<&Said>) -> Vec<MapRun> {
        let mut done = vec![];
        self.out = false;
        let last = self.last_at();
        // It ended with the last line, not whenever the next one comes.
        if last != 0 && at - last >= GAP { done.extend(self.finish(last)) }
        if line::is_game_start(text) { self.who.start() }
        let ended = self.log.feed(r, at, said);
        if let Some(c) = &mut self.current { c.map_ms += ended.iter().map(|s| s.of_run(&c.key)).sum::<i64>() }
        match said {
            // The map goes on if you're back in it soon.
            Some(Said::Opening) => self.leave(if last != 0 { last } else { at }),
            Some(Said::Area { id, level, .. }) => {
                self.naming = false;
                let ours = self.current.as_ref().map(|c| c.key.as_str());
                match self.log.entered.clone() {
                    Some(Step::Side { run: Some(run), .. }) if Some(run.as_str()) == ours => {
                        if id.get(..22).is_some_and(|i| i.eq_ignore_ascii_case("SettlersBossFallenStar")) { self.mark(STARFALL) }
                        self.in_map = true;
                    }
                    Some(Step::Map { key, .. }) => {
                        if Some(key.as_str()) != ours {
                            done.extend(self.finish(at));
                            let c = self.char.clone();
                            self.current = Some(MapRun {
                                key, name: known_name(id).map_or_else(|| r.map_name(id), Into::into), area_level: i64::from(*level), entered_at: at, left_at: at,
                                char_level: c.as_ref().and_then(|c| c.level), class_name: c.as_ref().and_then(|c| c.class.clone()), char: c.map(|c| c.name), ..MapRun::default()
                            });
                            self.naming = true;
                        }
                        self.in_map = true;
                    }
                    _ => { self.out = self.in_map; self.leave(at) }
                }
            }
            Some(Said::Zone(name)) => {
                if self.naming && self.in_map && let Some(c) = &mut self.current { c.name = name.clone() }
                self.naming = false;
            }
            Some(Said::Level { who, class, level }) => if self.is_me(who) {
                let level = i64::from(*level);
                self.char = Some(Character { name: who.clone(), class: Some(class.clone()), level: Some(level) });
                if self.in_map && let Some(c) = &mut self.current {
                    // On another character than was thought, or one known by a death only.
                    if c.char.as_ref() != Some(who) { run_on(c, who, Some(class.clone()), Some(level - 1)) }
                    else if c.char_level.is_none() {
                        c.class_name.get_or_insert_with(|| class.clone());
                        c.char_level = Some(level - 1 - c.levels_gained);
                    }
                    c.levels_gained += 1;
                }
            },
            Some(Said::Death(who)) => if self.is_me(who) {
                if self.char.as_ref().is_none_or(|c| c.name != *who) { self.char = Some(Character { name: who.clone(), class: None, level: None }) }
                if self.in_map && let Some(c) = &mut self.current {
                    if c.char.as_ref() != Some(who) { run_on(c, who, None, None) }
                    c.deaths += 1;
                }
            },
            Some(Said::Afk(_)) => {}
            None => if self.in_map {
                let label = match line::speaker(text) { Some(s) if line::is_info(text) => npc(s), _ => is_mirage(text).then_some(MIRAGE) };
                if let Some(l) = label { self.mark(l) }
            },
        }
        done
    }
    /// The map you're in, and since when its time runs on beside what it has; none: AFK.
    pub fn here(&self) -> Option<(&MapRun, Option<i64>)> {
        let c = self.current.as_ref().filter(|_| self.in_map)?;
        Some((c, self.log.current.as_ref().filter(|o| Stretch { at: (*o).clone(), to: o.from + 1 }.of_run(&c.key) > 0).map(|o| o.from)))
    }
    /// Where the time goes now.
    pub fn going(&self) -> Going {
        let (afk, hub) = self.log.current.as_ref().map_or((false, false), |o| (o.afk || o.state == Where::Off, o.state == Where::Hub));
        Going { heard: self.last_at(), afk, hub }
    }
    /// The map you came out of: it can still be gone back into, so it isn't saved yet.
    pub fn left(&self) -> Option<&MapRun> { self.current.as_ref().filter(|_| !self.in_map) }
    /// The same, when the last line was the one that took you out.
    pub fn just_left(&self) -> Option<&MapRun> { self.left().filter(|_| self.out) }
    fn is_me(&mut self, name: &str) -> bool {
        self.who.name = self.char.as_ref().map(|c| c.name.clone());
        self.who.seen(name)
    }
    fn mark(&mut self, label: &str) { if let Some(c) = &mut self.current && !c.npcs.iter().any(|n| n == label) { c.npcs.push(label.into()) } }
    fn leave(&mut self, at: i64) {
        if self.in_map && let Some(c) = &mut self.current { (c.left_at, self.in_map) = (at, false) }
    }
    /// The session is over, or another map started.
    pub fn finish(&mut self, at: i64) -> Option<MapRun> {
        if self.in_map && let Some(c) = &mut self.current {
            if let Some(open) = self.log.current.clone().filter(|o| at > o.from) { c.map_ms += Stretch { at: open, to: at }.of_run(&c.key) }
            (c.left_at, self.in_map) = (at, false);
        }
        self.current.take()
    }
}
fn run_on(c: &mut MapRun, name: &str, class: Option<String>, level: Option<i64>) { (c.char, c.class_name, c.char_level) = (Some(name.into()), class, level) }

/// The whole of a map: this visit, and those saved of it before. None: that has this one in it.
pub fn with_before(list: &[MapRun], run: MapRun) -> Option<MapRun> {
    Some(match list.iter().find(|m| m.key == run.key) {
        Some(old) if run.entered_at > old.entered_at && run.left_at <= old.left_at => return None,
        Some(old) if old.entered_at != run.entered_at => {
            let mut npcs = old.npcs.clone();
            for n in run.npcs { if !npcs.contains(&n) { npcs.push(n) } }
            MapRun { left_at: old.left_at.max(run.left_at), map_ms: old.map_ms + run.map_ms, deaths: old.deaths + run.deaths, npcs, levels_gained: old.levels_gained + run.levels_gained, ..old.clone() }
        }
        _ => run,
    })
}
/// Newest first, one copy per instance: going back into a saved one after a
/// long break adds to it. A visit inside the time saved for it was saved
/// before (the log read again after a restart), and adds nothing.
pub fn keep(mut list: Vec<MapRun>, run: MapRun) -> Vec<MapRun> {
    let Some(merged) = with_before(&list, run) else { return list };
    list.retain(|m| m.key != merged.key);
    list.insert(0, merged);
    list.sort_by_key(|m| std::cmp::Reverse(m.entered_at));
    list.truncate(MOST);
    list
}

fn mean(of: impl Iterator<Item = i64>) -> Option<f64> {
    let (n, sum) = of.fold((0, 0), |(n, s), ms| (n + 1, s + ms));
    (n > 0).then(|| sum as f64 / n as f64)
}
/// The mean of the last few finished maps, or none with too few. Logbooks
/// aren't timed against maps.
pub fn usual<'a>(r: &Rules, newest_first: impl Iterator<Item = &'a MapRun>) -> Option<f64> {
    let last: Vec<i64> = newest_first.filter(|m| m.map_ms > QUICK && !r.is_skipped(&m.name) && !r.is_logbook_run(&m.key)).take(USUAL_OF).map(|m| m.map_ms).collect();
    if last.len() < 3 { None } else { mean(last.into_iter()) }
}
/// Your usual time for this one: the same map's in the hour before it, else your last maps'.
pub fn usual_for(r: &Rules, run: &MapRun, newest_first: &[MapRun]) -> Option<f64> {
    let others = || newest_first.iter().filter(|m| m.key != run.key && m.map_ms > QUICK && m.entered_at < run.entered_at && !r.is_skipped(&m.name));
    mean(others().filter(|m| m.name == run.name && run.entered_at - m.entered_at <= 3_600_000).map(|m| m.map_ms)).or_else(|| usual(r, others()))
}

/// What a run shows as: PoE 1's by its name in the item data.
pub enum Item { Named(String), /** No item: PoE 2's castles. */ None }
/// `unique`: a unique map goes by that name.
pub fn item_of(r: &Rules, m: &MapRun, area: impl Fn(&str) -> bool, unique: impl Fn(&str) -> bool) -> Item {
    if r.is_logbook_run(&m.key) { return Item::Named("Expedition Logbook".into()) }
    if r.in_poe2() { return if r.is_league_name(&m.name) { Item::None } else { Item::Named(r.waystone(&m.name, u32::try_from(m.area_level).ok())) } }
    Item::Named(if !area(&m.name) && unique(&m.name) { m.name.clone() } else { format!("{} Map", m.name) })
}
