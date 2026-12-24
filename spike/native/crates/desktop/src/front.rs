//! Whether the app still has right who is in front. Windows tells it with an
//! event for each change, but one can come before the window it names is really
//! in front, with none after it: the hotkeys then stay off with the game there.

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

#[cfg(test)]
mod tests {
    use super::*;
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
