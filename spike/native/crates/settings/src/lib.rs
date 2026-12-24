//! The settings file, in the shape today's app saves it, and what follows from
//! it: which tools are on, the hotkeys to register, and the dock.
//!
//! The file is kept as JSON: settings of windows that aren't native yet stay
//! in it untouched. `data/<game>.json` is written by today's app (goldens/settings).
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub mod dock;
pub mod help;
pub mod keys;
pub mod merge;
pub mod opens;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Game { Poe1, Poe2 }

pub const NET_WORTH: &str = "woke-net-worth";

/// A key a tool has: the setting that holds it, and what it does.
#[derive(Deserialize)]
#[serde(default)]
#[derive(Default)]
pub struct ToolKey {
    pub prop: String,
    pub label: String,
    pub games: Option<Vec<String>>,
    /// Only while something else is set (`keys::works`).
    pub when: bool,
    pub keep: bool,
    pub opens: bool,
    pub action: Value,
}

#[derive(Deserialize)]
pub struct Tool {
    #[serde(rename = "type")]
    pub kind: String,
    pub name: String,
    pub group: String,
    pub icon: String,
    pub art: Option<String>,
    pub about: String,
    /// All tools lists it before it's placed.
    pub offered: bool,
    pub keys: Vec<ToolKey>,
}

#[derive(Deserialize)]
pub struct Module { pub id: String, pub name: String, pub widgets: Vec<String>, pub needs: Vec<String>, pub bare: bool }

/// What today's app knows of its tools in one game.
#[derive(Deserialize)]
pub struct Book {
    pub default: Value,
    pub tools: Vec<Tool>,
    pub groups: Vec<String>,
    pub modules: Vec<Module>,
    pub starters: Vec<String>,
    pub removed: Vec<String>,
}
impl Book {
    pub fn of(game: Game) -> &'static Book {
        static BOOKS: [OnceLock<Book>; 2] = [OnceLock::new(), OnceLock::new()];
        let (i, text) = match game {
            Game::Poe1 => (0, include_str!("../data/poe1.json")),
            Game::Poe2 => (1, include_str!("../data/poe2.json")),
        };
        BOOKS[i].get_or_init(|| serde_json::from_str(text).expect("the tool list"))
    }
    pub fn tool(&self, kind: &str) -> Option<&Tool> { self.tools.iter().find(|t| t.kind == kind) }
}

pub struct Settings {
    pub game: Game,
    pub value: Value,
    /// The stash reader is on (one of the app's own switches): Net worth is a tool then.
    pub reader: bool,
    file: Option<PathBuf>,
}

impl Settings {
    pub fn new(game: Game, value: Value) -> Settings { Settings { game, value, reader: false, file: None } }
    /// The saved settings, or a new player's. A file that can't be read is
    /// set aside, never written over.
    pub fn open(file: &Path, game: Game) -> Settings {
        let value = match std::fs::read_to_string(file) {
            Ok(text) => match serde_json::from_str::<Value>(&text).ok().filter(|v| v["widgets"].is_array()) {
                Some(v) => Some(v),
                None => { let _ = std::fs::rename(file, file.with_extension("unreadable.json")); None }
            },
            Err(_) => None,
        };
        Settings { game, value: value.unwrap_or_else(|| Book::of(game).default.clone()), reader: false, file: Some(file.into()) }
    }
    /// Written beside and swapped in, so a crash can't leave half a file.
    pub fn save(&self) -> std::io::Result<()> {
        let Some(file) = &self.file else { return Ok(()) };
        if let Some(dir) = file.parent() { std::fs::create_dir_all(dir)? }
        let next = file.with_extension("next");
        std::fs::write(&next, serde_json::to_vec_pretty(&self.value)?)?;
        std::fs::rename(next, file)
    }

    pub fn book(&self) -> &'static Book { Book::of(self.game) }
    pub fn poe2(&self) -> bool { self.game == Game::Poe2 }
    pub fn widgets(&self) -> &[Value] { self.value["widgets"].as_array().map_or(&[], |w| w) }
    /// The first window of this kind; null when there is none.
    pub fn widget(&self, kind: &str) -> &Value { self.widgets().iter().find(|w| w["wmType"] == kind).unwrap_or(&Value::Null) }
    pub fn widget_mut(&mut self, kind: &str) -> Option<&mut Value> { self.value["widgets"].as_array_mut()?.iter_mut().find(|w| w["wmType"] == kind) }
    pub fn widget_by_id(&mut self, id: i64) -> Option<&mut Value> { self.value["widgets"].as_array_mut()?.iter_mut().find(|w| w["wmId"] == id) }

    /// False for a tool this game doesn't have.
    pub fn module_on(&self, id: &str) -> bool {
        self.book().modules.iter().any(|m| m.id == id) && !self.value["woke"]["off"].as_array().is_some_and(|off| off.iter().any(|o| o == id))
    }
    pub fn widget_on(&self, kind: &str) -> bool {
        if kind == NET_WORTH { return self.reader }
        if self.book().removed.iter().any(|r| r == kind) { return false }
        self.book().modules.iter().find(|m| m.widgets.iter().any(|w| w == kind)).is_none_or(|m| self.module_on(&m.id))
    }
    pub fn set_module(&mut self, id: &str, on: bool) {
        let woke = &mut self.value["woke"];
        if woke.is_null() { *woke = json!({ "setupDone": false, "version": 5, "off": [] }) }
        let mut off: Vec<Value> = woke["off"].as_array().cloned().unwrap_or_default();
        off.retain(|o| o != id);
        if !on { off.push(id.into()) }
        woke["off"] = off.into();
    }
}

/// As JavaScript reads a setting as yes or no.
pub(crate) fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64() != Some(0.),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}
pub(crate) fn text(v: &Value) -> &str { v.as_str().unwrap_or("") }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case", rename_all_fields = "camelCase")]
pub enum Action {
    CopyItem { target: String, #[serde(default, skip_serializing_if = "Option::is_none")] focus_overlay: Option<bool> },
    TriggerEvent { target: String, #[serde(default, skip_serializing_if = "Option::is_none")] focus_overlay: Option<bool> },
    ToggleOverlay,
    PasteInChat { text: String, send: bool },
    StashSearch { text: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shortcut {
    pub shortcut: String,
    pub action: Action,
    /// Ctrl, Shift or Alt stay held for the game after the press.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub keep_mod_keys: bool,
}
