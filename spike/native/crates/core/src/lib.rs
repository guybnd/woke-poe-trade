//! Game data, the item reader and (later) the price check's filters.
//! No drawing and no Windows calls.
//!
//! ```no_run
//! use woke_core::{Game, GameData, parse};
//! let data = GameData::load("renderer/public".as_ref(), Game::Poe1)?;
//! let item = parse(&data, "Item Class: ...");
//! # Ok::<(), woke_core::DataError>(())
//! ```

pub mod classes;
pub mod data;
pub mod js;
pub mod parser;
pub mod trade2;
pub mod weapon;

pub use data::{BaseType, DataError, Game, GameData, Namespace, Stat, StatMatcher, StatOrGroup};
pub use parser::{ParseError, ParsedItem, make_identified_unique, parse};
