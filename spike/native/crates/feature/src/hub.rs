//! All features of the app: which of them run, and what they hear.
use crate::app::{App, Unsent};
use crate::log::{Line, Opened};
use crate::run::{self, Msg};
use crate::{Feature, Handle, Played};
use serde_json::Value;
use std::any::{Any, TypeId};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use woke_settings::Settings;

/// Anything one can hear, whichever it is.
#[derive(Clone)]
enum News { Opened(Opened), Lines(Arc<[Line]>, u64), Played(Played), Settings, Key(String, i64, String), Sent(u32, Result<(), Unsent>), Told(Arc<str>, Arc<Value>), Stop }

trait One: Send + Sync {
    fn kinds(&self) -> &'static [&'static str];
    /// `after`: the one that ran before, which may still be writing.
    fn start(&self, app: Arc<dyn App>, played: Played, after: Option<JoinHandle<()>>) -> JoinHandle<()>;
    fn hear(&self, n: News);
    fn handle(&self) -> &dyn Any;
}
struct Kind<F: Feature> { handle: Handle<F>, make: Arc<dyn Fn() -> F + Send + Sync> }
impl<F: Feature> One for Kind<F> {
    fn kinds(&self) -> &'static [&'static str] { F::KINDS }
    fn start(&self, app: Arc<dyn App>, played: Played, after: Option<JoinHandle<()>>) -> JoinHandle<()> { run::start(&self.handle, self.make.clone(), app, played, after) }
    fn hear(&self, n: News) {
        self.handle.send(match n {
            News::Opened(log) => Msg::Opened(log),
            News::Lines(lines, to) => Msg::Lines { lines, to },
            News::Played(p) => Msg::Played(p),
            News::Settings => Msg::Settings,
            News::Key(kind, id, what) => Msg::Key(kind, id, what),
            News::Sent(id, how) => Msg::Sent(id, how),
            News::Told(topic, data) => Msg::Told(topic, data),
            News::Stop => Msg::Stop,
        })
    }
    fn handle(&self) -> &dyn Any { &self.handle }
}

struct Entry { id: TypeId, one: Box<dyn One>, thread: Option<JoinHandle<()>>, /** Switched off, and maybe still writing. */ left: Option<JoinHandle<()>> }
struct Hub { all: Vec<Entry>, played: Played, /** The log in use, and how far it was handed out. */ log: Option<Opened>, ended: bool }

/// Called from any thread, and nothing here waits but `stop`. What is told from
/// one thread is heard in that order.
pub struct Features { app: Arc<dyn App>, hub: Mutex<Hub> }
impl Features {
    pub fn new(app: Arc<dyn App>, played: Played) -> Features { Features { app, hub: Mutex::new(Hub { all: vec![], played, log: None, ended: false }) } }
    fn hub(&self) -> MutexGuard<'_, Hub> { self.hub.lock().unwrap_or_else(|e| e.into_inner()) }

    /// One of the app's features. It starts with the next `settings`, if its tool is on.
    pub fn add<F: Feature>(&self, make: impl Fn() -> F + Send + Sync + 'static) -> Handle<F> {
        let handle = Handle::new();
        self.hub().all.push(Entry { id: TypeId::of::<F>(), one: Box::new(Kind { handle: handle.clone(), make: Arc::new(make) }), thread: None, left: None });
        handle
    }
    /// The handle `add` gave; none for a feature this app doesn't have.
    pub fn get<F: Feature>(&self) -> Option<Handle<F>> { self.hub().all.iter().find(|e| e.id == TypeId::of::<F>()).and_then(|e| e.one.handle().downcast_ref::<Handle<F>>().cloned()) }

    /// The settings changed, or were read: tools switched on start, those switched off stop.
    pub fn settings(&self, now: &Settings) {
        let mut hub = self.hub();
        if hub.ended { return }
        let (played, log) = (hub.played.clone(), hub.log.clone());
        for e in &mut hub.all {
            let on = e.one.kinds().iter().any(|k| now.widget_on(k));
            let runs = e.thread.as_ref().is_some_and(|t| !t.is_finished());
            match (on, e.thread.is_some()) {
                // One that kept failing stays off until its tool is switched off and on.
                (true, true) => if runs { e.one.hear(News::Settings) },
                (false, true) => {
                    e.one.hear(News::Stop);
                    e.left = e.thread.take();
                }
                (true, false) => {
                    e.thread = Some(e.one.start(self.app.clone(), played.clone(), e.left.take()));
                    if let Some(log) = &log { e.one.hear(News::Opened(log.clone())) }
                }
                (false, false) => {}
            }
        }
    }
    pub fn played(&self, now: Played) {
        let mut hub = self.hub();
        if hub.played == now { return }
        hub.played = now.clone();
        hub.tell(News::Played(now));
    }
    /// A log opened. After `played`, when it's the other game's.
    pub fn log_opened(&self, log: Opened) {
        let mut hub = self.hub();
        hub.log = Some(log.clone());
        hub.tell(News::Opened(log));
    }
    /// Lines just written, up to there in the log.
    pub fn log_lines(&self, lines: &[String], to: u64) {
        let mut hub = self.hub();
        let Some(log) = &mut hub.log else { return };
        log.at = to;
        if hub.all.iter().all(|e| e.thread.is_none()) { return }
        let (at, poe2) = (woke_base::time::now_ms(), hub.played.poe2());
        let lines: Arc<[Line]> = lines.iter().map(|l| Line::new(l, at, poe2)).collect();
        hub.tell(News::Lines(lines, to));
    }
    /// A hotkey's name, as "woke-trade:3:step". False: no feature of this app's.
    pub fn key(&self, target: &str) -> bool {
        let mut parts = target.splitn(3, ':');
        let (Some(kind), Some(id), Some(what)) = (parts.next(), parts.next().and_then(|i| i.parse().ok()), parts.next()) else { return false };
        let hub = self.hub();
        let Some(e) = hub.all.iter().find(|e| e.one.kinds().contains(&kind)) else { return false };
        e.one.hear(News::Key(kind.into(), id, what.into()));
        true
    }
    /// Every feature hears of it: a number none of its own is no news to it.
    pub fn sent(&self, id: u32, how: Result<(), Unsent>) { self.hub().tell(News::Sent(id, how)) }
    pub fn told(&self, topic: &str, data: &Value) { self.hub().tell(News::Told(topic.into(), Arc::new(data.clone()))) }

    /// Before the app ends: each writes what it still has. False: one took longer.
    pub fn stop(&self, within: Duration) -> bool {
        let until = Instant::now() + within;
        let mut threads: Vec<JoinHandle<()>> = {
            let mut hub = self.hub();
            hub.ended = true;
            hub.tell(News::Stop);
            hub.all.iter_mut().flat_map(|e| [e.thread.take(), e.left.take()]).flatten().collect()
        };
        loop {
            threads.retain(|t| !t.is_finished());
            if threads.is_empty() { return true }
            if Instant::now() >= until { return false }
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}
impl Hub { fn tell(&self, n: News) { for e in self.all.iter().filter(|e| e.thread.is_some()) { e.one.hear(n.clone()) } } }
