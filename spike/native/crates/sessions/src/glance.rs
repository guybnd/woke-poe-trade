//! The thin bar over the game: the map you're in and its time so far, then
//! the strategy run or the play session. What stands on it and when it shows
//! are settings. Ported from session-story/GlanceBar.vue, glance-fields.ts and
//! glance-run.ts, as they were before that bar went.
use crate::feature::State;
use crate::maps::{MapRun, QUICK};
use crate::rates::{MIN_RUN, RateTime, per_hour};
use serde_json::Value;
use woke_play::areas::Rules;
use woke_play::stretch::QUIET;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Field { Map = 1, Time = 2, Deaths = 4, Mechanics = 8, Maps = 16, Profit = 32, PerHour = 64, Total = 128, Avg = 256, Last = 512 }
/// As the settings name them, in the bar's order.
const NAMES: [(&str, Field); 10] = [
    ("map", Field::Map), ("time", Field::Time), ("deaths", Field::Deaths), ("mechanics", Field::Mechanics), ("maps", Field::Maps), ("profit", Field::Profit),
    ("perHour", Field::PerHour), ("total", Field::Total), ("avg", Field::Avg), ("last", Field::Last),
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When { /** In maps. */ Map, /** Also out of them while a strategy run goes. */ Run, /** As long as a session goes on. */ Game }

/// Its settings, by the names they had.
#[derive(Clone, Debug, PartialEq)]
pub struct Glance { pub on: bool, pub when: When, fields: u16, pub at: Option<(f32, f32)> }
impl Default for Glance { fn default() -> Glance { Glance::of(&Value::Null) } }
impl Glance {
    pub fn of(tool: &Value) -> Glance {
        let fields = tool["glanceFields"].as_array().map_or(Field::Map as u16 | Field::Time as u16 | Field::Maps as u16 | Field::Profit as u16 | Field::Last as u16,
            |l| NAMES.iter().filter(|(name, _)| l.iter().any(|f| f == name)).fold(0, |all, f| all | f.1 as u16));
        Glance { on: tool["glance"] != false, when: match tool["glanceShow"].as_str() { Some("run") => When::Run, Some("game") => When::Game, _ => When::Map }, fields, at: spot(&tool["glancePos"]) }
    }
    pub fn has(&self, f: Field) -> bool { self.fields & f as u16 != 0 }
    /// Any of the session's.
    pub fn sums(&self) -> bool { [Field::Maps, Field::Profit, Field::PerHour, Field::Total, Field::Avg].iter().any(|f| self.has(*f)) }
}
/// A place on the screen: a top centre, as shares of it.
pub fn spot(v: &Value) -> Option<(f32, f32)> {
    let share = |v: &Value| v.as_f64().filter(|n| (0. ..=1.).contains(n)).map(|n| n as f32);
    share(&v["x"]).zip(share(&v["y"]))
}

/// The map you're in.
#[derive(Clone, Debug, PartialEq)]
pub struct Here {
    pub run: MapRun,
    /// It runs since then; its time before that is the run's. None: AFK, it stands still.
    pub since: Option<i64>,
    /// The game's last line: long after it you count as away.
    pub heard: i64,
    /// Your usual time for it.
    pub usual: Option<f64>,
}
impl Here { pub fn ms(&self, now: i64) -> i64 { self.run.map_ms + self.since.map_or(0, |s| (now.min(self.heard + QUIET) - s).max(0)) } }

/// Since the session's last line, for its time up to now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Going { pub heard: i64, pub afk: bool, pub hub: bool }

/// The strategy run going on, as Net worth keeps it: its maps up to a stash read, its profit from that.
#[derive(Clone, Debug, PartialEq)]
pub struct RunNow { pub maps: f64, pub fights: f64, pub profit: f64, pub divine: Option<f64>, pub start: i64, /** The read its profit is from. */ pub read: Option<i64>, at: i64, last_map: Option<i64>, craft: bool, /** In maps, playing elsewhere, in the hideout, away. */ time: Option<[f64; 4]> }
impl RunNow {
    pub fn of(v: &Value, league: &str) -> Option<RunNow> {
        let n = |k: &str| v[k].as_f64().filter(|n| n.is_finite());
        let ms = |k: &str| n(k).map(|n| n as i64);
        if v["league"] != league { return None }
        let t = &v["time"];
        Some(RunNow {
            maps: n("maps")?, fights: n("fights").unwrap_or(0.), profit: n("profitChaos")?, divine: n("divine"), start: ms("startAt").unwrap_or(0), read: ms("timeTo"), at: ms("at").unwrap_or(0), last_map: ms("lastMapAt"), craft: v["craft"] == true,
            time: (|| Some([t["map"].as_f64()?, t["play"].as_f64()?, t["hub"].as_f64()?, t["off"].as_f64()?]))(),
        })
    }
    /// With those run since the read. A map is saved only as the next begins.
    pub fn maps_now(&self, r: &Rules, recent: &[MapRun]) -> f64 {
        let cut = self.last_map.unwrap_or(if self.maps > 0. { self.at } else { 0 });
        self.maps + recent.iter().filter(|m| !r.is_logbook_run(&m.key) && m.entered_at > cut && m.left_at > self.start).count() as f64
    }
    pub fn per_hour(&self, time: RateTime) -> Option<f64> {
        // Crafting is done in the hideout.
        let time = if self.craft && time == RateTime::Play { RateTime::Hub } else { time };
        let ms = self.time.map_or((self.read.unwrap_or(self.at) - self.start) as f64, |[map, play, hub, off]| map + play + if time == RateTime::Play { 0. } else { hub } + if time == RateTime::All { off } else { 0. });
        per_hour(self.profit, ms, MIN_RUN)
    }
    pub fn avg(&self, r: &Rules, recent: &[MapRun]) -> Option<f64> { avg(recent.iter().filter(|m| m.left_at > self.start && !r.is_logbook_run(&m.key) && !r.is_skipped(&m.name)).map(|m| m.map_ms)) }
}
/// None under two: one map is its own time.
pub fn avg(ms: impl Iterator<Item = i64>) -> Option<f64> {
    let real: Vec<i64> = ms.filter(|m| *m > QUICK).collect();
    (real.len() >= 2).then(|| real.iter().sum::<i64>() as f64 / real.len() as f64)
}

/// When it says something else by itself. None: it isn't up; `Some(None)`: not before something happens.
pub fn shows(s: &State, now: i64) -> Option<Option<f64>> {
    let g = &s.desk.glance;
    let out = (s.desk.run.is_some() && g.when != When::Map) || (s.live.is_some() && g.when == When::Game);
    if !g.on || s.here.is_none() && !out { return None }
    let next = |ms: i64, of: i64| (now + of - ms.rem_euclid(of)) as f64;
    if let Some(h) = s.here.as_ref().filter(|h| g.has(Field::Time) && h.since.is_some() && now < h.heard + QUIET) { return Some(Some(next(h.ms(now), 1000))) }
    Some((g.has(Field::Total) || g.has(Field::PerHour)).then(|| next(now, 60_000)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::Arc;
    const T: i64 = 1_798_000_000_000;
    #[test]
    fn its_settings() {
        let g = Glance::default();
        assert!(g.on && g.when == When::Map && g.at.is_none() && g.has(Field::Time) && g.has(Field::Profit) && !g.has(Field::Deaths) && g.sums());
        let g = Glance::of(&json!({ "glance": false, "glanceShow": "game", "glanceFields": ["deaths", "gone", 4], "glancePos": { "x": 0.25, "y": 0 } }));
        assert!(!g.on && g.when == When::Game && g.at == Some((0.25, 0.)) && g.has(Field::Deaths) && !g.has(Field::Map) && !g.sums());
        assert_eq!([json!({ "x": 2, "y": 0 }), json!({ "x": 0.1 }), json!("here")].map(|v| spot(&v)), [None; 3]);
    }
    #[test]
    fn when_it_shows_and_counts() {
        let mut s = State::default();
        let show = |s: &mut State, v: Value| s.desk.glance = Glance::of(&v);
        assert_eq!(shows(&s, T), None);
        s.here = Some(Arc::new(Here { run: MapRun { map_ms: 60_300, ..MapRun::default() }, since: Some(T - 5_000), heard: T - 5_000, usual: None }));
        assert_eq!((s.here.as_ref().unwrap().ms(T), shows(&s, T)), (65_300, Some(Some((T + 700) as f64))));
        // Nothing heard for a quarter of an hour is away.
        assert_eq!((s.here.as_ref().unwrap().ms(T + 9 * QUIET), shows(&s, T + 9 * QUIET)), (60_300 + QUIET, Some(None)));
        show(&mut s, json!({ "glanceFields": ["map"] }));
        assert_eq!(shows(&s, T), Some(None), "nothing on it counts");
        show(&mut s, json!({ "glance": false }));
        assert_eq!(shows(&s, T), None);
        // Out of maps.
        (s.here, s.live) = (None, Some(Arc::default()));
        for (when, run, up) in [("map", true, false), ("run", false, false), ("run", true, true), ("game", false, true), ("game", true, true)] {
            show(&mut s, json!({ "glanceShow": when }));
            s.desk.run = run.then(|| Arc::new(RunNow::of(&json!({ "league": "L", "maps": 1, "profitChaos": 2 }), "L").unwrap()));
            assert_eq!(shows(&s, T).is_some(), up, "{when} {run}");
        }
    }
    #[test]
    fn a_run_goes_on_after_its_read() {
        let h = 3_600_000;
        let v = json!({ "league": "L", "maps": 3, "profitChaos": 300, "startAt": T - 2 * h, "at": T - h, "timeTo": T - h, "time": { "map": h / 2, "play": 0, "hub": h / 4, "off": h / 4 } });
        assert_eq!(RunNow::of(&v, "Other"), None);
        assert_eq!(RunNow::of(&Value::Null, "L"), None);
        let r = RunNow::of(&v, "L").unwrap();
        let m = |ago: i64, key: &str| MapRun { key: key.into(), entered_at: T - ago, left_at: T - ago + 200_000, map_ms: 200_000, ..MapRun::default() };
        for rules in [Rules::poe1(), Rules::poe2(None)] {
            let recent = [m(h / 4, "a:1"), m(h / 2, "a:2"), m(h + h / 2, "a:3"), m(3 * h, "a:4")];
            assert_eq!((r.maps_now(&rules, &recent), r.avg(&rules, &recent), r.avg(&rules, &recent[2..])), (5., Some(200_000.), None));
        }
        assert_eq!([RateTime::Play, RateTime::Hub, RateTime::All].map(|t| r.per_hour(t)), [Some(600.), Some(400.), Some(300.)]);
        let craft = RunNow { craft: true, ..r };
        assert_eq!(craft.per_hour(RateTime::Play), Some(400.));
    }
}
