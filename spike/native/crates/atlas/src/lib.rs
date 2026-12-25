//! The Atlas strategies window: atlas trees with the Threads, costs and regexes that go with
//! them, and the picked one drawn over the game's own atlas tree. PoE 1's only.
//! After renderer/src/web/woke/atlas.
pub mod code;
pub mod drawn;
pub mod feature;
pub mod loadout;
pub mod model;
pub mod plan;
pub mod planner;
pub mod search_box;
pub mod shots;
pub mod strategies;
pub mod tree;
pub mod ui;

/// Its entry in the settings and its window's name.
pub const KIND: &str = "woke-atlas-strategies";
