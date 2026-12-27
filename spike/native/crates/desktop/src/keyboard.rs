//! Who has the keyboard once Windows tells of another window in front: the game, the overlay, a box on the dock, or none
//! of them. And with that whether the hotkeys are on.
//!
//! Only the answer is here, with no Windows, so a fault is a list of windows in a test below. What is done for it is
//! `on_foreground`'s, in `crates/app/src/platform.rs`. The same in both games: the game's window is all that counts.
use crate::front::{Front, Seen, told_again};

/// What there is to know as Windows tells of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    pub front: Front,
    /// With [`Front::Ours`]: the overlay's own window, not one beside it.
    pub overlay: bool,
    /// A box on the dock has asked for the keyboard.
    pub boxed: bool,
    /// The game was asked to the front since the overlay opened.
    pub asked: bool,
    /// The overlay or the game was given the front, and has yet to take it.
    pub coming: bool,
    /// The game is minimised.
    pub minimised: bool,
}

/// What the app goes by from now on. None: all stays as it was, also an overlay without the keyboard.
pub fn turn(seen: Seen, now: Moment) -> Option<Seen> {
    match now.front {
        // Windows tells of the game once more right after it refused the overlay.
        Front::Game if told_again(seen.kept, now.asked) => None,
        // This is about the one before.
        Front::Nobody if now.coming => None,
        // The game was the last, and stays that until a window has it: its hotkeys are the way back.
        Front::Nobody if (seen.game || seen.kept) && !now.minimised => None,
        Front::Game => Some(Seen { game: true, ..Seen::default() }),
        // For a box on the dock: that doesn't open the overlay.
        Front::Ours if now.overlay && now.boxed && !seen.open => Some(Seen { typing: true, ..Seen::default() }),
        Front::Ours => Some(Seen { open: true, ..Seen::default() }),
        Front::Other | Front::Nobody => Some(Seen::default()),
    }
}

/// Whether the rest of the app hears of it. Not of a box on the dock: for it the game was in front all along.
pub fn is_told(was: Seen, is: Seen) -> bool { !(is.typing || was.typing && is.game) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::front::missed;

    const NOW: Moment = Moment { front: Front::Nobody, overlay: false, boxed: false, asked: false, coming: false, minimised: false };
    const GAME: Moment = Moment { front: Front::Game, ..NOW };
    const OVERLAY: Moment = Moment { front: Front::Ours, overlay: true, ..NOW };
    const TOOL: Moment = Moment { front: Front::Ours, ..NOW };
    const OTHER: Moment = Moment { front: Front::Other, ..NOW };
    const SHUT: Seen = Seen { game: false, open: false, kept: false, typing: false };
    const PLAYING: Seen = Seen { game: true, ..SHUT };
    const OPEN: Seen = Seen { open: true, ..SHUT };
    const KEPT: Seen = Seen { kept: true, ..OPEN };
    const TYPING: Seen = Seen { typing: true, ..SHUT };

    /// One window after another, and what the app goes by after each.
    fn story(from: Seen, windows: &[(Moment, Seen)]) {
        let mut seen = from;
        for (i, (now, then)) in windows.iter().enumerate() {
            seen = turn(seen, *now).unwrap_or(seen);
            assert_eq!(seen, *then, "window {i}: {now:?}");
        }
    }

    #[test]
    fn from_the_game_to_the_overlay_and_back() {
        story(PLAYING, &[(OVERLAY, OPEN), (TOOL, OPEN), (OVERLAY, OPEN), (GAME, PLAYING), (OTHER, SHUT), (GAME, PLAYING)]);
        // A click from the game into a tool's window opens it too.
        story(PLAYING, &[(TOOL, OPEN), (OTHER, SHUT)]);
    }
    #[test]
    fn hotkeys_stay_on_with_nobody_in_front_after_the_game() {
        story(PLAYING, &[(NOW, PLAYING), (NOW, PLAYING), (GAME, PLAYING)]);
        story(PLAYING, &[(Moment { minimised: true, ..NOW }, SHUT)]);
        // After the overlay it was the overlay's.
        story(OPEN, &[(NOW, SHUT)]);
        // On its way from one to the other nobody has it for a moment.
        for seen in [PLAYING, OPEN, SHUT] { story(seen, &[(Moment { coming: true, minimised: true, ..NOW }, seen)]) }
    }
    #[test]
    fn an_overlay_windows_refused_the_front_stays_open_over_the_game() {
        story(KEPT, &[(GAME, KEPT), (NOW, KEPT), (GAME, KEPT), (OVERLAY, OPEN)]);
        story(KEPT, &[(Moment { asked: true, ..GAME }, PLAYING)]);
        story(KEPT, &[(OTHER, SHUT)]);
        story(KEPT, &[(TOOL, OPEN), (GAME, PLAYING)]);
    }
    #[test]
    fn a_box_on_the_dock_has_the_keyboard_and_the_overlay_stays_shut() {
        let boxed = Moment { boxed: true, ..OVERLAY };
        story(PLAYING, &[(boxed, TYPING), (boxed, TYPING), (GAME, PLAYING)]);
        story(PLAYING, &[(boxed, TYPING), (OVERLAY, OPEN)]);
        story(PLAYING, &[(boxed, TYPING), (OTHER, SHUT)]);
        // The overlay is open already: so it stays.
        story(OPEN, &[(boxed, OPEN)]);
        assert!(!is_told(PLAYING, TYPING) && !is_told(TYPING, PLAYING), "for the app the game was in front all along");
        assert!(is_told(TYPING, SHUT) && is_told(TYPING, OPEN) && is_told(PLAYING, OPEN) && is_told(OPEN, PLAYING));
    }
    /// What `look_front` finds amiss is put right by one more look, and then nothing is.
    #[test]
    fn a_change_nobody_told_of_is_put_right_at_once() {
        for seen in [SHUT, PLAYING, OPEN, KEPT, TYPING] {
            for now in [GAME, OVERLAY, TOOL, OTHER, NOW] {
                if !missed(now.front, seen) { continue }
                let then = turn(seen, now).unwrap_or(seen);
                assert!(then != seen && !missed(now.front, then), "{seen:?} {now:?} {then:?}");
            }
        }
    }
}
