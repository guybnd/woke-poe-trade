//! The overlay's own key, pressed faster than the overlay comes and goes: every press opens or shuts, and one held
//! does so once.
//!
//! Three things tell of a press, and none is right by itself. A hotkey comes for a held key too, as the app lets go
//! of it for the game. The overlay's window hears a new press as one still held, when the end of the one before went
//! to the game. Only the keyboard itself (raw input) tells the two apart, but that is another message, which may be
//! handled later than the press. So `crates/app/src/platform/run.rs` first takes in all the keyboard told until then.
//! And a press that is a hotkey Windows tells as the hotkey only: that is the keyboard's word too, once what it told
//! before is taken in, its end above all ([`OwnKey::hotkey`]). Measured on Windows 11 with a small program of its own, with
//! and without Shift or Alt: never a raw press for a hotkey's key, always the raw end. Nothing may wait for that press.

/// A key held repeats within a second, whatever the keyboard's settings: one not heard of for longer was let go unheard,
/// in a program with more rights than this one say.
const SILENT: u32 = 1100;
/// What hears a press, a hotkey say, has the time of the press, or a little later.
const NEAR: u32 = 100;
/// Windows' clock goes in steps of this.
const TICK: u32 = 16;
/// The key itself, whoever has the keyboard. Never told anything, all here is as if there were no such thing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OwnKey { down: bool, last: u32, /** When it went down. */ since: u32, /** The presses nothing was done for yet. */ presses: Vec<u32>,
    /** An end came without its press. */ ended: Option<u32> }
impl OwnKey {
    /// The player's key, never one this app sent. `at`: in Windows' ticks, as everywhere here.
    pub fn told(&mut self, down: bool, at: u32) {
        if down && !self.is_down(at) {
            // Without what is held beside it this is any key: most of them mean nothing here.
            self.presses.retain(|p| at.wrapping_sub(*p) < 1000);
            self.presses.push(at);
            self.since = at;
        }
        if !down { self.ended = (!self.down).then_some(at) }
        (self.down, self.last) = (down, at);
    }
    /// It came as a hotkey. With an end heard since the last one it's a new press, else one still held.
    pub fn hotkey(&mut self, at: u32) {
        // Told by the keyboard as well. One let go of since is another press, of the key without what is held beside it.
        let near = if self.is_down(at) { NEAR } else { TICK };
        if self.presses.iter().any(|p| at.wrapping_sub(*p) <= near) { return }
        // Its end has the same time, or is taken in already as this comes late.
        let ended = self.ended.take().filter(|end| before(at, *end));
        self.told(true, at);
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
    /// Still held since the press that counted, as far as was told.
    pub fn held(&self) -> bool { self.down && !self.presses.contains(&self.since) }
}

/// What the player holds beside a key, by the keyboard's word. Windows may count it as up: the app lets go of a hotkey's
/// keys for the game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Beside { pub shift: bool, pub ctrl: bool, pub alt: bool }
impl Beside {
    /// A key of the player's, by its number in Windows.
    pub fn told(&mut self, vk: u16, down: bool) {
        match vk { 0x10 => self.shift = down, 0x11 => self.ctrl = down, 0x12 => self.alt = down, _ => {} }
    }
    /// Just these are held. `now`: what Windows counts as down, for one that went down before anybody listened.
    pub fn just(self, wants: Beside, now: Beside) -> bool {
        let one = |told: bool, wants: bool, now: bool| if wants { told || now } else { !told };
        one(self.shift, wants.shift, now.shift) && one(self.ctrl, wants.ctrl, now.ctrl) && one(self.alt, wants.alt, now.alt)
    }
}

/// Said at `at`, for what was so before the overlay's key opened it with a press at `press`: that press is the newer word.
pub fn outdated(at: u32, press: u32) -> bool { (1..5000).contains(&press.wrapping_sub(at)) }

/// Escape was the game's, though the overlay's key had been pressed before it: the overlay wasn't in front yet.
/// Both in Windows' ticks, which come every 16 ms: with the same one it's the game's too, as shutting twice does no harm.
pub fn before(at: u32, front: u32) -> bool { front.wrapping_sub(at) as i32 >= 0 }

/// Escape heard at `at`, once an item's key pressed at `key` is taken in: it's for that one, so many ms after it. All the
/// keyboard told before that key was taken in as it came, so only the order counts: with both in one tick, or with a
/// hotkey told a moment late, the times say it was the earlier one.
pub fn escape_after(key: Option<u32>, at: u32) -> Option<i32> { key.map(|key| at.wrapping_sub(key) as i32) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_escape_in_one_tick_with_the_checks_key_is_for_that_check() {
        assert_eq!(escape_after(Some(1000), 1000), Some(0), "one tick");
        assert_eq!(escape_after(Some(1016), 1000), Some(-16), "the hotkey has the later time");
        assert_eq!(escape_after(Some(1000), 1031), Some(31));
        assert_eq!(escape_after(Some(u32::MAX), 0), Some(1), "the clock starts over");
        assert_eq!(escape_after(None, 1000), None);
    }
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
    fn the_overlays_key_is_that_only_with_what_belongs_beside_it() {
        let (none, shift) = (Beside::default(), Beside { shift: true, ..Beside::default() });
        let mut b = Beside::default();
        assert!(!b.just(shift, none) && b.just(none, none), "Space alone is typed");
        assert!(b.just(shift, shift), "held since before anybody listened");
        b.told(0x10, true);
        assert!(b.just(shift, none), "Windows counts it as up, let go of for the game");
        assert!(!b.just(none, none));
        b.told(0x11, true);
        assert!(!b.just(shift, shift), "Ctrl too");
        b.told(0x11, false);
        b.told(0x20, true);
        b.told(0x10, false);
        assert_eq!(b, none);
    }
    #[test]
    fn what_was_said_before_a_press_doesnt_undo_it() {
        assert!(outdated(1000, 1016) && !outdated(1016, 1016) && !outdated(1040, 1016));
        assert!(!outdated(1000, 9000), "no clock to go by");
    }
    #[test]
    fn an_escape_from_before_the_front_changed_was_the_games() {
        assert!(before(100, 116) && before(100, 100) && !before(116, 100));
        assert!(before(u32::MAX - 5, 10) && !before(10, u32::MAX - 5), "the clock starts over");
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
}
