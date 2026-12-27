//! What a press of Escape or of the overlay's own key means at that moment: open, shut, stay shut, or nothing.
//!
//! Only the answer is here, with no Windows and no clock, so a fault is a list of presses in a test below. What is done
//! for it is `crates/app/src/platform.rs`'s. How a press is told from a key still held: `quick.rs`.
//!
//! For now the app still goes by its own older code, asks here as well, and logs "two answers" where they differ.
use crate::answers::Opening;
use crate::quick::before;

/// What the app knows as the key comes. All times are Windows' ticks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Known {
    /// The overlay is open.
    pub open: bool,
    /// But Windows left the game the keyboard.
    pub kept: bool,
    /// It is on its way out, and nobody has the front yet.
    pub leaving: bool,
    /// The newest opening is for the overlay's own key.
    pub own_opens: bool,
    /// When the key that opens it with an item was pressed.
    pub check_at: Option<u32>,
    /// When the overlay came to the front for that key, or for its own.
    pub check_front: Option<u32>,
    pub own_front: Option<u32>,
    /// When the overlay's thread heard that it has the keyboard. 0: not yet.
    pub knows: u32,
}
impl Known {
    /// The overlay had the front at `at`, and its thread had yet to hear of it: it can't act on the key itself.
    pub fn unaware(&self, at: u32) -> bool { self.open && !self.kept && (self.knows == 0 || !before(self.knows, at)) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Escape {
    /// The game's, or the overlay's thread hears it.
    NotOurs,
    /// For the check on its way: it doesn't open.
    CheckStaysShut,
    /// For the check that came to the front only after the press.
    CheckShuts,
    /// The same two, for the overlay's own key.
    OwnStaysShut,
    OwnShuts,
    /// The overlay is open, and its thread doesn't know yet.
    ShutsUnaware,
}
/// Escape went down at `at`. The opening it was for is over.
pub fn escape(known: &Known, opening: &mut Opening, at: u32) -> Escape {
    let came_after = |front: Option<u32>| known.open && front.is_some_and(|front| before(at, front));
    let check = known.check_at.is_some();
    if check && !known.open && opening.end() { Escape::CheckStaysShut }
    else if check && came_after(known.check_front) { Escape::CheckShuts }
    else if known.own_opens && !known.open && opening.end() { Escape::OwnStaysShut }
    else if came_after(known.own_front) { Escape::OwnShuts }
    else if known.unaware(at) { Escape::ShutsUnaware }
    else { Escape::NotOurs }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Own { Shuts, /** Pressed again before the overlay was there. */ StaysShut, Opens }
/// The overlay's own key was pressed anew. On its way out the overlay counts as shut: the press opens it again.
pub fn own_key(known: &Known, opening: &mut Opening) -> Own {
    let open = known.open && !known.leaving;
    if open { Own::Shuts } else if known.own_opens && opening.end() { Own::StaysShut } else { Own::Opens }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// The app as far as these two keys go. The game is in front, unless the overlay is.
    #[derive(Default)]
    struct App { known: Known, opening: Opening, n: u32, own: bool }
    impl App {
        fn at(at: u32) -> Duration { Duration::from_millis(at.into()) }
        fn asks(&mut self, own: bool, at: u32) { self.n = self.opening.ask(true, false, App::at(at)); (self.own, self.known.own_opens) = (own, own) }
        /// The key of a price check.
        fn check(&mut self, at: u32) { self.known.check_at = Some(at); self.asks(false, at) }
        fn own(&mut self, at: u32) -> Own {
            self.known.check_at = None;
            let means = own_key(&self.known, &mut self.opening);
            if self.known.leaving { (self.known.leaving, self.known.open) = (false, false) }
            match means { Own::Shuts => self.shuts(), Own::StaysShut => {} Own::Opens => self.asks(true, at) }
            means
        }
        /// Its thread answered, and it has the front.
        fn front(&mut self, at: u32) -> bool {
            if self.opening.answered(self.n, App::at(at)).is_none() { return false }
            let (own, check) = if self.own { (Some(at), None) } else { (None, Some(at)) };
            self.known = Known { open: true, own_opens: false, own_front: own, check_front: check, knows: 0, ..self.known };
            true
        }
        fn escape(&mut self, at: u32) -> Escape {
            let means = escape(&self.known, &mut self.opening, at);
            if matches!(means, Escape::CheckShuts | Escape::OwnShuts | Escape::ShutsUnaware) { self.shuts() }
            means
        }
        fn shuts(&mut self) { self.known.leaving = true }
        /// Windows says the game has the front.
        fn gone(&mut self) { (self.known.leaving, self.known.open) = (false, false) }
    }

    /// 88a54285e, 4fc585fd0: the key right after an Escape was taken for one that shuts, and got lost.
    #[test]
    fn the_key_right_after_escape_opens_again() {
        let mut a = App::default();
        assert_eq!(a.own(1000), Own::Opens);
        assert!(a.front(1040));
        assert_eq!(a.escape(1100), Escape::ShutsUnaware, "its thread is at a picture");
        assert_eq!(a.own(1130), Own::Opens, "the game hasn't got the front yet");
        assert!(a.front(1170));
        a.known.knows = 1180;
        assert_eq!(a.escape(1300), Escape::NotOurs, "its thread hears that one itself");
    }
    /// 0f9e2fb1a: the check opened after an Escape that was meant for it.
    #[test]
    fn escape_right_after_the_checks_key_keeps_it_shut() {
        let mut a = App::default();
        a.check(1000);
        assert_eq!(a.escape(1016), Escape::CheckStaysShut);
        assert!(!a.front(1050), "nothing opens for it later");
        // Pressed before it was in front, told only after.
        a.check(2000);
        assert!(a.front(2060));
        assert_eq!(a.escape(2050), Escape::CheckShuts);
        a.gone();
        assert_eq!(a.escape(2200), Escape::NotOurs, "playing: the game's menu");
    }
    /// a2d2736ad, 49b92737c: of quick presses each counts.
    #[test]
    fn quick_presses_open_and_shut_in_turn() {
        let mut a = App::default();
        assert_eq!((a.own(1000), a.own(1050), a.own(1100)), (Own::Opens, Own::StaysShut, Own::Opens));
        assert!(a.front(1130));
        assert_eq!((a.own(1150), a.own(1200)), (Own::Shuts, Own::Opens));
        assert_eq!(a.escape(1210), Escape::OwnStaysShut);
        assert!(!a.front(1250));
        assert_eq!(a.own(1300), Own::Opens);
        assert!(a.front(1340));
        assert_eq!(a.escape(1330), Escape::OwnShuts);
    }
    /// 4cb80f9ad: Windows left the game the keyboard, so Escape comes as a hotkey of its own (`front::Escape`).
    #[test]
    fn over_the_game_without_the_keyboard_escape_is_told_elsewhere() {
        let mut a = App::default();
        a.check(1000);
        a.front(1040);
        a.known.kept = true;
        assert_eq!(a.escape(1200), Escape::NotOurs);
    }

    /// The app's own code of 27 December 2026, line by line (`own_key_told`, `own_key_pressed`), until this takes its place.
    fn escape_as_it_was(s: &Known, o: &mut Opening, at: u32) -> Escape {
        let since = crate::quick::escape_after(s.check_at, at);
        let after = since.is_some();
        let own_opening_ends = |o: &mut Opening| !(!(s.own_opens && !s.open) || !o.end());
        if after && (!s.open && o.end()) { return Escape::CheckStaysShut }
        if after && (s.open && s.check_front.is_some_and(|front| before(at, front))) { return Escape::CheckShuts }
        if own_opening_ends(o) { return Escape::OwnStaysShut }
        if s.open && s.own_front.is_some_and(|front| before(at, front)) { return Escape::OwnShuts }
        if s.open && !s.kept && match s.knows { 0 => true, knows => !before(knows, at) } { return Escape::ShutsUnaware }
        Escape::NotOurs
    }
    fn own_as_it_was(s: &Known, o: &mut Opening) -> Own {
        let mut s = *s;
        if std::mem::take(&mut s.leaving) && std::mem::take(&mut s.open) {}
        if s.open { return Own::Shuts }
        if !(!(s.own_opens && !s.open) || !o.end()) { return Own::StaysShut }
        Own::Opens
    }
    /// Every mix of what the app can know, with an opening in each of its states: the same answer, and the opening left
    /// the same.
    #[test]
    fn the_same_answers_as_the_app_gives() {
        let (t, ms) = (1000u32, Duration::from_millis);
        let mut openings = vec![Opening::new()];
        for end in 0..5 {
            let mut o = Opening::new();
            let n = o.ask(true, end == 4, ms(900));
            match end { 1 => { o.answered(n, ms(950)); } 2 => { o.end(); } 3 => { o.let_go(ms(960)); } _ => {} }
            openings.push(o);
        }
        let times = [None, Some(t - 40), Some(t), Some(t + 40), Some(t.wrapping_sub(u32::MAX / 2))];
        let mut seen = 0;
        for bits in 0..16u32 { for check_at in times { for check_front in times { for own_front in times { for knows in [0, t - 40, t, t + 40] { for o in &openings {
            let on = |n: u32| bits >> n & 1 == 1;
            let k = Known { open: on(0), kept: on(1), leaving: on(2), own_opens: on(3), check_at, check_front, own_front, knows };
            let (mut a, mut b) = (o.clone(), o.clone());
            assert_eq!(escape(&k, &mut a, t), escape_as_it_was(&k, &mut b, t), "{k:?} {o:?}");
            assert_eq!(a, b, "{k:?}");
            let (mut a, mut b) = (o.clone(), o.clone());
            assert_eq!(own_key(&k, &mut a), own_as_it_was(&k, &mut b), "{k:?} {o:?}");
            assert_eq!(a, b, "{k:?}");
            seen += 1;
        } } } } } }
        assert_eq!(seen, 16 * 5 * 5 * 5 * 4 * 6);
    }
}
