//! Whether the app still has right who is in front. Windows tells it with an
//! event for each change, but one can come before the window it names is really
//! in front, with none after it: the hotkeys then stay off with the game there.
use std::time::Duration;

/// Who Windows says is in front.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front { Game, /** The overlay, or a window that belongs to it. */ Ours, Other, Nobody }

/// What the app goes by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    /// The game is in front, so the hotkeys are on.
    pub game: bool,
    pub open: bool,
    /// The overlay is open, but Windows left the game in front.
    pub kept: bool,
    /// The overlay has the keyboard for a box on the dock.
    pub typing: bool,
}

/// Whether a change was missed. Nobody in front is no change: the last one has it still.
pub fn missed(front: Front, seen: Seen) -> bool {
    match front {
        Front::Game => !seen.game && !seen.kept,
        Front::Ours => !seen.open && !seen.typing,
        Front::Other => seen.game || seen.open || seen.typing,
        Front::Nobody => false,
    }
}

/// An event names the game as in front. True: that's nothing new, the overlay stays open
/// over it. `kept`: Windows refused the overlay the front, so the game never lost it, and
/// says so with one more event. `asked`: the game was asked to the front since the overlay
/// opened, by its key, Escape or a line on its way there: that shuts it.
pub fn told_again(kept: bool, asked: bool) -> bool { kept && !asked }

/// Windows refused the overlay the front though its key asked for it: it is asked again a few times, for a moment only.
/// Not once the player has pressed another key, or that one anew: those are the game's.
#[derive(Debug, Default)]
pub struct Again { at: Duration, /** The hotkey's own, till they are let go. */ keys: Vec<u16>, quiet: bool, tries: usize }
/// Between the tries, in ms: 150 in all.
const TRIES: [u32; 4] = [30, 30, 40, 50];
/// The game has 500 ms to copy, the overlay `answers::LATE` to open, and then come the tries.
const FOR: Duration = Duration::from_millis(1400);
impl Again {
    /// A hotkey that opens the overlay was pressed, with these keys.
    pub fn hotkey(&mut self, keys: Vec<u16>, now: Duration) { *self = Again { at: now, keys, quiet: true, tries: 0 } }
    /// A key of the player's, not one this app sent.
    pub fn key(&mut self, vk: u16, down: bool) {
        if !down { self.keys.retain(|k| *k != vk) } else if !self.keys.contains(&vk) { self.quiet = false }
    }
    /// It was refused. Some: ask again in so many ms.
    pub fn refused(&mut self, now: Duration) -> Option<u32> {
        if !self.may(now) { return None }
        let next = TRIES.get(self.tries).copied();
        self.tries += 1;
        next
    }
    pub fn may(&self, now: Duration) -> bool { self.quiet && now.saturating_sub(self.at) < FOR }
    /// An opening of its own: the tries start anew.
    pub fn first(&mut self) { self.tries = 0 }
    /// The next opening is for no hotkey, or a hotkey came that opens nothing.
    pub fn never(&mut self) { *self = Again::default() }
}

/// A window with a title the app looks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named { pub title: String, /** One of the game's own programs has it. */ pub real: bool }

/// The player went to `new`: whether that's the game from now on. A program of the
/// game's comes before any other window of its name (a folder called "Path of Exile").
/// Else the newest one with the same title. With both games open the app stays with
/// the one it has, as today's does.
pub fn follows(old: Option<&Named>, new: &Named) -> bool {
    old.is_none_or(|old| if new.real == old.real { new.title == old.title } else { new.real })
}
/// Found by its title alone. One not in front has to be the game itself, unless the
/// title is the player's own (a game streamed from elsewhere).
pub fn is_one(w: &Named, in_front: bool) -> bool { w.real || in_front || !["Path of Exile", "Path of Exile 2"].contains(&w.title.as_str()) }

/// The mouse on a pinned price check: once it has rested there its clicks and its wheel are
/// the check's. The game keeps the keyboard, so a flask still works with the mouse there.
#[derive(Default)]
pub struct Rest { n: u64, on: bool, over: bool }
impl Rest {
    /// The mouse came or went. Some: say so once the moment is over.
    pub fn mouse(&mut self, on: bool) -> Option<u64> { (self.n, self.on, self.over) = (self.n + 1, on, false); on.then_some(self.n) }
    /// The moment is over: whether the mouse rests there now.
    pub fn rested(&mut self, asked: u64) -> bool { self.over |= self.on && self.n == asked; self.over }
    pub fn takes(&self) -> bool { self.over }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_pinned_check_has_the_mouse_only_while_it_rests_there() {
        let mut r = Rest::default();
        let came = r.mouse(true).unwrap();
        assert!(!r.takes(), "one passing by clicks in the game");
        assert_eq!(r.mouse(false), None);
        let again = r.mouse(true).unwrap();
        assert!(!r.rested(came), "coming back counts anew");
        assert!(r.rested(again) && r.takes());
        r.mouse(false);
        assert!(!r.takes() && !r.rested(again), "gone, clicks are the game's at once");
    }
    #[test]
    fn a_refused_overlay_asks_again_only_while_the_player_presses_nothing() {
        const fn ms(n: u64) -> Duration { Duration::from_millis(n) }
        let (ctrl, d, w) = (0x11, 0x44, 0x57);
        let after = |keys: &[(u16, bool)]| { let mut a = Again::default(); a.hotkey(vec![ctrl, d], ms(5000)); for k in keys { a.key(k.0, k.1) } a };
        let tries = |a: &mut Again| { let (mut now, mut all) = (ms(5270), vec![]); while let Some(n) = a.refused(now) { all.push(n); now += ms(n as u64) } all };
        assert_eq!(tries(&mut after(&[])), [30, 30, 40, 50]);
        assert_eq!(tries(&mut after(&[(d, true), (d, true), (d, false), (ctrl, false)])), [30, 30, 40, 50], "held a moment, then let go");
        assert_eq!(tries(&mut after(&[(w, true)])), [0u32; 0], "the player walks on");
        assert_eq!(tries(&mut after(&[(ctrl, false), (ctrl, true)])), [0u32; 0], "a new press, for the game");
        assert_eq!(tries(&mut after(&[(w, false)])), [30, 30, 40, 50], "one held since before goes up");
        // Halfway through.
        let mut a = after(&[]);
        assert_eq!(a.refused(ms(5270)), Some(30));
        a.key(w, true);
        assert!(!a.may(ms(5300)) && a.refused(ms(5300)).is_none());
        // Not asked for by a key, or by one long ago.
        assert_eq!(Again::default().refused(ms(300)), None);
        assert_eq!(after(&[]).refused(ms(6399)), Some(30));
        assert_eq!(after(&[]).refused(ms(6400)), None);
        let mut a = after(&[]);
        a.never();
        assert_eq!(a.refused(ms(5100)), None);
        // Each opening has its own tries.
        let mut a = after(&[]);
        tries(&mut a);
        a.first();
        assert_eq!(a.refused(ms(5500)), Some(30));
    }
    #[test]
    fn an_overlay_windows_refused_stays_until_the_player_goes_back() {
        assert!(told_again(true, false), "the refusal's own event shuts the overlay it just left open");
        assert!(!told_again(true, true), "its key shuts it");
        assert!(!told_again(false, false), "a click on the game shuts an overlay that had the front");
    }
    const SHUT: Seen = Seen { game: false, open: false, kept: false, typing: false };
    const PLAYING: Seen = Seen { game: true, ..SHUT };
    const OPEN: Seen = Seen { open: true, ..SHUT };

    /// What `on_foreground` makes of an event, in short.
    fn told(front: Front, seen: Seen) -> Seen {
        match front { Front::Game => PLAYING, Front::Ours => OPEN, Front::Other => SHUT, Front::Nobody => seen }
    }

    #[test]
    fn the_same_game_again_is_seen_whatever_the_order() {
        // It closed with a tool open. The new window's only event came with nobody in front yet.
        let seen = told(Front::Nobody, SHUT);
        assert_eq!(seen, SHUT);
        assert!(missed(Front::Game, seen), "the hotkeys stay dead");
        let seen = told(Front::Game, seen);
        assert!(seen.game && !missed(Front::Game, seen));
        // Its event came while the last program was still in front.
        assert!(missed(Front::Game, told(Front::Other, SHUT)));
    }

    #[test]
    fn the_games_own_window_is_the_one_in_both_games() {
        for title in ["Path of Exile", "Path of Exile 2"] {
            let (game, folder) = (Named { title: title.into(), real: true }, Named { title: title.into(), real: false });
            assert!(is_one(&game, false) && !is_one(&folder, false) && is_one(&folder, true));
            assert!(follows(None, &folder) && follows(Some(&folder), &game) && !follows(Some(&game), &folder));
            // Started twice.
            assert!(follows(Some(&game), &game.clone()));
        }
        let of = |title: &str, real| Named { title: title.into(), real };
        assert!(!follows(Some(&of("Path of Exile", true)), &of("Path of Exile 2", true)) && !follows(Some(&of("Path of Exile 2", true)), &of("Path of Exile", true)));
        assert!(is_one(&of("Path of Exile on GeForce NOW", false), false));
    }

    #[test]
    fn nothing_is_done_twice() {
        for (front, seen) in [(Front::Game, PLAYING), (Front::Ours, OPEN), (Front::Ours, Seen { typing: true, ..SHUT }), (Front::Other, SHUT),
            // Windows refused the overlay the front: it stays open over the game.
            (Front::Game, Seen { kept: true, ..OPEN }),
            // The hotkeys stay on, the way back from there.
            (Front::Nobody, PLAYING), (Front::Nobody, OPEN), (Front::Nobody, SHUT)] { assert!(!missed(front, seen), "{front:?} {seen:?}") }
    }

    #[test]
    fn any_other_missed_change_is_seen() {
        for (front, seen) in [(Front::Other, PLAYING), (Front::Other, OPEN), (Front::Other, Seen { typing: true, ..SHUT }), (Front::Ours, PLAYING), (Front::Game, OPEN)] { assert!(missed(front, seen), "{front:?} {seen:?}") }
    }
}
