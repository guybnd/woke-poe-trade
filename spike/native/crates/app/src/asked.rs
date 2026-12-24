//! When the browser window stands, rests and has the keyboard, for tools the
//! page opens by itself: a key or an item handed to it, a link, a scan that
//! has something to show. Pure, so it is tested without a window
//! (crates/pages/tests/asked.rs).
use std::time::{Duration, Instant};

/// A key or an item takes the page this long at most to open its tool. The
/// window doesn't rest under it.
pub const OPENS: Duration = Duration::from_secs(2);
/// The overlay is up by then, if the key brings it up.
const KEYS: Duration = Duration::from_secs(3);

#[derive(Default)]
pub struct Asked {
    opens: Option<Instant>,
    keys: Option<Instant>,
    /// The player went on in a window of our own since they asked.
    elsewhere: bool,
}

/// After the page handed over everything it holds.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Next { /** A tool is open, as before. */ Stay, /** One opened while the window rested. */ Rise, /** None is open. */ Rest, /** At rest already. */ Resting, /** None yet: one may still open. */ Wait }

impl Asked {
    /// The page is to open a tool. `keys`: the player asked, so it gets the keyboard.
    pub fn ask(&mut self, keys: bool, now: Instant) {
        self.opens = Some(now);
        if keys { self.want_keys(now) }
    }
    /// The player opened a tool, maybe with the game still in front.
    pub fn want_keys(&mut self, now: Instant) { (self.keys, self.elsewhere) = (Some(now), false) }
    /// A click in a window of our own, or typing in a box there: the keyboard
    /// stays, however late the page opens what was asked for.
    pub fn went_elsewhere(&mut self) { (self.keys, self.elsewhere) = (None, true) }
    /// The page may have the keyboard for a tool opened by hand.
    pub fn may_take(&self) -> bool { !self.elsewhere }
    pub fn wants_keys(&self) -> bool { self.keys.is_some() }
    pub fn flushed(&mut self, resting: bool, any_open: bool, now: Instant) -> Next {
        if any_open { self.opens = None; return if resting { Next::Rise } else { Next::Stay } }
        if resting { return Next::Resting }
        if self.opens.is_some_and(|t| now.duration_since(t) < OPENS) { Next::Wait } else { Next::Rest }
    }
    /// Once, with the overlay up and a tool open on it. Never with the game in front.
    pub fn takes_keys(&mut self, seen: bool, open: bool, now: Instant) -> bool {
        if !seen || !open { return false }
        self.keys.take().is_some_and(|t| now.duration_since(t) < KEYS)
    }
}
