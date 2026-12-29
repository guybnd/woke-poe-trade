//! Reads the text the game copies for an item (TypeScript's parser/).
//!
//! `steps` has the shared steps in PoE 1's order; `poe2` swaps some of them.

pub mod gem_level;
pub mod item;
pub mod meta;
pub mod modifiers;
pub mod mods;
mod patterns;
mod poe2;
pub use poe2::category_name;
pub mod q20;
pub mod stats;
mod steps;

pub use item::ParsedItem;
pub use steps::make_identified_unique;

use crate::data::{Game, GameData};
use std::fmt;

/// Why a copy didn't read. The text is the key today's app shows its message by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// Not an item, or a line that makes no sense.
    Unreadable,
    /// An item the data doesn't have.
    Unknown,
}

impl ParseError {
    pub fn as_str(self) -> &'static str {
        match self {
            ParseError::Unreadable => "item.parse_error",
            ParseError::Unknown => "item.unknown",
        }
    }
}
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
impl std::error::Error for ParseError {}

type Section = Vec<String>;

/// What a step makes of a section.
enum Took {
    /// It was this step's: no other step sees it, and the next step is up.
    Parsed,
    /// Not this one: try the step on the next section.
    Skipped,
    /// The step isn't for this item.
    NotForItem,
}

#[derive(Clone, Copy)]
enum Step {
    Section(fn(&GameData, &[String], &mut ParsedItem) -> Result<Took, ParseError>),
    /// Works on the item, not on a section.
    Item(fn(&GameData, &mut ParsedItem) -> Result<(), ParseError>),
}

/// Reads an item's copy (Ctrl+C or the advanced Ctrl+Alt+C on it in the game).
pub fn parse(data: &GameData, clipboard: &str) -> Result<ParsedItem, ParseError> {
    // 3.30 marks skill and keyword links with a zero-width space, which no stat has.
    let clipboard = clipboard.replace('\u{200B}', "");
    let mut sections = text_to_sections(&clipboard);
    if data.is_poe2() {
        poe2::prepare(&mut sections);
    }
    for section in &mut sections {
        // "Searing Exarch Item" has no section of its own: it's at the end of the
        // last one. (poe.ninja does give it one, which is left empty.)
        while section.last().is_some_and(|l| *l == data.strings.item_eater || *l == data.strings.item_exarch) {
            section.pop();
        }
    }
    sections.retain(|section| !section.is_empty());

    if sections.first().ok_or(ParseError::Unreadable)?.get(2).is_some_and(|l| l == data.strings.cannot_use_item) {
        // The class and rarity lines go to the section with the name.
        let mut first = sections.remove(0);
        first.pop();
        let second = sections.first_mut().ok_or(ParseError::Unreadable)?;
        first.append(second);
        *second = first;
    }
    let mut item = steps::parse_name_plate(data, &sections.remove(0))?;
    item.raw_text = clipboard;

    let steps: &[Step] = match data.game {
        Game::Poe1 => steps::POE1,
        Game::Poe2 => poe2::POE2,
    };
    for step in steps {
        match step {
            Step::Item(step) => step(data, &mut item)?,
            Step::Section(step) => {
                for i in 0..sections.len() {
                    match step(data, &sections[i], &mut item)? {
                        Took::Parsed => {
                            sections.remove(i);
                            break;
                        }
                        Took::Skipped => {}
                        Took::NotForItem => break,
                    }
                }
            }
        }
    }
    item.mods_lost = steps::mods_lost(data, &sections, &item);
    Ok(item)
}

fn text_to_sections(text: &str) -> Vec<Section> {
    let mut sections = vec![Section::new()];
    // A line break at the end makes no line of its own.
    for line in text.split_inclusive('\n') {
        let line = line.strip_suffix('\n').map_or(line, |l| l.strip_suffix('\r').unwrap_or(l));
        if line == "--------" {
            sections.push(Section::new());
        } else if let Some(section) = sections.last_mut() {
            section.push(line.to_owned());
        }
    }
    sections.retain(|section| !section.is_empty());
    sections
}
