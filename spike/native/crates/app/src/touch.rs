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
mod tests {
    use super::*;
    const ICON: HitArea = HitArea { id: 7, rect: Rect { x: 100, y: 0, w: 40, h: 40 }, takes: true };
    const NOTE: HitArea = HitArea { id: 8, rect: Rect { x: 120, y: 20, w: 200, h: 40 }, takes: false };
    const ON: (i32, i32) = (110, 10);
    const OFF: (i32, i32) = (900, 700);
    fn rig() -> Touch {
        let mut t = Touch::default();
        assert_eq!(t.areas(&[ICON, NOTE], OFF, &[], 0.), []);
        assert!(!t.live());
        assert_eq!(t.state(Front::Game, true, OFF, &[], 0.), []);
        assert!(t.live());
        t
    }
    fn to(t: &mut Touch, at: (i32, i32), now: f64) -> Vec<Act> { t.moved(at, || true, now) }

    #[test]
    fn over_an_icon_the_mouse_is_ours_and_off_it_the_games() {
        let mut t = rig();
        assert_eq!(to(&mut t, ON, 1.), [Act::Take, Act::Over(vec![7])]);
        assert_eq!(to(&mut t, (139, 39), 2.), [Act::Over(vec![7, 8])]);
        assert_eq!(to(&mut t, (140, 39), 3.), [Act::Give, Act::Over(vec![8])], "the far edge isn't in it");
        assert_eq!(to(&mut t, OFF, 4.), [Act::Over(vec![])]);
        assert!(!t.taken());
    }
    #[test]
    fn clicks_are_caught_on_the_place_under_the_mouse_and_nowhere_else() {
        const NEXT: HitArea = HitArea { id: 9, rect: Rect { x: 140, y: 0, w: 40, h: 40 }, takes: true };
        let mut t = rig();
        assert_eq!(t.catch(None, false), None);
        t.areas(&[NOTE, ICON, NEXT], OFF, &[], 1.);
        to(&mut t, (130, 30), 2.);
        assert_eq!(t.catch(None, false), Some(ICON.rect), "not the note's, which is only told of");
        to(&mut t, (150, 30), 3.);
        assert_eq!(t.catch(Some(ICON.rect), false), Some(NEXT.rect), "it goes along");
        let mut t = typing();
        assert_eq!(t.catch(None, false), Some(ICON.rect), "a box's own clicks come the same way");
        t.rescue(20.);
        assert_eq!(t.catch(Some(ICON.rect), false), None);
        // Held since the game had the mouse: the game's.
        let mut t = rig();
        t.pressed(Button::Right, OFF, 1.);
        to(&mut t, ON, 2.);
        assert_eq!(t.catch(None, false), None);
    }
    #[test]
    fn the_end_of_a_drag_is_caught_before_the_mouse_is_the_games() {
        let mut t = rig();
        to(&mut t, ON, 1.);
        t.pressed(Button::Left, ON, 2.);
        to(&mut t, OFF, 3.);
        assert_eq!(t.catch(Some(ICON.rect), true), Some(ICON.rect));
        // The hook hears of it first, and only then does Windows hand it out.
        t.released(Button::Left, OFF, 4.);
        assert_eq!(t.catch(Some(ICON.rect), true), Some(ICON.rect));
        assert_eq!(t.catch(Some(ICON.rect), false), None);
    }
    #[test]
    fn a_place_dragged_along_is_caught_where_it_was_until_let_go() {
        let at = |x, y| HitArea { rect: Rect { x, y, ..ICON.rect }, ..ICON };
        let mut t = rig();
        to(&mut t, ON, 1.);
        t.pressed(Button::Left, ON, 2.);
        // The mouse is ahead of it each time.
        for (n, x) in [300, 600, 890].into_iter().enumerate() {
            let now = 10. * n as f64;
            to(&mut t, (x + 200, 700), 10. + now);
            t.areas(&[at(x, 690)], (x + 200, 700), &[Button::Left], 12. + now);
            assert_eq!(t.catch(Some(ICON.rect), true), Some(ICON.rect));
        }
        t.areas(&[at(890, 690)], OFF, &[Button::Left], 50.);
        t.released(Button::Left, OFF, 60.);
        assert_eq!(t.catch(Some(ICON.rect), false), Some(at(890, 690).rect), "let go on it: it's caught there now");
        // Held still for longer than anyone drags.
        let mut t = rig();
        to(&mut t, ON, 1.);
        t.pressed(Button::Left, ON, 2.);
        to(&mut t, OFF, 3.);
        assert_eq!(t.check(OFF, 29_000.), []);
        assert_eq!(t.catch(Some(ICON.rect), true), Some(ICON.rect));
        t.check(OFF, 30_100.);
        t.check(OFF, 31_700.);
        assert_eq!(t.catch(Some(ICON.rect), true), None);
        t.released(Button::Left, OFF, 32_000.);
        to(&mut t, ON, 32_001.);
        t.pressed(Button::Left, ON, 32_002.);
        assert_eq!(t.catch(Some(ICON.rect), true), Some(ICON.rect), "the next one counts again");
    }
    #[test]
    fn a_place_that_starts_taking_clicks_under_a_still_mouse_is_caught_and_the_top_one_wins() {
        let on = (200, 30);
        let mut t = rig();
        to(&mut t, on, 1.);
        assert_eq!(t.catch(None, false), None);
        assert_eq!(t.areas(&[ICON, HitArea { takes: true, ..NOTE }], on, &[], 250.), [Act::Take]);
        assert_eq!(t.catch(None, false), Some(NOTE.rect));
        to(&mut t, (130, 30), 251.);
        assert_eq!(t.catch(Some(NOTE.rect), false), Some(NOTE.rect), "over the icon as well: the note is later in the list");
        t.areas(&[HitArea { takes: true, ..NOTE }, ICON], (130, 30), &[], 252.);
        assert_eq!(t.catch(Some(NOTE.rect), false), Some(ICON.rect));
    }
    #[test]
    fn nothing_is_caught_once_the_overlay_opens_hides_or_the_game_is_left() {
        for pressed in [false, true] {
            for (front, shown) in [(Front::Open, true), (Front::Away, true), (Front::Game, false)] {
                let mut t = rig();
                to(&mut t, ON, 1.);
                if pressed { t.pressed(Button::Left, ON, 2.); }
                t.state(front, shown, ON, &[], 3.);
                assert_eq!(t.catch(Some(ICON.rect), pressed), None, "{front:?} {shown} {pressed}");
            }
            let mut t = rig();
            to(&mut t, ON, 1.);
            if pressed { t.pressed(Button::Left, ON, 2.); }
            t.areas(&[], ON, &[], 3.);
            assert_eq!(t.catch(Some(ICON.rect), pressed), None);
        }
    }
    #[test]
    fn a_press_the_game_got_is_told_and_one_of_ours_is_not() {
        let mut t = rig();
        to(&mut t, (200, 30), 1.);
        assert_eq!(t.pressed(Button::Right, (200, 30), 2.), [Act::Pressed { id: 8, right: true }]);
        assert_eq!(t.released(Button::Right, (200, 30), 3.), []);
        to(&mut t, ON, 4.);
        assert_eq!(t.pressed(Button::Left, ON, 5.), []);
        assert_eq!(t.released(Button::Left, ON, 6.), []);
        assert!(t.taken(), "still ours after a click: the next one is too");
        assert_eq!(to(&mut t, OFF, 7.), [Act::Give, Act::Over(vec![])]);
    }
    #[test]
    fn a_held_button_never_loses_the_game_its_mouse() {
        let mut t = rig();
        t.pressed(Button::Right, OFF, 1.);
        assert_eq!(to(&mut t, ON, 2.), [Act::Over(vec![7])]);
        assert_eq!(t.pressed(Button::Left, ON, 3.), [Act::Pressed { id: 7, right: false }]);
        t.released(Button::Left, ON, 4.);
        assert_eq!(t.released(Button::Right, ON, 5.), [Act::Take]);
        // Held since before anyone watched.
        let mut t = Touch::default();
        t.areas(&[ICON], ON, &[], 0.);
        assert_eq!(t.state(Front::Game, true, ON, &[Button::Left], 0.), [Act::Over(vec![7])]);
        assert_eq!(to(&mut t, (111, 10), 1.), []);
        // Its release went unseen.
        assert_eq!(t.moved((112, 10), || false, 2.), [Act::Take]);
    }
    #[test]
    fn a_drag_keeps_the_mouse_until_let_go_also_when_its_area_goes() {
        let mut t = rig();
        to(&mut t, ON, 1.);
        t.pressed(Button::Left, ON, 2.);
        assert_eq!(to(&mut t, OFF, 3.), [Act::Over(vec![])]);
        assert_eq!(t.areas(&[NOTE], OFF, &[Button::Left], 4.), []);
        assert_eq!(t.check(OFF, 20_000.), []);
        assert!(t.taken());
        assert_eq!(t.released(Button::Left, OFF, 20_001.), [Act::Give]);
        // The release never comes: 30 s, and then the off-area wait.
        to(&mut t, OFF, 21_000.);
        t.areas(&[ICON], OFF, &[], 21_001.);
        to(&mut t, ON, 21_002.);
        t.pressed(Button::Left, ON, 21_003.);
        assert_eq!(t.check(OFF, 51_000.), []);
        assert_eq!(t.check(OFF, 51_100.), []);
        assert_eq!(t.check(OFF, 52_700.), [Act::Give, Act::Over(vec![])]);
    }
    #[test]
    fn no_areas_means_nothing_runs() {
        let mut t = rig();
        to(&mut t, ON, 1.);
        t.pressed(Button::Left, ON, 2.);
        assert_eq!(t.areas(&[], ON, &[Button::Left], 3.), [Act::Give, Act::Over(vec![])], "at once, button held or not");
        assert!(!t.live() && !t.taken());
        assert_eq!(to(&mut t, ON, 4.), []);
        assert_eq!(t.pressed(Button::Left, ON, 5.), []);
        assert_eq!(t.state(Front::Open, true, ON, &[], 6.), []);
        assert!(!t.live());
    }
    #[test]
    fn the_same_list_again_does_nothing() {
        let mut t = rig();
        to(&mut t, ON, 1.);
        assert_eq!(t.areas(&[ICON, NOTE], ON, &[], 2.), []);
        assert!(t.taken());
    }
    #[test]
    fn an_area_that_comes_or_goes_under_a_still_mouse() {
        let mut t = rig();
        to(&mut t, ON, 1.);
        assert_eq!(t.areas(&[NOTE], ON, &[], 2.), [Act::Give, Act::Over(vec![])]);
        assert_eq!(t.areas(&[ICON], ON, &[], 3.), [Act::Take, Act::Over(vec![7])]);
        // The same place, only told of from now on.
        assert_eq!(t.areas(&[HitArea { takes: false, ..ICON }], ON, &[], 4.), [Act::Give]);
    }
    #[test]
    fn another_program_in_front_or_a_hidden_window_gives_it_back() {
        for (front, shown) in [(Front::Away, true), (Front::Game, false)] {
            for click in [false, true] {
                let mut t = rig();
                to(&mut t, ON, 1.);
                if click { t.pressed(Button::Left, ON, 2.); t.released(Button::Left, ON, 3.); }
                assert_eq!(t.state(front, shown, ON, &[], 4.), [Act::Give, Act::Over(vec![])]);
                assert!(!t.live());
                assert_eq!(t.state(Front::Game, true, ON, &[], 5.), [Act::Take, Act::Over(vec![7])], "and back");
            }
        }
    }
    #[test]
    fn the_open_overlay_has_the_mouse_by_itself_and_still_hears_where_it_is() {
        let mut t = rig();
        to(&mut t, ON, 1.);
        assert_eq!(t.state(Front::Open, true, ON, &[], 2.), []);
        assert!(!t.taken());
        assert_eq!(to(&mut t, OFF, 3.), [Act::Over(vec![])]);
        assert_eq!(to(&mut t, ON, 4.), [Act::Over(vec![7])]);
        assert_eq!(t.pressed(Button::Left, ON, 5.), [], "a click in the window");
        t.released(Button::Left, ON, 6.);
        assert_eq!(t.state(Front::Game, true, ON, &[], 7.), [Act::Take]);
    }
    #[test]
    fn a_hook_windows_dropped_does_not_keep_the_mouse() {
        let mut t = rig();
        to(&mut t, ON, 1.);
        assert_eq!(t.check(ON, 500.), []);
        assert_eq!(t.check(OFF, 1000.), []);
        assert_eq!(t.check(OFF, 2000.), []);
        assert_eq!(t.check(OFF, 2500.), [Act::Give, Act::Over(vec![])]);
        assert_eq!(to(&mut t, ON, 3000.), [Act::Take, Act::Over(vec![7])]);
    }
    #[test]
    fn after_the_rescue_key_the_area_under_the_mouse_waits_for_it_to_leave() {
        let mut t = rig();
        to(&mut t, ON, 1.);
        assert_eq!(t.rescue(2.), [Act::Give]);
        assert_eq!(to(&mut t, (111, 10), 3.), []);
        assert!(!t.taken());
        to(&mut t, OFF, 4.);
        assert_eq!(to(&mut t, ON, 5.), [Act::Take, Act::Over(vec![7])]);
    }

    /// A rig with a box open on the icon after a click there, and the keyboard with it.
    fn typing() -> Touch {
        let mut t = rig();
        to(&mut t, ON, 1.);
        t.pressed(Button::Left, ON, 2.);
        t.released(Button::Left, ON, 3.);
        assert_eq!(t.ask(7, 10.), []);
        assert_eq!(t.keys(false, false, 11.), [Act::TakeKeys]);
        assert_eq!(t.state(Front::Typing, true, ON, &[], 12.), []);
        assert!(t.typing() && t.taken());
        t
    }
    #[test]
    fn a_box_gets_the_keyboard_and_gives_it_back() {
        let mut t = typing();
        assert_eq!(to(&mut t, (111, 11), 5000.), [], "it keeps it while the mouse is there");
        t.done(6000.);
        assert_eq!(t.keys(true, false, 6001.), [], "Enter is still down");
        assert_eq!(t.keys(false, false, 6100.), [Act::GiveKeys]);
        assert!(t.typing(), "until the game is in front, our window isn't the open overlay");
        assert_eq!(t.state(Front::Game, true, ON, &[], 6110.), []);
        assert!(!t.typing() && t.taken(), "the mouse is still on the icon");
    }
    #[test]
    fn only_a_click_there_a_moment_ago_opens_one() {
        let mut t = rig();
        assert_eq!(t.ask(7, 1.), [Act::KeysLost], "never clicked");
        to(&mut t, ON, 2.);
        assert_eq!(t.ask(7, 3.), [Act::KeysLost], "only hovered");
        t.pressed(Button::Left, ON, 4.);
        t.released(Button::Left, ON, 5.);
        assert_eq!(t.ask(8, 6.), [Act::KeysLost], "another one");
        assert_eq!(t.ask(99, 6.), [Act::KeysLost], "not in the list");
        assert_eq!(t.ask(7, 2000.), [Act::KeysLost], "too long ago");
        t.pressed(Button::Left, ON, 2100.);
        t.released(Button::Left, ON, 2101.);
        to(&mut t, OFF, 2102.);
        assert_eq!(t.ask(7, 2103.), [Act::KeysLost], "the mouse went on");
        assert!(!t.typing());
        // A click the game got isn't one of ours.
        let mut t = rig();
        t.areas(&[NOTE], (200, 30), &[], 1.);
        t.pressed(Button::Left, (200, 30), 2.);
        assert_eq!(t.ask(8, 3.), [Act::KeysLost]);
        assert!(!t.typing());
    }
    #[test]
    fn a_key_held_in_the_game_does_not_come_along() {
        let mut t = rig();
        to(&mut t, ON, 1.);
        t.pressed(Button::Left, ON, 2.);
        t.released(Button::Left, ON, 3.);
        t.ask(7, 10.);
        assert_eq!(t.keys(true, false, 500.), []);
        assert_eq!(t.keys(false, false, 530.), [Act::TakeKeys]);
        let mut t = rig();
        to(&mut t, ON, 1.);
        t.pressed(Button::Left, ON, 2.);
        t.released(Button::Left, ON, 3.);
        t.ask(7, 10.);
        assert_eq!(t.keys(true, false, 1600.), [Act::KeysLost], "still walking");
        assert!(!t.typing());
        assert_eq!(t.keys(false, false, 1700.), []);
    }
    #[test]
    fn the_mouse_leaving_or_the_area_going_ends_it() {
        let mut t = typing();
        assert_eq!(to(&mut t, OFF, 100.), [Act::Give, Act::Over(vec![]), Act::KeysLost]);
        assert_eq!(t.keys(false, false, 130.), [Act::GiveKeys]);
        t.done(131.);
        assert_eq!(t.keys(false, false, 200.), [], "asked once");
        assert_eq!(t.keys(false, false, 800.), [Act::GiveKeys], "and again if Windows didn't");
        for list in [vec![], vec![NOTE], vec![HitArea { takes: false, ..ICON }]] {
            let mut t = typing();
            assert!(t.areas(&list, ON, &[], 100.).contains(&Act::KeysLost));
            assert_eq!(t.keys(false, false, 130.), [Act::GiveKeys]);
        }
        let mut t = typing();
        assert!(t.state(Front::Typing, false, ON, &[], 100.).contains(&Act::KeysLost), "hidden");
        assert_eq!(t.keys(false, false, 130.), [Act::GiveKeys]);
    }
    #[test]
    fn picking_text_out_of_the_box_keeps_it() {
        let mut t = typing();
        t.pressed(Button::Left, ON, 100.);
        assert_eq!(to(&mut t, OFF, 101.), [Act::Over(vec![])]);
        assert_eq!(t.released(Button::Left, OFF, 102.), [Act::Give, Act::KeysLost]);
        assert_eq!(t.keys(false, false, 130.), [Act::GiveKeys]);
    }
    #[test]
    fn another_program_or_the_game_itself_in_front_only_ends_the_claim() {
        for front in [Front::Away, Front::Game] {
            let mut t = typing();
            assert!(t.state(front, true, ON, &[], 100.).contains(&Act::KeysLost));
            assert!(!t.typing());
            assert_eq!(t.keys(false, false, 200.), [], "nobody is pulled to the front");
        }
        // On its way back as the player goes elsewhere.
        let mut t = typing();
        t.done(100.);
        assert!(!t.state(Front::Away, true, ON, &[], 101.).contains(&Act::KeysLost));
        assert_eq!(t.keys(false, false, 130.), []);
    }
    #[test]
    fn the_overlay_opening_around_the_box_leaves_it_alone() {
        let mut t = typing();
        assert_eq!(t.state(Front::Open, true, ON, &[], 100.), []);
        assert!(!t.typing());
        assert_eq!(to(&mut t, OFF, 101.), [Act::Over(vec![])]);
        t.done(102.);
        assert_eq!(t.keys(false, false, 103.), [], "Enter in it doesn't close the overlay");
        to(&mut t, ON, 104.);
        assert_eq!(t.ask(7, 105.), [], "it has the keyboard there");
    }
    #[test]
    fn windows_not_bringing_it_to_the_front_is_told() {
        let mut t = rig();
        to(&mut t, ON, 1.);
        t.pressed(Button::Left, ON, 2.);
        t.released(Button::Left, ON, 3.);
        t.ask(7, 10.);
        assert_eq!(t.keys(false, false, 11.), [Act::TakeKeys]);
        assert_eq!(t.keys(false, false, 300.), []);
        assert_eq!(t.keys(false, false, 700.), [Act::KeysLost]);
        assert!(!t.typing());
    }
    /// Let go with the mouse on an icon, off the screen as it hangs, and back with the mouse at `at`.
    fn hung(at: (i32, i32)) -> Touch {
        let mut t = rig();
        to(&mut t, ON, 1.);
        t.rescue(1000.);
        t.state(Front::Game, false, ON, &[], 1001.);
        assert_eq!(to(&mut t, OFF, 2000.), [], "nobody watches it leave");
        t.state(Front::Game, true, at, &[], 5000.);
        t
    }
    #[test]
    fn after_a_hang_the_icon_works_at_once_if_the_mouse_had_left_it() {
        assert_eq!(to(&mut hung(OFF), ON, 5001.), [Act::Take, Act::Over(vec![7])], "the first move goes straight onto it");
        // Nothing changed but where the mouse is seen.
        let mut t = rig();
        to(&mut t, ON, 1.);
        t.rescue(2.);
        t.state(Front::Open, true, OFF, &[], 3.);
        t.state(Front::Game, true, OFF, &[], 4.);
        assert_eq!(to(&mut t, ON, 5.), [Act::Take, Act::Over(vec![7])]);
    }
    #[test]
    fn after_a_hang_the_icon_still_under_the_mouse_stays_the_games_until_it_has_left() {
        let mut t = hung(ON);
        assert_eq!(to(&mut t, (111, 10), 5001.), []);
        assert_eq!(t.pressed(Button::Left, (111, 10), 5002.), [Act::Pressed { id: 7, right: false }]);
        t.released(Button::Left, (111, 10), 5003.);
        assert!(!t.taken());
        to(&mut t, OFF, 5004.);
        assert_eq!(to(&mut t, ON, 5005.), [Act::Take, Act::Over(vec![7])]);
    }
    #[test]
    fn after_a_hang_the_card_that_goes_leaves_the_icon_under_the_mouse_with_the_game() {
        let mut t = rig();
        t.areas(&[ICON, NOTE], ON, &[], 1.);
        to(&mut t, ON, 2.);
        t.rescue(1000.);
        t.state(Front::Game, false, ON, &[], 1001.);
        t.state(Front::Game, true, ON, &[], 5000.);
        assert_eq!(t.areas(&[ICON], ON, &[], 5001.), []);
        assert_eq!(to(&mut t, (111, 10), 5002.), []);
        assert!(!t.taken());
        // And one that goes with the mouse on none: at once.
        t.areas(&[ICON, NOTE], OFF, &[], 5003.);
        assert_eq!(to(&mut t, ON, 5004.), [Act::Take, Act::Over(vec![7])]);
    }
    #[test]
    fn a_button_the_game_holds_since_the_rescue_key_stays_the_games_on_the_way_back() {
        let mut t = rig();
        to(&mut t, ON, 1.);
        t.rescue(2.);
        t.pressed(Button::Right, ON, 3.);
        to(&mut t, OFF, 4.);
        to(&mut t, ON, 5.);
        assert!(!t.taken());
        assert_eq!(t.released(Button::Right, ON, 6.), [Act::Take]);
    }
    #[test]
    fn the_rescue_key_takes_the_keyboard_back_too() {
        let mut t = typing();
        assert_eq!(t.rescue(100.), [Act::Give, Act::KeysLost, Act::GiveKeys]);
        assert!(!t.typing());
    }
    #[test]
    fn alt_is_told_only_with_areas_and_the_game_in_front() {
        assert_eq!(Touch::default().alt(true), []);
        let mut t = rig();
        assert_eq!(t.alt(true), [Act::Alt(true)]);
        assert_eq!(t.alt(true), [], "a repeat");
        assert_eq!(t.watch(), Some(250));
        assert_eq!(t.keys(true, true, 1.), []);
        assert_eq!(t.alt(false), [Act::Alt(false)]);
        t.alt(true);
        assert_eq!(t.keys(false, false, 2.), [Act::Alt(false)], "its release went unseen");
        t.alt(true);
        assert_eq!(t.state(Front::Open, true, OFF, &[], 3.), [Act::Alt(false)]);
        assert_eq!(t.alt(true), []);
        assert_eq!(t.watch(), None);
        let mut t = rig();
        t.alt(true);
        assert_eq!(t.areas(&[], OFF, &[], 3.), [Act::Alt(false)]);
    }
    /// A carried rune (woke_reads::ui::Bar) has another number while the mouse is on it.
    #[test]
    fn a_carried_rune_under_the_mouse_stays_with_alt_held_and_never_takes_a_click() {
        let rune = |id| HitArea { id, rect: Rect { x: 1000, y: 1000, w: 60, h: 60 }, takes: false };
        let (on, far, mut t) = ((1030, 1030), rune(0x5000_0000), rig());
        t.areas(&[far, ICON], OFF, &[], 1.);
        assert!(!t.stays());
        to(&mut t, on, 2.);
        assert_eq!(t.over, [far.id]);
        let near = rune(0x7800_0000);
        assert_eq!(t.areas(&[near, ICON], on, &[], 3.), [Act::Over(vec![near.id])]);
        t.alt(true);
        assert_eq!(t.peek(true, on, &[], 279.), []);
        assert!(t.stays() && !t.taken() && t.over == [near.id]);
        t.pressed(Button::Left, on, 300.);
        t.released(Button::Left, on, 310.);
        assert!(!t.taken());
    }
    #[test]
    fn alt_held_to_see_the_game_leaves_the_kept_tooltip_to_be_dragged() {
        let tip = |takes| HitArea { id: KEPT + 1, rect: Rect { x: 1000, y: 1000, w: 200, h: 100 }, takes };
        let (on, mut t) = ((1050, 1050), rig());
        assert!(!t.stays());
        t.areas(&[ICON, NOTE, tip(false)], on, &[], 1.);
        assert!(t.stays());
        // Lying on it already, as after a click that went through to the game.
        t.pressed(Button::Left, on, 2.);
        t.released(Button::Left, on, 3.);
        assert!(!t.taken());
        t.alt(true);
        assert_eq!(t.areas(&[ICON, NOTE, tip(true)], on, &[], 4.), [Act::Take]);
        assert_eq!(t.peek(true, on, &[], 279.), []);
        assert!(t.taken() && t.catch(None, false) == Some(tip(true).rect), "Alt held on");
        to(&mut t, ON, 300.);
        assert!(!t.taken() && t.over.is_empty(), "the icon isn't drawn, so its place is the game's");
        t.peek(false, ON, &[], 400.);
        assert!(t.taken(), "and it is back with the icon");
    }
}
