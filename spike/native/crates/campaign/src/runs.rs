//! The run timer's rules: a run from the first zone to the last, with a split for
//! each act, driven by the game's log. PoE 1 has acts 1 to 10 and ends in the
//! Epilogue; PoE 2 acts 1 to 6 and ends in the endgame town. Runs from its Early
//! Access had acts 1 to 4, then three interludes (21 to 23) in any order.
use crate::acts::lettered;
use crate::lines;
use crate::soft;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use woke_feature::facts::Facts;
use woke_feature::zone::{self, Said};
use woke_settings::Game;

pub const HISTORY: usize = 30;
/// No act is done this fast: another character walked into a later one.
const MIN_ACT: i64 = 30_000;

/// A boss inside an act, timed once. Its arena logs nothing, so one that speaks
/// is timed by its first line in its area, and one that doesn't by the way in.
pub struct Boss { pub id: &'static str, pub act: i64, pub label: &'static str, pub area: &'static str, speaker: Option<&'static str> }
const fn boss(id: &'static str, act: i64, label: &'static str, area: &'static str, speaker: Option<&'static str>) -> Boss { Boss { id, act, label, area, speaker } }
const BOSSES1: [Boss; 18] = [
    boss("brutus", 1, "Brutus", "1_1_7_2", Some("Brutus, the Warden")),
    boss("merveil", 1, "Merveil", "1_1_11_2", Some("Merveil")),
    boss("weaver", 2, "The Weaver", "1_2_10", None),
    boss("oversoul", 2, "Vaal Oversoul", "1_2_14_3", None),
    boss("dominus", 3, "Dominus", "1_3_18_2", Some("Dominus")),
    boss("kaom", 4, "Kaom", "1_4_4_3", Some("King Kaom")),
    boss("daresso", 4, "Daresso", "1_4_5_2", Some("Daresso")),
    boss("malachai", 4, "Malachai", "1_4_6_3", Some("Malachai")),
    boss("avarius", 5, "Avarius", "1_5_5", Some("Avarius")),
    boss("kitava5", 5, "Kitava", "1_5_8", None),
    boss("tukohama", 6, "Tukohama", "2_6_5", Some("Tukohama")),
    boss("brine-king", 6, "Brine King", "2_6_15", None),
    boss("arakaali", 7, "Arakaali", "2_7_12_2", None),
    boss("doedre8", 8, "Doedre", "2_8_2_2", None),
    boss("shakari", 9, "Shakari", "2_9_4", None),
    boss("garukhan", 9, "Garukhan", "2_9_8", None),
    boss("trinity", 9, "Depraved Trinity", "2_9_10_2", None),
    boss("kitava10", 10, "Kitava", "2_10_6", None),
];
const BOSSES2: [Boss; 9] = [
    boss("geonor", 1, "Count Geonor", "G1_15", None),
    boss("jamanra", 2, "Jamanra", "G2_12", None),
    boss("doryani", 3, "Doryani", "G3_17", None),
    boss("tavakai", 4, "Tavakai", "G4_11_2", None),
    boss("lumerius", 5, "Lumerius", "G5_16", None),
    boss("beast", 6, "The Beast", "G6_6_2", None),
    boss("wulfric", 21, "Thane Wulfric", "P1_6", None),
    boss("azmadi", 22, "Azmadi", "P2_7", None),
    boss("zolin", 23, "Zolin and Zelina", "P3_7", None),
];

/// Run time in towns and hideouts, AFK, and both at once, up to a split or a boss.
/// None on ones saved before these were kept.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Away {
    #[serde(deserialize_with = "soft::maybe", skip_serializing_if = "Option::is_none")] pub town_ms: Option<i64>,
    #[serde(deserialize_with = "soft::maybe", skip_serializing_if = "Option::is_none")] pub afk_ms: Option<i64>,
    #[serde(deserialize_with = "soft::maybe", skip_serializing_if = "Option::is_none")] pub both_ms: Option<i64>,
}
/// A boss reached.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Mark { pub id: String, #[serde(default, deserialize_with = "soft::int")] pub total_ms: i64, #[serde(flatten)] pub away: Away }
/// An act done: the run's time on entering the next.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Split {
    #[serde(deserialize_with = "soft::int")] pub act: i64,
    #[serde(default, deserialize_with = "soft::int")] pub total_ms: i64,
    #[serde(default, deserialize_with = "soft::maybe")] pub level: Option<i64>,
    #[serde(flatten)] pub away: Away,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Run {
    #[serde(deserialize_with = "soft::int")] pub id: i64,
    #[serde(deserialize_with = "soft::int")] pub started_at: i64,
    /// Banked before the clock last went on: `elapsed`.
    #[serde(deserialize_with = "soft::int")] pub elapsed_ms: i64,
    #[serde(deserialize_with = "soft::maybe")] pub running_since: Option<i64>,
    #[serde(deserialize_with = "soft::int")] pub act: i64,
    /// Where you are: a boss's line only counts in its area.
    #[serde(deserialize_with = "soft::any", skip_serializing_if = "Option::is_none")] pub area_id: Option<String>,
    #[serde(deserialize_with = "soft::any")] pub zone: String,
    /// Run time on entering it.
    #[serde(deserialize_with = "soft::int")] pub zone_since_ms: i64,
    #[serde(deserialize_with = "soft::any")] pub char_name: String,
    #[serde(deserialize_with = "soft::any")] pub class_name: String,
    #[serde(deserialize_with = "soft::maybe")] pub level: Option<i64>,
    #[serde(deserialize_with = "soft::list")] pub splits: Vec<Split>,
    #[serde(deserialize_with = "soft::list")] pub marks: Vec<Mark>,
    #[serde(deserialize_with = "soft::any")] pub finished: bool,
    #[serde(deserialize_with = "soft::maybe")] pub ended_at: Option<i64>,
    /// Closed stretches only; `*_since_ms` is the run time the open one began.
    #[serde(flatten)] pub away: Away,
    #[serde(deserialize_with = "soft::maybe")] pub town_since_ms: Option<i64>,
    #[serde(deserialize_with = "soft::maybe")] pub afk_since_ms: Option<i64>,
    #[serde(deserialize_with = "soft::maybe")] pub both_since_ms: Option<i64>,
    /// Timed before AFK was kept, by the timer and by its timeline.
    #[serde(deserialize_with = "soft::any", skip_serializing_if = "is_no")] pub afk_unknown: bool,
    /// Its town and AFK time is from a timeline made again from the log.
    #[serde(deserialize_with = "soft::any", skip_serializing_if = "is_no")] pub away_estimated: bool,
    /// The game closed: the next area entered sets it going again.
    #[serde(deserialize_with = "soft::any", skip_serializing_if = "is_no")] pub paused_by_close: bool,
    /// The first zone's seed. Another one there before the first split may be a new character's.
    #[serde(deserialize_with = "soft::any", skip_serializing_if = "Option::is_none")] pub start_seed: Option<String>,
    #[serde(deserialize_with = "soft::maybe", skip_serializing_if = "Option::is_none")] pub new_start_at: Option<i64>,
    #[serde(deserialize_with = "soft::any", skip_serializing_if = "Option::is_none")] pub new_start_seed: Option<String>,
    #[serde(flatten)] pub rest: Map<String, Value>,
}
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_no(b: &bool) -> bool { !b }

fn add(to: &mut Option<i64>, ms: i64) { *to = Some(to.unwrap_or(0) + ms.max(0)) }

impl Run {
    pub fn new(now: i64) -> Run {
        let none = Some(0);
        Run { id: now, started_at: now, running_since: Some(now), act: 1, away: Away { town_ms: none, afk_ms: none, both_ms: none }, ..Run::default() }
    }
    pub fn elapsed(&self, now: i64) -> i64 { self.elapsed_ms + self.running_since.map_or(0, |s| (now - s).max(0)) }
    pub fn going(&self) -> bool { !self.finished && self.running_since.is_some() }
    /// Town, AFK and both so far, the open stretches too.
    pub fn away_now(&self, now: i64) -> Away {
        let t = self.elapsed(now);
        let so_far = |ms: Option<i64>, since: Option<i64>| Some(ms.unwrap_or(0) + since.map_or(0, |s| (t - s).max(0)));
        Away { town_ms: so_far(self.away.town_ms, self.town_since_ms), afk_ms: so_far(self.away.afk_ms, self.afk_since_ms), both_ms: so_far(self.away.both_ms, self.both_since_ms) }
    }
    pub fn split(&self, act: i64) -> Option<&Split> { self.splits.iter().find(|s| s.act == act) }
    pub fn mark(&self, id: &str) -> Option<&Mark> { self.marks.iter().find(|m| m.id == id) }
    pub fn last_total(&self) -> i64 { self.splits.last().map_or(0, |s| s.total_ms) }
    fn push_split(&mut self, act: i64, now: i64) { self.splits.push(Split { act, total_ms: self.elapsed(now), level: self.level, away: self.away_now(now) }) }
    fn push_mark(&mut self, b: &Boss, now: i64) { if self.mark(b.id).is_none() { self.marks.push(Mark { id: b.id.into(), total_ms: self.elapsed(now), away: self.away_now(now) }) } }
    fn close_town(&mut self, t: i64) { if let Some(s) = self.town_since_ms.take() { add(&mut self.away.town_ms, t - s) } }
    fn close_both(&mut self, t: i64) { if let Some(s) = self.both_since_ms.take() { add(&mut self.away.both_ms, t - s) } }
    fn close_afk(&mut self, t: i64) { if let Some(s) = self.afk_since_ms.take() { add(&mut self.away.afk_ms, t - s) } self.close_both(t) }
    /// AFK mode on or off. True when that changed anything.
    pub fn afk(&mut self, on: bool, now: i64) -> bool {
        if self.finished || on == self.afk_since_ms.is_some() { return false }
        let t = self.elapsed(now);
        if on { self.afk_since_ms = Some(t); if self.town_since_ms.is_some() { self.both_since_ms = Some(t) } } else { self.close_afk(t) }
        true
    }
    pub fn pause(&mut self, now: i64) { if self.running_since.is_some() { self.elapsed_ms = self.elapsed(now); self.running_since = None; } }
    pub fn resume(&mut self, now: i64) { if self.running_since.is_none() && !self.finished { self.running_since = Some(now) } }
    fn finish(&mut self, now: i64) { self.pause(now); (self.paused_by_close, self.finished, self.ended_at) = (false, true, Some(now)); }
    /// The game started again: the clock stops at the last line before it closed, and
    /// AFK ends there, which the next start never says. True when anything changed.
    pub fn game_restarted(&mut self, last: Option<i64>) -> bool {
        let Some(last) = last.filter(|_| !self.finished) else { return false };
        let Some(since) = self.running_since else { return self.afk(false, last) };
        self.pause(last.max(since));
        self.paused_by_close = true;
        self.close_afk(self.elapsed_ms);
        true
    }
    /// A level of the run's character: false when it's someone else's.
    fn follow(&mut self, only: &str, who: &str, class: &str, level: i64) -> bool {
        if if only.is_empty() { !self.char_name.is_empty() && self.char_name != who } else { only != who } { return false }
        // Its own levelling: a new first zone was its own.
        if self.char_name == who { self.new_start_at = None }
        (self.char_name, self.class_name, self.level) = (who.into(), class.into(), Some(level));
        true
    }
}

/// One game's runs, as saved: PoE 1's in the timer's own entry, PoE 2's in the `poe2` inside it.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Store {
    #[serde(deserialize_with = "soft::any")] pub run: Option<Run>,
    #[serde(deserialize_with = "soft::list")] pub history: Vec<Run>,
    /// The run to race. None: the best one.
    #[serde(deserialize_with = "soft::maybe")] pub compare_to: Option<i64>,
    /// The last line heard, to catch up after a restart.
    #[serde(deserialize_with = "soft::int")] pub last_log_at: i64,
    /// Runs whose timeline goes at the next start: until then Undo finds it.
    #[serde(deserialize_with = "soft::list")] pub timeline_trash: Vec<i64>,
    #[serde(deserialize_with = "soft::any")] pub skip_town: bool,
    #[serde(deserialize_with = "soft::any")] pub skip_afk: bool,
}
/// The settings the rules go by.
#[derive(Clone, PartialEq, Debug)]
pub struct Habits { /** A new character starts a run. */ pub auto_start: bool, /** Only this character's levels. */ pub only: String, pub bosses: bool }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RowState { Done, Current, Todo }
#[derive(Clone, PartialEq, Debug)]
pub struct MarkRow { pub id: &'static str, pub label: &'static str, pub total: Option<i64>, pub cmp_total: Option<i64>, pub delta: Option<i64> }
#[derive(Clone, PartialEq, Debug)]
pub struct Row {
    pub act: i64,
    pub state: RowState,
    pub segment: Option<i64>,
    pub total: Option<i64>,
    pub level: Option<i64>,
    pub cmp_total: Option<i64>,
    pub cmp_segment: Option<i64>,
    pub delta: Option<i64>,
    /// Faster than in every earlier run.
    pub gold: bool,
    pub marks: Vec<MarkRow>,
}

/// Which game's rules.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rules { Poe1, Poe2 }
const CHAPTERS1: [i64; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
const CHAPTERS2: [i64; 6] = [1, 2, 3, 4, 5, 6];
const EARLY: [i64; 7] = [1, 2, 3, 4, 21, 22, 23];
/// When Early Access ran, for a run given up before its interludes.
const EARLY_RAN: std::ops::Range<i64> = 1_733_443_200_000..1_797_015_600_000;
/// The endgame town.
const END2: &str = "G_Endgame_Town";
fn interlude(ch: i64) -> bool { ch > 20 }
fn early(run: &Run) -> bool { interlude(run.act) || run.splits.iter().any(|s| interlude(s.act)) }
fn chapters2(run: Option<&Run>) -> &'static [i64] { if run.is_some_and(early) { &EARLY } else { &CHAPTERS2 } }

impl Rules {
    pub fn of(poe2: bool) -> Rules { if poe2 { Rules::Poe2 } else { Rules::Poe1 } }
    fn is2(self) -> bool { self == Rules::Poe2 }
    pub fn first_area(self) -> &'static str { if self.is2() { "G1_1" } else { "1_1_1" } }
    /// For "starts on ...".
    pub fn first_zone(self) -> &'static str { if self.is2() { "The Riverbank" } else { "the Twilight Strand" } }
    pub fn end_title(self) -> &'static str { if self.is2() { "End run (in the last act, this counts as finished)" } else { "End run (in act 10 this counts as finished)" } }
    pub fn bosses(self) -> &'static [Boss] { if self.is2() { &BOSSES2 } else { &BOSSES1 } }
    pub fn chapters(self) -> &'static [i64] { if self.is2() { &CHAPTERS2 } else { &CHAPTERS1 } }
    fn last(self) -> i64 { if self.is2() { 6 } else { 10 } }
    pub fn label(self, ch: i64) -> String {
        match self { Rules::Poe1 if ch == 11 => "Epilogue".into(), Rules::Poe2 if interlude(ch) => format!("Interlude {}", ch - 20), _ => format!("Act {ch}") }
    }
    /// In a narrow column.
    pub fn short(self, ch: i64) -> String { if self.is2() && interlude(ch) { format!("I{}", ch - 20) } else { ch.to_string() } }
    /// The act an area is in, towns too. None for maps, hideouts and PoE 2's endgame town.
    pub fn chapter(self, area: &str) -> Option<i64> {
        if !self.is2() { return zone::act(area).map(i64::from) }
        if area.starts_with('G') { lettered(area, 'G').filter(|n| (1..=6).contains(n)) } else if area.starts_with('P') { lettered(area, 'P').filter(|n| (1..=3).contains(n)).map(|n| 20 + n) } else { None }
    }
    /// A town, a hideout, or a hub that works like one.
    pub fn town_like(self, area: &str) -> bool { zone::town_like(Facts::of(if self.is2() { Game::Poe2 } else { Game::Poe1 }), area) }
    /// The area whose entry ends the campaign.
    pub fn is_end(self, area: &str) -> bool { if self.is2() { area == END2 } else { zone::act(area) == Some(11) } }
    /// What a moment after the last split counts toward.
    pub fn after_last_split(self, run: &Run) -> i64 { if self.is2() { run.act } else { run.splits.last().map_or(run.act, |s| s.act + 1).min(10) } }

    /// The time of a run that finished the campaign.
    pub fn total(self, run: &Run) -> Option<i64> {
        let last = run.splits.last().filter(|_| run.finished)?;
        if self.is2() { chapters2(Some(run)).iter().all(|c| run.split(*c).is_some()) } else { last.act == 10 }.then_some(last.total_ms)
    }
    pub fn complete(self, run: &Run) -> bool { self.total(run).is_some() }
    /// Time in one act. None: no split for it (PoE 1: or the act before, as when lines were missed).
    pub fn segment(self, run: &Run, ch: i64) -> Option<i64> {
        let i = run.splits.iter().position(|s| s.act == ch)?;
        let before = if self.is2() { if i > 0 { run.splits[i - 1].total_ms } else { 0 } } else if ch == 1 { 0 } else { run.split(ch - 1)?.total_ms };
        Some(run.splits[i].total_ms - before)
    }
    /// Ended by hand here, the campaign counts as finished: for when its end isn't seen.
    fn ends_here(self, run: &Run) -> bool {
        if !self.is2() { return run.act == 10 && run.split(10).is_none() }
        chapters2(Some(run)).iter().filter(|c| run.split(**c).is_none()).eq([&run.act])
    }
    fn chapter_start(self, run: &Run) -> i64 { if self.is2() { run.last_total() } else { run.split(run.act - 1).map_or(0, |s| s.total_ms) } }
    fn clean(self, run: &Run) -> bool { run.splits.iter().all(|s| self.segment(run, s.act).is_none_or(|ms| ms >= MIN_ACT)) }
    /// Early Access was a campaign of another length: never the best run.
    fn counts(self, run: &Run) -> bool { self.clean(run) && !(self.is2() && (early(run) || EARLY_RAN.contains(&run.started_at))) }

    fn fastest<'a>(self, runs: impl Iterator<Item = &'a Run>) -> Option<&'a Run> { runs.filter_map(|r| Some((self.total(r)?, r))).min_by_key(|r| r.0).map(|r| r.1) }
    pub fn best(self, runs: &[Run]) -> Option<&Run> { self.fastest(runs.iter().filter(|r| self.counts(r))) }
    /// The run to race: the one picked, else the best. Never the current one itself.
    pub fn racing(self, st: &Store) -> Option<&Run> { self.racing_but(st, st.run.as_ref().map(|r| r.id)) }
    pub fn racing_but(self, st: &Store, but: Option<i64>) -> Option<&Run> {
        let others = || st.history.iter().filter(|r| Some(r.id) != but);
        st.compare_to.and_then(|id| others().find(|r| r.id == id)).or_else(|| self.fastest(others().filter(|r| self.counts(r))))
    }
    fn best_segment<'a>(self, runs: impl Iterator<Item = &'a Run>, ch: i64) -> Option<i64> { runs.filter(|r| self.counts(r)).filter_map(|r| self.segment(r, ch)).min() }
    /// The best time of every act together, the acts of the run going too.
    pub fn sum_of_best(self, st: &Store) -> Option<i64> {
        let now = st.run.as_ref().filter(|r| !r.finished);
        self.chapters().iter().map(|c| self.best_segment(st.history.iter().chain(now), *c)).sum()
    }

    /// The oldest runs drop off, but never the best one, nor the best of those that can't be it.
    fn keep(self, st: &mut Store, run: Run) {
        let mut all = std::mem::take(&mut st.history);
        all.retain(|r| r.id != run.id);
        all.insert(0, run);
        let best = [self.best(&all).map(|r| r.id), self.fastest(all.iter().filter(|r| self.clean(r) && !self.counts(r))).map(|r| r.id)];
        let is_best = |r: &Run| best.contains(&Some(r.id));
        let mut dropped = all.split_off(all.len().min(HISTORY));
        let mut i = all.len();
        for at in best.into_iter().flatten() {
            let Some(late) = dropped.iter().position(|r| r.id == at) else { continue };
            while i > 1 { i -= 1; if !is_best(&all[i]) { std::mem::swap(&mut all[i], &mut dropped[late]); break } }
        }
        st.timeline_trash.extend(dropped.iter().map(|r| r.id));
        st.history = all;
    }
    /// Ends the run by hand.
    pub fn end(self, st: &mut Store, now: i64) {
        let Some(mut run) = st.run.take_if(|r| !r.finished) else { return };
        if self.ends_here(&run) { run.push_split(run.act, now) }
        run.finish(now);
        // One that never left its first act in its first minute is noise.
        if run.splits.is_empty() && run.elapsed_ms < 60_000 { st.timeline_trash.push(run.id); return }
        st.run = Some(run.clone());
        self.keep(st, run);
    }
    pub fn start(self, st: &mut Store, now: i64) { self.end(st, now); st.run = Some(Run::new(now)); }

    /// A line of the log, and what it says. True when anything changed. AFK and the
    /// game starting are the timer's own (`timer`).
    pub fn hear(self, st: &mut Store, by: &Habits, line: &str, said: Option<&Said>, now: i64) -> bool {
        match said {
            Some(Said::Area { id, seed, .. }) => self.area(st, by, id, Some(seed.as_str()).filter(|s| !s.is_empty()), now),
            Some(Said::Zone(name)) => {
                let Some(run) = st.run.as_mut().filter(|r| !r.finished) else { return false };
                if self.is2() { run.zone = woke_base::text::trim(name).into() } else { run.zone.clone_from(name); run.zone_since_ms = run.elapsed(now); }
                true
            }
            Some(Said::Level { who, class, level }) => self.level(st, by, who, class, i64::from(*level), now),
            Some(_) => false,
            None => {
                let Some(run) = st.run.as_mut().filter(|r| !r.finished && by.bosses && !self.is2()) else { return false };
                let Some(who) = lines::speaker(line) else { return false };
                let Some(b) = BOSSES1.iter().find(|b| b.speaker == Some(who) && b.act == run.act && run.area_id.as_deref() == Some(b.area)).filter(|b| run.mark(b.id).is_none()) else { return false };
                run.push_mark(b, now);
                true
            }
        }
    }

    fn area(self, st: &mut Store, by: &Habits, id: &str, seed: Option<&str>, now: i64) -> bool {
        let first = id == self.first_area();
        if first {
            // The same seed is the same instance: back in the first zone, the run goes on.
            // Another may be a new character's, or the same one's after a crash. A run nobody
            // levelled in starts again; else it waits for another character's level 2.
            let new = st.run.as_mut().filter(|r| !r.finished && r.splits.is_empty() && seed.is_some() && r.start_seed.is_some() && r.start_seed.as_deref() != seed && woke_base::text::trim(&by.only).is_empty());
            let mut again = false;
            if let Some(r) = new {
                again = r.char_name.is_empty();
                if !again { r.new_start_at = Some(now); r.new_start_seed = seed.map(Into::into); }
            }
            if by.auto_start && (again || st.run.as_ref().is_none_or(|r| r.finished || !r.splits.is_empty())) {
                self.start(st, now);
                let r = st.run.as_mut().expect("just started");
                r.area_id = Some(id.into());
                r.start_seed = seed.map(Into::into);
                return true
            }
        }
        let Some(run) = st.run.as_mut().filter(|r| !r.finished) else { return false };
        // Started by hand, then its first zone.
        if first && run.start_seed.is_none() && run.splits.is_empty() { run.start_seed = seed.map(Into::into) }
        if std::mem::take(&mut run.paused_by_close) { run.resume(now) }
        let t = run.elapsed(now);
        run.close_town(t);
        run.close_both(t);
        if self.town_like(id) {
            run.town_since_ms = Some(t);
            if run.afk_since_ms.is_some() { run.both_since_ms = Some(t) }
        }
        let ch = self.chapter(id);
        // Started by hand on a character past act 1: it begins where it is.
        if run.area_id.is_none() && run.splits.is_empty() && let Some(c) = ch.filter(|c| *c > 1 && (self.is2() || *c <= 10)) { run.act = c }
        run.area_id = Some(id.into());
        // PoE 2 says a zone's name again each time the world map closes: its clock starts on entering.
        if self.is2() { run.zone_since_ms = t }
        let ended = if self.is2() { id == END2 && (run.act == 6 || interlude(run.act)) } else { run.act == 10 && ch == Some(11) };
        if ended {
            if run.split(run.act).is_none() || !self.is2() { run.push_split(run.act, now) }
            run.finish(now);
            let run = run.clone();
            self.keep(st, run);
            return true
        }
        if let Some(c) = ch.filter(|c| self.is_next(run, *c)) { run.push_split(run.act, now); run.act = c; }
        if by.bosses && let Some(b) = self.bosses().iter().find(|b| b.act == run.act && b.area == id && b.speaker.is_none()) { run.push_mark(b, now) }
        true
    }
    /// No act can be skipped, so a bigger jump is another character. An interlude
    /// comes after act 4, in any order; never back.
    fn is_next(self, run: &Run, ch: i64) -> bool {
        if !self.is2() { return ch == run.act + 1 }
        if ch == run.act || run.split(ch).is_some() { return false }
        if interlude(ch) { run.act == 4 || interlude(run.act) } else { !interlude(run.act) && ch == run.act + 1 }
    }
    fn level(self, st: &mut Store, by: &Habits, who: &str, class: &str, level: i64, now: i64) -> bool {
        let only = woke_base::text::trim(&by.only);
        let Some(run) = st.run.as_ref().filter(|r| !r.finished) else { return false };
        // Another character at level 2, after the first zone with a new seed: its run starts from there.
        if let Some(at) = run.new_start_at.filter(|_| run.splits.is_empty() && by.auto_start && only.is_empty() && !run.char_name.is_empty() && run.char_name != who && level == 2) {
            let (area, zone, seed) = (run.area_id.clone(), run.zone.clone(), run.new_start_seed.clone());
            self.start(st, at.min(now));
            let r = st.run.as_mut().expect("just started");
            (r.area_id, r.zone, r.start_seed) = (area, zone, seed);
            return r.follow(only, who, class, level)
        }
        let run = st.run.as_mut().expect("checked");
        if !run.follow(only, who, class, level) { return false }
        // Its own character levelling in a later act: lines were missed. Those acts get no
        // time of their own, which keeps this run from being the best.
        let Some(here) = run.area_id.as_deref().and_then(|a| self.chapter(a)) else { return true };
        let missed = if interlude(here) { if interlude(run.act) || run.split(here).is_some() { return true } 5 } else if interlude(run.act) || here > self.last() { return true } else { here };
        if here > run.act {
            for a in run.act..missed { run.push_split(a, now) }
            run.act = here;
        }
        true
    }

    /// The acts in this run's order, then the raced one's, then the usual.
    fn order(self, run: Option<&Run>, cmp: Option<&Run>) -> Vec<i64> {
        if !self.is2() { return CHAPTERS1.to_vec() }
        let all = chapters2(run.or(cmp));
        let mine = run.iter().flat_map(|r| r.splits.iter().map(|s| s.act).chain((!r.finished).then_some(r.act)));
        let theirs = cmp.iter().flat_map(|r| r.splits.iter().map(|s| s.act)).filter(|c| all.contains(c));
        let mut out = vec![];
        for c in mine.chain(theirs).chain(all.iter().copied()) { if !out.contains(&c) { out.push(c) } }
        out
    }
    pub fn rows(self, st: &Store, cmp: Option<&Run>, now: i64) -> Vec<Row> {
        let run = st.run.as_ref();
        self.order(run, cmp).into_iter().map(|act| {
            let theirs = cmp.and_then(|c| c.split(act)).map(|s| s.total_ms);
            let mut row = Row { act, state: RowState::Todo, segment: None, total: None, level: None, cmp_total: theirs, cmp_segment: cmp.and_then(|c| self.segment(c, act)), delta: None, gold: false, marks: vec![] };
            let mut mine = None;
            if let Some((r, s)) = run.and_then(|r| Some((r, r.split(act)?))) {
                let segment = self.segment(r, act);
                let best = self.best_segment(st.history.iter().filter(|o| o.id != r.id), act);
                mine = run;
                row = Row { state: RowState::Done, segment, total: Some(s.total_ms), level: s.level, delta: theirs.map(|t| s.total_ms - t), gold: segment.zip(best).is_some_and(|(a, b)| a < b), ..row };
            } else if let Some(r) = run.filter(|r| !r.finished && r.act == act) {
                let total = r.elapsed(now);
                mine = run;
                // Its difference shows only once you're behind.
                row = Row { state: RowState::Current, segment: Some(total - self.chapter_start(r)), level: r.level, delta: theirs.map(|t| total - t).filter(|d| *d > 0), ..row };
            }
            row.marks = self.bosses().iter().filter(|b| b.act == act).filter_map(|b| {
                let at = |r: Option<&Run>| r.and_then(|r| r.mark(b.id)).map(|m| m.total_ms);
                let (total, cmp_total) = (at(mine), at(cmp));
                total.or(cmp_total)?;
                Some(MarkRow { id: b.id, label: b.label, total, cmp_total, delta: total.zip(cmp_total).map(|(a, b)| a - b) })
            }).collect();
            row
        }).collect()
    }
}

/// The one difference to show: behind on this act, else at the last boss in it, else at the last act done.
pub fn headline(rows: &[Row]) -> Option<i64> {
    let now = rows.iter().find(|r| r.state == RowState::Current);
    now.and_then(|r| r.delta.or_else(|| r.marks.iter().rev().find_map(|m| m.delta))).or_else(|| rows.iter().rev().filter(|r| r.state == RowState::Done).find_map(|r| r.delta))
}

// ---- town and AFK time left out ----

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Leave { pub town: bool, pub afk: bool }
impl Leave {
    pub fn any(self) -> bool { self.town || self.afk }
    /// Time that was both comes off once.
    fn cut(self, a: &Away) -> i64 {
        let of = |on: bool, ms: Option<i64>| if on { ms.unwrap_or(0) } else { 0 };
        of(self.town, a.town_ms) + of(self.afk, a.afk_ms) - of(self.town && self.afk, a.both_ms)
    }
}
impl Run {
    /// Its splits have their town and AFK time.
    pub fn has_away(&self) -> bool { self.splits.iter().all(|s| s.away.town_ms.is_some() && s.away.afk_ms.is_some()) && self.marks.iter().all(|m| m.away.town_ms.is_some()) }
    /// Shown without what is left out, it still has some of it in.
    pub fn is_rough(&self, o: Leave) -> bool { o.any() && (!self.has_away() || self.away_estimated || (o.afk && self.afk_unknown)) }
    /// To read only: every split, boss and the clock without the time left out. A run
    /// still going comes back stopped at `now`.
    pub fn without(&self, o: Leave, now: i64) -> Run {
        let mut run = self.clone();
        if !o.any() || !self.has_away() { return run }
        let less = |a: &Away| if a.town_ms.is_some() { o.cut(a) } else { 0 };
        for s in &mut run.splits { s.total_ms -= less(&s.away) }
        for m in &mut run.marks { m.total_ms -= less(&m.away) }
        let cut = o.cut(&self.away_now(now));
        run.elapsed_ms = self.elapsed(now) - cut;
        run.running_since = None;
        // Time in the zone stays the real one.
        if !self.finished { run.zone_since_ms -= cut }
        run
    }
}
impl Store {
    pub fn leave(&self) -> Leave { Leave { town: self.skip_town, afk: self.skip_afk } }
    /// Why a run the switches can't change stays as it was. Empty when none does.
    pub fn leave_note(&self) -> &'static str {
        let o = self.leave();
        let any = |f: fn(&Run) -> bool| o.any() && self.run.iter().chain(&self.history).any(f);
        if any(|r| !r.has_away()) { return "~ Runs with no timeline (Client.txt no longer has them) keep their whole time." }
        if any(|r| r.away_estimated) { return "~ Town time for runs rebuilt from Client.txt is an estimate: breaks count where they happened." }
        if o.afk && any(|r| r.afk_unknown) { return "~ AFK time wasn't kept before 21 Dec, so older runs (~) still have it in." }
        ""
    }
    /// The runs as the Splits tab has them.
    pub fn shown(&self, now: i64) -> Store {
        let o = self.leave();
        Store { run: self.run.as_ref().map(|r| r.without(o, now)), history: self.history.iter().map(|r| r.without(o, now)).collect(), timeline_trash: vec![], ..*self }
    }
}
