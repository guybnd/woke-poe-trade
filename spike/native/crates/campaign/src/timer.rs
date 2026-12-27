//! The run timer as you play: the log's lines in, one game's runs and the
//! timeline of the one going out.
use crate::guide::Stepped;
use crate::runs::{Habits, Row, RowState, Rules, Run, Store, headline};
use crate::timeline::{Note, Put, Timeline};
use woke_feature::Line;
use woke_feature::zone::Said;

pub struct Timer {
    pub rules: Rules,
    pub st: Store,
    pub by: Habits,
    /// For the timelines, in order; taken by whoever keeps the files.
    pub notes: Vec<Note>,
    /// The guide's steps, until the lines up to them are heard.
    steps: Vec<Stepped>,
    /// The log was read back: before that the run may still be the one from before the app closed.
    caught_up: bool,
}

impl Timer {
    pub fn new(rules: Rules, mut st: Store, by: Habits, now: i64) -> Timer {
        if st.last_log_at == 0 { st.last_log_at = now }
        Timer { rules, st, by, notes: vec![], steps: vec![], caught_up: false }
    }
    /// Timelines of runs removed before this start: their files go now.
    pub fn trash(&mut self) -> Vec<i64> {
        let st = &mut self.st;
        let kept = |id: i64| st.run.iter().chain(&st.history).any(|r| r.id == id);
        std::mem::take(&mut st.timeline_trash).into_iter().filter(|id| !kept(*id)).collect()
    }

    /// Lines of the log, in order. True when the runs changed.
    pub fn hear(&mut self, lines: &[Line]) -> bool {
        let mut changed = false;
        for l in lines {
            let before = std::mem::replace(&mut self.st.last_log_at, l.at);
            changed |= self.line(l, before);
        }
        changed
    }
    fn line(&mut self, l: &Line, before: i64) -> bool {
        let Timer { rules, st, by, notes, .. } = self;
        let at = l.at;
        let mut note = |run: &Run, put| notes.push(Note { run: run.id, put, ms: run.elapsed(at), at });
        if let (Some(Said::Opening), Some(run)) = (&l.said, &mut st.run) && run.game_restarted(Some(before)) {
            // The timeline's AFK ends with the game too.
            note(run, Put::Afk(false));
            return true
        }
        if let Some(Said::Afk(on)) = l.said {
            let Some(run) = st.run.as_mut().filter(|r| !r.finished) else { return false };
            let changed = run.afk(on, at);
            note(run, Put::Afk(on));
            return changed
        }
        let was = st.run.as_ref().map(|r| (r.id, r.level));
        let changed = rules.hear(st, by, &l.text, l.said.as_ref(), at);
        let Some(run) = st.run.as_ref().filter(|r| !r.finished) else { return changed };
        let level_was = was.filter(|w| w.0 == run.id).and_then(|w| w.1);
        let mine = |who: &str| !run.char_name.is_empty() && run.char_name == who;
        match &l.said {
            Some(Said::Area { id, .. }) => note(run, Put::Area(id.clone())),
            Some(Said::Zone(name)) => note(run, Put::Zone(name.clone())),
            // Its own character's, once a level.
            Some(Said::Level { who, level, .. }) if mine(who) && run.level == Some(i64::from(*level)) && level_was != run.level => note(run, Put::Level(i64::from(*level))),
            Some(Said::Death(who)) if mine(who) => note(run, Put::Death),
            _ => {}
        }
        changed
    }
    /// The log was read back, and what came meanwhile is heard.
    pub fn is_caught_up(&mut self) { self.caught_up = true; self.put_steps() }
    /// The guide moved. The run's own line may still be to come, so steps wait for `hear`.
    pub fn stepped(&mut self, steps: impl IntoIterator<Item = Stepped>) {
        self.steps.extend(steps);
        let over = self.steps.len().saturating_sub(2000);
        self.steps.drain(..over);
    }
    /// After the lines the guide moved for are heard here too.
    pub fn put_steps(&mut self) {
        let Some(run) = self.st.run.as_ref().filter(|_| self.caught_up) else { return };
        for e in self.steps.drain(..) {
            // The guide follows whoever levels; only this run's character counts.
            if run.finished || e.at < run.started_at - 1000 || (!run.char_name.is_empty() && !e.who.is_empty() && run.char_name != e.who) { continue }
            let mut note = |put| self.notes.push(Note { run: run.id, put, ms: run.elapsed(e.at), at: e.at });
            if e.step < e.prev { note(Put::Back(e.step)) }
            for (i, text) in e.done { note(Put::Step(i, text)) }
        }
    }

    // ---- by hand ----

    pub fn start(&mut self, now: i64) { self.rules.start(&mut self.st, now) }
    pub fn end(&mut self, now: i64) { self.rules.end(&mut self.st, now) }
    pub fn toggle_pause(&mut self, now: i64) {
        let Some(run) = &mut self.st.run else { return };
        run.paused_by_close = false;
        if run.running_since.is_some() { run.pause(now) } else { run.resume(now) }
    }
    /// Race this one. The best one is raced anyway.
    pub fn race(&mut self, id: i64, now: i64) {
        if !self.st.history.iter().any(|r| r.id == id && self.rules.complete(r)) { return }
        let best = self.rules.best(&self.st.shown(now).history).map(|r| r.id);
        self.st.compare_to = Some(id).filter(|_| best != Some(id));
    }
    /// Out of the past runs. What it gives back undoes it.
    pub fn remove(&mut self, id: i64) -> Option<Removed> {
        let at = self.st.history.iter().position(|r| r.id == id)?;
        let run = self.st.history.remove(at);
        self.st.timeline_trash.push(id);
        let raced = self.st.compare_to.take_if(|c| *c == id).is_some();
        Some(Removed { run, older: self.st.history[at..].iter().map(|r| r.id).collect(), raced })
    }
    /// Only this run goes back: another may have been saved since.
    pub fn undo(&mut self, r: Removed) {
        let st = &mut self.st;
        let id = r.run.id;
        if st.history.iter().any(|h| h.id == id) { return }
        let at = st.history.iter().position(|h| r.older.contains(&h.id)).unwrap_or(st.history.len());
        st.history.insert(at, r.run);
        if r.raced { st.compare_to.get_or_insert(id); }
        st.timeline_trash.retain(|t| *t != id);
    }
    /// Runs timed before town and AFK time were kept get them from their timelines.
    pub fn fill_away(&mut self, id: i64, tl: &Timeline) -> bool {
        let rules = self.rules;
        self.st.run.iter_mut().chain(&mut self.st.history).filter(|r| r.id == id).fold(false, |any, r| crate::timeline::fill_away(r, tl, rules) | any)
    }
}
#[derive(Clone)]
pub struct Removed { run: Run, older: Vec<i64>, raced: bool }
impl Removed { pub fn id(&self) -> i64 { self.run.id } }

/// Past runs: finished ones as they are, then those quit early, which fold away. With
/// none finished yet the quit ones are the whole list.
pub fn grouped(history: &[Run], rules: Rules) -> (Vec<&Run>, Vec<&Run>) {
    let (done, quit): (Vec<_>, Vec<_>) = history.iter().partition(|r| rules.complete(r));
    if done.is_empty() { (quit, done) } else { (done, quit) }
}

/// One game's runs as they show now: town and AFK time out when that was asked.
pub struct Look {
    pub shown: Store,
    /// The one raced.
    pub cmp: Option<Run>,
    pub rows: Vec<Row>,
    pub total: i64,
    /// In town so far.
    pub town: i64,
    pub delta: Option<i64>,
    /// In the act going.
    pub act: Option<i64>,
    pub best: Option<(i64, i64)>,
    pub sum_of_best: Option<i64>,
    /// The run, or the one raced, still has time in that was to be left out.
    pub run_rough: bool,
    pub cmp_rough: bool,
}
impl Look {
    pub fn of(st: &Store, rules: Rules, now: i64) -> Look {
        let shown = st.shown(now);
        let cmp = rules.racing(&shown).cloned();
        let rows = rules.rows(&shown, cmp.as_ref(), now);
        let leave = st.leave();
        Look {
            total: shown.run.as_ref().map_or(0, |r| r.elapsed(now)),
            town: st.run.as_ref().and_then(|r| r.away_now(now).town_ms).unwrap_or(0),
            delta: headline(&rows),
            act: rows.iter().find(|r| r.state == RowState::Current).and_then(|r| r.segment),
            best: rules.best(&shown.history).and_then(|r| Some((r.id, rules.total(r)?))),
            sum_of_best: rules.sum_of_best(&shown),
            run_rough: st.run.as_ref().is_some_and(|r| r.is_rough(leave)),
            cmp_rough: cmp.as_ref().is_some_and(|r| r.is_rough(leave)),
            shown, cmp, rows,
        }
    }
    pub fn rough(&self) -> bool { self.run_rough || self.cmp_rough }
}
