//! What the app does for a feature. The app has one, tests have their own.
use crate::sound::Sound;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use woke_settings::Game;

/// The answer to `App::ask`, as JSON text.
pub type Asked = Result<String, String>;

/// Why a chat line never reached the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsent { /** The game wasn't in front. */ Away, /** Too many lines before it. */ Busy, /** Another program had the clipboard. */ Held }


/// Called on a feature's own threads.
pub trait App: Send + Sync + 'static {
    fn settings(&self) -> Arc<Value>;
    /// Changes the settings as they are at that moment, saves them, and tells every window.
    fn change(&self, f: &mut dyn FnMut(&mut Value));
    /// What today's page can ask of its main process: "doc-put", "sessions-list", "trades-add". Waits for the answer.
    /// A file written with "doc-put" is told to every feature, as `topics::DOC`.
    /// `game`: whose files it's about, which needn't be the one played now; none for what is the same in both.
    fn ask(&self, game: Option<Game>, op: &str, args: &Value) -> Asked;
    /// Whole lines of a log between two places in it, from the first written at
    /// `since`, each with the time written on it (milliseconds; none on some).
    fn read_back(&self, path: &str, since: Option<i64>, from: u64, to: u64) -> Vec<(String, Option<i64>)>;
    /// Types a line into the game's chat. The number comes back with what became of it.
    fn chat(&self, text: &str) -> u32;
    fn search_stash(&self, text: &str);
    fn sound(&self, sound: Sound);
    /// Opens a tool's window. `to`: where in it, as its window understands it.
    fn open(&self, kind: &str, to: Value);
    /// That tool's window is there the next time the overlay is, or now when it is: nothing comes between
    /// the player and the game.
    fn show(&self, _kind: &str) {}
    /// Does what one of the scans' keys does over the game (crates/over, `Over::key`), by the key's
    /// target: "woke-essence-once:7".
    fn marks(&self, _target: &str) {}
    /// The same for the window with this number, of a tool that is there twice.
    fn open_copy(&self, kind: &str, _id: i64, to: Value) { self.open(kind, to) }
    /// A web page, in the player's own browser: http and https only.
    fn link(&self, url: &str);
    /// A notification of Windows' own.
    fn alert(&self, title: &str, body: &str);
    /// Something over the game, with no window open, as crates/over draws it
    /// (`Over::told`): `{"kind":"deck-hit","hit":{..}}`, null for gone. A new one gets its kind there.
    fn over(&self, _what: Value) {}
    /// An event for today's pages that are still open.
    fn tell_page(&self, topic: &str, data: Value);
    /// The folder with the newest data of that game: what `GameData::load` and its like take.
    fn data_root(&self, _game: Game) -> PathBuf { PathBuf::new() }
    /// Asks for poe.ninja's prices at once. How long it can't be asked yet: then nothing was done.
    fn prices_again(&self) -> Duration { Duration::ZERO }
    /// The overlay is open over the game, with the keyboard.
    fn overlay_up(&self) -> bool { false }
    /// For the app's log. Never what a player typed, copied or was sent.
    fn log(&self, line: &str);
}
