//! Alt alone, held in the game, hides everything of ours to see what's under
//! it. Ported from OverlayVisibility.ts. After 275 ms of left Alt with no Ctrl
//! or Shift; any other key, or Alt coming up, shows it again. Not while the
//! overlay has the keyboard, where Alt is for tooltips. Only looks: the game
//! gets every key as if this weren't here.
//!
//! Today's app hears the keys everywhere. Here they're heard only with the game
//! in front, so leaving it shows everything again, and an Alt whose release went
//! unseen (Alt+Tab) can't keep it hidden: [`SeeThrough::tick`] looks at the key.
use std::time::Duration;

const AFTER: Duration = Duration::from_millis(275);
/// Windows may ring a little before the time.
const EARLY: Duration = Duration::from_millis(10);
const LOOK: Duration = Duration::from_millis(250);
const LEFT_ALT: u16 = 0xA4;

#[derive(Default)]
pub struct SeeThrough { since: Option<Duration>, hidden: bool }
impl SeeThrough {
    /// A key in the game. `ours`: this app sent it; the Alt an item copy presses
    /// again isn't a fresh one. Some: hide everything, or show it again.
    pub fn key(&mut self, vk: u16, down: bool, ours: bool, alt: bool, other_mods: bool, now: Duration) -> Option<bool> {
        if ours { return None }
        if down && vk == LEFT_ALT && !other_mods {
            if !self.hidden { self.since.get_or_insert(now); }
            return None
        }
        if down || !alt { self.show() } else { None }
    }
    /// The game lost the keyboard, or the overlay opened.
    pub fn show(&mut self) -> Option<bool> {
        self.since = None;
        std::mem::take(&mut self.hidden).then_some(false)
    }
    /// `alt`: the key is down right now.
    pub fn tick(&mut self, alt: bool, now: Duration) -> Option<bool> {
        if !alt { return self.show() }
        if now.saturating_sub(self.since?) < AFTER { return None }
        self.since = None;
        self.hidden = true;
        Some(true)
    }
    /// When to call [`SeeThrough::tick`]. None: nothing to look at.
    pub fn wait(&self) -> Option<Duration> { if self.since.is_some() { Some(AFTER + EARLY) } else { self.hidden.then_some(LOOK) } }
}

#[cfg(test)]
mod tests {
    use super::*;
    const D: u16 = b'D' as u16;
    const fn ms(n: u64) -> Duration { Duration::from_millis(n) }
    fn down(s: &mut SeeThrough, vk: u16, t: u64) -> Option<bool> { s.key(vk, true, false, true, false, ms(t)) }

    #[test]
    fn alt_held_alone_hides_and_its_release_shows() {
        let mut s = SeeThrough::default();
        assert_eq!(s.wait(), None);
        assert_eq!(down(&mut s, LEFT_ALT, 0), None);
        assert_eq!(s.wait(), Some(AFTER + EARLY));
        // Held keys repeat: that doesn't start it over.
        assert_eq!(down(&mut s, LEFT_ALT, 250), None);
        assert_eq!(s.tick(true, ms(274)), None);
        assert_eq!(s.tick(true, ms(275)), Some(true));
        assert_eq!(down(&mut s, LEFT_ALT, 300), None);
        assert_eq!(s.tick(true, ms(525)), None);
        assert_eq!(s.key(LEFT_ALT, false, false, false, false, ms(600)), Some(false));
        assert_eq!(s.wait(), None);
    }
    #[test]
    fn a_tap_or_alt_with_another_key_never_hides() {
        let mut s = SeeThrough::default();
        down(&mut s, LEFT_ALT, 0);
        assert_eq!(s.key(LEFT_ALT, false, false, false, false, ms(100)), None);
        assert_eq!((s.wait(), s.tick(true, ms(900))), (None, None));
        down(&mut s, LEFT_ALT, 1000);
        assert_eq!(down(&mut s, D, 1100), None, "Alt + D checks a price");
        assert_eq!(s.key(D, false, false, true, false, ms(1150)), None);
        assert_eq!((s.wait(), s.tick(true, ms(2000))), (None, None));
    }
    #[test]
    fn another_key_shows_it_again() {
        let mut s = SeeThrough::default();
        down(&mut s, LEFT_ALT, 0);
        s.tick(true, ms(275));
        assert_eq!(down(&mut s, D, 400), Some(false));
        assert_eq!(down(&mut s, D, 430), None);
    }
    #[test]
    fn ctrl_shift_the_right_alt_and_our_own_keys_do_not_count() {
        let mut s = SeeThrough::default();
        assert_eq!(s.key(LEFT_ALT, true, false, true, true, ms(0)), None);
        assert_eq!(s.wait(), None);
        assert_eq!(down(&mut s, 0xA5, 0), None);
        assert_eq!(s.wait(), None);
        assert_eq!(s.key(LEFT_ALT, true, true, true, false, ms(0)), None);
        assert_eq!(s.wait(), None);
        // An item copy lets go of a held Alt and presses it again: nothing changes.
        down(&mut s, LEFT_ALT, 0);
        s.tick(true, ms(275));
        assert_eq!(s.key(LEFT_ALT, false, true, false, false, ms(300)), None);
    }
    #[test]
    fn nothing_leaves_it_hidden() {
        for lost in [false, true] {
            let mut s = SeeThrough::default();
            down(&mut s, LEFT_ALT, 0);
            s.tick(true, ms(275));
            // Another program or the overlay came to the front; or the release went unseen.
            assert_eq!(if lost { s.tick(false, ms(525)) } else { s.show() }, Some(false));
            assert_eq!(s.wait(), None);
        }
        let mut s = SeeThrough::default();
        down(&mut s, LEFT_ALT, 0);
        assert_eq!(s.show(), None, "gone before it hid anything");
        assert_eq!(s.tick(true, ms(275)), None);
    }
}
