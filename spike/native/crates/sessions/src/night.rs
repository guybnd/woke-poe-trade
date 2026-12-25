//! A play session: the maps, the time out of them and the deaths, from the
//! first zone change until the log goes quiet. Ported from
//! session-story/story.ts and night-tiles.ts.
//!
//! The game logs no logout, so one ends when nothing is written for [`GAP`], or
//! when the game was closed that long. AFK doesn't count: chat while AFK keeps
//! nothing going.
use crate::rates::{self, RateTime};
use crate::saved::{More, each, no, num_or, soft, whole, whole_or};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use woke_play::areas::{Rules, known_name};
use woke_play::line::{self, Said};
use woke_play::me::Me;
use woke_play::runs::{Counts, Step};
use woke_play::stretch::{Open, PlayLog, QUIET, State};

pub const GAP: i64 = QUIET;
/// Kept on disk.
pub const MOST: usize = 20;

/// An area you were in, until the next one.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Seg {
    #[serde(deserialize_with = "whole")]
    pub at: i64,
    #[serde(deserialize_with = "soft")]
    pub map: bool,
    /// The map's ("MapWorldsStrand:12"), also in its side areas.
    #[serde(deserialize_with = "soft")]
    pub key: String,
    #[serde(deserialize_with = "soft")]
    pub name: String,
    #[serde(deserialize_with = "soft")]
    pub named: bool,
    #[serde(deserialize_with = "whole")]
    pub level: i64,
    /// Hideout or town.
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub hub: bool,
    /// Endgame play that isn't a map.
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub end: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Died { #[serde(deserialize_with = "whole")] pub at: i64, #[serde(deserialize_with = "soft")] pub key: String }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Levelled {
    #[serde(deserialize_with = "soft")]
    pub char: String,
    #[serde(deserialize_with = "whole")]
    pub level: i64,
    /// Kept as yours when read: older builds kept everyone's.
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub mine: bool,
}

/// The one going on, as it is saved while you play.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Draft {
    pub started_at: i64,
    /// Time of the last line.
    pub last_at: i64,
    #[serde(deserialize_with = "each")]
    pub segs: Vec<Seg>,
    #[serde(deserialize_with = "each")]
    pub deaths: Vec<Died>,
    #[serde(default, deserialize_with = "each", skip_serializing_if = "Vec::is_empty")]
    pub levels: Vec<Levelled>,
    /// Your character, once a death or level-up decided it.
    #[serde(default, deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub me: Option<String>,
    /// AFK since then, and the times that ended.
    #[serde(default, deserialize_with = "whole_or", skip_serializing_if = "Option::is_none")]
    pub afk_at: Option<i64>,
    #[serde(default, deserialize_with = "soft", skip_serializing_if = "Vec::is_empty")]
    pub afk: Vec<(i64, i64)>,
    /// The game was closed and opened again: the next one can start right away.
    #[serde(default, deserialize_with = "soft", skip_serializing_if = "no")]
    pub ended_by_opening: bool,
    #[serde(flatten)]
    pub more: More,
}
impl Draft {
    /// Worth keeping: a map that isn't on the skip list, or endgame play out of maps.
    pub fn has_play(&self, r: &Rules) -> bool {
        let skip = self.skipped(r);
        self.segs.iter().any(|s| s.map && !skip.contains(s.key.as_str()) || s.end)
    }
    /// By the names, as they are counted: a changed list applies to tonight too.
    fn skipped(&self, r: &Rules) -> HashSet<&str> { self.segs.iter().filter(|s| s.map && r.is_skipped(&s.name)).map(|s| s.key.as_str()).collect() }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NightMap {
    #[serde(deserialize_with = "soft")]
    pub name: String,
    #[serde(deserialize_with = "whole")]
    pub level: i64,
    #[serde(deserialize_with = "whole")]
    pub entered_at: i64,
    #[serde(deserialize_with = "whole")]
    pub map_ms: i64,
    /// Out of maps after this one, until the next.
    #[serde(deserialize_with = "whole")]
    pub other_ms: i64,
    #[serde(deserialize_with = "whole")]
    pub deaths: i64,
    #[serde(flatten)]
    pub more: More,
}
/// A part of the strip.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Part {
    #[serde(deserialize_with = "whole")]
    pub ms: i64,
    /// Which of the maps; none for time out of them.
    #[serde(deserialize_with = "soft")]
    pub map: Option<usize>,
    /// A vault: drawn faint, its time counts as out of maps.
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub skipped: bool,
    #[serde(deserialize_with = "soft", skip_serializing_if = "no")]
    pub afk: bool,
    #[serde(flatten)]
    pub more: More,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LevelUps { #[serde(deserialize_with = "soft")] pub char: String, #[serde(deserialize_with = "whole")] pub from: i64, #[serde(deserialize_with = "whole")] pub to: i64 }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Best {
    /// With its count: "3 × Divine Orb".
    #[serde(deserialize_with = "soft")]
    pub name: String,
    #[serde(deserialize_with = "soft", serialize_with = "crate::saved::num")]
    pub chaos: f64,
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub item: Option<String>,
}
impl Best {
    /// The item's own name; older ones only have it behind the count.
    pub fn item(&self) -> &str {
        self.item.as_deref().unwrap_or_else(|| self.name.split_once(" × ").filter(|n| !n.0.is_empty() && n.0.bytes().all(|b| b.is_ascii_digit())).map_or(&self.name, |n| n.1))
    }
}

/// A finished one, or the one going on, as it is counted.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Night {
    pub id: String,
    #[serde(deserialize_with = "whole")]
    pub started_at: i64,
    #[serde(default, deserialize_with = "whole")]
    pub ended_at: i64,
    #[serde(deserialize_with = "each")]
    pub maps: Vec<NightMap>,
    #[serde(deserialize_with = "each")]
    pub strip: Vec<Part>,
    #[serde(default, deserialize_with = "whole")]
    pub map_ms: i64,
    /// All that isn't a map, AFK left out; of that, hideout and town (older ones don't say).
    #[serde(default, deserialize_with = "whole")]
    pub other_ms: i64,
    #[serde(default, deserialize_with = "whole_or", skip_serializing_if = "Option::is_none")]
    pub hub_ms: Option<i64>,
    #[serde(default, deserialize_with = "whole_or", skip_serializing_if = "Option::is_none")]
    pub afk_ms: Option<i64>,
    #[serde(default, deserialize_with = "soft")]
    pub deaths_at: Vec<i64>,
    /// From the stash reads in it.
    #[serde(default, deserialize_with = "soft", serialize_with = "num_or")]
    pub profit_chaos: Option<f64>,
    #[serde(default, deserialize_with = "soft", serialize_with = "num_or")]
    pub divine: Option<f64>,
    #[serde(default, deserialize_with = "soft")]
    pub best: Option<Best>,
    #[serde(default, deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub level_ups: Option<Vec<LevelUps>>,
    /// The longest time out of maps between two of them.
    #[serde(default, deserialize_with = "whole_or", skip_serializing_if = "Option::is_none")]
    pub longest_break_ms: Option<i64>,
    /// Stash reads up to here are this one's.
    #[serde(default, deserialize_with = "whole_or", skip_serializing_if = "Option::is_none")]
    pub stash_to: Option<i64>,
    #[serde(default, deserialize_with = "soft", skip_serializing_if = "no")]
    pub ended_by_opening: bool,
    #[serde(flatten)]
    pub more: More,
}

/// Reads the log into the session going on.
#[derive(Default)]
pub struct Tracker {
    draft: Option<Draft>,
    /// Where you are, for this draft.
    log: Option<PlayLog>,
    /// The last line before the game closed, while nothing has come since.
    opened_at: Option<i64>,
    /// Carried into the next one until the game starts again.
    me: Option<String>,
}
impl Tracker {
    pub fn draft(&self) -> Option<&Draft> { self.draft.as_ref() }
    /// Goes on with a saved one.
    pub fn resume(&mut self, draft: Option<Draft>) { (self.draft, self.log) = (draft, None) }

    /// One line, by its time and what it says. The session that ended before it, if one did.
    pub fn feed(&mut self, r: &Rules, text: &str, at: i64, said: Option<&Said>) -> Option<Draft> {
        if line::is_game_start(text) {
            self.me = None;
            if let Some(d) = &mut self.draft { d.me = None }
        }
        if matches!(said, Some(Said::Opening)) {
            // A crash or a restart. Back soon, it goes on, and the time closed is
            // neither a map's nor the hideout's.
            if let Some(d) = &self.draft {
                let last = d.last_at;
                self.opened_at = Some(last);
                self.read(r, at, said);
                if let Some(d) = &mut self.draft { d.segs.push(Seg { at: last, named: true, ..Seg::default() }) }
            }
            return None
        }
        let ended = if self.draft.as_ref().is_some_and(|d| at - d.last_at >= GAP) { self.finish(r) } else { None };
        self.opened_at = None;
        if self.draft.is_none() && matches!(said, Some(Said::Area { .. })) {
            self.log = None;
            self.draft = Some(Draft { started_at: at, last_at: at, me: self.me.clone(), ..Draft::default() });
        }
        if self.draft.is_none() { return ended }
        let was_afk = self.draft.as_ref().is_some_and(|d| d.afk_at.is_some());
        self.read(r, at, said);
        let (Some(d), Some(log)) = (&mut self.draft, &self.log) else { return ended };
        match said {
            Some(Said::Area { id, level, .. }) => if let Some(step) = &log.entered {
                let run = log.current.as_ref().and_then(|c| c.run.clone());
                let map = run.is_some();
                let own = map && !matches!(step, Step::Side { .. });
                let known = if own { known_name(id) } else { None };
                let hub = log.current.as_ref().is_some_and(|c| c.state == State::Hub);
                d.segs.push(Seg {
                    at, map, key: run.unwrap_or_else(|| step.key().into()),
                    name: if own { known.map_or_else(|| r.map_name(id), Into::into) } else { String::new() },
                    named: map && !own || known.is_some(), level: i64::from(*level),
                    hub, end: !hub && !map && r.is_endgame(id, *level),
                });
            },
            // "You have entered Strand." names the map it follows.
            Some(Said::Zone(name)) => if let Some(s) = d.segs.last_mut().filter(|s| s.map && !s.named) { (s.name, s.named) = (name.clone(), true) },
            Some(Said::Level { who, level, .. }) => if is_me(d, &mut self.me, who) { d.levels.push(Levelled { char: who.clone(), level: i64::from(*level), mine: true }) },
            Some(Said::Death(who)) => if let Some(key) = d.segs.last().map(|s| s.key.clone()) && is_me(d, &mut self.me, who) { d.deaths.push(Died { at, key }) },
            _ => {}
        }
        // While AFK other lines (chat) keep nothing going.
        if !was_afk || d.afk_at.is_none() { d.last_at = d.last_at.max(at) }
        ended
    }

    /// Into the play log, and its AFK stretches into the draft.
    fn read(&mut self, r: &Rules, at: i64, said: Option<&Said>) {
        let Some(d) = &mut self.draft else { return };
        let log = self.log.get_or_insert_with(|| match d.segs.last() {
            None => PlayLog::new(Counts::Story),
            Some(s) => PlayLog::resume(Counts::Story, Some(Open {
                from: d.afk_at.unwrap_or(s.at),
                state: if s.hub { State::Hub } else if s.map { State::Map } else if !s.key.is_empty() { State::Play } else { State::Off },
                afk: d.afk_at.is_some(), run: s.map.then(|| s.key.clone()), area: None,
            }), Some(d.last_at), vec![], None),
        });
        d.afk.extend(log.feed(r, at, said).iter().filter(|s| s.at.afk).map(|s| (s.at.from, s.to)));
        d.afk_at = log.current.as_ref().filter(|c| c.afk).map(|c| c.from);
    }

    /// Ends one that has been quiet long enough.
    pub fn tick(&mut self, r: &Rules, now: i64) -> Option<Draft> {
        if self.draft.as_ref().is_some_and(|d| now - d.last_at >= GAP) { self.finish(r) } else { None }
    }
    fn finish(&mut self, r: &Rules) -> Option<Draft> {
        self.log = None;
        let opened = self.opened_at.take();
        let mut d = self.draft.take()?;
        if opened.is_some_and(|o| o >= d.last_at) { d.ended_by_opening = true }
        d.has_play(r).then_some(d)
    }
}
/// A death or level-up: yours, or a party member's.
fn is_me(d: &mut Draft, me: &mut Option<String>, name: &str) -> bool {
    if !(Me { name: d.me.clone(), confirmed: d.me.is_some() }).seen(name) { return false }
    d.me = Some(name.into());
    *me = d.me.clone();
    true
}

/// `ended_at`: the last line, or now for one still going.
pub fn summarize(r: &Rules, d: &Draft, ended_at: i64) -> Night {
    let skip = d.skipped(r);
    let mut maps: Vec<NightMap> = vec![];
    let mut by_key: HashMap<&str, usize> = HashMap::new();
    let mut strip: Vec<Part> = vec![];
    let (mut map_ms, mut other_ms, mut hub_ms, mut afk_ms) = (0, 0, 0, 0);
    let mut last_map: Option<usize> = None;
    let mut afk = d.afk.clone();
    if let Some(from) = d.afk_at.filter(|a| ended_at > *a) { afk.push((from, ended_at)) }
    // With the AFK inside it where it happened.
    let mut draw = |from: i64, to: i64, map: Option<usize>, skipped: bool| {
        let mut add = |ms: i64, away: bool| {
            if ms <= 0 { return }
            let part = if away { Part { ms, afk: true, ..Part::default() } } else if skipped { Part { ms, skipped, ..Part::default() } } else { Part { ms, map, ..Part::default() } };
            match strip.last_mut() {
                Some(p) if p.afk == away && (away || p.skipped == skipped && p.map == map) => p.ms += ms,
                _ => strip.push(part),
            }
        };
        let mut t = from;
        for (a, b) in &afk {
            let (x, y) = ((*a).max(t), (*b).min(to));
            if y <= x { continue }
            add(x - t, false);
            add(y - x, true);
            t = y;
        }
        add(to - t, false);
    };
    for (i, s) in d.segs.iter().enumerate() {
        let end = d.segs.get(i + 1).map_or(ended_at, |n| n.at);
        let away: i64 = afk.iter().map(|(a, b)| ((*b).min(end) - (*a).max(s.at)).max(0)).sum();
        let ms = (end - s.at - away).max(0);
        if s.hub { hub_ms += ms }
        afk_ms += away;
        // A vault isn't a map: its time is out of maps.
        let vault = s.map && skip.contains(s.key.as_str());
        if s.map && !vault {
            let at = *by_key.entry(&s.key).or_insert_with(|| {
                maps.push(NightMap { name: s.name.clone(), level: s.level, entered_at: s.at, ..NightMap::default() });
                maps.len() - 1
            });
            if s.named && !s.name.is_empty() { maps[at].name = s.name.clone() }
            maps[at].map_ms += ms;
            map_ms += ms;
            last_map = Some(at);
            draw(s.at, end, Some(at), false);
        } else {
            other_ms += ms;
            if let Some(m) = last_map { maps[m].other_ms += ms }
            draw(s.at, end, None, vault);
        }
    }
    // Only with a map on both sides. AFK isn't part of a break.
    let (mut longest, mut gap, mut after) = (0, 0, false);
    for p in &strip {
        if p.map.is_some() {
            if after { longest = longest.max(gap) }
            (gap, after) = (0, true);
        } else if !p.afk { gap += p.ms }
    }
    for x in &d.deaths { if let Some(m) = by_key.get(x.key.as_str()) { maps[*m].deaths += 1 } }
    Night {
        id: d.started_at.to_string(), started_at: d.started_at, ended_at, maps, strip, map_ms, other_ms,
        hub_ms: Some(hub_ms), afk_ms: Some(afk_ms),
        deaths_at: d.deaths.iter().filter(|x| !skip.contains(x.key.as_str())).map(|x| x.at).collect(),
        level_ups: Some(level_ups(d)), longest_break_ms: Some(longest), ended_by_opening: d.ended_by_opening,
        ..Night::default()
    }
}
/// One line per character. Marked ones are yours; of older ones, those of the
/// same character, or else of the first that levelled.
fn level_ups(d: &Draft) -> Vec<LevelUps> {
    let own: Vec<&str> = d.levels.iter().filter(|l| l.mine).map(|l| l.char.as_str()).collect();
    let first = d.levels.first().map(|l| l.char.as_str());
    let mut out: Vec<LevelUps> = vec![];
    for l in d.levels.iter().filter(|l| if own.is_empty() { Some(l.char.as_str()) == first } else { own.contains(&l.char.as_str()) }) {
        match out.iter_mut().find(|x| x.char == l.char) {
            Some(x) => x.to = x.to.max(l.level),
            None => out.push(LevelUps { char: l.char.clone(), from: l.level - 1, to: l.level }),
        }
    }
    out
}

/// Newest first; the same one again takes its old copy's place.
pub fn keep(mut nights: Vec<Night>, night: Night) -> Vec<Night> {
    nights.retain(|n| n.id != night.id);
    nights.insert(0, night);
    nights.sort_by_key(|n| std::cmp::Reverse(n.started_at));
    nights.truncate(MOST);
    nights
}

/// Time out of maps, for the tiles and the search: hideout, then the rest from
/// a minute on. Nights from before hideout was kept have one line.
pub fn out_of_maps(n: &Night) -> Vec<(&'static str, i64)> {
    let Some(hub) = n.hub_ms else { return vec![("Out of maps", n.other_ms)] };
    let other = (n.other_ms - hub).max(0);
    let mut out = vec![("Hideout", hub)];
    if other >= 60_000 { out.push(("Other", other)) }
    out
}

impl Night {
    /// AFK left out.
    pub fn played_ms(&self) -> i64 { self.ended_at - self.started_at - self.afk_ms.unwrap_or(0) }
    /// What its per hour counts.
    pub fn rate_ms(&self, time: RateTime) -> i64 {
        match time {
            RateTime::All => self.ended_at - self.started_at,
            RateTime::Hub => self.played_ms(),
            RateTime::Play => self.played_ms() - self.hub_ms.unwrap_or(0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shows { Chaos, Signed, Duration, Clock, Count, Rate }
impl Shows { pub fn name(self) -> &'static str { match self { Shows::Chaos => "chaos", Shows::Signed => "signed", Shows::Duration => "duration", Shows::Clock => "clock", Shows::Count => "count", Shows::Rate => "rate" } } }
/// Always the same ten in the same places; none is a dash.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile { pub key: &'static str, pub label: &'static str, pub value: Option<f64>, pub shows: Shows }
/// `profit` in chaos; `ms` is what the per hour setting counts.
pub fn tiles(n: &Night, profit: Option<f64>, ms: f64) -> [Tile; 10] {
    let maps = Some(n.maps.len() as f64).filter(|m| *m > 0.);
    let rate = |amount: f64| rates::per_hour(amount, ms, rates::MIN_NIGHT);
    let out = out_of_maps(n);
    let minute = |ms: Option<i64>| ms.filter(|m| *m >= 60_000).map(|m| m as f64);
    let tile = |key, label, value, shows| Tile { key, label, value, shows };
    [
        tile("profit", "Profit", profit, Shows::Signed),
        tile("perHour", "Per hour", profit.and_then(rate), Shows::Chaos),
        tile("perMap", "Per map", profit.zip(maps).map(|(p, m)| p / m), Shows::Signed),
        tile("avgMap", "Avg map", maps.map(|m| n.map_ms as f64 / m), Shows::Clock),
        tile("mapsPerHour", "Maps/h", maps.and_then(rate), Shows::Rate),
        tile("out", out[0].0, Some(out[0].1 as f64), Shows::Duration),
        tile("other", "Other", out.get(1).map(|o| o.1 as f64), Shows::Duration),
        tile("afk", "AFK", minute(n.afk_ms), Shows::Duration),
        tile("break", "Break", minute(n.longest_break_ms), Shows::Clock),
        tile("deaths", "Deaths", Some(n.deaths_at.len() as f64), Shows::Count),
    ]
}

/// Profit of Farming's sessions in a night, and how many. One belongs to the
/// night it started in or just before, never to two: `next` is the next one's start.
pub fn farming_profit(n: &Night, next: Option<i64>, sessions: &[(i64, f64)]) -> Option<(f64, usize)> {
    let inside: Vec<f64> = sessions.iter().filter(|(at, _)| at + GAP >= n.started_at && *at <= n.ended_at + GAP && next.is_none_or(|x| at + GAP < x)).map(|s| s.1).collect();
    (!inside.is_empty()).then(|| (inside.iter().sum(), inside.len()))
}

/// What came into the stash at a read.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Came {
    #[serde(deserialize_with = "whole")]
    pub at: i64,
    #[serde(deserialize_with = "each")]
    pub added: Vec<CameLine>,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct CameLine { #[serde(deserialize_with = "soft")] pub name: String, #[serde(deserialize_with = "whole")] pub count: i64, #[serde(deserialize_with = "soft")] pub chaos: f64, #[serde(deserialize_with = "soft")] pub tip: Option<String> }
/// The biggest single gain between two times.
pub fn best_drop(reads: &[Came], from: i64, to: i64) -> Option<Best> {
    let mut best: Option<Best> = None;
    for l in reads.iter().filter(|r| r.at >= from && r.at <= to).flat_map(|r| &r.added) {
        if l.chaos > best.as_ref().map_or(0., |b| b.chaos) {
            best = Some(Best { name: if l.count > 1 { format!("{} × {}", l.count, l.name) } else { l.name.clone() }, chaos: l.chaos, item: Some(l.tip.clone().unwrap_or_else(|| l.name.clone())) });
        }
    }
    best
}
