//! Alt held alone looks through the overlay at the game. An Alt held for a hotkey doesn't: Windows hands out a hotkey
//! before the keys pressed ahead of it, and may not tell of its press at all beside that.
use crate::quick::before;

/// When an Alt that goes down begins the wait for that look. Times are Windows' own, of the keys themselves.
#[derive(Debug, Default)]
pub struct Through { /** The last hotkey. */ hotkey: Option<u32> }
impl Through {
    /// The player's Alt went down, or repeats. True: the wait begins, unless it's on. Not for one that went down before
    /// a hotkey and is only told now. A keyboard repeats the last key alone, so after that no Alt still held comes again.
    pub fn alt(&self, at: u32) -> bool { !self.hotkey.is_some_and(|key| before(at, key)) }
    /// As any other key it ends the wait and the look. Those others are told in their turn, and need no word here.
    pub fn hotkey(&mut self, at: u32) { self.hotkey = Some(at) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alt_held_alone_looks_at_the_game_whatever_was_pressed_before() {
        let mut t = Through::default();
        assert!(t.alt(1000) && t.alt(1250), "repeats and all");
        t.hotkey(3000);
        assert!(t.alt(3500), "a hotkey, let go, and Alt after it");
    }
    #[test]
    fn a_hotkey_handled_before_its_own_alt_still_ends_the_wait() {
        let mut t = Through::default();
        t.hotkey(2000);
        assert!(!t.alt(1940) && !t.alt(2000), "that Alt was the hotkey's");
        assert!(t.alt(2100));
    }
    #[test]
    fn windows_clock_may_start_over() {
        let mut t = Through::default();
        t.hotkey(u32::MAX - 5);
        assert!(!t.alt(u32::MAX - 60) && t.alt(20));
    }
}
