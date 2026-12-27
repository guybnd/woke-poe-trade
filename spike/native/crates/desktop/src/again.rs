//! The mouse that rests while the overlay opens. The toolkit takes a move to where it last saw the mouse for
//! none, so the opened overlay is told with a made-up one where it is: only where no real one says so.
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::SeqCst};

pub struct Again {
    /// Where the last move the overlay heard was.
    at: AtomicIsize,
    /// It moved since the overlay knows that it's open.
    moved: AtomicBool,
    /// A made-up move came to the overlay since then.
    told: AtomicBool,
}
impl Default for Again { fn default() -> Again { Again::new() } }
impl Again {
    pub const fn new() -> Again { Again { at: AtomicIsize::new(-1), moved: AtomicBool::new(false), told: AtomicBool::new(false) } }
    /// The overlay knows that it's open.
    pub fn opened(&self) { self.moved.store(false, SeqCst); self.told.store(false, SeqCst) }
    /// A move the overlay hears. Windows also sends one when only the windows changed: to the same place, it's none.
    pub fn heard(&self, at: isize) { if self.at.swap(at, SeqCst) != at { self.moved.store(true, SeqCst) } }
    /// One made up here went to it.
    pub fn told(&self, at: isize) { self.at.store(at, SeqCst); self.told.store(true, SeqCst) }
    /// Whether to tell it. `slipped`: something moved under the mouse since the last time.
    pub fn wanted(&self, slipped: bool) -> bool { !self.moved.load(SeqCst) && (slipped || !self.told.load(SeqCst)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_resting_mouse_is_told_once() {
        let a = Again::new();
        a.heard(7);
        a.opened();
        // Windows says it again as the overlay comes: that's no move.
        a.heard(7);
        assert!(a.wanted(false));
        a.told(7);
        assert!(!a.wanted(false), "a card or a tooltip that opened meanwhile hears nothing");
        assert!(a.wanted(true), "the icons moved under it");
    }
    #[test]
    fn nothing_is_made_up_for_a_mouse_that_moves() {
        let a = Again::new();
        a.opened();
        a.heard(3);
        assert!(!a.wanted(false) && !a.wanted(true));
        // The next opening begins anew.
        a.opened();
        assert!(a.wanted(false));
    }
    #[test]
    fn one_that_did_not_get_there_is_said_again() {
        let a = Again::new();
        a.opened();
        assert!(a.wanted(false) && a.wanted(false));
    }
}
