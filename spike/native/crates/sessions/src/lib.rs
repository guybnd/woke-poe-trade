//! Sessions: play sessions ("nights"), the maps in them, deaths and Farming's
//! old sessions. What is recorded, how it is saved and what the window counts
//! from it; `ui` draws it. The saved files are today's, unchanged: see
//! README.md.
pub mod after;
pub mod death_mods;
pub mod deaths;
mod desk;
pub mod feature;
pub mod glance;
pub use desk::{Change, Shown};
pub mod history;
pub mod listing;
pub mod maps;
pub mod modlist;
pub mod night;
pub mod offers;
pub mod rates;
pub mod recorder;
pub mod saved;
pub mod spend;
pub mod totals;
pub mod sales;
pub mod ui;
