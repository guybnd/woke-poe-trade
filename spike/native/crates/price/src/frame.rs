//! Where the window stands and how big it is, and the first checks' tour.
//! Lengths are unscaled pixels; the place is kept as a share of the screen.
use serde::{Deserialize, Serialize};

pub const MIN_WIDTH: f64 = 320.;
pub const MIN_HEIGHT: f64 = 200.;
/// A drag moves the window once the mouse has gone this far.
pub const DRAG_FROM: f64 = 4.;

/// Where the player left it. `x` and `y` are percent of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Position {
    pub x: f64,
    pub y: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub w: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub h: Option<f64>,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen { pub w: f64, pub h: f64 }
/// The window as it stood when a drag began.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Start { pub left: f64, pub top: f64, pub width: f64, pub height: f64 }

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Floating {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    /// The most it may take; a short check is shorter.
    pub height: Option<f64>,
    /// Its middle is on the screen's right half.
    pub right: bool,
}
impl Floating {
    pub fn tallest(&self, screen: Screen) -> f64 { self.height.unwrap_or(screen.h - self.top) }
}

fn between(v: f64, lo: f64, hi: f64) -> f64 { v.min(hi).max(lo) }

pub fn floating(pos: &Position, screen: Screen, default_width: f64) -> Floating {
    let width = pos.w.unwrap_or(default_width).min(screen.w);
    let height = pos.h.map(|h| h.min(screen.h));
    let left = between(pos.x / 100. * screen.w, 0., screen.w - width);
    let top = between(pos.y / 100. * screen.h, 0., screen.h - height.unwrap_or(MIN_HEIGHT));
    Floating { left, top, width, height, right: left + width / 2. > screen.w / 2. }
}

pub fn moved(saved: Position, start: Start, dx: f64, dy: f64, screen: Screen) -> Position {
    let left = between(start.left + dx, 0., screen.w - start.width);
    let top = between(start.top + dy, 0., screen.h - saved.h.unwrap_or(MIN_HEIGHT));
    Position { x: left / screen.w * 100., y: top / screen.h * 100., ..saved }
}

/// By its right edge (`dw`), its bottom edge (`dh`) or both.
pub fn resized(saved: Position, start: Start, dw: Option<f64>, dh: Option<f64>, screen: Screen) -> Position {
    let mut next = Position { x: start.left / screen.w * 100., y: start.top / screen.h * 100., ..saved };
    let size = |from: f64, by: f64, least: f64, room: f64| round((from + by).max(least).min(room.max(least)));
    if let Some(d) = dw { next.w = Some(size(start.width, d, MIN_WIDTH, screen.w - start.left)) }
    if let Some(d) = dh { next.h = Some(size(start.height, d, MIN_HEIGHT, screen.h - start.top)) }
    next
}
/// As JavaScript rounds: halves go up.
pub(crate) fn round(v: f64) -> f64 { (v + 0.5).floor() }

/// How far a drag can take a window: a big one may hang off the screen, with
/// enough of it left to catch.
pub fn clamp_drag(start: Start, dx: f64, dy: f64, screen: Screen) -> (f64, f64) {
    const BIG: f64 = 0.5;
    const KEEP: f64 = 160.;
    let axis = |from: f64, size: f64, screen: f64, d: f64| {
        let room = screen - (from + size);
        let most = if size > screen * BIG { room.max(screen - KEEP - from).max(0.) } else { room.max(0.) };
        between(d, -from, most)
    };
    (axis(start.left, start.width, screen.w, dx), axis(start.top, start.height, screen.h, dy))
}

// ---- the tour ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stop { Mods, Ninja, Listings }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bit { Text(&'static str), Key(&'static str), Accent(&'static str), Dim(&'static str), Up(&'static str), Down(&'static str) }

impl Stop {
    pub const ALL: [Stop; 3] = [Stop::Mods, Stop::Ninja, Stop::Listings];
    pub fn title(self) -> &'static str {
        match self { Stop::Mods => "Mod rows", Stop::Ninja => "poe.ninja price", Stop::Listings => "Listings" }
    }
    /// Its card stands over what it points at, not under.
    pub fn above(self) -> bool { self == Stop::Listings }
    pub fn text(self, poe2: bool) -> Vec<Bit> {
        use Bit::*;
        match self {
            Stop::Mods => vec![Text("Click a mod to switch it on or off. "), Key("Ctrl + Click"), Text(" searches only that one. "), Key("Right-click"), Text(" for its tiers and more.")],
            Stop::Ninja => vec![Text(if poe2 {
                "poe.ninja's price, with no trade search spent. When it has a dashed line, click it to read it per divine or in exalts."
            } else {
                "poe.ninja's price, with no trade search spent. When it has a dashed line, click it to read it per divine or in chaos."
            })],
            Stop::Listings => vec![Accent("Highlighted prices"), Text(" are the listings the trade price comes from. "), Dim("Dim rows"),
                Text(" are left out or over a week old. The time on the right turns "), Up("green"), Text(" under an hour and "), Down("red"), Text(" after a week.")],
        }
    }
}

/// One run of it: which card is up and which were.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tour { pub now: Option<Stop>, passed: Vec<Stop>, over: bool }
impl Tour {
    /// The first card whose target shows, once one does. A target that left keeps its card's turn.
    pub fn look(&mut self, shows: impl Fn(Stop) -> bool) {
        if self.over || self.now.is_some_and(&shows) { return }
        let from = self.now.map_or(0, |n| Self::index(n));
        self.now = Stop::ALL[from..].iter().copied().find(|s| shows(*s));
    }
    /// "Next": false when it was the last.
    pub fn next(&mut self, shows: impl Fn(Stop) -> bool) -> bool {
        let Some(now) = self.now else { return false };
        self.passed.push(now);
        self.now = Stop::ALL[Self::index(now) + 1..].iter().copied().find(|s| shows(*s));
        self.over = self.now.is_none();
        !self.over
    }
    /// (which, of how many), of those this check has.
    pub fn place(&self, shows: impl Fn(Stop) -> bool) -> (usize, usize) {
        let Some(now) = self.now else { return (0, 0) };
        let at = Self::index(now);
        let there = |i: usize, s: Stop| if i < at { self.passed.contains(&s) } else { i == at || shows(s) };
        let count = |to: usize| Stop::ALL.iter().enumerate().take(to).filter(|(i, s)| there(*i, **s)).count();
        (count(at + 1), count(Stop::ALL.len()))
    }
    fn index(s: Stop) -> usize { Stop::ALL.iter().position(|x| *x == s).unwrap_or(0) }
}

/// What is kept of it between runs of the app.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hints { pub checks: u32, pub shows: u32, pub done: bool }
impl Hints {
    /// From the 3rd check in the window, on two checks at most.
    pub fn may_tour(&self) -> bool { !self.done && self.checks >= 3 && self.shows < 2 }
}

#[cfg(test)]
mod tests {
    use super::*;
    const S: Screen = Screen { w: 2000., h: 1000. };
    fn at(left: f64, top: f64, width: f64, height: f64) -> Start { Start { left, top, width, height } }

    #[test]
    fn a_place_off_the_screen_comes_back_onto_it() {
        let f = floating(&Position { x: 99., y: 99., w: None, h: None }, S, 460.);
        assert_eq!((f.left, f.top, f.width, f.right), (1540., 800., 460., true));
        let f = floating(&Position { x: 10., y: 10., w: Some(5000.), h: Some(5000.) }, S, 460.);
        assert_eq!((f.left, f.top, f.width, f.height), (0., 0., 2000., Some(1000.)));
    }
    #[test]
    fn moving_keeps_its_size() {
        let was = Position { x: 0., y: 0., w: Some(600.), h: Some(500.) };
        assert_eq!(moved(was, at(100., 100., 600., 300.), 100., 900., S), Position { x: 10., y: 50., ..was });
    }
    #[test]
    fn an_edge_stops_at_the_least_size_and_the_screen() {
        let from = at(1000., 200., 460., 400.);
        let r = resized(Position::default(), from, Some(-400.), None, S);
        assert_eq!((r.x, r.y, r.w, r.h), (50., 20., Some(320.), None));
        let r = resized(Position::default(), from, Some(5000.), Some(5000.), S);
        assert_eq!((r.w, r.h), (Some(1000.), Some(800.)));
    }
    #[test]
    fn a_big_window_may_hang_off() {
        assert_eq!(clamp_drag(at(100., 100., 460., 300.), 9000., 9000., S), (1440., 600.));
        assert_eq!(clamp_drag(at(100., 0., 460., 900.), 0., 9000., S), (0., 840.));
        assert_eq!(clamp_drag(at(100., 50., 460., 900.), -9000., -9000., S), (-100., -50.));
    }
    #[test]
    fn the_tour_skips_what_is_not_there() {
        let mut t = Tour::default();
        t.look(|_| false);
        assert_eq!(t.now, None);
        let there = |s: Stop| s != Stop::Ninja;
        t.look(there);
        assert_eq!((t.now, t.place(there)), (Some(Stop::Mods), (1, 2)));
        assert!(t.next(there));
        assert_eq!((t.now, t.place(there)), (Some(Stop::Listings), (2, 2)));
        assert!(!t.next(there));
        t.look(there);
        assert_eq!(t.now, None);
    }
    #[test]
    fn the_tour_waits_for_the_third_check() {
        let h = |checks, shows, done| Hints { checks, shows, done }.may_tour();
        assert!(!h(2, 0, false) && h(3, 0, false) && h(9, 1, false) && !h(9, 2, false) && !h(3, 0, true));
    }
}
