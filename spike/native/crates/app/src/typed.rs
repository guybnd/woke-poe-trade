//! Letters typed on the open overlay with no box in focus open search with
//! them (TabBar.vue). The page takes the keyboard a moment later: what is typed
//! until then belongs to the same search. Pure, so it is tested without a
//! window (crates/pages/tests/typed.rs).
use std::time::{Duration, Instant};

/// The page has the keyboard by then.
const LATE: Duration = Duration::from_secs(3);

/// What of the page is up.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Up { /** Nothing that search would replace. */ Free, Search, /** Settings, or a window that stands alone. */ Other }

#[derive(Default)]
pub struct Typed { text: String, last: Option<Instant>, opened: bool }

impl Typed {
    /// A key's character: what search is to be asked for now.
    pub fn key(&mut self, c: &str, up: Up, now: Instant) -> Option<&str> {
        if c.is_empty() || !c.chars().all(char::is_alphanumeric) { return None }
        let same = self.last.is_some_and(|t| now.duration_since(t) < LATE);
        if up == Up::Other || (up == Up::Search && !same) { return None }
        if !same { *self = Typed::default() }
        self.text.push_str(c);
        self.last = Some(now);
        Some(&self.text)
    }
    /// The page's windows changed. Once search shuts, the next letter starts anew.
    pub fn see(&mut self, up: Up) {
        if up == Up::Search { self.opened = true } else if self.opened { *self = Typed::default() }
    }
}
