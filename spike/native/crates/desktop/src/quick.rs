//! The overlay's own key, pressed faster than the overlay comes and goes: every press opens or shuts, and one held
//! does so once.
//!
//! Three things tell of a press, and none is right by itself. A hotkey comes for a held key too, as the app lets go
//! of it for the game. The overlay's window hears a new press as one still held, when the end of the one before went
//! to the game. Only the keyboard itself (raw input) tells the two apart, but that is another message, which may be
//! handled later than the press. So `crates/app/src/platform.rs` first takes in all the keyboard told until then.

/// A key held repeats within a second, whatever the keyboard's settings: one not heard of for longer was let go unheard,
/// in a program with more rights than this one say.
const SILENT: u32 = 1100;
/// The key itself, whoever has the keyboard. Never told anything, all here is as if there were no such thing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnKey { down: bool, /** Nothing was done for this press yet. */ new: bool, last: u32 }
impl OwnKey {
    pub const fn new() -> OwnKey { OwnKey { down: false, new: false, last: 0 } }
    /// The player's key, never one this app sent. `at`: in Windows' ticks, as everywhere here.
    pub fn told(&mut self, down: bool, at: u32) {
        self.new |= down && !self.is_down(at);
        (self.down, self.last) = (down, at);
    }
    fn is_down(&self, at: u32) -> bool { self.down && at.wrapping_sub(self.last) as i32 <= SILENT as i32 }
    /// Something heard it. Whether it counts, once for each press. `repeats`: what else is known says it's one still held.
    pub fn acts(&mut self, repeats: bool, at: u32) -> bool { std::mem::take(&mut self.new) || !self.is_down(at) && !repeats }
    /// Still held since the press that counted, as far as was told.
    pub fn held(&self) -> bool { self.down && !self.new }
}

/// Escape was the game's, though the overlay's key had been pressed before it: the overlay wasn't in front yet.
/// Both in Windows' ticks, which come every 16 ms: with the same one it's the game's too, as shutting twice does no harm.
pub fn before(at: u32, front: u32) -> bool { front.wrapping_sub(at) as i32 >= 0 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_quick_press_counts_and_a_held_key_once() {
        let mut k = OwnKey::new();
        // Pressed and let go again and again: whatever the hotkey's own guard or the window says.
        for (n, repeats) in [false, true, true, true].into_iter().enumerate() {
            let at = 1000 + n as u32 * 20;
            k.told(true, at);
            assert!(k.acts(repeats, at) && k.held());
            k.told(false, at + 10);
            assert!(!k.held());
        }
        // Held: its repeats look like new presses, now to the hotkey, now to the window.
        k.told(true, 5000);
        assert!(k.acts(false, 5000));
        for (n, repeats) in [false, true, false].into_iter().enumerate() {
            let at = 6000 + n as u32 * 33;
            k.told(true, at);
            assert!(!k.acts(repeats, at) && k.held());
        }
        k.told(false, 6100);
        k.told(true, 6120);
        assert!(!k.held() && k.acts(true, 6120), "let go and pressed anew");
    }
    #[test]
    fn a_press_heard_behind_the_next_one_counts_once() {
        let mut k = OwnKey::new();
        // Two presses were over before anything was done for them, and then came one message for both.
        for (n, down) in [true, false, true, false].into_iter().enumerate() { k.told(down, 1000 + n as u32 * 10) }
        assert!(k.acts(true, 1040));
        assert!(!k.acts(true, 1040), "a repeat, as nothing new was pressed");
    }
    #[test]
    fn without_the_keyboards_word_it_is_as_before() {
        let mut k = OwnKey::new();
        assert!(k.acts(false, 1000) && !k.acts(true, 1000) && !k.held());
        // It went down here and up where nobody told: the key isn't dead for that.
        k.told(true, 2000);
        assert!(k.acts(false, 2000));
        assert!(!k.acts(false, 3000));
        assert!(k.acts(false, 3200), "a hotkey, with no word of the key itself");
        k.told(true, 9000);
        assert!(k.acts(true, 9000), "and the window's, with one");
    }
    #[test]
    fn an_escape_from_before_the_front_changed_was_the_games() {
        assert!(before(100, 116) && before(100, 100) && !before(116, 100));
        assert!(before(u32::MAX - 5, 10) && !before(10, u32::MAX - 5), "the clock starts over");
    }
}
