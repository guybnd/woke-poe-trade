//! How a feature offers rows to the Ctrl + Space search: it looks at what was
//! typed and answers with cards. Plain data and no window code, so a feature
//! tests its answers as text, and the search draws them all the same way.
//!
//! ```ignore
//! struct Tonight(Handle<Sessions>);
//! impl Offers for Tonight {
//!     fn id(&self) -> &'static str { "session" }
//!     fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card> {
//!         let Some(state) = self.0.state() else { return vec![] }; // its tool is off
//!         ..
//!     }
//! }
//! ```
//!
//! Registered beside its window in `crates/app/src/features.rs` (`searches`).
mod card;
mod cx;
pub mod saved;
/// How typed words match a name: rank your own rows by it (`rank`, `norm`, `Typed`).
pub mod text;

pub use card::*;
pub use cx::*;

/// One kind of answer. Called on the search's own thread, once for every key
/// pressed: read files the first time you're asked, keep them, and be quick
/// after. A fault in one leaves the others answering.
pub trait Offers: Send + Sync {
    /// Short and unique, for the log.
    fn id(&self) -> &'static str;
    /// Where its cards come: lower first, then by id. In PoE 1 the search's own
    /// go by tens (`answers/mod.rs`), with places left free for the tools': bosses
    /// 30 and 40, their drops 60, zones 240, net worth 280, worth selling 290,
    /// runs 300, sales 310, listed 320, the session 330.
    fn order(&self, _poe2: bool) -> i32 { 100 }
    /// `typed`: as it was typed, 2 letters or more. Which game is played, and the
    /// prices, are in `cx`; say nothing for a game you have no answer in.
    fn look_up(&self, typed: &str, cx: &Cx) -> Vec<Card>;
    /// What its tool does by a key, for "Do it now".
    fn commands(&self, _poe2: bool) -> Vec<Command> { vec![] }
    /// The search opens: a good time to read a file it will want.
    fn open(&self, _cx: &Cx) {}
}

/// What an answer reads from the game's files: once, and again when newer ones are in use.
pub struct Read<T>(std::sync::Mutex<Option<(std::path::PathBuf, std::sync::Arc<T>)>>);
impl<T> Default for Read<T> { fn default() -> Read<T> { Read(Default::default()) } }
impl<T> Read<T> {
    pub fn get(&self, cx: &Cx, make: impl FnOnce(&Cx) -> T) -> std::sync::Arc<T> {
        let mut had = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((from, t)) = &*had && from == cx.root { return t.clone() }
        let new = std::sync::Arc::new(make(cx));
        *had = Some((cx.root.into(), new.clone()));
        new
    }
}

/// A row of "Do it now". `target`: what its key sends, such as "woke-run-timer:3:pause".
#[derive(Clone, Debug, PartialEq)]
pub struct Command { pub name: String, /** The key it's on, when one is set. */ pub keys: Option<String>, pub target: String }
