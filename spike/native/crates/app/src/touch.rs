//! Places of ours that answer the mouse while the player has the keyboard in
//! the game: the dock's icons and cards. Everywhere else, and whenever nothing
//! here says otherwise, clicks go through our window to the game.
//!
//! When the mouse is taken and given back is decided by today's rules
//! (`woke_pages::hover`, ported from hover.ts). Two things differ, as the dock
//! asks: a click never gives our window the keyboard, and after the rescue key
//! an area under the mouse stays the game's until the mouse has left it.
//!
//! A box you type in on such an area gets the keyboard by asking ([`Touch::ask`]),
//! only after a click on that area. It goes back when the box says so, or by
//! itself: the mouse leaves the area, the area goes, the window hides, or the
//! game or another program comes to the front. No key that is down crosses over,
//! in either direction: half a press would stay stuck in the game, and an Enter
//! still down would open its chat.
//! No Windows in here, and no clock: `platform.rs` brings both.
use woke_pages::hover::{Button, Do, Hover};

/// `x`, `y` from the overlay window's top left, in real pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitArea {
    pub id: u32,
    pub rect: Rect,
    /// Clicks land on our window here. Else they're the game's, and only told of.
    pub takes: bool,
}
impl HitArea {
    fn has(&self, (x, y): (i32, i32)) -> bool { let r = self.rect; r.w > 0 && r.h > 0 && x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h }
    fn zone(&self) -> serde_json::Value {
        let r = self.rect;
        // Today's zones hold their far edge too; ours end a pixel before it, as they're drawn.
        serde_json::json!({ "id": self.id.to_string(), "px": [r.x, r.y, r.w - 1, r.h - 1], "activate": self.takes })
    }
}

/// Tooltips left over the game have ids from here, the dock's icons lower ones.
pub const KEPT: u32 = 0x7000_0000;

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    /// Clicks land on our window from now on.
    Take,
    /// Clicks are the game's again.
    Give,
    /// All the areas under the mouse now.
    Over(Vec<u32>),
    /// The game got this press.
    Pressed { id: u32, right: bool },
    /// Our window comes to the front now, for a box on an area.
    TakeKeys,
    /// The game comes to the front, if our window still is there.
    GiveKeys,
    /// The box has the keyboard no longer, or didn't get it.
    KeysLost,
    /// Alt went down or up in the game.
    Alt(bool),
}

/// A box asked for the keyboard this long after the click at most.
const CLICK_MS: f64 = 1500.;
/// Keys held in the game get this long to come up before a box has the keyboard.
const HELD_MS: f64 = 1500.;
/// Windows gets this long to bring a window to the front.
const FRONT_MS: f64 = 600.;
/// Then the game gets the keyboard back, keys held or not.
const LEAVE_MS: f64 = 2000.;

/// The keyboard, asked for by a box on the area `id`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Claim { id: u32, step: Step, since: f64 }
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step { /** Until the held keys are up. */ Waiting, /** Windows was asked. */ Coming, Has, /** Until the held keys are up. */ Leaving, /** The game was asked to the front. */ Gone }

/// Who has the keyboard; no areas count while nobody of ours or the game does.
/// `Typing`: our window, only for a box on an area.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front { Game, Typing, Open, Away }

pub struct Touch {
    areas: Vec<HitArea>,
    front: Front,
    /// Our window is on screen.
    shown: bool,
    hover: Hover,
    live: bool,
    /// The overlay is open, as `hover` was last told: again would make it forget a click of ours.
    told: Option<bool>,
    mouse: Option<(i32, i32)>,
    over: Vec<u32>,
    held: Vec<Button>,
    ours: bool,
    /// A press held too long, or whose end went unseen, no longer counts as one.
    given_up: bool,
    /// The rescue key was pressed, and the mouse hasn't left the areas since.
    rescued: bool,
    /// The areas under the last left click our window got, and when.
    clicked: (Vec<u32>, f64),
    claim: Option<Claim>,
    alt: bool,
    /// Alt held to see the game: all of ours is away but the tooltips left over it, which Alt is for.
    peek: bool,
}
impl Default for Touch {
    fn default() -> Touch { Touch { areas: vec![], front: Front::Away, shown: false, hover: Hover::default(), live: false, told: None, mouse: None, over: vec![], held: vec![], ours: false, given_up: false, rescued: false, clicked: (vec![], 0.), claim: None, alt: false, peek: false } }
}

impl Touch {
    /// The mouse has to be watched. False: nothing in here needs to run.
    pub fn live(&self) -> bool { self.live }
    /// Clicks land on our window because of an area.
    #[cfg(test)]
    pub fn taken(&self) -> bool { self.ours }
    /// Where the small window that catches the clicks lies. `was`: where it lies
    /// now. `pressed`: a press on it is still down. It stays put for that, so the
    /// end of a drag doesn't land in the game, unless our window has no say any more.
    pub fn catch(&self, was: Option<Rect>, pressed: bool) -> Option<Rect> {
        if pressed && self.live && !self.given_up && self.front != Front::Open { return was }
        if !self.ours { return None }
        // The last one lies on top.
        self.areas.iter().rev().find(|a| a.takes && self.counts(a) && self.mouse.is_some_and(|m| a.has(m))).map(|a| a.rect).or(was)
    }
    /// A look at the game leaves something of ours on screen.
    pub fn stays(&self) -> bool { self.areas.iter().any(|a| a.id >= KEPT) }
    fn counts(&self, a: &HitArea) -> bool { !self.peek || a.id >= KEPT }
    /// A look at the game began or ended.
    pub fn peek(&mut self, on: bool, mouse: (i32, i32), down: &[Button], now: f64) -> Vec<Act> {
        if std::mem::replace(&mut self.peek, on) == on { return vec![] }
        let mut out = self.settle(mouse, down, now, true);
        self.hold(now, &mut out);
        out
    }
    /// The areas under the last left click that was ours.
    pub fn clicked(&self) -> &[u32] { &self.clicked.0 }
    /// Our window may be in front for a box, not as the open overlay.
    pub fn typing(&self) -> bool { self.claim.is_some() }
    /// Windows was asked to bring it there, and hasn't yet.
    pub fn coming(&self) -> bool { self.claim.is_some_and(|c| c.step == Step::Coming) }
    /// How often [`Touch::check`] and [`Touch::keys`] are to be called, in ms. None: not at all.
    pub fn watch(&self) -> Option<u32> {
        match self.claim { Some(Claim { step: Step::Has, .. }) => Some(250), Some(_) => Some(30), None => (self.ours || self.alt).then_some(250) }
    }

    /// `mouse` and `down`: where the mouse is and which buttons are held, right now.
    pub fn areas(&mut self, areas: &[HitArea], mouse: (i32, i32), down: &[Button], now: f64) -> Vec<Act> {
        if self.areas == areas { return vec![] }
        self.areas = areas.to_vec();
        let mut out = self.settle(mouse, down, now, true);
        self.hold(now, &mut out);
        out
    }
    pub fn state(&mut self, front: Front, shown: bool, mouse: (i32, i32), down: &[Button], now: f64) -> Vec<Act> {
        if (self.front, self.shown) == (front, shown) { return vec![] }
        (self.front, self.shown) = (front, shown);
        let mut out = self.settle(mouse, down, now, false);
        if self.front != Front::Game && std::mem::take(&mut self.alt) { out.push(Act::Alt(false)) }
        self.fronted(now, &mut out);
        self.hold(now, &mut out);
        out
    }
    fn settle(&mut self, mouse: (i32, i32), down: &[Button], now: f64, changed: bool) -> Vec<Act> {
        let live = !self.areas.is_empty() && self.shown && self.front != Front::Away;
        let mut out = vec![];
        if !live {
            if std::mem::take(&mut self.live) { self.stop(&mut out) }
            return out
        }
        self.mouse = Some(mouse);
        // It may have left them while nobody watched: the overlay hung, or was away.
        let left = self.leaves(mouse);
        if !std::mem::replace(&mut self.live, true) {
            // A button held since before anyone watched counts as held: it's a skill, or a walk.
            (self.hover, self.told) = (Hover::default(), None);
            self.held = down.to_vec();
            self.fill(now);
            for b in down { self.hover.pressed(*b, mouse.0 as f64, mouse.1 as f64, now); }
        } else if changed || left {
            let done = self.fill(now);
            self.act(done, &mut out);
            if left { self.hold_again(mouse, now) }
        }
        let open = self.front == Front::Open;
        if self.told.replace(open) != Some(open) {
            // An opened overlay has the mouse everywhere: that's the window's own affair.
            if open { self.ours = false }
            let done = self.hover.focus(open, !open, now);
            self.act(done, &mut out);
        }
        let done = self.hover.moved(mouse.0 as f64, mouse.1 as f64, now);
        self.act(done, &mut out);
        self.look(&mut out);
        out
    }
    /// True, once: the rescue key's areas are the mouse's again, as it is on none.
    fn leaves(&mut self, at: (i32, i32)) -> bool { !self.areas.iter().any(|a| a.has(at)) && std::mem::take(&mut self.rescued) }
    /// A button pressed while no area counted is the game's still, wherever it's dragged.
    fn hold_again(&mut self, at: (i32, i32), now: f64) { for b in self.held.clone() { self.hover.pressed(b, at.0 as f64, at.1 as f64, now); } }
    fn fill(&mut self, now: f64) -> Vec<Do> {
        let zones: Vec<_> = if self.rescued { vec![] } else { self.areas.iter().filter(|a| self.counts(a) && a.rect.w > 0 && a.rect.h > 0).map(HitArea::zone).collect() };
        self.hover.zones(&serde_json::json!({ "owner": "dock", "zones": zones }), now)
    }
    fn stop(&mut self, out: &mut Vec<Act>) {
        self.hover = Hover::default();
        self.told = None;
        self.held.clear();
        self.mouse = None;
        if std::mem::take(&mut self.ours) { out.push(Act::Give) }
        if std::mem::take(&mut self.alt) { out.push(Act::Alt(false)) }
        self.look(out);
    }
    fn act(&mut self, done: Vec<Do>, out: &mut Vec<Act>) {
        for d in done {
            match d {
                Do::TakeMouse => if !std::mem::replace(&mut self.ours, true) { out.push(Act::Take) },
                Do::GiveMouse | Do::Release => if std::mem::take(&mut self.ours) { out.push(Act::Give) },
                // Today's app gives the window the keyboard here. The game keeps it.
                Do::Focus | Do::Say(_) | Do::Watch { .. } => {}
            }
        }
    }
    fn look(&mut self, out: &mut Vec<Act>) {
        let is_over = |a: &HitArea| self.counts(a) && self.mouse.is_some_and(|m| a.has(m));
        // Hundreds of times a second: nothing is made unless it changed.
        if self.areas.iter().filter(|a| is_over(a)).map(|a| a.id).eq(self.over.iter().copied()) { return }
        self.over = self.areas.iter().filter(|a| is_over(a)).map(|a| a.id).collect();
        out.push(Act::Over(self.over.clone()));
    }

    /// A button is thought to be held.
    pub fn holds(&self) -> bool { !self.held.is_empty() }
    /// `any_down`: asked only if a button is thought to be held; a release can go unseen.
    pub fn moved(&mut self, at: (i32, i32), any_down: impl FnOnce() -> bool, now: f64) -> Vec<Act> {
        let mut out = vec![];
        if !self.live { return out }
        self.mouse = Some(at);
        if !self.held.is_empty() && !any_down() { self.held.clear(); self.hover.woke_up(); }
        if self.leaves(at) { self.fill(now); self.hold_again(at, now) }
        let done = self.hover.moved(at.0 as f64, at.1 as f64, now);
        self.act(done, &mut out);
        self.look(&mut out);
        self.hold(now, &mut out);
        out
    }
    pub fn pressed(&mut self, button: Button, at: (i32, i32), now: f64) -> Vec<Act> {
        let mut out = vec![];
        if !self.live { return out }
        // Told before anything changes: this press went to whoever had the mouse until now.
        let to_game = !self.ours && self.front != Front::Open;
        self.mouse = Some(at);
        self.look(&mut out);
        self.given_up = false;
        if !self.held.contains(&button) { self.held.push(button) }
        let done = self.hover.pressed(button, at.0 as f64, at.1 as f64, now);
        self.act(done, &mut out);
        if button == Button::Left { self.clicked = if self.ours && !to_game { (self.over.clone(), now) } else { (vec![], 0.) } }
        if to_game && matches!(button, Button::Left | Button::Right) {
            out.extend(self.over.iter().map(|id| Act::Pressed { id: *id, right: button == Button::Right }));
        }
        out
    }
    pub fn released(&mut self, button: Button, at: (i32, i32), now: f64) -> Vec<Act> {
        let mut out = vec![];
        if !self.live { return out }
        self.mouse = Some(at);
        self.held.retain(|b| *b != button);
        let done = self.hover.released(button, at.0 as f64, at.1 as f64, now);
        self.act(done, &mut out);
        self.look(&mut out);
        self.hold(now, &mut out);
        out
    }
    /// A few times a second while [`Touch::taken`], with the mouse's real place:
    /// Windows drops a slow hook without a word, and then nothing says the mouse left.
    pub fn check(&mut self, at: (i32, i32), now: f64) -> Vec<Act> {
        let mut out = vec![];
        if !self.live { return out }
        let done = self.hover.check(at.0 as f64, at.1 as f64, now);
        self.act(done, &mut out);
        if !out.is_empty() { self.given_up = true; self.mouse = Some(at); self.held.clear(); self.hover.woke_up(); self.look(&mut out); self.hold(now, &mut out) }
        out
    }
    /// The rescue key: every click is the game's, now.
    pub fn rescue(&mut self, now: f64) -> Vec<Act> {
        let mut out = vec![];
        if !self.live { return out }
        self.rescued = true;
        let done = self.fill(now);
        self.act(done, &mut out);
        if std::mem::take(&mut self.ours) { out.push(Act::Give) }
        if self.claim.is_some_and(|c| !matches!(c.step, Step::Leaving | Step::Gone)) { out.push(Act::KeysLost) }
        // A stuck player's key: it doesn't wait for anything.
        if let Some(c) = self.claim.take() && c.step != Step::Waiting { out.push(Act::GiveKeys) }
        out
    }

    // ---- The keyboard ----

    fn step(&mut self, step: Step, now: f64) { if let Some(c) = &mut self.claim { (c.step, c.since) = (step, now) } }
    /// A box opened on this area after a click on it.
    pub fn ask(&mut self, id: u32, now: f64) -> Vec<Act> {
        // The open overlay has the keyboard anyway.
        if self.front == Front::Open { return vec![] }
        let clicked = self.clicked.0.contains(&id) && now - self.clicked.1 < CLICK_MS;
        let there = self.live && self.over.contains(&id) && self.areas.iter().any(|a| a.id == id && a.takes);
        let mut out = vec![];
        if !clicked || !there { self.lose(now, &mut out); if out.is_empty() { out.push(Act::KeysLost) } return out }
        match &mut self.claim {
            // From one box to the next.
            Some(c) => { c.id = id; if c.step == Step::Leaving { c.step = Step::Has } else if c.step == Step::Gone { (c.step, c.since) = (Step::Waiting, now) } }
            None => self.claim = Some(Claim { id, step: Step::Waiting, since: now }),
        }
        out
    }
    /// The box closed: the game gets the keyboard back.
    pub fn done(&mut self, now: f64) { self.leave(now) }
    fn leave(&mut self, now: f64) {
        match self.claim.map(|c| c.step) {
            Some(Step::Waiting) => self.claim = None,
            Some(Step::Coming | Step::Has) => self.step(Step::Leaving, now),
            _ => {}
        }
    }
    fn lose(&mut self, now: f64, out: &mut Vec<Act>) {
        if self.claim.is_none_or(|c| matches!(c.step, Step::Leaving | Step::Gone)) { return }
        out.push(Act::KeysLost);
        self.leave(now);
    }
    /// Who came to the front.
    fn fronted(&mut self, now: f64, out: &mut Vec<Act>) {
        let Some(c) = self.claim else { return };
        match (self.front, c.step) {
            (Front::Typing, Step::Coming) => self.step(Step::Has, now),
            (Front::Typing, _) | (Front::Game, Step::Waiting | Step::Coming) => {}
            // The overlay opened around the box: the box stays, as any in it.
            (Front::Open, _) => self.claim = None,
            // Not ours to give back: the player went there.
            (Front::Game | Front::Away, step) => {
                self.claim = None;
                if !matches!(step, Step::Leaving | Step::Gone) { out.push(Act::KeysLost) }
            }
        }
    }
    /// The area with the box still has the mouse. A drag that began in it may leave it.
    fn hold(&mut self, now: f64, out: &mut Vec<Act>) {
        let Some(c) = self.claim else { return };
        let there = self.live && self.areas.iter().any(|a| a.id == c.id && a.takes) && (self.over.contains(&c.id) || self.ours && !self.held.is_empty());
        if !there { self.lose(now, out) }
    }
    /// Some keys are down (any but the mouse's), and Alt is.
    pub fn keys(&mut self, down: bool, alt: bool, now: f64) -> Vec<Act> {
        let mut out = vec![];
        if !alt && std::mem::take(&mut self.alt) { out.push(Act::Alt(false)) }
        let Some(c) = self.claim else { return out };
        let past = now - c.since;
        match c.step {
            Step::Waiting if !down => { self.step(Step::Coming, now); out.push(Act::TakeKeys) }
            Step::Waiting if past > HELD_MS => self.lose(now, &mut out),
            // Windows didn't bring it to the front.
            Step::Coming if past > FRONT_MS => { self.claim = None; out.push(Act::KeysLost) }
            // A button still down belongs to a click in our window.
            Step::Leaving if !down && !self.held.contains(&Button::Left) || past > LEAVE_MS => { self.step(Step::Gone, now); out.push(Act::GiveKeys) }
            Step::Gone if past > FRONT_MS => { self.step(Step::Gone, now); out.push(Act::GiveKeys) }
            _ => {}
        }
        out
    }
    /// The game's own Alt, repeats too.
    pub fn alt(&mut self, down: bool) -> Vec<Act> {
        if self.alt == down || down && !(self.live && self.front == Front::Game) { return vec![] }
        self.alt = down;
        vec![Act::Alt(down)]
    }
}

#[cfg(test)]
mod tests;
