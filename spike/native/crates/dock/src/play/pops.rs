//! A summary that a tool puts up over the middle of the game by itself, for a
//! few seconds: one at a time, the newest. It leaves the mouse to the game
//! until that rests on it, and stays as long as it does. After
//! session-story/MapToast.vue.
use super::{Core, Id, REST, Spot};

/// So long after the mouse left it.
const LEFT: f64 = 2_500.;
/// It came up under a mouse that was there already: the next click is meant for what is under it.
const UNDER: f64 = 400.;

/// What the tool has in it; the frame, its title and its close button are drawn for it.
pub struct Popped { pub title: String, /** Beside it, smaller. */ pub small: String, pub body: gpui::AnyElement }

pub(super) struct Pop {
    pub id: Id,
    /// Each comes anew.
    pub n: u64,
    since: f64,
    until: f64,
    /// The mouse was there first, and hasn't left yet.
    under: bool,
    /// The mouse is on it: when it takes that.
    rest: Option<f64>,
    held: bool,
    /// Clicks on it are ours.
    pub takes: bool,
}

impl Core {
    pub(super) fn put_pop(&mut self, id: Id, ms: f64) {
        let now = self.world.now;
        self.pops += 1;
        self.pop = Some(Pop { id, n: self.pops, since: now, until: now + ms, under: self.over.contains(&Spot::Pop), rest: None, held: false, takes: false });
    }
    pub(super) fn end_pop(&mut self, id: Id) { if self.pop.as_ref().is_some_and(|p| p.id == id) { self.shut_pop() } }
    pub fn shut_pop(&mut self) { self.pop = None; self.over.remove(&Spot::Pop); }
    /// What is up, unless a window covers everything.
    pub(super) fn popped(&self) -> Option<&Pop> { self.pop.as_ref().filter(|_| !self.blocked) }
    /// Whose it is.
    pub fn summary(&self) -> Option<Id> { self.popped().map(|p| p.id) }
    /// After the mouse came or went.
    pub(super) fn pop_mouse(&mut self) {
        let (on, now, active) = (self.over.contains(&Spot::Pop), self.world.now, self.active);
        let Some(p) = &mut self.pop else { return };
        if !on {
            if p.held { p.until = p.until.max(now + LEFT) }
            (p.under, p.held, p.rest, p.takes) = (false, false, None, false);
        } else if !p.held && !p.under {
            // With the overlay open the mouse is ours anyway, and moves only over what is there.
            if !active && now - p.since < UNDER { p.under = true; return }
            (p.held, p.rest) = (true, Some(now + REST));
        }
    }
    pub(super) fn pop_next(&self) -> Option<f64> { self.pop.as_ref().and_then(|p| if p.held { p.rest } else { Some(p.until) }) }
    pub(super) fn pop_tick(&mut self) {
        let now = self.world.now;
        let Some(p) = &mut self.pop else { return };
        if p.rest.is_some_and(|at| at <= now) { (p.rest, p.takes) = (None, true) }
        if !p.held && p.until <= now { self.shut_pop() }
    }
    /// A click on it: its tool hears "pop", and it goes.
    pub fn press_pop(&mut self) {
        let Some(id) = self.summary() else { return };
        self.shut_pop();
        self.act(id, "pop", "");
    }
}
