//! A feature's thread, and the handle its windows hold.
use crate::app::{App, Unsent};
use crate::log::{Line, Opened};
use crate::{Cx, Feature, Log, Played};
use futures::channel::mpsc as wake;
use serde_json::Value;
use woke_net::prices::book::PriceBook;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub(crate) type Then<F> = Box<dyn FnOnce(&mut F, &mut Cx<F>) + Send>;
pub(crate) enum Msg<F: Feature> {
    Do(F::Do),
    Done(Then<F>),
    Opened(Opened),
    /// `to`: so far the log is read with these.
    Lines { lines: Arc<[Line]>, to: u64 },
    Played(Played),
    Prices(Arc<PriceBook>),
    Settings,
    /// The last: whether the overlay was open.
    Key(String, i64, String, bool),
    Sent(u32, Result<(), Unsent>),
    Told(Arc<str>, Arc<Value>),
    Stop,
}

/// Rings when there is something new to draw. Rings for many changes at once count as one.
pub type Watch = wake::Receiver<()>;

pub(crate) struct Shared<F: Feature> {
    state: Mutex<Option<Arc<F::State>>>,
    /// With which of its runs this is.
    to: Mutex<(u64, Option<Sender<Msg<F>>>)>,
    /// One list for the first and its copies: what rings one rings all.
    watches: Arc<Mutex<Vec<wake::Sender<()>>>>,
    /// Of a tool that is there twice: those after the first, by their number in the settings.
    copies: Mutex<Vec<(i64, Handle<F>)>>,
    /// Of a copy: the first's handle, and whether that has its entry now, because the one before it was removed.
    first: Option<(Handle<F>, AtomicBool)>,
}
use woke_base::lock;

/// For a window, a card or a menu: good as long as the app runs, whether the
/// feature is on or not. Nothing here waits.
pub struct Handle<F: Feature>(pub(crate) Arc<Shared<F>>);
impl<F: Feature> Clone for Handle<F> { fn clone(&self) -> Self { Handle(self.0.clone()) } }
impl<F: Feature> Handle<F> {
    pub(crate) fn new() -> Self { Self::made(Arc::default(), None) }
    fn made(watches: Arc<Mutex<Vec<wake::Sender<()>>>>, first: Option<(Handle<F>, AtomicBool)>) -> Self { Handle(Arc::new(Shared { state: Mutex::default(), to: Mutex::new((0, None)), watches, copies: Mutex::default(), first })) }
    /// The one for the window with this number (`at.id`): its own with `OWN_COPY` and a tool that is
    /// there twice, else this. Ask as the window is made.
    pub fn of(&self, id: i64) -> Handle<F> { lock(&self.0.copies).iter().find(|c| c.0 == id).map_or(self, |c| &c.1).clone() }
    /// The tool's others that are there, each with its number. For what goes by a feature's state and has no window.
    pub fn others(&self) -> Vec<(i64, Handle<F>)> { lock(&self.0.copies).clone() }
    /// Of one of those, its number, as long as it speaks for itself. None: it's the tool's first.
    pub fn apart(&self) -> Option<i64> {
        let (first, is) = self.0.first.as_ref()?;
        if is.load(SeqCst) { return None }
        lock(&first.0.copies).iter().find(|c| Arc::ptr_eq(&c.1.0, &self.0)).map(|c| c.0)
    }
    pub(crate) fn copy(&self, id: i64) -> Handle<F> {
        let mut all = lock(&self.0.copies);
        if let Some(c) = all.iter().find(|c| c.0 == id) { return c.1.clone() }
        let new = Self::made(self.0.watches.clone(), Some((self.clone(), AtomicBool::new(false))));
        all.push((id, new.clone()));
        new
    }
    /// Its entry is the tool's first now, or no longer.
    pub(crate) fn is_first(&self, now: bool) { if let Some((_, is)) = &self.0.first && is.swap(now, SeqCst) != now { self.ring() } }
    /// Who speaks for it.
    fn now(&self) -> &Handle<F> { self.0.first.as_ref().filter(|f| f.1.load(SeqCst)).map_or(self, |f| &f.0) }
    /// None: its tool is off, or it hasn't started yet.
    pub fn state(&self) -> Option<Arc<F::State>> { lock(&self.now().0.state).clone() }
    pub fn act(&self, what: F::Do) { self.now().send(Msg::Do(what)) }
    pub fn watch(&self) -> Watch {
        let (ring, heard) = wake::channel(0);
        lock(&self.0.watches).push(ring);
        heard
    }
    pub(crate) fn send(&self, m: Msg<F>) { if let Some(to) = &lock(&self.0.to).1 { let _ = to.send(m); } }
    fn show(&self, state: Option<F::State>) {
        *lock(&self.0.state) = state.map(Arc::new);
        self.ring();
    }
    fn ring(&self) {
        // Full: it was rung before, and nobody has looked yet.
        lock(&self.0.watches).retain_mut(|w| !w.try_send(()).is_err_and(|e| e.is_disconnected()));
    }
}

/// So often in a minute it's made anew, then it stays off.
const FAULTS: usize = 3;

/// `entry`: of a copy, its number in the settings.
pub(crate) fn start<F: Feature>(handle: &Handle<F>, entry: Option<i64>, make: Arc<dyn Fn() -> F + Send + Sync>, app: Arc<dyn App>, played: Played, after: Option<JoinHandle<()>>) -> JoinHandle<()> {
    let (to, asked) = channel();
    let n = { let mut now = lock(&handle.0.to); *now = (now.0 + 1, Some(to.clone())); now.0 };
    let handle = handle.clone();
    std::thread::Builder::new().name(F::KINDS[0].into()).spawn(move || {
        // It reads the files the other one may still be writing.
        if let Some(t) = after { let _ = t.join(); }
        run(&handle, entry, &*make, app, played, to, &asked);
        // Another may have been started since, and waits.
        let mut now = lock(&handle.0.to);
        if now.0 == n { now.1 = None; drop(now); handle.show(None) }
    }).expect("a thread")
}

fn run<F: Feature>(handle: &Handle<F>, entry: Option<i64>, make: &dyn Fn() -> F, app: Arc<dyn App>, played: Played, to: Sender<Msg<F>>, asked: &Receiver<Msg<F>>) {
    let name = F::KINDS[0];
    let mut faults: Vec<Instant> = vec![];
    let mut cx = Cx::new(app.clone(), played, entry, to);
    let mut logs = Logs::default();
    'anew: loop {
        let guarded = |f: &mut dyn FnMut()| catch_unwind(AssertUnwindSafe(f)).is_ok();
        let mut made: Option<F> = None;
        (cx.changed, cx.tick) = (true, None);
        let mut ok = guarded(&mut || {
            let f = made.insert(make());
            cx.again = false;
            f.start(&mut cx);
            logs.again(f, &mut cx);
        });
        if let Some(mut f) = made {
            while ok {
                if std::mem::take(&mut cx.changed) { ok = guarded(&mut || handle.show(Some(f.state()))); if !ok { break } }
                let kept = f.docs().iter().filter_map(|d| d.due()).min();
                let msg = match [cx.tick, kept].into_iter().flatten().min() {
                    None => asked.recv().map_err(|_| RecvTimeoutError::Disconnected),
                    Some(at) => asked.recv_timeout(at.saturating_duration_since(Instant::now())),
                };
                let mut msg = match msg { Ok(m) => Some(m), Err(RecvTimeoutError::Timeout) => None, Err(RecvTimeoutError::Disconnected) => Some(Msg::Stop) };
                if matches!(msg, Some(Msg::Stop)) {
                    guarded(&mut || f.stop(&mut cx));
                    cx.finish();
                    // What the files' lane still had to say, and with that the files as they should be.
                    while let Ok(m) = asked.try_recv() { if let Msg::Done(then) = m { let mut then = Some(then); guarded(&mut || if let Some(t) = then.take() { t(&mut f, &mut cx) }); } }
                    guarded(&mut || for d in f.docs() { if d.due().is_some() { d.again(&*app); } });
                    cx.finish();
                    break 'anew
                }
                ok = guarded(&mut || {
                    if let Some(m) = msg.take() { hear(&mut f, m, &mut logs, &mut cx) }
                    let now = Instant::now();
                    if cx.tick.is_some_and(|t| t <= now) { cx.tick = None; f.tick(&mut cx) }
                    if f.docs().into_iter().filter(|d| d.due().is_some_and(|t| t <= now)).fold(false, |c, d| d.again(&*app) | c) { cx.changed = true }
                });
            }
            // What it still had to write isn't what the fault was about.
            guarded(&mut || for d in f.docs() { if d.due().is_some() { d.again(&*app); } });
        }
        let now = Instant::now();
        faults.retain(|t| now.duration_since(*t) < Duration::from_secs(60));
        faults.push(now);
        app.log(&format!("{name}: a fault, {}", if faults.len() >= FAULTS { "and it stays off" } else { "started again" }));
        if faults.len() >= FAULTS { cx.finish(); break }
    }
}

fn hear<F: Feature>(f: &mut F, m: Msg<F>, logs: &mut Logs, cx: &mut Cx<F>) {
    cx.at_press = None;
    match m {
        Msg::Do(what) => f.act(what, cx),
        Msg::Done(then) => then(f, cx),
        Msg::Opened(log) => logs.opened(f, log, cx),
        Msg::Lines { lines, to } => logs.live(f, &lines, to, cx),
        Msg::Played(p) => {
            let was = std::mem::replace(&mut cx.played, p);
            if !was.same_place(&cx.played) { cx.no_prices() }
            f.played(&was, cx)
        }
        Msg::Prices(book) => { cx.prices = book; f.prices(cx) }
        Msg::Settings => f.settings(cx),
        Msg::Key(kind, id, what, up) => { cx.at_press = Some(up); f.key(&kind, id, &what, cx) }
        Msg::Sent(id, how) => f.sent(id, how, cx),
        Msg::Told(topic, data) => f.told(&topic, &data, cx),
        Msg::Stop => {}
    }
    if std::mem::take(&mut cx.again) && logs.now.as_ref().is_some_and(|o| o.poe2 == cx.played.poe2()) { logs.back(f, 0, true, cx) }
}

/// The logs this feature has read, and how far.
#[derive(Default)]
struct Logs { now: Option<Opened>, before: Vec<Opened>, /** While lines are read back: a fault then was in them. */ reading: bool, /** So far after a fault in live lines, which it doesn't get again. */ past: Option<u64> }
impl Logs {
    fn opened<F: Feature>(&mut self, f: &mut F, log: Opened, cx: &mut Cx<F>) {
        let same = |o: &&Opened| o.path == log.path && o.id == log.id && o.at <= log.at;
        let had = self.now.as_ref().filter(same).map(|o| (o.at, false)).or_else(|| self.before.iter().find(same).map(|o| (o.at, true)));
        self.before.retain(|o| o.path != log.path);
        if let Some(was) = self.now.replace(log.clone()) && was.path != log.path { self.before.push(was) }
        self.back(f, had.map_or(0, |h| h.0), had.is_none_or(|h| h.1), cx);
    }
    fn live<F: Feature>(&mut self, f: &mut F, lines: &[Line], to: u64, cx: &mut Cx<F>) {
        self.past = Some(to);
        f.log(Log::Live(lines), cx);
        self.past = None;
        if let Some(o) = &mut self.now { o.at = to }
    }
    /// It was made anew after a fault, and knows of no line.
    fn again<F: Feature>(&mut self, f: &mut F, cx: &mut Cx<F>) {
        self.before.clear();
        if self.now.is_none() { return }
        if std::mem::take(&mut self.reading) { f.log(Log::Back { lines: &[], anew: true }, cx) } else { self.back(f, 0, true, cx) }
        if let (Some(to), Some(o)) = (self.past.take(), &mut self.now) { o.at = to }
    }
    fn back<F: Feature>(&mut self, f: &mut F, from: u64, anew: bool, cx: &mut Cx<F>) {
        let Some(log) = self.now.clone() else { return };
        self.reading = true;
        let since = f.back_to(cx);
        // More of the same: all of it, however old.
        let found = if since.is_none() || from >= log.at { vec![] } else { cx.app.read_back(&log.path, since.filter(|_| anew), from, log.at) };
        let mut last = 0;
        let lines: Vec<Line> = found.into_iter().map(|(text, at)| { last = at.unwrap_or(last); Line::new(&text, last, at, log.poe2) }).collect();
        f.log(Log::Back { lines: &lines, anew }, cx);
        self.reading = false;
    }
}
