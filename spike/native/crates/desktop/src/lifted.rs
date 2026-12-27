//! The keys held for a copy. The game copies nothing on Ctrl + Alt + C, and it may look at the keys only when it gets
//! to the C, a picture or more after it was sent. So the left Alt the player holds goes up and our Ctrl stays down
//! until the copy has ended. Which keys the player's own hand has down is told apart from what Windows counts as down.
use std::time::Duration;

/// The game has answered by now, or has nothing under the mouse: Ctrl isn't held for longer, as a click would be Ctrl + click.
pub const ANSWERS: Duration = Duration::from_millis(150);

/// For how long the game had its chance, as seen by an app that looks every few ms. A longer gap between two looks was a
/// stall, of ours or of the whole PC: the game may have stood still too, so it counts as a short one.
#[derive(Clone, Copy, Debug)]
pub struct Waited { from: Duration, last: Duration, sum: Duration }
impl Waited {
    const LOOK: Duration = Duration::from_millis(40);
    /// Nobody waits for longer than this, stalls and all.
    const MOST: Duration = Duration::from_millis(1500);
    pub fn from(now: Duration) -> Waited { Waited { from: now, last: now, sum: Duration::ZERO } }
    pub fn till(&mut self, now: Duration) -> Duration {
        self.sum += now.saturating_sub(self.last).min(Self::LOOK);
        self.last = now;
        let all = now.saturating_sub(self.from);
        if all >= Self::MOST { all } else { self.sum }
    }
}

/// How the copy ended for the left Alt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End { /** It never went up. */ Untouched, /** It's to be pressed again. */ Press, /** The player let go. */ LetGo, /** The player pressed it anew. */ Anew, /** Another program was or is in front. */ Away, /** The overlay opens for it, or may. */ Opens, /** Another of our keys let go of it. */ Taken, /** Windows didn't let it go up. */ Refused }
impl End {
    pub fn say(self) -> &'static str {
        match self {
            End::Untouched => "left Alt wasn't let go",
            End::Press => "left Alt was let go and pressed again",
            End::LetGo => "left Alt was let go and not pressed again: the player let go too",
            End::Anew => "left Alt was let go and not pressed again: the player pressed it anew",
            End::Away => "left Alt was let go and not pressed again: the game wasn't in front all along",
            End::Opens => "left Alt was let go and not pressed again: it opens the overlay",
            End::Taken => "left Alt was let go and not pressed again: another hotkey was pressed",
            End::Refused => "Windows didn't let left Alt go up",
        }
    }
}

#[derive(Debug, Default)]
pub struct Lifted {
    /// Up for Windows by us, and held by the player.
    up: bool,
    /// Why it won't be pressed again. None with `up`: it still may.
    why: Option<End>,
    /// The player has it down.
    held: bool,
    /// Our press was sent and hasn't come by yet.
    sent: bool,
    /// We pressed it again, and the player's release hasn't been heard since.
    again: bool,
    /// Ctrl is down by us, for so long.
    ctrl: Option<Waited>,
    /// The copy's keys are being handed over, and whose Ctrl is by now.
    sending: Option<Sending>,
}
/// `Up`: let go of while our keys go out, maybe before our Ctrl went down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sending { Ours, Theirs, Up }
impl Lifted {
    /// A copy begins, with none under way. An Alt still up from the last one stays the player's.
    pub fn begins(&mut self) { self.why = None }
    /// About to go up, with the player holding it.
    pub fn alt_up(&mut self) { (self.up, self.held, self.why, self.sent, self.again) = (true, true, None, false, false) }
    /// Windows counts it as up, and the player holds it.
    pub fn is_up(&self) -> bool { self.up }
    /// A left Alt came by. True: our own press came after the player let go, so it has to go up again.
    pub fn alt(&mut self, down: bool, ours: bool) -> bool {
        if ours { return down && std::mem::take(&mut self.sent) && !self.held }
        self.held = down;
        if std::mem::take(&mut self.up) { self.why = Some(if down { End::Anew } else { End::LetGo }) }
        false
    }
    /// The player's release, told a second way that comes late: Windows may have dropped the first. True: if Windows
    /// has it down all the same, that is our press, and it goes up.
    pub fn alt_let_go(&mut self) -> bool { self.alt(false, false); std::mem::take(&mut self.again) }
    /// It stays up, and nothing more is known of it.
    pub fn forget(&mut self, why: End) { if std::mem::take(&mut self.up) { self.why = Some(why) } }
    /// The copy has ended. `opens`: the overlay does for it, or may.
    pub fn ends(&mut self, in_game: bool, opens: bool) -> End {
        if !self.up { return self.why.take().unwrap_or(End::Untouched) }
        if !in_game { self.up = false; return End::Away }
        // Still held and up: the keys beside it are the app's until the player lets go.
        if opens { return End::Opens }
        (self.up, self.sent, self.again) = (false, true, true);
        End::Press
    }
    /// Someone has to hear the keys: whether the player lets go, before our press or right as it comes.
    pub fn listens(&self) -> bool { self.up || self.sent || self.ctrl.is_some() }
    pub fn ctrl_down(&mut self, now: Duration) { self.ctrl = Some(Waited::from(now)) }
    pub fn has_ctrl(&self) -> bool { self.ctrl.is_some() }
    /// The player pressed that very key: it's theirs now.
    pub fn ctrl_theirs(&mut self) { self.ctrl = None; if let Some(s) = &mut self.sending { *s = Sending::Theirs } }
    /// And let go of it. Ours may go down only after that, and nobody would hold it.
    pub fn ctrl_let_go(&mut self) { if self.sending == Some(Sending::Theirs) { self.sending = Some(Sending::Up) } }
    /// True: it's to go up now.
    pub fn ctrl_ends(&mut self) -> bool {
        let is = self.ctrl.take().is_some();
        if is && let Some(s) = &mut self.sending { *s = Sending::Up }
        is
    }
    /// The copy's keys go out: another key of the player's may come by before all of them did.
    pub fn sends(&mut self) { self.sending = Some(Sending::Ours) }
    /// They're out. True: our Ctrl has to go up once more, or it would stay down.
    pub fn sent(&mut self) -> bool { self.sending.take() == Some(Sending::Up) }
    pub fn ctrl_due(&mut self, now: Duration) -> bool { self.ctrl.as_mut().is_some_and(|w| w.till(now) >= ANSWERS) }
}

#[cfg(test)]
mod tests {
    use super::*;
    const T: Duration = Duration::from_millis(1000);
    fn up() -> Lifted { let mut l = Lifted::default(); l.alt_up(); l }
    #[test]
    fn a_key_while_the_copys_keys_go_out_leaves_no_ctrl_down() {
        let mut l = Lifted::default();
        l.ctrl_down(T);
        l.sends();
        // It lets go of a Ctrl that has yet to go down.
        assert!(l.ctrl_ends() && l.sent() && !l.has_ctrl() && !l.sent());
        // The player's own Ctrl since then stays theirs.
        l.ctrl_down(T);
        l.sends();
        l.ctrl_ends();
        l.ctrl_theirs();
        assert!(!l.sent());
        // And with nothing in between it stays till the copy ends.
        l.ctrl_down(T);
        l.sends();
        assert!(!l.sent() && l.ctrl_ends() && !l.sent());
    }
    #[test]
    fn a_whole_tap_of_ctrl_while_the_copys_keys_go_out_leaves_none_down() {
        let sending = || { let mut l = Lifted::default(); l.ctrl_down(T); l.sends(); l };
        let mut l = sending();
        l.ctrl_theirs();
        l.ctrl_let_go();
        assert!(l.sent() && !l.has_ctrl() && !l.sent());
        // Down again, it's the player's.
        let mut l = sending();
        l.ctrl_theirs();
        l.ctrl_let_go();
        l.ctrl_theirs();
        assert!(!l.sent());
        // The end of a press from before our keys takes nothing from the copy.
        let mut l = sending();
        l.ctrl_let_go();
        assert!(!l.sent() && l.has_ctrl());
        // Once they're out, the player's own release does it.
        let mut l = sending();
        l.sent();
        l.ctrl_theirs();
        l.ctrl_let_go();
        assert!(!l.sent());
    }
    #[test]
    fn alt_held_all_along_is_pressed_again_once() {
        let mut l = up();
        assert!(l.is_up() && l.listens());
        // Our own release comes by.
        assert!(!l.alt(false, true) && l.is_up());
        assert_eq!(l.ends(true, false), End::Press);
        assert!(!l.is_up() && l.listens(), "until our press came by");
        assert!(!l.alt(true, true) && !l.listens());
        assert_eq!(l.ends(true, false), End::Untouched);
    }
    #[test]
    fn let_go_during_the_copy_it_stays_up() {
        let mut l = up();
        assert!(!l.alt(false, false) && !l.is_up());
        assert_eq!(l.ends(true, false), End::LetGo);
        assert!(!l.listens());
        // And pressed anew it's down already.
        let mut l = up();
        l.alt(false, false);
        l.alt(true, false);
        assert_eq!(l.ends(true, false), End::LetGo);
        let mut l = up();
        l.alt(true, false);
        assert_eq!(l.ends(true, false), End::Anew);
    }
    #[test]
    fn let_go_right_before_our_press_comes_by_it_goes_up_again() {
        let mut l = up();
        assert_eq!(l.ends(true, false), End::Press);
        assert!(!l.alt(false, false));
        assert!(l.alt(true, true), "or it would be stuck");
        assert!(!l.alt(true, true) && !l.listens());
        // After it, the player's own release does it.
        let mut l = up();
        l.ends(true, false);
        assert!(!l.alt(true, true) && !l.alt(false, false));
    }
    #[test]
    fn a_release_heard_only_the_second_way_leaves_nothing_down() {
        let mut l = up();
        assert!(!l.alt_let_go() && !l.is_up());
        assert_eq!(l.ends(true, false), End::LetGo);
        let mut l = up();
        l.ends(true, false);
        l.alt(true, true);
        assert!(l.alt_let_go() && !l.alt_let_go(), "after our press: once");
        // Nothing of it is told of a later copy.
        let mut l = up();
        l.ends(true, true);
        l.alt(false, false);
        l.begins();
        assert_eq!(l.ends(true, false), End::Untouched);
    }
    #[test]
    fn elsewhere_or_with_the_overlay_opening_it_stays_up() {
        let mut l = up();
        assert_eq!((l.ends(false, false), l.is_up()), (End::Away, false));
        let mut l = up();
        l.forget(End::Away);
        assert_eq!((l.ends(true, false), l.is_up()), (End::Away, false), "back in the game by then");
        let mut l = up();
        assert_eq!((l.ends(true, true), l.is_up()), (End::Opens, true), "the keys beside it stay ours while it's held");
        l.alt(false, false);
        assert!(!l.is_up() && !l.listens());
        // The next copy starts anew.
        l.alt_up();
        assert_eq!(l.ends(true, false), End::Press);
    }
    #[test]
    fn a_stall_isnt_time_the_game_had() {
        let ms = Duration::from_millis;
        let mut w = Waited::from(T);
        assert_eq!((w.till(T + ms(10)), w.till(T + ms(26))), (ms(10), ms(26)));
        assert_eq!(w.till(T + ms(426)), ms(66), "400 ms without a look");
        assert_eq!(w.till(T + ms(436)), ms(76));
        assert!(w.till(T + ms(1500)) >= ms(1500), "and never for longer than that");
    }
    #[test]
    fn our_ctrl_ends_once_and_is_never_taken_from_the_player() {
        let mut l = Lifted::default();
        assert!(!l.ctrl_ends());
        l.ctrl_down(T);
        assert!(l.listens());
        for n in 1..15 { assert!(!l.ctrl_due(T + Duration::from_millis(n * 10))) }
        assert!(l.ctrl_due(T + ANSWERS));
        assert!(l.ctrl_ends() && !l.ctrl_ends() && !l.listens());
        l.ctrl_down(T);
        l.ctrl_theirs();
        assert!(!l.ctrl_ends());
    }
}
