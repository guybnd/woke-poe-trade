//! May the tools' page be loaded anew for a window that stays empty? The last
//! step there is, never while it loses something, and never one after the other.
//! Pure, so it is tested without a window (crates/pages/tests/renew.rs).
use std::time::{Duration, Instant};

/// A new page that didn't help isn't tried again before this.
const APART: Duration = Duration::from_secs(600);
/// What the page holds may be over soon (a save, an answer on its way): asked this often, this far apart.
const ASKS: u8 = 4;
pub const ASK_AGAIN: Duration = Duration::from_secs(4);

#[derive(Default)]
pub struct Renew {
    last: Option<Instant>,
    /// The tool it is for, and how often the page was asked.
    waits: Option<(String, u8)>,
}
#[derive(Debug, PartialEq)]
pub enum Do {
    /// The page's last changes saved, and a new one in its place.
    NewPage,
    /// Asked again after [`ASK_AGAIN`] what it holds.
    AskAgain,
    No(String),
}
impl Renew {
    /// The tool that a new page is wanted for.
    pub fn waits(&self) -> Option<&str> { self.waits.as_ref().map(|w| w.0.as_str()) }
    /// It draws after all, or was shut.
    pub fn over(&mut self, kind: &str) { if self.waits() == Some(kind) { self.waits = None } }
    /// `holds`: what a new page couldn't know. The page stays as it is then, with one window empty.
    pub fn stuck(&mut self, kind: &str, holds: Option<String>, now: Instant) -> Do {
        if let Some(t) = self.last.filter(|t| now.duration_since(*t) < APART) {
            self.waits = None;
            return Do::No(format!("one was loaded {} s ago", now.duration_since(t).as_secs()))
        }
        let asked = self.waits.take().filter(|w| w.0 == kind).map_or(0, |w| w.1);
        match holds {
            None => { self.last = Some(now); Do::NewPage }
            Some(what) if asked + 1 >= ASKS => Do::No(format!("this one holds {what}")),
            Some(_) => { self.waits = Some((kind.into(), asked + 1)); Do::AskAgain }
        }
    }
}
