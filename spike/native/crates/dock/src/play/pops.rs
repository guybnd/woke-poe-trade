//! A summary that a tool puts up over the middle of the game by itself, for a
//! few seconds: one at a time, the newest. It leaves the mouse to the game
//! until that rests on it for a moment, and stays as long as it does. After
//! session-story/MapToast.vue. And the thin bars that stand there as long as
//! their tool says so.
use super::{Core, Id, Spot};

/// So long after the mouse left it.
const LEFT: f64 = 2_500.;
/// It came up under a mouse that was there already: the next click is meant for what is under it.
const UNDER: f64 = 400.;
/// Clicks are its own once the mouse was on it this long: short, or a quick click on it goes to the game.
const REST: f64 = 100.;
/// The same with the mouse there first: time enough to see it.
const SEEN: f64 = 800.;

/// What the tool has in it; the frame, its title and its close button are drawn for it.
pub struct Popped {
    pub title: String,
    /// Beside it, smaller.
    pub small: String,
    pub body: gpui::AnyElement,
    /// Where you dragged it: its top centre, as shares of the screen.
    pub at: Option<(f32, f32)>,
    /// As big as you made it.
    pub size: Option<PopSize>,
    /// The cog in its title: what the tool hears of a click on it, and its tooltip.
    pub cog: Option<(&'static str, &'static str)>,
}
/// `tall`: at least so high. None: as high as what is in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PopSize { pub wide: f32, pub tall: Option<f32> }
impl PopSize {
    pub fn new(wide: f32, tall: Option<f32>) -> PopSize { PopSize { wide: wide.clamp(340., 960.).round(), tall: tall.filter(|t| *t > 0.).map(|t| t.min(600.).round()) } }
}
/// `again`: when it says something else by itself.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bar { pub at: Option<(f32, f32)>, pub again: Option<f64> }

pub(super) struct Pop {
    pub id: Id,
    /// Each comes anew.
    pub n: u64,
    since: f64,
    until: f64,
    /// The mouse was there first, and hasn't left yet: it goes by itself all the same.
    under: bool,
    /// The mouse is on it: when it takes that.
    rest: Option<f64>,
    held: bool,
    /// Being dragged: it keeps the mouse, wherever that is for a moment.
    carried: bool,
    /// Clicks on it are ours.
    pub takes: bool,
}

impl Core {
    pub(super) fn put_pop(&mut self, id: Id, ms: f64) {
        let now = self.world.now;
        self.pops += 1;
        let under = self.over.contains(&Spot::Pop);
        self.pop = Some(Pop { id, n: self.pops, since: now, until: now + ms, under, rest: under.then_some(now + SEEN), held: false, carried: false, takes: false });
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
        let Some(p) = self.pop.as_mut().filter(|p| !p.carried) else { return };
        if !on {
            if p.held { p.until = p.until.max(now + LEFT) }
            (p.under, p.held, p.rest, p.takes) = (false, false, None, false);
        } else if !p.held && !p.under {
            // With the overlay open the mouse is ours anyway, and moves only over what is there.
            if !active && now - p.since < UNDER { (p.under, p.rest) = (true, Some(now + SEEN)); return }
            (p.held, p.rest) = (true, Some(now + REST));
        }
    }
    pub(super) fn pop_next(&self) -> Option<f64> { self.pop.as_ref().and_then(|p| {
        let ends = Some(p.until).filter(|t| t.is_finite() && !p.held && !p.carried);
        p.rest.into_iter().chain(ends).min_by(f64::total_cmp)
    }) }
    pub(super) fn pop_tick(&mut self) {
        let now = self.world.now;
        let Some(p) = &mut self.pop else { return };
        if p.rest.is_some_and(|at| at <= now) { (p.rest, p.takes) = (None, true) }
        if !p.held && !p.carried && p.until <= now { self.shut_pop() }
    }
    pub(super) fn carry_pop(&mut self, on: bool) {
        let Some(p) = &mut self.pop else { return };
        p.carried = on;
        // Whoever drags it has seen it: it stays as long as the mouse does.
        if on && std::mem::take(&mut p.under) { p.held = true }
        if !on { self.pop_mouse() }
    }
    /// Those up now.
    pub fn bars(&self) -> &[(Id, Bar)] { if self.blocked { &[] } else { &self.bars } }
}
