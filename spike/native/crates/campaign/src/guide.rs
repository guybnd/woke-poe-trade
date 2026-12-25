//! The campaign guide as you play: what each line of the log does to the route,
//! and whose route it is.
use crate::acts::{Campaign, Pill};
use crate::lines;
use crate::place::{Place, Progress, Seen, Starts};
use crate::route::{self, Move, Options, Route, Step};
use woke_feature::zone::Said;

/// The guide's step changed: the run timer keeps when each was finished.
#[derive(Clone, PartialEq, Debug)]
pub struct Stepped {
    pub prev: usize,
    pub step: usize,
    /// The log line's time, or the click's.
    pub at: i64,
    /// Whom the guide follows, empty when not known yet.
    pub who: String,
    /// The steps passed going forward.
    pub done: Vec<(usize, String)>,
}

/// How long the followed character must go without levelling before another's levels take over.
const QUIET: i64 = 20 * 60_000;

/// The followed character's place at its last level: surely its own.
#[derive(Default)]
struct Own { name: String, step: usize, starts: Starts, ticked: Vec<usize> }

pub struct Guide {
    pub game: Campaign,
    pub route: Route,
    pub progress: Progress,
    /// Only this character's levels count. Empty: whoever you play.
    pub only: String,
    /// Other characters seen levelling, the last to come at the end.
    others: Vec<Seen>,
    other: Option<String>,
    /// Levels in a row by one of them.
    streak: (String, u32),
    /// When the followed one last levelled, by the log.
    levelled: i64,
    own: Own,
    /// Taken by whoever listens.
    pub stepped: Vec<Stepped>,
}

impl Guide {
    pub fn new(game: Campaign, progress: Progress, only: String) -> Guide {
        let route = game.route(progress.options);
        // A restart in the middle of a session isn't a quiet spell.
        let levelled = progress.at.state.updated_at;
        let mut g = Guide { game, route, progress, only, others: vec![], other: None, streak: Default::default(), levelled, own: Own::default(), stepped: vec![] };
        g.remember();
        g.renumber();
        g
    }
    fn at(&mut self) -> &mut Place { &mut self.progress.at }
    fn remember(&mut self) {
        let Place { step, state } = &self.progress.at;
        self.own = Own { name: state.char_name.clone(), step: *step, starts: state.step_starts.clone(), ticked: state.list_done.clone() };
    }
    /// Saved steps are numbered for the guide they were saved on.
    fn renumber(&mut self) {
        let Guide { game, route, progress, own, .. } = self;
        if !game.poe2 { progress.fold(|old| route.from_old(old)); return }
        let late = game.late_acts(&if progress.options.league_start { route::Route::default() } else { game.route(Options::default()) });
        let late = if progress.options.league_start { game.late_acts(route) } else { late };
        if late != progress.late_acts {
            progress.late_acts = late.into();
            for p in progress.everyone() {
                // Ticks are step numbers of the list that was.
                p.state.list_done.clear();
                p.state.town_trip = None;
                if late.is_empty() { continue }
                let step = route.in_late_acts(p.step, &p.state.area_id, game.act_of(&p.state.area_id));
                if step != p.step { p.step = step; p.state.step_starts.clear(); }
            }
            if !late.is_empty() { own.name.clear() }
        }
        if !game.edition().is_empty() && game.edition() != progress.edition {
            progress.edition = game.edition().into();
            for p in progress.everyone().filter(|p| p.step > 0 && !p.state.area_id.is_empty()) {
                let step = route.near(p.step, &p.state.area_id);
                if step != p.step { p.step = step; p.state.step_starts.clear(); }
            }
            own.name.clear();
        }
    }
    /// The guide's options changed: other steps, so your place is found again.
    pub fn set_options(&mut self, options: Options) {
        if options == self.progress.options { return }
        self.progress.options = options;
        self.route = self.game.route(options);
        // A saved character's own area isn't known, so its step stays.
        for (_, c) in &mut self.progress.chars { c.state.step_starts.clear(); c.state.list_done.clear(); c.state.town_trip = None; }
        self.own.name.clear();
        // Asleep, or nowhere yet: the place is kept.
        let Place { step, state } = &mut self.progress.at;
        if state.asleep || state.area_id.is_empty() { return }
        state.step_starts.clear();
        state.list_done.clear();
        state.town_trip = None;
        let found = self.route.resync(&state.area_id);
        if found > 0 { *step = found }
        self.remember();
    }
    /// PoE 2's guide came in anew.
    pub fn set_game(&mut self, game: Campaign) {
        self.route = game.route(self.progress.options);
        self.game = game;
        self.renumber();
    }

    fn set_step(&mut self, step: usize, at: i64) {
        let prev = self.progress.at.step;
        if step != prev {
            let done = self.route.steps.iter().skip(prev).take(step.saturating_sub(prev).min(50)).map(|s| (s.index, route::flat(&s.parts))).collect();
            self.stepped.push(Stepped { prev, step, at, who: self.progress.at.state.char_name.clone(), done });
        }
        self.at().step = step;
        self.at().state.start_step(step, at);
    }
    /// Ticks that count: only while the route has acts that are plain lists.
    fn ticked(&self) -> &[usize] { if self.game.listed().is_empty() { &[] } else { &self.progress.at.state.list_done } }
    /// A step on or back by hand: a button, the wheel, a key. True when it moved.
    pub fn step_by(&mut self, by: i64, now: i64) -> bool {
        let last = self.route.steps.len();
        let mut step = self.progress.at.step.saturating_add_signed(by as isize).min(last);
        if by > 0 && !self.ticked().is_empty() {
            let (past, left) = Route::skip_ticked(step, self.ticked());
            step = past.min(last);
            self.at().state.list_done = left;
        }
        if step == self.progress.at.step { return false }
        self.set_step(step, now);
        // A portal back no longer undoes a visit to a town.
        self.at().state.town_trip = None;
        true
    }

    /// A line of the log, and what it says. True when anything changed.
    pub fn hear(&mut self, line: &str, said: Option<&Said>, at: i64) -> bool {
        match said {
            Some(Said::Area { id, level, .. }) => { self.entered(&self.game.area_id(id).to_owned(), i64::from(*level), at); true }
            Some(Said::Zone(name)) => { self.at().state.zone.clone_from(name); true }
            Some(Said::Level { who, class, level }) => self.level(Seen { name: who.clone(), class: class.clone(), level: i64::from(*level) }, at),
            Some(_) => false,
            None if lines::trial_finished(line) => { let (step, area) = self.spot(); self.done(area.map(|a| self.route.on_trial(step, &a)), at) }
            None if self.game.poe2 && self.quest_points(line) => true,
            None => {
                let (step, area) = self.spot();
                self.done(area.and_then(|a| Some(self.route.on_kill(step, &a, lines::boss_killed(line, &a)?))), at)
            }
        }
    }
    /// After a batch of lines that changed something: the time of the last that did.
    pub fn heard(&mut self, at: i64) { self.at().state.updated_at = at }

    /// Your step, and the campaign zone you're in while the guide is awake.
    fn spot(&self) -> (usize, Option<String>) {
        let Place { step, state } = &self.progress.at;
        (*step, (!state.asleep && self.game.act_of(&state.area_id).is_some()).then(|| state.area_id.clone()))
    }
    fn done(&mut self, step: Option<usize>, at: i64) -> bool {
        let Some(step) = step.filter(|s| *s != self.progress.at.step) else { return false };
        self.set_step(step, at);
        true
    }
    /// Only for a character seen from its start: one met later goes by points per act.
    fn quest_points(&mut self, line: &str) -> bool {
        let s = &mut self.progress.at.state;
        let (Some(n), Some(had)) = (lines::quest_points(line), s.quest_points) else { return false };
        if s.char_name.is_empty() { return false }
        s.quest_points = Some(had + n);
        true
    }

    fn entered(&mut self, id: &str, level: i64, at: i64) {
        let from = std::mem::replace(&mut self.at().state.area_id, id.into());
        let act = self.game.act_of(id);
        let first = id == self.game.first_area();
        let s = &mut self.progress.at.state;
        s.area_level = Some(level);
        if act.is_some() { s.act = act }
        if first {
            // Whatever came before was another character's steps, kept for when it's back.
            let new = self.progress.at.step > 3;
            if new { self.progress.save_character(); self.streak.1 = 0; }
            let Place { step, state: s } = &mut self.progress.at;
            s.step_starts.clear();
            s.list_done.clear();
            s.town_trip = None;
            s.quest_points.get_or_insert(0);
            if new {
                *step = 0;
                (s.char_name, s.class_name, s.level, s.quest_points) = (String::new(), String::new(), None, Some(0));
                s.gems_got.clear();
            }
        }
        let s = &mut self.progress.at.state;
        s.asleep = self.game.asleep_after(s.asleep, id);
        if s.asleep { s.town_trip = None; return }
        let prev = self.progress.at.step;
        let listed = self.route.on_enter_listed(prev, id, &self.game.data, self.game.listed(), &self.progress.at.state.list_done);
        let step = match &listed {
            // The zone you were already in (a death, out and back): no progress.
            _ if from == id => prev,
            Some((step, _)) => *step,
            None => self.route.on_enter(prev, id, &self.game.data),
        };
        if let Some((_, ticked)) = listed { self.at().state.list_done = ticked }
        let went = Move { prev, step, from: &from, to: id };
        let trip = self.progress.at.state.town_trip.take();
        let step = went.step_after(trip.as_ref());
        self.progress.at.state.town_trip = went.next_trip(trip.as_ref(), &self.game.data, |a| self.game.act_of(a).is_some());
        if step != prev { self.set_step(step, at) }
    }

    fn other(&mut self, c: Seen) { match self.others.iter_mut().find(|o| o.name == c.name) { Some(o) => *o = c, None => self.others.push(c) } }
    /// The log names a character only when it levels, party members too. In a party you
    /// both level; on another character of yours, the followed one has gone quiet.
    fn level(&mut self, c: Seen, at: i64) -> bool {
        let pinned = woke_base::text::trim(&self.only).to_owned();
        let followed = self.progress.at.state.char_name.clone();
        let wanted = if pinned.is_empty() { &followed } else { &pinned };
        if !wanted.is_empty() && *wanted != c.name {
            self.other(c.clone());
            self.other = Some(c.name.clone());
            self.streak = if self.streak.0 == c.name { (c.name.clone(), self.streak.1 + 1) } else { (c.name.clone(), 1) };
            if !pinned.is_empty() || followed.is_empty() || self.streak.1 < 2 || at - self.levelled < QUIET { return false }
            // The zones since the followed one last levelled were this one's: it gets its place from then back.
            if self.own.name == followed {
                let Place { step, state } = &mut self.progress.at;
                *step = self.own.step;
                (state.step_starts, state.list_done, state.town_trip) = (std::mem::take(&mut self.own.starts), std::mem::take(&mut self.own.ticked), None);
            }
            self.take_over(&c, at);
            return true
        }
        self.streak.1 = 0;
        self.levelled = at;
        // The name to follow changed, or the first level after a new character's start.
        if c.name != followed && (!followed.is_empty() || self.progress.chars.iter().any(|o| o.0 == c.name)) { self.take_over(&c, at); return true }
        self.others.retain(|o| o.name != c.name);
        let s = &mut self.progress.at.state;
        (s.char_name, s.class_name, s.level) = (c.name, c.class, Some(c.level));
        self.remember();
        true
    }
    fn take_over(&mut self, c: &Seen, at: i64) {
        let s = self.progress.at.state.clone();
        if !s.char_name.is_empty() { self.other(Seen { name: s.char_name, class: s.class_name, level: s.level.unwrap_or(0) }) }
        self.others.retain(|o| o.name != c.name);
        self.progress.switch(c, self.route.resync(&s.area_id));
        self.other = self.others.last().map(|o| o.name.clone());
        self.streak.1 = 0;
        self.levelled = at;
        self.remember();
    }
    /// The other character seen last, to follow with a click.
    pub fn other_character(&self) -> Option<&Seen> { self.others.iter().find(|o| Some(&o.name) == self.other.as_ref()) }
    /// Follow that one. The name to save as the one to follow, when a name was set.
    pub fn follow(&mut self, name: &str, now: i64) -> Option<String> {
        let c = self.others.iter().find(|o| o.name == name)?.clone();
        let pinned = !woke_base::text::trim(&self.only).is_empty();
        if pinned { self.only.clone_from(&c.name) }
        self.take_over(&c, now);
        pinned.then_some(c.name)
    }

    // ---- to look at ----

    pub fn current(&self) -> Option<&Step> { self.route.steps.get(self.progress.at.step) }
    pub fn upcoming(&self, count: usize) -> Vec<&Step> { self.route.upcoming(self.progress.at.step, count.max(1), self.ticked()) }
    /// Steps done, and how long each took.
    pub fn behind(&self, count: usize) -> Vec<(&Step, Option<i64>)> { self.route.behind(self.progress.at.step, count.min(5)).iter().map(|s| (s, self.progress.at.state.step_took(s.index))).collect() }
    /// Recipes of the zone you're in, and the current step's own.
    pub fn crafts(&self) -> Vec<String> {
        let mut all = self.route.zone_crafts(self.progress.at.step);
        for c in self.current().iter().flat_map(|s| &s.crafts) { if !all.contains(c) { all.push(c.clone()) } }
        all
    }
    pub fn pill(&self) -> Option<Pill> {
        let s = &self.progress.at.state;
        self.game.act_of(&s.area_id)?;
        let level = s.level?;
        // Nothing to kill in town: against the next zone. Past the campaign the route doesn't know where you go.
        if !self.game.is_town(&s.area_id) { return Some(self.game.pill(level, s.area_level?, &s.area_id, false)) }
        if s.asleep { return None }
        let (id, area) = self.route.next_fight(self.progress.at.step, &self.game.data)?;
        Some(self.game.pill(level, area, id, true))
    }
    /// The icon shows in the campaign's zones and towns, while the route has steps left or you're in the Epilogue.
    pub fn shows(&self) -> bool {
        let s = &self.progress.at.state;
        let act = self.game.act_of(&s.area_id);
        !s.asleep && act.is_some() && (self.current().is_some() || act == Some(11))
    }
    pub fn badge(&self) -> Option<String> {
        let act = self.current().map(|s| s.act).or_else(|| self.game.act_of(&self.progress.at.state.area_id).filter(|a| *a == 11))?;
        Some(self.game.act_short(act))
    }
}
