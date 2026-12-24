//! What the app does for a feature. The app has one, tests have their own.
use serde_json::Value;
use std::sync::Arc;

/// The answer to `App::ask`, as JSON text.
pub type Asked = Result<String, String>;

/// Why a chat line never reached the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsent { /** The game wasn't in front. */ Away, /** Too many lines before it. */ Busy }

/// The app's short sounds. Whether and how loud is the player's setting, which the feature reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sound { Whisper { /** 0 to 1. */ volume: f32 }, LiveSearch { volume: f32 }, BigCard { volume: f32 } }

/// Called on a feature's own threads.
pub trait App: Send + Sync + 'static {
    fn settings(&self) -> Arc<Value>;
    /// Changes the settings as they are at that moment, saves them, and tells every window.
    fn change(&self, f: &mut dyn FnMut(&mut Value));
    /// What today's page can ask of its main process: "doc-put", "sessions-list", "trades-add". Waits for the answer.
    fn ask(&self, op: &str, args: &Value) -> Asked;
    /// Whole lines of a log between two places in it, from the first written at
    /// `since`, each with the time written on it (milliseconds; none on some).
    fn read_back(&self, path: &str, since: Option<i64>, from: u64, to: u64) -> Vec<(String, Option<i64>)>;
    /// Types a line into the game's chat. The number comes back with what became of it.
    fn chat(&self, text: &str) -> u32;
    fn search_stash(&self, text: &str);
    fn sound(&self, sound: Sound);
    /// Opens a tool's window. `to`: where in it, as its window understands it.
    fn open(&self, kind: &str, to: Value);
    /// A notification of Windows' own.
    fn alert(&self, title: &str, body: &str);
    /// An event for today's pages that are still open.
    fn tell_page(&self, topic: &str, data: Value);
    /// For the app's log. Never what a player typed, copied or was sent.
    fn log(&self, line: &str);
}
