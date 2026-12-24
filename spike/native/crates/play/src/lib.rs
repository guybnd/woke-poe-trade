//! What the game's log says about how you play: its lines, which areas are
//! maps, which entry is a new map run, and where the time went. No files, no
//! clock of its own and nothing drawn. Each part takes the [`areas::Rules`] of
//! the game it reads, so nothing here is set for the whole app.
pub mod areas;
pub mod clock;
pub mod line;
pub mod me;
pub mod runs;
pub mod stretch;
