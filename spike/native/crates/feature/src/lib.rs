//! A part of the app that works with no window open: what records your trades,
//! your sessions, your run. It owns its data on a thread of its own; its window,
//! its card in the dock and its hotkeys ask it for things and draw what it shows.
//! No drawing in here. How a tool is built on it: ../../SHARED.md.
//!
//! What a feature can count on:
//! - Everything it hears comes one at a time and in the order it happened.
//! - `start` is over before it hears of anything else: it reads its own files there.
//! - Every line of the game's log comes once. `Log::Back` has those from before,
//!   once for every log that opens, also when there are none; then `Log::Live`.
//! - A fault costs the one thing it was hearing. The feature is made anew and
//!   starts again from its files; its handle stays good.
mod app;
mod cx;
mod doc;
pub mod facts;
mod hub;
pub mod log;
mod notes;
mod run;
mod sound;
pub mod zone;

pub use app::{App, Asked, Unsent};
pub use cx::{Cx, Lane};
pub use doc::{Doc, Kept};
pub use hub::Features;
pub use log::{Line, Log};
pub use notes::{Note, Notes};
pub use run::{Handle, Watch};
pub use sound::Sound;
pub use woke_settings::played::Played;

use serde_json::Value;

pub trait Feature: Sized + Send + 'static {
    /// The tools it belongs to, by their `wmType`. It runs while one of them is
    /// switched on, and hears their hotkeys.
    const KINDS: &'static [&'static str];
    /// What its window and card draw from. Keep long lists in an `Arc` in it:
    /// it's made again after everything that called `cx.changed()`.
    type State: Send + Sync + 'static;
    /// It only listens beside another of the same tools, and never gets their hotkeys.
    const ONLY_LISTENS: bool = false;
    /// What it shows is kept in its tool's entry in the settings (a list, a watchlist). A player who has
    /// the tool twice from before then gets one of these for each: `cx.tool` is its own entry, and a
    /// window's is `handle.of(at.id)`. Not for one that writes files or counts what happens in the game.
    const OWN_COPY: bool = false;
    /// What its window, card or menu can ask for.
    type Do: Send + 'static;

    fn state(&self) -> Self::State;
    /// Reads its files. Before the first line of the log.
    fn start(&mut self, _cx: &mut Cx<Self>) {}
    fn act(&mut self, what: Self::Do, cx: &mut Cx<Self>);
    /// From when on it wants the log read back (milliseconds); none: not at all.
    /// Asked after `start`, and when another log opens.
    fn back_to(&self, _cx: &Cx<Self>) -> Option<i64> { None }
    fn log(&mut self, _log: Log<'_>, _cx: &mut Cx<Self>) {}
    /// Another game or league, or the game's window came or went: `cx.played()`.
    fn played(&mut self, _was: &Played, _cx: &mut Cx<Self>) {}
    /// New prices for the league played now: `cx.prices()`.
    fn prices(&mut self, _cx: &mut Cx<Self>) {}
    /// The settings were changed, here or anywhere: `cx.tool(kind)`.
    fn settings(&mut self, _cx: &mut Cx<Self>) {}
    /// One of its hotkeys: "woke-trade:3:step" is `("woke-trade", 3, "step")`. A name of two parts is
    /// the key's own: "woke-essence-scan:7" is `("woke-essence-scan", 7, "woke-essence-scan")`.
    /// `cx.overlay_up()` is as it was at the press.
    fn key(&mut self, _kind: &str, _id: i64, _what: &str, _cx: &mut Cx<Self>) {}
    /// What became of a line `cx.chat` sent.
    fn sent(&mut self, _id: u32, _how: Result<(), Unsent>, _cx: &mut Cx<Self>) {}
    /// News from another part of the app, by its topic (`topics`).
    fn told(&mut self, _topic: &str, _data: &Value, _cx: &mut Cx<Self>) {}
    /// The time given to `cx.tick_in` is over.
    fn tick(&mut self, _cx: &mut Cx<Self>) {}
    /// Its files, to be tried again when one couldn't be read or written, and
    /// written once more at the end.
    fn docs(&mut self) -> Vec<&mut dyn Kept> { vec![] }
    /// The app ends, or its tool was switched off. A second at most.
    fn stop(&mut self, _cx: &mut Cx<Self>) {}
}

/// What `told` can bring. The same names as today's page hears them by.
pub mod topics {
    /// An item was copied in the game: `{ "target", "text", "position": { "x", "y" }, "screen": { "w", "h" } }`.
    /// `target`: what its key is for ("price-check", "woke-map-mods", "woke-craft-item"); the Craft button of a price
    /// check says it too. `position`: where the mouse was, in real pixels from the corner of the game's window,
    /// `screen` its size. `tag`: Craft shows only the mods of this one, "Life".
    pub const ITEM: &str = "item-copied";
    /// How the last read of your character went. Whatever else the stash and
    /// sales readers tell comes as well, by their names (background/src/site).
    pub const CHARACTER: &str = "character-sync";
    /// One of the app's own windows wrote a kept file, no feature: `{ "collection", "key" }`.
    pub const DOC: &str = "doc-changed";
    /// Newer items, mods and tables are in use for the game played now: `cx.data_root()` is another.
    pub const DATA: &str = "new-data";
    /// What the reader of the screen saw or did, for both games' scans: `{ "type": "state" | "clear" |
    /// "reading", .. }` (crates/screen/README.md). The marks over the game add `{ "type": "once", .. }`
    /// for one read of the whole screen: `"reading": true`, then its `"labels"`, or `"failed": why`.
    pub const ESSENCE: &str = "essence-scan";
    pub const RUNESHAPE: &str = "runeshape-scan";
    /// The overlay opened over the game, with the keyboard, or went: true or false.
    pub const OVERLAY: &str = "overlay";
    /// Every panel was hidden by its key, or they're back: true or false.
    pub const HIDDEN: &str = "panels-hidden";
}
