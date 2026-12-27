//! The settings as the tools' page holds them, so that what it saves can be told
//! from what changed here. Pure, so it is tested without a window
//! (crates/pages/tests/held.rs).
//!
//! Both sides change them at once and hear of it later. So each says with its own
//! what it had heard of the other by then, and only what is new since is laid over
//! the rest: nothing you just changed is lost, whatever crosses on the way.
use serde_json::Value;
use std::time::Duration;
use woke_settings::merge::merge;

/// So many settings are sent to a page that says nothing of them.
const AHEAD: usize = 8;

pub struct Held {
    /// What both had when they went their own ways: the page's last save, or the
    /// last settings that it took.
    base: Value,
    /// Sent since, with their numbers: it hasn't said yet that it took them.
    out: Vec<(u32, Value)>,
    ready: bool,
    /// Since it loaded: its saves, and the settings sent to it.
    heard: u32,
    sent: u32,
}
/// Settings for the page (`tell::changed_after`).
#[derive(Debug, PartialEq)]
pub struct Told { pub contents: String, /** Its saves that are in them. */ pub had: u32, pub nth: u32, /** What it loaded with, the first time. */ pub from: Option<String> }
impl Held {
    pub fn new(now: Value) -> Held { Held { base: now, out: vec![], ready: false, heard: 0, sent: 0 } }
    /// The page is loading and asks what it starts with: the first time, or
    /// again after a reload or a crash. True: it was there before.
    pub fn loads(&mut self, now: &Value) -> bool {
        let was = self.ready;
        *self = Held::new(now.clone());
        was
    }
    /// The page is up. False: it was already.
    pub fn up(&mut self) -> bool { !std::mem::replace(&mut self.ready, true) }
    pub fn ready(&self) -> bool { self.ready }
    /// Its saves so far.
    pub fn heard(&self) -> u32 { self.heard }
    fn page(&self) -> &Value { self.out.last().map_or(&self.base, |o| &o.1) }
    /// It hasn't taken in so many that it is sent no more for now.
    pub fn behind(&self) -> bool { self.out.len() >= AHEAD }
    pub fn differs(&self, now: &Value) -> bool { now != self.page() }
    /// Something other than the settings here is sent (the unseen try).
    pub fn put(&mut self, page: Value) -> Told {
        let from = (self.heard == 0 && self.sent == 0).then(|| self.base.to_string());
        self.sent += 1;
        let contents = page.to_string();
        self.out.push((self.sent, page));
        Told { contents, had: self.heard, nth: self.sent, from }
    }
    /// The settings changed here: the words for the page. None: it has them, or
    /// it isn't up and couldn't hear them, or it is far behind: a page that hangs would
    /// have every change kept for it. It gets the newest once it goes on (`taken`).
    pub fn pass(&mut self, now: &Value) -> Option<Told> { (self.ready && !self.behind() && self.differs(now)).then(|| self.put(now.clone())) }
    /// The page saved, with the settings up to `seen` taken in. The settings as they
    /// are then, and whether some are still on their way to it.
    pub fn saved(&mut self, ours: &Value, theirs: Value, seen: u32) -> (Value, bool) {
        self.heard += 1;
        self.taken(seen);
        let now = merge(&self.base, ours, &theirs);
        // It puts them together with this save as well.
        for (_, v) in &mut self.out { *v = merge(&self.base, v, &theirs) }
        self.base = theirs;
        (now, !self.out.is_empty())
    }
    /// It took the settings in, up to this one.
    pub fn taken(&mut self, seen: u32) {
        while self.out.first().is_some_and(|o| o.0 <= seen) { self.base = self.out.remove(0).1 }
    }
}

/// How long a page that was asked for what it holds may say nothing. Until `PATIENCE` a tool
/// waits to open or shut, so that both changes go in at once; they do without it as well.
pub const PATIENCE: Duration = Duration::from_secs(2);
/// Then it is asked once more, and after the same time again it is taken for hung. Twice,
/// for a PC that slept meanwhile: the page had none of the first.
pub const HUNG: Duration = Duration::from_secs(20);
/// What is due when one of these is over.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Due { GoOn, AskAgain, End }
impl Due {
    pub fn after(self) -> Duration { if self == Due::GoOn { PATIENCE } else { HUNG } }
    /// And next, if it still says nothing. None: that was the last.
    pub fn next(self) -> Option<Due> { match self { Due::GoOn => Some(Due::AskAgain), Due::AskAgain => Some(Due::End), Due::End => None } }
}
