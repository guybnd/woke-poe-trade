//! What a new list starts with, the patch of the game and how long a search may
//! be. The file is written by goldens/regex-library from today's app.
use serde_json::{Value, json};
use std::sync::LazyLock;

static ALL: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../data/starters.json")).expect("data/starters.json"));

/// The game patch now. A search saved in another may be worded differently.
pub fn patch() -> &'static str { ALL["patch"].as_str().expect("a patch") }
/// The game's search box takes no more, as JavaScript counts letters.
pub fn most() -> usize { ALL["most"].as_u64().expect("a length") as usize }
/// Whole entries, numbered from 1.
pub fn poe1() -> &'static Value { &ALL["poe1"] }
/// Name, text, folder (`category`), tags and notes.
pub fn poe2() -> &'static [Value] { ALL["poe2"].as_array().expect("a list") }

/// An entry with nothing in it yet.
pub fn empty(id: i64) -> Value { json!({ "id": id, "name": "", "text": "", "category": "", "tags": [], "notes": "", "hotkey": null }) }
