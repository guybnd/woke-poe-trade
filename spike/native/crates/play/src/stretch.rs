//! Where your time went, line by line: in a map, playing elsewhere, in a
//! hideout or town, or away. Sessions, its maps and Net worth add up these, so
//! a map takes the same minutes in each. Ported from shared/play-log.ts.
use crate::areas::Rules;
use crate::line::Said;
use crate::runs::{Counts, MapRuns, RunsAt, Step};

/// No line for this long counts as away from then on.
pub const QUIET: i64 = 15 * 60_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// In a map or a side area of one.
    Map,
    /// Any other area: the campaign, boss arenas.
    Play,
    /// Hideout, town and the like.
    Hub,
    /// The game closed, or nothing written for [`QUIET`].
    Off,
}
impl State {
    pub fn name(self) -> &'static str { match self { State::Map => "map", State::Play => "play", State::Hub => "hub", State::Off => "off" } }
}

/// The one you're in.
#[derive(Clone, Debug, PartialEq)]
pub struct Open {
    pub from: i64,
    pub state: State,
    /// `state` is where you stood, but the time counts as away.
    pub afk: bool,
    pub run: Option<String>,
    pub area: Option<String>,
}
impl Open {
    /// Before the first area's line.
    fn unknown(from: i64) -> Open { Open { from, state: State::Play, afk: false, run: None, area: None } }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Stretch { pub at: Open, pub to: i64 }
impl Stretch {
    /// Its time in that run, when you were there.
    pub fn of_run(&self, run: &str) -> i64 {
        if self.at.run.as_deref() == Some(run) && !self.at.afk && self.at.state != State::Off { self.to - self.at.from } else { 0 }
    }
}

#[derive(Clone, Debug)]
pub struct PlayLog {
    pub current: Option<Open>,
    /// Time of the newest line.
    pub last_at: Option<i64>,
    /// What the last line entered, when it was an area's.
    pub entered: Option<Step>,
    pub runs: MapRuns,
}
impl PlayLog {
    pub fn new(counts: Counts) -> PlayLog { PlayLog { current: None, last_at: None, entered: None, runs: MapRuns::new(counts) } }
    /// From where a saved read stopped. Without `runs`, the current one's run is where you are.
    pub fn resume(counts: Counts, current: Option<Open>, last_at: Option<i64>, recent: Vec<String>, runs: Option<RunsAt>) -> PlayLog {
        let run = current.as_ref().and_then(|c| c.run.clone());
        let runs = runs.unwrap_or_else(|| RunsAt { in_run: run.is_some(), run, sides: vec![] });
        PlayLog { current: current.map(|c| Open { area: None, ..c }), last_at, entered: None, runs: MapRuns::resume(counts, recent, runs) }
    }

    /// One line, by what it says. The stretches that ended with it.
    pub fn feed(&mut self, r: &Rules, at: i64, said: Option<&Said>) -> Vec<Stretch> {
        let mut ended = vec![];
        self.entered = None;
        let last = self.last_at;
        let opening = matches!(said, Some(Said::Opening));
        if !opening && let Some(last) = last && at - last >= QUIET {
            let was = self.current.clone().unwrap_or_else(|| Open::unknown(at));
            // Away since the quiet began; back with this line, as you were.
            if was.state != State::Off && !was.afk {
                self.start(Open { from: last + QUIET, state: State::Off, afk: false, run: None, area: None }, &mut ended);
                self.start(Open { from: at, ..was }, &mut ended);
            }
        }
        let cur = self.current.clone().unwrap_or_else(|| Open::unknown(at));
        match said {
            Some(Said::Opening) => {
                // Closed from its last line until now.
                self.start(Open { from: last.map_or(at, |l| l.min(at)), state: State::Off, afk: cur.afk, run: None, area: None }, &mut ended);
                self.runs.at.in_run = false;
            }
            Some(Said::Afk(on)) if *on != cur.afk || self.current.is_none() => self.start(Open { from: at, afk: *on, ..cur }, &mut ended),
            Some(Said::Area { id, seed, .. }) => {
                // A new area ends AFK too.
                let step = self.runs.enter(r, id, seed);
                let state = state_of(r, id, &step);
                self.start(Open { from: at, state, afk: false, run: step.run().map(Into::into), area: Some(id.clone()) }, &mut ended);
                self.entered = Some(step);
            }
            _ => {}
        }
        self.last_at = Some(last.map_or(at, |l| l.max(at)));
        ended
    }
    fn start(&mut self, next: Open, ended: &mut Vec<Stretch>) {
        let to = next.from;
        if let Some(was) = self.current.replace(next) && to > was.from { ended.push(Stretch { at: was, to }) }
    }
}

fn state_of(r: &Rules, id: &str, step: &Step) -> State {
    if r.is_town_like(id) { return State::Hub }
    match step {
        // A vault is a run, but no map time.
        Step::Map { farmed, .. } => if *farmed { State::Map } else { State::Play },
        // Map time even when its map isn't known (read from a later line on).
        Step::Side { run, .. } if run.is_some() || r.is_side(id) => State::Map,
        _ => State::Play,
    }
}
