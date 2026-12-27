//! All features of the app: which of them run, and what they hear.
use crate::app::{App, Unsent};
use crate::log::{Line, Opened};
use crate::run::{self, Msg};
use crate::{Feature, Handle, Played};
use serde_json::Value;
use woke_net::prices::book::PriceBook;
use std::any::{Any, TypeId};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Anything one can hear, whichever it is.
#[derive(Clone)]
enum News { Opened(Opened), Lines(Arc<[Line]>, u64), Played(Played), Prices(Arc<PriceBook>), Settings, Key(String, i64, String, bool), Sent(u32, Result<(), Unsent>), Told(Arc<str>, Arc<Value>), Stop }

trait One: Send + Sync {
    fn kinds(&self) -> &'static [&'static str];
    fn takes_keys(&self) -> bool;
    /// `after`: the one that ran before, which may still be writing.
    fn start(&self, app: Arc<dyn App>, played: Played, after: Option<JoinHandle<()>>) -> JoinHandle<()>;
    fn hear(&self, n: News);
    fn handle(&self) -> &dyn Any;
    /// Another for the entry with this number; none when one is enough.
    fn copy(&self, id: i64) -> Option<Box<dyn One>>;
    /// Of a copy: the tool's first has its entry now, or no longer.
    fn is_first(&self, now: bool);
}
struct Kind<F: Feature> { handle: Handle<F>, entry: Option<i64>, make: Arc<dyn Fn() -> F + Send + Sync> }
impl<F: Feature> One for Kind<F> {
    fn kinds(&self) -> &'static [&'static str] { F::KINDS }
    fn takes_keys(&self) -> bool { !F::ONLY_LISTENS }
    fn start(&self, app: Arc<dyn App>, played: Played, after: Option<JoinHandle<()>>) -> JoinHandle<()> { run::start(&self.handle, self.entry, self.make.clone(), app, played, after) }
    fn hear(&self, n: News) {
        self.handle.send(match n {
            News::Opened(log) => Msg::Opened(log),
            News::Lines(lines, to) => Msg::Lines { lines, to },
            News::Played(p) => Msg::Played(p),
            News::Prices(book) => Msg::Prices(book),
            News::Settings => Msg::Settings,
            News::Key(kind, id, what, up) => Msg::Key(kind, id, what, up),
            News::Sent(id, how) => Msg::Sent(id, how),
            News::Told(topic, data) => Msg::Told(topic, data),
            News::Stop => Msg::Stop,
        })
    }
    fn handle(&self) -> &dyn Any { &self.handle }
    fn copy(&self, id: i64) -> Option<Box<dyn One>> { F::OWN_COPY.then(|| Box::new(Kind { handle: self.handle.copy(id), entry: Some(id), make: self.make.clone() }) as _) }
    fn is_first(&self, now: bool) { self.handle.is_first(now) }
}

struct Entry { id: TypeId, /** The number of its entry in the settings, when it's not its tool's first (`OWN_COPY`). */ copy: Option<i64>, one: Box<dyn One>, thread: Option<JoinHandle<()>>, /** Switched off, and maybe still writing. */ left: Option<JoinHandle<()>> }
struct Hub {
    all: Vec<Entry>,
    played: Played,
    /// Each game's log, and how far it was handed out. The one of the game not
    /// played now was found before anyone said that game is played.
    logs: [Option<Opened>; 2],
    prices: Option<Arc<PriceBook>>,
    ended: bool,
}

/// Called from any thread, and nothing here waits but `stop`. What is told from
/// one thread is heard in that order.
pub struct Features { app: Arc<dyn App>, hub: Mutex<Hub> }
impl Features {
    pub fn new(app: Arc<dyn App>, played: Played) -> Features { Features { app, hub: Mutex::new(Hub { all: vec![], played, logs: [None, None], prices: None, ended: false }) } }
    fn hub(&self) -> MutexGuard<'_, Hub> { self.hub.lock().unwrap_or_else(|e| e.into_inner()) }

    /// One of the app's features. It starts with the next `settings`, if its tool is on.
    pub fn add<F: Feature>(&self, make: impl Fn() -> F + Send + Sync + 'static) -> Handle<F> {
        let handle = Handle::new();
        self.hub().all.push(Entry { id: TypeId::of::<F>(), copy: None, one: Box::new(Kind { handle: handle.clone(), entry: None, make: Arc::new(make) }), thread: None, left: None });
        handle
    }
    /// The handle `add` gave; none for a feature this app doesn't have.
    pub fn get<F: Feature>(&self) -> Option<Handle<F>> { self.hub().all.iter().find(|e| e.id == TypeId::of::<F>()).and_then(|e| e.one.handle().downcast_ref::<Handle<F>>().cloned()) }

    /// The settings changed, or were read: tools switched on start, those switched off stop.
    /// `on`: whether a tool is switched on in the game played now.
    pub fn settings(&self, on: &dyn Fn(&str) -> bool) {
        let settings = self.app.settings();
        let mut hub = self.hub();
        if hub.ended { return }
        let there = hub.copies(&settings);
        let (played, log, prices) = (hub.played.clone(), hub.log().cloned(), hub.prices.clone());
        for e in &mut hub.all {
            let on = e.copy.is_none_or(|id| there.contains(&(e.one.kinds()[0], id))) && e.one.kinds().iter().any(|k| on(k));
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
                    if let Some(book) = &prices { e.one.hear(News::Prices(book.clone())) }
                    if let Some(log) = &log { e.one.hear(News::Opened(log.clone())) }
                }
                (false, false) => {}
            }
        }
    }
    pub fn played(&self, now: Played) {
        let mut hub = self.hub();
        if hub.played == now { return }
        let other = hub.played.game != now.game;
        if other { let was = usize::from(hub.played.poe2()); hub.logs[was] = None }
        if !hub.played.same_place(&now) { hub.prices = None }
        hub.played = now.clone();
        hub.tell(News::Played(now));
        if other && let Some(log) = hub.log().cloned() { hub.tell(News::Opened(log)) }
    }
    /// The prices of the league played now, after `played` has said which it is.
    pub fn prices(&self, book: Arc<PriceBook>) {
        let mut hub = self.hub();
        // Still the other game's.
        if book.poe2 != hub.played.poe2() || hub.prices.as_ref().is_some_and(|b| Arc::ptr_eq(b, &book)) { return }
        hub.prices = Some(book.clone());
        hub.tell(News::Prices(book));
    }
    /// A log opened. The other game's is heard once that game is played.
    pub fn log_opened(&self, log: Opened) {
        let mut hub = self.hub();
        hub.logs[usize::from(log.poe2)] = Some(log.clone());
        if log.poe2 == hub.played.poe2() { hub.tell(News::Opened(log)) }
    }
    /// Lines just written, up to there in the log. `written`: reads the time on a line.
    pub fn log_lines(&self, path: &str, lines: &[String], written: impl Fn(&str) -> Option<i64>, to: u64) {
        let mut hub = self.hub();
        let Some(log) = hub.logs.iter_mut().flatten().find(|l| *l.path == *path) else { return };
        log.at = to;
        let poe2 = log.poe2;
        if poe2 != hub.played.poe2() || hub.all.iter().all(|e| e.thread.is_none()) { return }
        let at = woke_base::time::now_ms();
        let lines: Arc<[Line]> = lines.iter().map(|l| Line::new(l, at, written(l), poe2)).collect();
        hub.tell(News::Lines(lines, to));
    }
    /// A hotkey's name, as "woke-trade:3:step". False: no feature of this app's.
    /// It goes to the tool with that number: today's names for the keys of saved
    /// searches begin with "woke-trade" too, and are Trade searches'.
    pub fn key(&self, target: &str) -> bool {
        let mut parts = target.splitn(3, ':');
        let (Some(name), Some(id)) = (parts.next(), parts.next().and_then(|i| i.parse().ok())) else { return false };
        // "woke-essence-scan:7": the key's name says all of it.
        let what = parts.next().unwrap_or(name);
        let settings = self.app.settings();
        let owner = settings["widgets"].as_array().and_then(|w| w.iter().find(|w| w["wmId"] == id)).and_then(|w| w["wmType"].as_str());
        let kind = owner.unwrap_or(name);
        let hub = self.hub();
        let mut its = hub.all.iter().filter(|e| e.one.takes_keys() && e.one.kinds().contains(&kind));
        let first = its.clone().find(|e| e.copy.is_none());
        let Some(e) = its.find(|e| e.copy == Some(id) && e.thread.is_some()).or(first) else { return false };
        e.one.hear(News::Key(kind.into(), id, what.into(), self.app.overlay_up()));
        true
    }
    /// Every feature hears of it: a number none of its own is no news to it.
    pub fn sent(&self, id: u32, how: Result<(), Unsent>) { self.hub().tell(News::Sent(id, how)) }
    pub fn told(&self, topic: &str, data: &Value) { if self.any() { self.hub().tell(News::Told(topic.into(), Arc::new(data.clone()))) } }
    /// One of them runs: the game's log must be followed, page or no page.
    pub fn any(&self) -> bool { self.hub().all.iter().any(|e| e.thread.is_some()) }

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
impl Hub {
    /// The entries after a tool's first, each with its own of the features that want that. Nearly always none.
    fn copies(&mut self, settings: &Value) -> Vec<(&'static str, i64)> {
        let widgets = settings["widgets"].as_array().map_or(&[][..], |w| w);
        let (mut there, mut new) = (vec![], vec![]);
        for e in self.all.iter().filter(|e| e.copy.is_none()) {
            let kind = e.one.kinds()[0];
            for id in widgets.iter().filter(|w| w["wmType"] == kind).skip(1).filter_map(|w| w["wmId"].as_i64()) {
                there.push((kind, id));
                if !self.all.iter().any(|o| o.id == e.id && o.copy == Some(id)) && let Some(one) = e.one.copy(id) { new.push(Entry { id: e.id, copy: Some(id), one, thread: None, left: None }) }
            }
        }
        self.all.extend(new);
        for e in &self.all { if let Some(id) = e.copy { let kind = e.one.kinds()[0]; e.one.is_first(widgets.iter().find(|w| w["wmType"] == kind).is_some_and(|w| w["wmId"] == id)) } }
        there
    }
    fn log(&self) -> Option<&Opened> { self.logs[usize::from(self.played.poe2())].as_ref() }
    fn tell(&self, n: News) { for e in self.all.iter().filter(|e| e.thread.is_some()) { e.one.hear(n.clone()) } }
}
