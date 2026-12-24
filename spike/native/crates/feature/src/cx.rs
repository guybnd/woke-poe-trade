//! What a feature has at hand while it hears of something.
use crate::app::{App, Asked, Sound};
use crate::run::Msg;
use crate::{Feature, Played};
use serde_json::Value;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

/// Work away from the feature's thread. In one lane it's done in the order it was asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane { /** Saves and reads of files. Finished before the app ends. */ Files, /** What asks a site, and may take long. Given up when the app ends. */ Sites }

type Job = Box<dyn FnOnce() + Send>;

pub struct Cx<F: Feature> {
    pub(crate) app: Arc<dyn App>,
    pub(crate) played: Played,
    pub(crate) changed: bool,
    pub(crate) tick: Option<Instant>,
    pub(crate) me: Sender<Msg<F>>,
    lanes: [Option<(Sender<Job>, std::thread::JoinHandle<()>)>; 2],
}

impl<F: Feature> Cx<F> {
    pub(crate) fn new(app: Arc<dyn App>, played: Played, me: Sender<Msg<F>>) -> Cx<F> { Cx { app, played, changed: true, tick: None, me, lanes: [None, None] } }

    /// Its windows and card are drawn anew, from `state`.
    pub fn changed(&mut self) { self.changed = true }
    pub fn played(&self) -> &Played { &self.played }
    pub fn now(&self) -> i64 { woke_base::time::now_ms() }

    // ---- time ----

    /// `tick` is called once then. One at a time: this replaces the last.
    pub fn tick_in(&mut self, wait: Duration) { self.tick = Some(Instant::now() + wait) }
    pub fn no_tick(&mut self) { self.tick = None }

    // ---- the settings ----

    pub fn settings(&self) -> Arc<Value> { self.app.settings() }
    /// The settings of a tool's first window; null when it was never used.
    pub fn tool(&self, kind: &str) -> Value { widgets(&self.settings()).find(|w| w["wmType"] == kind).cloned().unwrap_or(Value::Null) }
    pub fn tool_by_id(&self, id: i64) -> Value { widgets(&self.settings()).find(|w| w["wmId"] == id).cloned().unwrap_or(Value::Null) }
    /// Changes one thing in the settings as they are now. Set only what is meant:
    /// a value read earlier and put back undoes what others did meanwhile.
    pub fn change(&self, f: impl FnOnce(&mut Value)) {
        let mut f = Some(f);
        self.app.change(&mut |v| if let Some(f) = f.take() { f(v) });
    }
    /// The same for a tool's first window. Nothing happens when it has none.
    pub fn change_tool(&self, kind: &str, f: impl FnOnce(&mut Value)) {
        self.change(|v| if let Some(w) = v["widgets"].as_array_mut().and_then(|w| w.iter_mut().find(|w| w["wmType"] == kind)) { f(w) });
    }

    // ---- files and sites ----

    /// Waits for the answer: for small files, and in `start`.
    pub fn ask(&self, op: &str, args: &Value) -> Asked { self.app.ask(op, args) }
    /// Away from this thread. `then` hears the answer here, after what came meanwhile.
    pub fn ask_later(&mut self, lane: Lane, op: &'static str, args: Value, then: impl FnOnce(Asked, &mut F, &mut Cx<F>) + Send + 'static) {
        let app = self.app.clone();
        self.later(lane, move || app.ask(op, &args), then);
    }
    pub fn later<R: Send + 'static>(&mut self, lane: Lane, work: impl FnOnce() -> R + Send + 'static, then: impl FnOnce(R, &mut F, &mut Cx<F>) + Send + 'static) {
        let me = self.me.clone();
        let app = self.app.clone();
        let job: Job = Box::new(move || match std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)) {
            Ok(r) => { let _ = me.send(Msg::Done(Box::new(move |f, cx| then(r, f, cx)))); }
            Err(_) => app.log("a feature's work away from its thread failed"),
        });
        let (jobs, _) = self.lanes[lane as usize].get_or_insert_with(|| {
            let (jobs, asked) = channel::<Job>();
            let thread = std::thread::Builder::new().name(format!("{} {lane:?}", F::KINDS[0])).spawn(move || for job in asked { job() }).expect("a thread");
            (jobs, thread)
        });
        let _ = jobs.send(job);
    }
    /// The files' lane to its end. The sites' goes on by itself, and nobody hears of it.
    pub(crate) fn finish(&mut self) {
        let [files, _] = std::mem::take(&mut self.lanes);
        if let Some((jobs, thread)) = files { drop(jobs); let _ = thread.join(); }
    }

    // ---- the game and the player ----

    /// Types it into the game's chat; `sent` hears what became of it, by this number.
    pub fn chat(&self, text: &str) -> u32 { self.app.chat(text) }
    pub fn search_stash(&self, text: &str) { self.app.search_stash(text) }
    pub fn sound(&self, sound: Sound) { self.app.sound(sound) }
    pub fn open(&self, kind: &str, to: Value) { self.app.open(kind, to) }
    pub fn alert(&self, title: &str, body: &str) { self.app.alert(title, body) }
    pub fn tell_page(&self, topic: &str, data: Value) { self.app.tell_page(topic, data) }
    pub fn log(&self, line: &str) { self.app.log(line) }
}

fn widgets(v: &Value) -> impl Iterator<Item = &Value> { v["widgets"].as_array().into_iter().flatten() }
