//! The settings as the tools' page holds them, so that what it saves can be told
//! from what changed here. Pure, so it is tested without a window
//! (crates/pages/tests/held.rs).
use serde_json::Value;
use std::time::{Duration, Instant};
use woke_settings::merge::merge;

/// The page takes new settings in at once, busy or not. Later than this, a save is its own again.
const TAKES: Duration = Duration::from_secs(2);

pub struct Held {
    page: Value,
    /// And as it had them until it takes in the last ones sent.
    before: Option<(Value, Instant)>,
    ready: bool,
}
impl Held {
    pub fn new(now: Value) -> Held { Held { page: now, before: None, ready: false } }
    /// The page is loading and asks what it starts with: the first time, or
    /// again after a reload or a crash. True: it was there before.
    pub fn loads(&mut self, now: &Value) -> bool {
        (self.page, self.before) = (now.clone(), None);
        std::mem::replace(&mut self.ready, false)
    }
    /// The page is up. False: it was already.
    pub fn up(&mut self) -> bool { !std::mem::replace(&mut self.ready, true) }
    pub fn ready(&self) -> bool { self.ready }
    pub fn differs(&self, now: &Value) -> bool { *now != self.page }
    /// Something other than the settings here was sent (the unseen try).
    pub fn put(&mut self, page: Value) { self.page = page }
    /// The settings changed here: the words for the page. None: it has them, or
    /// it isn't up and couldn't hear them.
    pub fn pass(&mut self, now: &Value, at: Instant) -> Option<String> {
        if !self.ready || !self.differs(now) { return None }
        let had = std::mem::replace(&mut self.page, now.clone());
        if self.before.as_ref().is_none_or(|b| at.duration_since(b.1) > TAKES) { self.before = Some((had, at)) }
        Some(now.to_string())
    }
    /// The page saved. The settings as they are then, and whether it is owed
    /// them: it sent these before it heard of the last ones.
    pub fn saved(&mut self, ours: &Value, theirs: Value, at: Instant) -> (Value, bool) {
        if let Some((had, _)) = self.before.as_ref().filter(|b| at.duration_since(b.1) < TAKES) { return (merge(had, ours, &theirs), true) }
        let now = merge(&self.page, ours, &theirs);
        self.page = theirs;
        (now, false)
    }
    /// It took the last settings in.
    pub fn taken(&mut self) { self.before = None }
}
