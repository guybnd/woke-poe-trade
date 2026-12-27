//! Where you were, from the game's log: in a map, elsewhere, in a hideout, or
//! away. Per hour goes by the time between two reads. Ported from
//! net-worth/play-time.ts; the log itself is read once for every tool.
use serde::{Deserialize, Serialize};
use woke_feature::Line;
use woke_play::areas::Rules;
use woke_play::line::Said;
use woke_play::runs::{Counts, RECENT, Step, key};
use woke_play::stretch::{Open, PlayLog, QUIET, State, Stretch};
use woke_sessions::saved::{num, soft};

/// From each until the next you were there.
pub type Marks = [(i64, State)];
#[derive(Clone, Debug)]
pub struct Where {
    log: PlayLog,
    pub marks: Vec<(i64, State)>,
    /// When each new map was opened: a portal back in is the same one.
    pub maps: Vec<i64>,
    /// Of boss arenas: a fight, not a map.
    pub fights: Vec<i64>,
    recent_fights: Vec<String>,
}
fn state(o: &Open) -> State { if o.afk { State::Off } else { o.state } }

impl Where {
    /// Until the first line of an area the game wasn't on.
    pub fn new(from: i64) -> Where {
        let away = Open { from, state: State::Off, afk: false, run: None, area: None };
        Where { log: PlayLog::resume(Counts::Maps, Some(away), None, vec![], None), marks: vec![(from, State::Off)], maps: vec![], fights: vec![], recent_fights: vec![] }
    }
    fn mark(&mut self, at: i64, s: State) {
        match self.marks.last_mut() { Some(l) if l.1 == s => {} Some(l) if l.0 == at => l.1 = s, _ => self.marks.push((at, s)) }
    }
    pub fn hear(&mut self, rules: &Rules, line: &Line) { if let Some(at) = line.written { self.said(rules, at, line.said.as_ref()) } }
    pub fn said(&mut self, rules: &Rules, at: i64, said: Option<&Said>) {
        if self.log.last_at.is_some_and(|l| at < l) { return }
        let was = self.log.current.clone();
        for Stretch { at: o, .. } in self.log.feed(rules, at, said) { self.mark(o.from, state(&o)) }
        if self.log.current != was && let Some(o) = self.log.current.clone() { self.mark(o.from, state(&o)) }
        let (Some(Said::Area { id, seed, .. }), Some(step)) = (said, &self.log.entered) else { return };
        if !rules.is_boss(id) { if matches!(step, Step::Map { new: true, farmed: true, .. }) { self.maps.push(at) } return }
        // A boss in a side area of a map belongs to that map.
        let in_map = was.is_some_and(|w| w.state == State::Map) && rules.is_side(id);
        let k = key(id, seed);
        if !in_map && (seed.is_empty() || !self.recent_fights.contains(&k)) { self.fights.push(at) }
        self.recent_fights.retain(|x| *x != k);
        self.recent_fights.push(k);
        self.recent_fights.drain(..self.recent_fights.len().saturating_sub(RECENT));
    }
    /// Up to `now`: with no line for a while you're away, not in that map all night.
    pub fn until(&self, now: i64) -> Vec<(i64, State)> {
        let mut out = self.marks.clone();
        if let (Some(at), Some(last)) = (self.log.last_at.map(|l| l + QUIET), out.last()) && last.1 != State::Off && now >= at && at > last.0 { out.push((at, State::Off)) }
        out
    }
    /// Nothing before `from` is asked for any more.
    pub fn trim(&mut self, from: i64) {
        let old = self.marks.iter().skip(1).take_while(|m| m.0 <= from).count();
        self.marks.drain(..old);
        for l in [&mut self.maps, &mut self.fights] { l.retain(|at| *at >= from) }
    }
}

/// Milliseconds of each state, by its place in `State`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Times {
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub map: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub play: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub hub: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub off: f64,
}
impl Times {
    /// Out of hideouts or in them, but in the game.
    pub fn there(&self) -> f64 { self.map + self.play + self.hub }
    fn of(&mut self, s: State) -> &mut f64 { match s { State::Map => &mut self.map, State::Play => &mut self.play, State::Hub => &mut self.hub, State::Off => &mut self.off } }
    pub fn add(&mut self, t: Times) { self.map += t.map; self.play += t.play; self.hub += t.hub; self.off += t.off }
}
/// Before the first mark nothing is known, and it's away; with none it's all play.
pub fn time_in(marks: &Marks, from: i64, to: i64) -> Times {
    let mut out = Times::default();
    if to <= from { return out }
    let after = marks.partition_point(|m| m.0 <= from);
    let mut s = if after > 0 { marks[after - 1].1 } else if marks.is_empty() { State::Play } else { State::Off };
    let mut t = from;
    for m in marks[after..].iter().take_while(|m| m.0 < to) {
        *out.of(s) += (m.0 - t) as f64;
        (t, s) = *m;
    }
    *out.of(s) += (to - t) as f64;
    out
}
pub fn state_at(marks: &Marks, at: i64) -> Option<State> { marks[..marks.partition_point(|m| m.0 <= at)].last().map(|m| m.1) }
