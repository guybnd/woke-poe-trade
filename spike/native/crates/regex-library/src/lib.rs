//! The Regex library: saved searches for the game's own search box, in folders,
//! each game its own list. Rules first (`text`, `list`, `change`, `poe2`, `site`),
//! then what other tools save here (`save`), what works with no window open
//! (`feature`), and the window (`ui`).
mod apart;
pub mod change;
pub mod feature;
pub mod list;
pub mod poe2;
pub mod save;
pub mod search_box;
pub mod site;
pub mod starters;
pub mod text;
pub mod ui;

pub const KIND: &str = "woke-regex-library";
/// Other tools keep their searches in folders of their own under these.
pub const ATLAS: &str = "Atlas strategies";
pub const POB: &str = "PoB builds";
