//! The overlay's own key, pressed faster than the overlay comes and goes: every press opens or shuts, and one held
//! does so once.
//!
//! Three things tell of a press, and none is right by itself. A hotkey comes for a held key too, as the app lets go
//! of it for the game. The overlay's window hears a new press as one still held, when the end of the one before went
//! to the game. Only the keyboard itself (raw input) tells the two apart, but that is another message, which may be
//! handled later than the press. So `crates/app/src/platform.rs` first takes in all the keyboard told until then.
//! And a press that is a hotkey Windows tells as the hotkey only: that is the keyboard's word too, once what it told
//! before is taken in, its end above all ([`OwnKey::hotkey`]). Measured on Windows 11 with `examples/rawkey.rs`, with
//! and without Shift or Alt: never a raw press for a hotkey's key, always the raw end. Nothing may wait for that press.

/// A key held repeats within a second, whatever the keyboard's settings: one not heard of for longer was let go unheard,
/// in a program with more rights than this one say.
const SILENT: u32 = 1100;
/// What hears a press, a hotkey say, has the time of the press, or a little later.
const NEAR: u32 = 100;
/// Windows' clock goes in steps of this.
const TICK: u32 = 16;
/// A key held repeats after 250 ms at the soonest, by Windows' own setting: down again sooner, it was let go unheard.
const SOONEST: u32 = 200;
/// The key itself, whoever has the keyboard. Never told anything, all here is as if there were no such thing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OwnKey { down: bool, last: u32, /** When it went down. */ since: u32, /** The presses nothing was done for yet. */ presses: Vec<u32>,
    /** An end came without its press. */ ended: Option<u32>, /** This press was told as a hotkey. */ by_hotkey: bool }
impl OwnKey {
    /// The player's key, never one this app sent. `at`: in Windows' ticks, as everywhere here.
    pub fn told(&mut self, down: bool, at: u32) {
        if down && (!self.is_down(at) || (TICK + 1..SOONEST).contains(&at.wrapping_sub(self.since))) {
            // Without what is held beside it this is any key: most of them mean nothing here.
            self.presses.retain(|p| at.wrapping_sub(*p) < 1000);
            self.presses.push(at);
            self.since = at;
            self.by_hotkey = false;
        }
        if !down { self.ended = (!self.down).then_some(at) }
        (self.down, self.last) = (down, at);
    }
    /// It came as a hotkey. With an end heard since the last one it's a new press, else one still held.
    pub fn hotkey(&mut self, at: u32) {
        // Told by the keyboard as well. One let go of since is another press, of the key without what is held beside it.
        let near = if self.is_down(at) { NEAR } else { TICK };
        if self.presses.iter().any(|p| at.wrapping_sub(*p) <= near) { self.by_hotkey |= self.is_down(at); return }
        // Its end has the same time, or is taken in already as this comes late.
        let ended = self.ended.take().filter(|end| before(at, *end));
        self.told(true, at);
        self.by_hotkey |= self.since == at;
        if let Some(end) = ended { self.told(false, end) }
    }
    fn is_down(&self, at: u32) -> bool { self.down && at.wrapping_sub(self.last) as i32 <= SILENT as i32 }
    /// Something heard it, pressed at `at`. Whether it counts, once for each press: what heard an earlier one may be
    /// slower than what heard this. `repeats`: what else is known says it's one still held.
    pub fn acts(&mut self, repeats: bool, at: u32) -> bool {
        match self.presses.iter().rposition(|p| at.wrapping_sub(*p) <= NEAR) {
            Some(i) => { self.presses.remove(i); true }
            None => !self.is_down(at) && !repeats,
        }
    }
    /// For the log: what the keyboard told last, before `at`.
    pub fn words(&self, at: u32) -> String { format!("the keyboard told of it {} ms before, as {}", at.wrapping_sub(self.last) as i32, if self.down { "down" } else { "up" }) }
    /// It counts as held since it did something, and Windows may be asked whether it is. Not after a hotkey: this app sends the end of
    /// its key itself then, so that Windows has one still held as up.
    pub fn to_ask(&self, at: u32) -> bool { self.is_down(at) && self.held() && !self.by_hotkey }
    /// Windows was asked at `at`, and has the key up: its end was told to nobody here.
    pub fn is_up(&mut self, at: u32) { if self.to_ask(at) { self.told(false, at) } }
    /// Still held since the press that counted, as far as was told.
    pub fn held(&self) -> bool { self.down && !self.presses.contains(&self.since) }
}

/// Said at `at`, for what was so before the overlay's key opened it with a press at `press`: that press is the newer word.
pub fn outdated(at: u32, press: u32) -> bool { (1..5000).contains(&press.wrapping_sub(at)) }

/// Escape was the game's, though the overlay's key had been pressed before it: the overlay wasn't in front yet.
/// Both in Windows' ticks, which come every 16 ms: with the same one it's the game's too, as shutting twice does no harm.
pub fn before(at: u32, front: u32) -> bool { front.wrapping_sub(at) as i32 >= 0 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_quick_press_counts_and_a_held_key_once() {
        let mut k = OwnKey::default();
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
    fn a_press_and_its_end_in_one_tick_dont_leave_the_key_down() {
        let mut k = OwnKey::default();
        for n in 0..4 {
            let at = 1000 + n * 32;
            // Handled late: the keyboard's word up to the press is taken in first, and that end is part of it.
            k.told(false, at);
            k.hotkey(at);
            assert!(k.acts(false, at) && !k.held(), "press {n}");
        }
        // An end from before is none of this press.
        k.told(false, 2000);
        k.hotkey(2050);
        assert!(k.acts(false, 2050) && k.held());
    }
    /// 25 December: it shut the overlay, was let go there, and the next press 440 ms later did nothing.
    #[test]
    fn an_end_nobody_told_of_costs_no_press() {
        let mut k = OwnKey::default();
        k.told(true, 1000);
        assert!(k.acts(false, 1000) && k.to_ask(1050));
        k.is_up(1060);
        assert!(!k.held() && !k.to_ask(1070));
        k.hotkey(1440);
        assert!(k.acts(false, 1440) && k.held());
        // That press was a hotkey, held on: Windows has it as up, as this app said so, and its repeats are none of a new one.
        k.is_up(1500);
        assert!(!k.to_ask(1500) && k.held());
        k.hotkey(1940);
        assert!(!k.acts(false, 1940) && !k.to_ask(1940));
        // Told by both, it was a hotkey all the same.
        k.told(false, 2000);
        k.told(true, 2500);
        k.hotkey(2500);
        assert!(k.acts(false, 2500) && !k.to_ask(2510));
        k.is_up(2510);
        k.told(true, 2900);
        assert!(!k.acts(false, 2900));
        // The end told after all, late: it's no end of a press to come.
        k.told(false, 2950);
        k.told(true, 3000);
        assert!(k.acts(false, 3000));
        k.is_up(3040);
        k.told(false, 3030);
        k.hotkey(3200);
        assert!(k.acts(false, 3200) && k.held());
    }
    #[test]
    fn down_again_sooner_than_any_repeat_is_another_press() {
        // The end of each went to a window on its way in or out, and was told to nobody.
        let mut k = OwnKey::default();
        k.hotkey(1000);
        assert!(k.acts(false, 1000));
        k.told(true, 1040);
        assert!(k.acts(true, 1040), "in the overlay, whose window calls it a repeat");
        k.hotkey(1080);
        assert!(k.acts(true, 1080) && !k.acts(true, 1081) && k.held());
        // Held from here on: the first repeat comes at 250 ms or later, the next ones close together.
        for at in [1330, 1363, 1396, 1429] { k.told(true, at); assert!(!k.acts(false, at), "{at}") }
        k.hotkey(1462);
        assert!(!k.acts(false, 1462) && k.held());
        // The same press told twice, a tick apart.
        k.told(false, 1500);
        k.hotkey(3000);
        k.told(true, 3016);
        assert!(k.acts(false, 3000) && !k.acts(false, 3016));
    }
    #[test]
    fn the_key_by_itself_right_before_isnt_the_hotkeys_press() {
        let mut k = OwnKey::default();
        k.told(true, 1000);
        k.told(false, 1030);
        k.hotkey(1080);
        assert!(k.acts(false, 1080) && k.held());
        k.hotkey(1330);
        assert!(!k.acts(false, 1330), "held: its first repeat");
    }
    /// 25 December, on Windows: Space held a little long opened the overlay and shut it again, and of quick presses
    /// some were lost.
    #[test]
    fn a_hotkey_whose_press_the_keyboard_doesnt_tell() {
        let mut k = OwnKey::default();
        for (n, repeats) in [false, true, true, true].into_iter().enumerate() {
            let at = 1000 + n as u32 * 40;
            k.hotkey(at);
            assert!(k.acts(repeats, at) && k.held(), "press {n}");
            k.told(false, at + 10);
        }
        // Held: the first repeat as a hotkey, the next ones to the window, which the keyboard tells of.
        k.hotkey(5000);
        assert!(k.acts(false, 5000));
        k.hotkey(5500);
        assert!(!k.acts(false, 5500) && k.held());
        for at in [5533, 5566] { k.told(true, at); assert!(!k.acts(false, at) && k.held()) }
        // Told by both, it's one press.
        k.told(false, 5600);
        k.told(true, 5700);
        k.hotkey(5700);
        assert!(k.acts(false, 5700) && !k.acts(false, 5700));
        k.told(false, 5710);
        k.hotkey(5800);
        k.told(true, 5800);
        assert!(k.acts(false, 5800) && !k.acts(false, 5801));
    }
    #[test]
    fn a_press_heard_late_leaves_the_next_one_alone() {
        // The overlay's thread was busy, and the keyboard is two presses on.
        let two = || { let mut k = OwnKey::default(); for (down, at) in [(true, 1000), (false, 1010), (true, 1020)] { k.told(down, at) } k };
        let mut k = two();
        assert!(k.acts(false, 1000) && !k.held(), "nothing was done for the second one yet");
        assert!(k.acts(false, 1020) && k.held());
        assert!(!k.acts(true, 1500), "a repeat");
        // The second one as a hotkey, sooner than the first.
        let mut k = two();
        assert!(k.acts(false, 1025) && k.held() && k.acts(true, 1000));
        assert!(!k.acts(true, 1500));
        // Typed long before, with nothing held beside it.
        let mut k = OwnKey::default();
        k.told(true, 1000);
        assert!(!k.acts(true, 1400));
    }
    #[test]
    fn what_was_said_before_a_press_doesnt_undo_it() {
        assert!(outdated(1000, 1016) && !outdated(1016, 1016) && !outdated(1040, 1016));
        assert!(!outdated(1000, 9000), "no clock to go by");
    }
    #[test]
    fn without_the_keyboards_word_it_is_as_before() {
        let mut k = OwnKey::default();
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
