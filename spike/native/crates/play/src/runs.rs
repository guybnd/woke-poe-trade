//! Which entry of an area is a new map run, a portal back into one, or a side
//! area of one. Sessions, Net worth and the death log all count with this, so a
//! map is the same everywhere. Ported from shared/map-runs.ts.
use crate::areas::Rules;

/// Going back into any of the last 16 is the same run, not a new one.
pub const RECENT: usize = 16;

pub fn key(area: &str, seed: &str) -> String { format!("{area}:{seed}") }
/// Of a key like "MapWorldsStrand:12".
pub fn area_of(key: &str) -> &str { key.rsplit_once(':').map_or(key, |k| k.0) }

/// What counts as a map, and what stays part of one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counts {
    /// As the game has it: Net worth.
    Maps,
    /// Logbook runs too: Sessions.
    Story,
    /// Farmed maps only, without Chayula's tower in PoE 2: the death log.
    Deaths,
}
impl Counts {
    pub fn is_map(self, r: &Rules, id: &str) -> bool {
        match self {
            Counts::Maps => r.is_map(id),
            Counts::Story => r.is_map(id) || r.is_logbook(id),
            Counts::Deaths => if r.in_poe2() { r.is_map(id) } else { r.is_farmed(id) },
        }
    }
    pub fn stays(self, r: &Rules, id: &str) -> bool {
        match self {
            Counts::Maps => r.stays_in_run(id),
            Counts::Story => r.stays_in_run(id) || r.is_logbook_side(id),
            Counts::Deaths => if r.in_poe2() { r.is_side(id) } else { r.stays_in_run(id) },
        }
    }
    fn is_farmed(self, r: &Rules, id: &str) -> bool {
        match self {
            Counts::Maps => r.is_farmed(id),
            Counts::Story => r.is_farmed(id) || r.is_logbook(id),
            Counts::Deaths => true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// `new`: not a portal back into a recent one. `farmed`: false for an area
    /// on the skip list, which is never a run of its own.
    Map { key: String, new: bool, farmed: bool },
    /// `run`: the map it belongs to; none when entered from a hideout.
    Side { key: String, run: Option<String> },
    Other { key: String },
}
impl Step {
    pub fn key(&self) -> &str { match self { Step::Map { key, .. } | Step::Side { key, .. } | Step::Other { key } => key } }
    pub fn run(&self) -> Option<&str> { match self { Step::Map { key, .. } => Some(key), Step::Side { run, .. } => run.as_deref(), Step::Other { .. } => None } }
}

/// Where a tracker stopped, for a later read to carry on from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunsAt { pub run: Option<String>, pub in_run: bool, pub sides: Vec<(String, String)> }

#[derive(Clone, Debug)]
pub struct MapRuns {
    counts: Counts,
    /// The newest last.
    pub recent: Vec<String>,
    /// The run you're in or were last in; its and the recent ones' side areas.
    pub at: RunsAt,
}
impl MapRuns {
    pub fn new(counts: Counts) -> MapRuns { MapRuns::resume(counts, vec![], RunsAt::default()) }
    pub fn resume(counts: Counts, mut recent: Vec<String>, at: RunsAt) -> MapRuns {
        recent.drain(..recent.len().saturating_sub(RECENT));
        MapRuns { counts, recent, at }
    }
    /// The log generated this area.
    pub fn enter(&mut self, r: &Rules, id: &str, seed: &str) -> Step {
        let key = key(id, seed);
        if self.counts.stays(r, id) {
            let known = self.at.sides.iter().position(|s| s.0 == key);
            if self.at.in_run && let Some(run) = self.at.run.clone().filter(|r| !r.is_empty()) {
                match known { Some(i) => self.at.sides[i].1 = run, None => self.at.sides.push((key.clone(), run)) }
            }
            let run = self.at.sides.iter().find(|s| s.0 == key).map(|s| s.1.clone());
            self.at.in_run = run.is_some();
            if run.is_some() { self.at.run = run.clone() }
            return Step::Side { key, run }
        }
        if self.counts.is_map(r, id) {
            let farmed = self.counts.is_farmed(r, id);
            // Without a seed the instances can't be told apart: each counts.
            let new = seed.is_empty() || !self.recent.contains(&key);
            if farmed {
                self.recent.retain(|k| *k != key);
                self.recent.push(key.clone());
                self.recent.drain(..self.recent.len().saturating_sub(RECENT));
            }
            let recent = &self.recent;
            self.at.sides.retain(|s| s.1 == key || recent.contains(&s.1));
            (self.at.run, self.at.in_run) = (Some(key.clone()), true);
            return Step::Map { key, new, farmed }
        }
        self.at.in_run = false;
        Step::Other { key }
    }
}
