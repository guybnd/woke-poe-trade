//! League challenges (PoE 1): a guide's page beside its list, ticked by what your
//! profile on pathofexile.com says you finished. Rules first (`pages`, `progress`),
//! then what works with no window open (`feature`), the window and the icon (`ui`).
pub mod feature;
pub mod pages;
pub mod progress;
pub mod ui;

pub const KIND: &str = "woke-challenges";
