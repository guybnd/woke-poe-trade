//! Craft: press currency on an item and see every mod it can get, with its
//! chance. Lab gems: what the Divine Font is worth. The rules are plain
//! functions, checked against what they gave before (goldens/craft); no drawing in them.
pub mod actions;
pub mod anoint;
pub mod bench;
pub mod catalysts;
pub mod tags;
pub mod copy_text;
pub mod crafts;
pub mod colour;
pub mod corrupting;
pub mod data;
pub mod defence;
pub mod divine;
pub mod edits;
pub mod emotions;
pub mod engine;
pub mod fates;
pub mod feature;
pub mod focus;
pub mod gems;
pub mod harvest;
pub mod lab_gems;
pub mod implicits;
pub mod item;
pub mod kit;
pub mod metamods;
pub mod numbers;
pub mod pool;
pub mod rail;
pub mod read;
pub mod rolls;
pub mod rows;
pub mod runes;
pub mod setup;
pub mod sim;
pub mod special;
pub mod steps;
pub mod text;
pub mod ui;
pub mod ways;
pub mod weapon;

pub type Str = std::sync::Arc<str>;
/// Numbers from 0 up to 1.
pub type Random<'a> = &'a mut dyn FnMut() -> f64;
