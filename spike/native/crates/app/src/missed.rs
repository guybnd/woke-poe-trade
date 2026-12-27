//! A key for the hovered item that has nothing to work on: what the player is
//! told, in today's words, without any page.
use woke_settings::keys;

pub const NO_ITEM: &str = "No item under the mouse. Hover over an item and try again.";
/// Nobody can copy then, the game neither.
pub const HELD: &str = "Another program is using the clipboard. Try again.";
const NO_TEXT: &str = "The game gave no item text for what is under the mouse.";

#[derive(Debug, PartialEq)]
pub enum Missed { Note(&'static str), /** The last check comes back. */ Last, Nothing }
/// No item came. `held`: another program has the clipboard, so nobody knows what is under the mouse. Else nothing
/// was. `last`: there's a check to bring back; `open`: something is up already.
pub fn missed(target: &str, last: bool, open: bool, held: bool) -> Missed {
    match target {
        _ if held => Missed::Note(HELD),
        keys::PRICE_CHECK if last => if open { Missed::Nothing } else { Missed::Last },
        keys::FILTER_RULE => Missed::Note(NO_TEXT),
        _ => Missed::Note(NO_ITEM),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_over_nothing_says_so_or_brings_the_last_check_back() {
        assert_eq!(missed(keys::PRICE_CHECK, false, false, false), Missed::Note(NO_ITEM));
        // The ready note or a copy nobody could read is up: still said.
        assert_eq!(missed(keys::PRICE_CHECK, false, true, false), Missed::Note(NO_ITEM));
        assert_eq!(missed(keys::PRICE_CHECK, true, false, false), Missed::Last);
        assert_eq!(missed(keys::PRICE_CHECK, true, true, false), Missed::Nothing);
        for last in [false, true] {
            assert_eq!(missed(keys::FILTER_RULE, last, false, false), Missed::Note(NO_TEXT));
            for t in ["item-check", "open-wiki", "search-similar", "woke-craft"] { assert_eq!(missed(t, last, last, false), Missed::Note(NO_ITEM)) }
        }
    }
}
