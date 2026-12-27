//! What the log's lines come to: play sessions, maps and deaths, from one read
//! of each line. No files and no clock; [`crate::feature`] keeps what comes out.
//! Ported from session-story/record.ts and death-recap/record.ts, which were
//! three readers in a page.
use crate::deaths::{self, Death, Entry, Event};
use crate::maps::{MapLog, MapRun};
use crate::night::{self, Draft};
use woke_feature::Line;
use woke_play::areas::Rules;
use woke_clock::line_time;

#[derive(Clone, Debug, PartialEq)]
pub enum Out { /** A play session is over. */ Night(Draft), /** A map is over. */ Map(MapRun), /** You came out of a map, just now. It may go on. */ Left(MapRun), Death(Death), Entered(Entry) }

/// How far the log was read before: lines from until then count for nothing again.
#[derive(Clone, Copy, Debug, Default)]
pub struct Seen {
    /// The end of the last session, or of the one that was going on.
    pub night: i64,
    /// When the last map was left. That second counts again: the next one's line can be in it.
    pub maps: i64,
}

#[derive(Default)]
pub struct Recorder { pub nights: night::Tracker, pub maps: MapLog, pub deaths: deaths::Tracker }

impl Recorder {
    /// Lines from before the app looked.
    pub fn back(&mut self, r: &Rules, lines: &[Line], seen: Seen, out: &mut Vec<Out>) {
        let maps_read = self.maps.last_at();
        for l in lines {
            // Each death is known by its own time: told twice, it's kept once.
            self.death(r, l, line_time(&*l.text).unwrap_or(l.at), out);
            let Some(at) = line_time(&*l.text) else { continue };
            if at > seen.night { self.night(r, l, at, out) }
            if at >= seen.maps && at > maps_read { self.map(r, l, at, out) }
        }
    }
    /// Lines as they are written.
    pub fn live(&mut self, r: &Rules, lines: &[Line], out: &mut Vec<Out>) {
        for l in lines {
            let at = line_time(&*l.text).unwrap_or(l.at);
            self.death(r, l, at, out);
            self.night(r, l, at, out);
            self.map(r, l, at, out);
            out.extend(self.maps.just_left().cloned().map(Out::Left));
        }
    }
    /// Ends a session that has been quiet long enough.
    pub fn tick(&mut self, r: &Rules, now: i64, out: &mut Vec<Out>) { if let Some(d) = self.nights.tick(r, now) { self.over(d, out) } }

    fn death(&mut self, r: &Rules, l: &Line, at: i64, out: &mut Vec<Out>) {
        out.extend(self.deaths.feed(r, &l.text, at, l.said.as_ref()).map(|e| match e { Event::Death(d) => Out::Death(d), Event::Map(m) => Out::Entered(m) }));
    }
    fn night(&mut self, r: &Rules, l: &Line, at: i64, out: &mut Vec<Out>) { if let Some(d) = self.nights.feed(r, &l.text, at, l.said.as_ref()) { self.over(d, out) } }
    fn map(&mut self, r: &Rules, l: &Line, at: i64, out: &mut Vec<Out>) { out.extend(self.maps.feed(r, &l.text, at, l.said.as_ref()).into_iter().map(Out::Map)) }
    /// Its last map is over with it.
    fn over(&mut self, d: Draft, out: &mut Vec<Out>) {
        out.extend(self.maps.finish(d.last_at).map(Out::Map));
        out.push(Out::Night(d));
    }
}
