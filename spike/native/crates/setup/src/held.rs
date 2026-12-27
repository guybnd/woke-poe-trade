//! Copies of the settings, held for as long as a window is open. `Setup` owns them; a copy
//! remembers which settings it was made from, so its save is only what was changed in it.
//! `Copied` is the native windows' one, `Held` the setup window's.
//!
//! The setup window works on a copy too: before each
//! save it asks for the settings as they are (`config-fresh`) and puts what was
//! picked there into those. So what it changed is told from that answer.
use crate::{Setup, files};
use serde_json::Value;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_settings::merge::merge;

/// The settings that a copy was made from, or last put together with. The copy itself is its
/// holder's, to change as it likes.
#[derive(Default)]
pub struct Copied { had: Arc<Value> }
impl Copied {
    /// A copy, from here on.
    pub fn start(&mut self, setup: &Setup) -> Value {
        self.had = setup.settings();
        (*self.had).clone()
    }
    /// Saves what was changed in `mine`. What others changed meanwhile stays, and is still news
    /// to this copy: `take` has it.
    pub fn save(&mut self, setup: &Setup, mine: &Value) {
        let now = setup.save_since(&self.had, mine);
        self.had = if *now == *mine { now } else { Arc::new(mine.clone()) };
    }
    /// What the copy should be now: the settings as they are, with what was changed in `mine` and
    /// not saved yet.
    pub fn take(&mut self, setup: &Setup, mine: &Value) -> Value {
        let now = setup.settings();
        let all = merge(&self.had, mine, &now);
        self.had = now;
        all
    }
}

/// The page gives up a save after 15 s (SetupWizard.vue): one that never came holds no news back for longer.
const SAVES: Duration = Duration::from_secs(20);

pub struct Held { fresh: Arc<Value>, told: Arc<Value>, saving: Option<Instant> }
impl Held {
    /// It starts with these.
    pub fn new(now: Arc<Value>) -> Held { Held { fresh: now.clone(), told: now, saving: None } }
    /// It asks for them to save (`None`), and is answered.
    pub fn begins(&mut self, answer: Option<&Value>) {
        self.saving = Some(Instant::now());
        if let Some(now) = answer.and_then(Value::as_str).and_then(files::parse) { self.fresh = Arc::new(now) }
    }
    /// The settings changed elsewhere: what to tell it. Nothing in the middle of a save: new
    /// settings replace the page's whole, and with them went a click it had yet to save, such as
    /// Finish's. That save takes the change along, or is answered with it.
    pub fn news(&mut self, now: &Arc<Value>) -> Option<String> { self.news_at(now, Instant::now()) }
    pub fn news_at(&mut self, now: &Arc<Value>, at: Instant) -> Option<String> {
        if self.saving.is_some_and(|s| at.saturating_duration_since(s) < SAVES) || **now == *self.told { return None }
        self.told = now.clone();
        Some(now.to_string())
    }
    /// It saved `value`. What it's told back: its own words, unless there is more to tell, then all of it.
    pub fn saved(&mut self, setup: &Setup, value: Value, text: &str, quiet: bool) -> Option<String> {
        let now = setup.save_since(&self.fresh, &value);
        let back = if *now != value { Some(now.to_string()) } else { (!quiet).then(|| text.to_string()) };
        *self = Held { fresh: Arc::new(value), told: now, saving: None };
        back
    }
}
