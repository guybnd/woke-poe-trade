//! Scrying (PoE 1): which map's Scrying Orb adds the most to the maps you run, against
//! what the orb costs. Rules first (`scry`), then what works with no window open
//! (`feature`), and the window (`ui`).
pub mod feature;
pub mod scry;
pub mod ui;

pub const KIND: &str = "woke-scrying";
