//! Lines of the game's log.
use crate::zone::{self, Said};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub text: Arc<str>,
    /// Milliseconds: when it came, or for one read back the time written on it.
    pub at: i64,
    /// The time written on it, to the second. The same when it's read back after a
    /// restart, so what is kept for a line is named by this. None on some lines.
    pub written: Option<i64>,
    /// What the game says in it, when it is one of the lines every tool wants.
    pub said: Option<Said>,
}
impl Line {
    pub fn new(text: &str, at: i64, written: Option<i64>, poe2: bool) -> Line { Line { text: text.into(), at, written, said: zone::read(text, poe2) } }
}

#[derive(Clone, Copy, Debug)]
pub enum Log<'a> {
    /// Written before the app looked: all of it at once, from `back_to` on. Comes
    /// once for each log that opens, empty too, and ends what is old. `anew`:
    /// another log than the last one (the other game's, or the game made a new
    /// file); else more of the same one, that was written while it wasn't followed.
    Back { lines: &'a [Line], anew: bool },
    /// Just written.
    Live(&'a [Line]),
}
impl<'a> Log<'a> {
    pub fn lines(&self) -> &'a [Line] { match self { Log::Back { lines, .. } | Log::Live(lines) => lines } }
    pub fn live(&self) -> bool { matches!(self, Log::Live(_)) }
}

/// A log that opened: read from here on. Told before any line of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Opened { pub path: Arc<str>, pub poe2: bool, /** The file's own number: a new file of the same name has another. */ pub id: u64, /** So much of it is old. */ pub at: u64 }
