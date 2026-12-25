//! Where a tool's window stands: a spot on the screen, in percent, and which
//! point of the window is held there, as today's app keeps it (overlay/anchor.ts,
//! ui/panel-fit.ts, ui/window-anchor.ts). Growing, it grows away from that point.
//! Sizes are kept in the window's own pixels, places in the screen's.
use serde_json::{Value, json};
use woke_base::place::{Screen, Start, between};

/// The point held: 0 left or top, 0.5 the middle, 1 right or bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hold { pub x: f64, pub y: f64 }
/// Every one there is, as "tl" to "br".
pub const HOLDS: [&str; 9] = ["tl", "tc", "tr", "cl", "cc", "cr", "bl", "bc", "br"];
impl Hold {
    pub fn read(pos: &str) -> Option<Hold> {
        let share = |c: u8| match c { b't' | b'l' => Some(0.), b'c' => Some(0.5), b'b' | b'r' => Some(1.), _ => None };
        match pos.as_bytes() { [y, x] => Some(Hold { x: share(*x)?, y: share(*y)? }), _ => None }
    }
    pub fn name(self) -> &'static str { HOLDS[((self.y * 2.).round() * 3. + (self.x * 2.).round()) as usize % 9] }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor { pub hold: Hold, pub x: f64, pub y: f64 }
impl Anchor {
    pub fn read(v: &Value) -> Option<Anchor> { Some(Anchor { hold: Hold::read(v["pos"].as_str()?)?, x: v["x"].as_f64()?, y: v["y"].as_f64()? }) }
    pub fn write(self) -> Value { json!({ "pos": self.hold.name(), "x": self.x, "y": self.y }) }
    /// That of a window standing there.
    pub fn of(hold: Hold, at: Start, s: Screen) -> Anchor { Anchor { hold, x: (at.left + hold.x * at.width) / s.w * 100., y: (at.top + hold.y * at.height) / s.h * 100. } }
}
/// Beside the rail, on the side of the screen that's empty (popupAnchor).
pub const FIRST: Anchor = Anchor { hold: Hold { x: 0., y: 0. }, x: 10., y: 12. };

/// To its title bar: the anchor it had, and the one the bar was given.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Small { pub anchor: Anchor, pub pinned: Anchor }

/// What stands beside a tool keeps its size under these, in the order of `Room`. The first two are today's.
const ROOMS: [&str; 3] = ["browser", "detail", "detail-wide"];
/// And the page alone that Item info can show (`Body::page`).
const PAGE: &str = "item-lookup";
pub type Size = (Option<f64>, Option<f64>);
/// What a tool's entry in the settings says of its window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kept { pub anchor: Anchor, /** Its title bar's pin, for a tool with one. */ pub pinned: bool, /** What the player made it, in the window's own pixels. */ pub size: Size, /** The same of what stands beside the tool, by `Room`. */ pub beside: [Size; 3], /** Of a page alone. */ pub page: Size, pub small: Option<Small> }
impl Kept {
    pub fn read(entry: &Value) -> Kept {
        let long = |of: &str, k: &str| entry["wokeSizes"][of][k].as_f64().filter(|n| *n > 0.);
        let small = &entry["wokeMinimized"];
        Kept {
            anchor: Anchor::read(&entry["anchor"]).unwrap_or(FIRST),
            pinned: entry["pinned"] == true,
            size: (long("main", "w"), long("main", "h")),
            beside: ROOMS.map(|of| (long(of, "w"), long(of, "h"))),
            page: (long(PAGE, "w"), long(PAGE, "h")),
            small: Anchor::read(&small["anchor"]).zip(Anchor::read(&small["pinned"])).map(|(anchor, pinned)| Small { anchor, pinned }),
        }
    }
    /// Only what is the window's: the rest of the entry is its tool's.
    pub fn write(&self, entry: &mut Value) {
        let Some(e) = entry.as_object_mut() else { return };
        e.insert("anchor".into(), self.anchor.write());
        // A second panel of today's window keeps its size there too.
        let sizes = e.entry("wokeSizes").or_insert_with(|| json!({}));
        if !sizes.is_object() { *sizes = json!({}) }
        if let Some(sizes) = sizes.as_object_mut() {
            for (of, (w, h)) in [("main", self.size), (PAGE, self.page)].into_iter().chain(ROOMS.into_iter().zip(self.beside)) {
                let mut size = serde_json::Map::new();
                for (k, v) in [("w", w), ("h", h)] { if let Some(v) = v { size.insert(k.into(), v.into()); } }
                if size.is_empty() { sizes.shift_remove(of); } else { sizes.insert(of.into(), size.into()); }
            }
        }
        match self.small {
            Some(s) => { e.insert("wokeMinimized".into(), json!({ "anchor": s.anchor.write(), "pinned": s.pinned.write() })); }
            None => { e.shift_remove("wokeMinimized"); }
        }
    }
}
/// Today's app kept some windows' sizes by a name of their own (WPanel's `size-key`): moves one to
/// where this window has its own, or the page beside it (`beside`: it was `list` narrower than
/// all). For the tool's feature, as it reads its settings. False: there was none to move.
pub fn move_size(entry: &mut Value, name: &str, beside: Option<f64>) -> bool {
    let Some(sizes) = entry["wokeSizes"].as_object_mut() else { return false };
    let Some(mut size) = sizes.shift_remove(name) else { return false };
    let to = if beside.is_some() { ROOMS[0] } else { "main" };
    if let (Some(list), Some(w)) = (beside, size["w"].as_f64()) { size["w"] = (w - list).max(ROOM).into() }
    if !sizes.contains_key(to) && size.is_object() { sizes.insert(to.into(), size); }
    true
}
/// `Body::PIN`: whether it stays while you play. Today's app goes by the flag.
pub fn write_pin(entry: &mut Value, on: bool) {
    let Some(e) = entry.as_object_mut() else { return };
    e.insert("pinned".into(), on.into());
    let mut flags = e.get("wmFlags").and_then(Value::as_array).cloned().unwrap_or_default();
    flags.retain(|f| f != GOES);
    if !on { flags.push(GOES.into()) }
    e.insert("wmFlags".into(), flags.into());
}
/// Shut when the overlay goes, not only out of sight.
pub const GOES: &str = "hide-on-blur";

/// Near a screen edge it keeps a size one can use, and is moved instead.
const ROOM: f64 = 240.;
/// The most room there is at its anchor.
pub fn most(a: Anchor, s: Screen) -> (f64, f64) {
    let room = |at: f64, share: f64| if share == 0. { 100. - at } else if share == 1. { at } else { 2. * at.min(100. - at) };
    ((room(a.x, a.hold.x) / 100. * s.w).max(ROOM).min(s.w - 8.), (room(a.y, a.hold.y) / 100. * s.h - 4.).max(ROOM).min(s.h))
}
/// A window this big at its anchor, moved to be on the screen. One that's too
/// big keeps its top left there, where the title is.
pub fn standing(a: Anchor, (width, height): (f64, f64), s: Screen) -> Start {
    let fit = |at: f64, long: f64, screen: f64| if at < 0. || long > screen { 0. } else { at.min(screen - long) };
    Start { left: fit(a.x / 100. * s.w - a.hold.x * width, width, s.w), top: fit(a.y / 100. * s.h - a.hold.y * height, height, s.h), width, height }
}

/// Which end of the window its bar keeps: that of the half it is wholly on, or
/// the left one, where the title is, when that is the nearer.
fn keeps_left(a: Anchor, b: Start, s: Screen) -> bool {
    let (right, half) = (b.left + b.width, s.w / 2.);
    if right <= half { return true }
    if b.left >= half { return false }
    b.left <= s.w - right || a.hold.x == 0.
}
/// To its title bar.
pub fn shrink(a: Anchor, at: Start, s: Screen) -> Small {
    let x = if keeps_left(a, at, s) { 0. } else { 1. };
    Small { anchor: a, pinned: Anchor::of(Hold { x, y: 0. }, at, s) }
}
/// And back: where it was, or towards the free side of the screen when the bar was dragged.
pub fn grow(was: Small, now: Anchor, bar: Start, s: Screen) -> Anchor {
    if now == was.pinned { return was.anchor }
    let side = |from: f64, long: f64, screen: f64| if from + long / 2. <= screen / 2. { 0. } else { 1. };
    Anchor::of(Hold { x: side(bar.left, bar.width, s.w), y: side(bar.top, bar.height, s.h) }, bar, s)
}
/// Kept inside, for a value that came from elsewhere.
pub fn sane(a: Anchor) -> Anchor { Anchor { x: between(a.x, 0., 100.), y: between(a.y, 0., 100.), ..a } }

#[cfg(test)]
mod tests {
    use super::*;
    const S: Screen = Screen { w: 2000., h: 1000. };
    fn a(pos: &str, x: f64, y: f64) -> Anchor { Anchor { hold: Hold::read(pos).unwrap(), x, y } }

    #[test]
    fn reads_and_writes_what_todays_app_has() {
        let was = json!({ "wmId": 7, "wmType": "woke-trade", "anchor": { "pos": "br", "x": 98.5, "y": 90 }, "wokeSizes": { "main": { "w": 460, "h": 300 }, "side": { "w": 200 }, "browser": { "w": 900 }, "item-lookup": { "w": 960, "h": 700 } }, "wokeMinimized": { "anchor": { "pos": "tl", "x": 1, "y": 2 }, "pinned": { "pos": "tr", "x": 3, "y": 4 } } });
        let kept = Kept::read(&was);
        assert_eq!((kept.anchor, kept.size, kept.beside[0], kept.page), (a("br", 98.5, 90.), (Some(460.), Some(300.)), (Some(900.), None), (Some(960.), Some(700.))));
        let mut to = was.clone();
        kept.write(&mut to);
        assert_eq!(Kept::read(&to), kept);
        assert_eq!((&to["wmId"], &to["wokeSizes"]["side"]), (&was["wmId"], &was["wokeSizes"]["side"]));
        Kept { size: (None, None), beside: Default::default(), page: (None, None), small: None, ..kept }.write(&mut to);
        assert_eq!((&to["wokeSizes"], to.get("wokeMinimized")), (&json!({ "side": { "w": 200 } }), None));
        // Nothing kept, or nonsense: where a tool opens the first time.
        for v in [json!({}), json!({ "anchor": { "pos": "xx", "x": 1, "y": 1 } }), Value::Null] { assert_eq!(Kept::read(&v), Kept { anchor: FIRST, pinned: false, size: (None, None), beside: Default::default(), page: (None, None), small: None }) }
        for h in HOLDS { assert_eq!(Hold::read(h).unwrap().name(), h) }
    }
    #[test]
    fn stands_by_its_anchor_and_on_the_screen() {
        let at = |x: Anchor, w, h| { let p = standing(x, (w, h), S); (p.left, p.top) };
        assert_eq!(at(a("tl", 10., 12.), 400., 300.), (200., 120.));
        assert_eq!(at(a("br", 100., 100.), 400., 300.), (1600., 700.));
        assert_eq!(at(a("cc", 50., 50.), 400., 300.), (800., 350.));
        assert_eq!(at(a("tl", 95., 95.), 400., 300.), (1600., 700.));
        assert_eq!(at(a("br", 3., 3.), 400., 300.), (0., 0.));
        assert_eq!(at(a("tl", 50., 50.), 400., 1200.), (1000., 0.));
        assert_eq!(most(a("tl", 10., 12.), S), (1800., 876.));
        assert_eq!(most(a("cc", 50., 10.), S), (1992., 240.));
    }
    #[test]
    fn to_its_bar_and_back() {
        let box_of = |left, top, width, height| Start { left, top, width, height };
        let left = shrink(a("tl", 10., 12.), box_of(200., 120., 400., 300.), S);
        assert_eq!(left.pinned, a("tl", 10., 12.));
        // Wholly on the right half: its right end stays, also when it hangs by its left.
        let right = shrink(a("tl", 60., 10.), box_of(1200., 100., 400., 300.), S);
        assert_eq!(right.pinned, a("tr", 80., 10.));
        // Not moved: as it was, to the bit.
        assert_eq!(grow(right, right.pinned, box_of(1344., 100., 256., 40.), S), a("tl", 60., 10.));
        // Dragged to the bottom right it opens up and to the left.
        let bar = box_of(1700., 950., 256., 40.);
        assert_eq!(grow(right, a("tr", 97.8, 95.), bar, S), a("br", 97.8, 99.));
    }
    #[test]
    fn a_dragged_window_keeps_its_hold() {
        for h in HOLDS {
            let to = Start { left: 300., top: 200., width: 400., height: 300. };
            let got = standing(Anchor::of(Hold::read(h).unwrap(), to, S), (400., 300.), S);
            assert!((got.left - 300.).abs() < 1e-9 && (got.top - 200.).abs() < 1e-9);
        }
    }
}
