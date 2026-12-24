//! What stands beside a price check: the item's family, what it is made from
//! or makes, where it drops, a unique's kinds, and the Blood Altar's recipes.
//! No drawing: the panel crate draws a `List`.

pub mod beasts;
mod family;
pub mod made;
mod page;
pub mod recipe;
mod sections;
pub mod tables;
pub mod tips;
pub mod unique;

pub use sections::{Ask, DropTier, KEPT_FOLDS, Keystone, List, Row, Section, Sub, SumLine, foul_url, price_text, ratio_text, uniques_on};
pub use page::{item_url, wiki_url};
pub use tips::Tips;

use std::cmp::Ordering;

/// A pattern, made once.
macro_rules! re {
    ($text:expr) => {{
        static RE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new($text).expect("a fixed pattern"));
        &*RE
    }};
}
pub(crate) use re;

/// `localeCompare` for item names: marks before digits before letters, accents
/// only as a tie-break, then lower case first.
pub(crate) fn locale_cmp(a: &str, b: &str) -> Ordering {
    use unicode_normalization::UnicodeNormalization;
    const MARKS: &str = " _-,;:!?.'\"()[]{}@*/\\&#%+<=>|~$";
    let rank = |c: char| match c {
        _ if c.is_alphabetic() => (3, c.to_lowercase().next().unwrap_or(c) as u32),
        _ if c.is_ascii_digit() => (2, c as u32),
        _ => (1, MARKS.find(c).map_or(1000 + c as u32, |i| i as u32)),
    };
    let letters = |s: &str| s.nfd().filter(|c| !('\u{300}'..='\u{36f}').contains(c)).map(rank).collect::<Vec<_>>();
    letters(a).cmp(&letters(b)).then_with(|| a.chars().map(char::is_uppercase).cmp(b.chars().map(char::is_uppercase)))
}

/// The game's words without their colour marks: "<uniqueitem>{Headhunter}".
pub fn plain_words(text: &str) -> String {
    re!(r"<[^>]*>|[{}]").replace_all(text, "").into_owned()
}
