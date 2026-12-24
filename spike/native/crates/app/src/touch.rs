//! Places of ours that answer the mouse while the player has the keyboard in
//! the game: the dock's icons and cards. Everywhere else, and whenever nothing
//! here says otherwise, clicks go through our window to the game.
//!
//! When the mouse is taken and given back is decided by today's rules
//! (`woke_pages::hover`, ported from hover.ts). Two things differ, as the dock
//! asks: a click never gives our window the keyboard, and after the rescue key
//! an area under the mouse stays the game's until the mouse has left it.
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
}

/// Who has the keyboard; no areas count while neither the game nor the overlay does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front { Game, Open, Away }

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
    /// The rescue key was pressed, and the mouse hasn't left the areas since.
    rescued: bool,
}
impl Default for Touch {
    fn default() -> Touch { Touch { areas: vec![], front: Front::Away, shown: false, hover: Hover::default(), live: false, told: None, mouse: None, over: vec![], held: vec![], ours: false, rescued: false } }
}

impl Touch {
    /// The mouse has to be watched. False: nothing in here needs to run.
    pub fn live(&self) -> bool { self.live }
    /// Clicks land on our window because of an area.
    pub fn taken(&self) -> bool { self.ours }

    /// `mouse` and `down`: where the mouse is and which buttons are held, right now.
    pub fn areas(&mut self, areas: &[HitArea], mouse: (i32, i32), down: &[Button], now: f64) -> Vec<Act> {
        if self.areas == areas { return vec![] }
        self.areas = areas.to_vec();
        self.rescued = false;
        self.settle(mouse, down, now, true)
    }
    pub fn state(&mut self, front: Front, shown: bool, mouse: (i32, i32), down: &[Button], now: f64) -> Vec<Act> {
        if (self.front, self.shown) == (front, shown) { return vec![] }
        (self.front, self.shown) = (front, shown);
        self.settle(mouse, down, now, false)
    }
    fn settle(&mut self, mouse: (i32, i32), down: &[Button], now: f64, changed: bool) -> Vec<Act> {
        let live = !self.areas.is_empty() && self.shown && self.front != Front::Away;
        let mut out = vec![];
        if !live {
            if std::mem::take(&mut self.live) { self.stop(&mut out) }
            return out
        }
        self.mouse = Some(mouse);
        if !std::mem::replace(&mut self.live, true) {
            // A button held since before anyone watched counts as held: it's a skill, or a walk.
            (self.hover, self.told) = (Hover::default(), None);
            self.held = down.to_vec();
            self.fill(now);
            for b in down { self.hover.pressed(*b, mouse.0 as f64, mouse.1 as f64, now); }
        } else if changed {
            let done = self.fill(now);
            self.act(done, &mut out);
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
    fn fill(&mut self, now: f64) -> Vec<Do> {
        let zones: Vec<_> = if self.rescued { vec![] } else { self.areas.iter().filter(|a| a.rect.w > 0 && a.rect.h > 0).map(HitArea::zone).collect() };
        self.hover.zones(&serde_json::json!({ "owner": "dock", "zones": zones }), now)
    }
    fn stop(&mut self, out: &mut Vec<Act>) {
        self.hover = Hover::default();
        self.told = None;
        self.held.clear();
        self.mouse = None;
        if std::mem::take(&mut self.ours) { out.push(Act::Give) }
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
        let is_over = |a: &HitArea| self.mouse.is_some_and(|m| a.has(m));
        // Hundreds of times a second: nothing is made unless it changed.
        if self.areas.iter().filter(|a| is_over(a)).map(|a| a.id).eq(self.over.iter().copied()) { return }
        self.over = self.areas.iter().filter(|a| is_over(a)).map(|a| a.id).collect();
        out.push(Act::Over(self.over.clone()));
    }

    /// `any_down`: asked only if a button is thought to be held; a release can go unseen.
    pub fn moved(&mut self, at: (i32, i32), any_down: impl FnOnce() -> bool, now: f64) -> Vec<Act> {
        let mut out = vec![];
        if !self.live { return out }
        self.mouse = Some(at);
        if !self.held.is_empty() && !any_down() { self.held.clear(); self.hover.woke_up(); }
        if self.rescued && !self.areas.iter().any(|a| a.has(at)) { self.rescued = false; self.fill(now); }
        let done = self.hover.moved(at.0 as f64, at.1 as f64, now);
        self.act(done, &mut out);
        self.look(&mut out);
        out
    }
    pub fn pressed(&mut self, button: Button, at: (i32, i32), now: f64) -> Vec<Act> {
        let mut out = vec![];
        if !self.live { return out }
        // Told before anything changes: this press went to whoever had the mouse until now.
        let to_game = !self.ours && self.front == Front::Game;
        self.mouse = Some(at);
        self.look(&mut out);
        if !self.held.contains(&button) { self.held.push(button) }
        let done = self.hover.pressed(button, at.0 as f64, at.1 as f64, now);
        self.act(done, &mut out);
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
        out
    }
    /// A few times a second while [`Touch::taken`], with the mouse's real place:
    /// Windows drops a slow hook without a word, and then nothing says the mouse left.
    pub fn check(&mut self, at: (i32, i32), now: f64) -> Vec<Act> {
        let mut out = vec![];
        if !self.live { return out }
        let done = self.hover.check(at.0 as f64, at.1 as f64, now);
        self.act(done, &mut out);
        if !out.is_empty() { self.mouse = Some(at); self.held.clear(); self.hover.woke_up(); self.look(&mut out) }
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
        out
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
}
