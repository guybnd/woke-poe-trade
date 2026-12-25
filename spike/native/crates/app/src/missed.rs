//! A key for the hovered item that has nothing to work on: what the player is
//! told, in today's words, without any page.
use woke_core::GameData;
use woke_core::parser::plate_name;
use woke_settings::keys;

pub const NO_ITEM: &str = "No item under the mouse. Hover over an item and try again.";
const NO_TEXT: &str = "The game gave no item text for what is under the mouse.";
pub const NO_PAGE: &str = "Woke can't read this item yet, so it can't find its page.";

#[derive(Debug, PartialEq)]
pub enum Missed { Note(&'static str), /** The last check comes back. */ Last, Nothing }
/// Nothing was under the mouse. `last`: there's a check to bring back; `open`: something is up already.
pub fn missed(target: &str, last: bool, open: bool) -> Missed {
    match target {
        keys::PRICE_CHECK if last => if open { Missed::Nothing } else { Missed::Last },
        keys::FILTER_RULE => Missed::Note(NO_TEXT),
        _ => Missed::Note(NO_ITEM),
    }
}

/// The keys that open the item's page on a site (item-check/hotkeyable-actions.ts).
const SITES: [&str; 3] = ["open-wiki", "open-poedb", "open-craft-of-exile"];
/// A key for a site, on a copy that names no page there. While the data is being read, the page judges.
pub fn pageless(target: &str, data: Option<&GameData>, copy: &str) -> bool {
    SITES.contains(&target) && data.is_some_and(|d| woke_core::parse(d, copy).is_err()) && plate_name(copy).is_none()
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_core::Game;

    #[test]
    fn a_key_over_nothing_says_so_or_brings_the_last_check_back() {
        assert_eq!(missed(keys::PRICE_CHECK, false, false), Missed::Note(NO_ITEM));
        // The ready note or a copy nobody could read is up: still said.
        assert_eq!(missed(keys::PRICE_CHECK, false, true), Missed::Note(NO_ITEM));
        assert_eq!(missed(keys::PRICE_CHECK, true, false), Missed::Last);
        assert_eq!(missed(keys::PRICE_CHECK, true, true), Missed::Nothing);
        for last in [false, true] {
            assert_eq!(missed(keys::FILTER_RULE, last, false), Missed::Note(NO_TEXT));
            for t in ["item-check", "open-wiki", "search-similar", "woke-craft"] { assert_eq!(missed(t, last, last), Missed::Note(NO_ITEM)) }
        }
    }
    #[test]
    fn only_a_copy_without_a_page_is_kept_from_the_tools() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|p| p.join("testing/fixtures").is_dir()).unwrap();
        for (game, real) in [(Game::Poe1, "items/unique-bubonic-trail.txt"), (Game::Poe2, "poe2/BowThreeAugments.txt")] {
            let d = GameData::load(&root.join("renderer/public"), game).unwrap();
            let real = std::fs::read_to_string(root.join("testing/fixtures").join(real)).unwrap();
            let magic = "Item Class: Belts\r\nRarity: Magic\r\nSmouldering Made Up Belt of the Whale\r\n--------\r\nItem Level: 84\r\n";
            for t in SITES {
                assert!(pageless(t, Some(&d), magic), "{game:?} {t}");
                assert!(!pageless(t, None, magic), "the data isn't in yet");
                assert!(!pageless(t, Some(&d), &real));
                assert!(!pageless(t, Some(&d), "Item Class: Belts\r\nRarity: Unique\r\nMade Up Cord\r\nLeather Belt\r\n"), "its page by the name");
            }
            for t in ["item-check", "search-similar", "price-check"] { assert!(!pageless(t, Some(&d), magic)) }
        }
    }
}
