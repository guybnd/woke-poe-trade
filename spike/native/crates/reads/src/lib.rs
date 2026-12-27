//! What the on-screen reads found, as windows and icons: Essence scan, Soul cores
//! and Wickerman of PoE 1, Expedition Solver of PoE 2. The marks over the game are
//! crates/over; its rules count here too, so a mark and its window can't disagree.
//! `ui` draws, and nothing else does. See README.md.
pub mod essence;
pub mod solver;
pub mod soul_cores;
pub mod ui;
pub mod wickerman;

use serde_json::Value;
use woke_feature::Asked;

/// What an op answered; an answer that is no JSON is none.
fn value(said: Asked) -> Result<Value, String> { said.map(|t| serde_json::from_str(&t).unwrap_or_default()) }
/// A word of a tool's settings, unless it's empty.
fn word(tool: &Value, key: &str) -> Option<String> { tool[key].as_str().filter(|t| !t.is_empty()).map(Into::into) }
