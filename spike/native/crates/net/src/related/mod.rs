//! What stands beside a price check: the item's family, what it is made from
//! or makes, where it drops, a unique's kinds, and the Blood Altar's recipes.
//! No drawing: the panel crate draws a `List`.

pub mod beasts;
mod family;
pub mod made;
pub mod numbers;
mod page;
pub mod recipe;
mod sections;
pub mod tables;
pub mod tips;
pub mod unique;

pub use sections::{Ask, DropTier, KEPT_FOLDS, Keystone, List, Row, Section, Sub, SumLine, foul_url, price_text, ratio_text, uniques_on, without_runic};
pub use page::{item_url, wiki_url};
pub use tips::Tips;

pub use woke_base::text::locale_cmp;

/// A pattern, made once.
macro_rules! re {
    ($text:expr) => {{
        static RE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new($text).expect("a fixed pattern"));
        &*RE
    }};
}
pub(crate) use re;

