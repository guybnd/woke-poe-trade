//! Keeps the picked league's prices loaded: every half hour while someone
//! prices things or something that is always on follows them, sooner after a
//! failure. Today's rules (background/Prices.ts, market/collector.ts).

use woke_settings::played::Played;
use super::book::{PriceBook, Row, poe1_path};
use super::poe2::{self, DaysStore, Day1Table};
use crate::client::{Client, Clock, Inner};
use crate::http::Request;
use crate::job::{CANCELLED, Cancel, lock};
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

const RETRY_INTERVAL_MS: f64 = 4.0 * 60_000.0;
const UPDATE_INTERVAL_MS: f64 = 31.0 * 60_000.0;
const INTEREST_SPAN_MS: f64 = 20.0 * 60_000.0;
const FAILED_RETRY_MS: f64 = 60_000.0;
const STUCK_DOWNLOAD_MS: f64 = 2.0 * 60_000.0;
/// PoE 2's thirty-odd categories go out this many at a time.
const PARALLEL: usize = 6;
/// The page's thirty-odd PoE 2 lists come one after the other: read once they're all in.
const FOLLOW_MS: f64 = 10_000.0;

const NINJA: &str = "poe.ninja";

/// When to download. Times are ms on a clock that only runs forward.
#[derive(Clone, Debug)]
pub struct Schedule {
    updated: f64,
    failed: f64,
    wanted: f64,
    /// Wanted all the time, with nothing open too.
    kept: bool,
    started: Option<f64>,
}

impl Default for Schedule {
    fn default() -> Self {
        const NEVER: f64 = f64::NEG_INFINITY;
        Schedule { updated: NEVER, failed: NEVER, wanted: NEVER, kept: false, started: None }
    }
}

impl Schedule {
    /// Someone looks at prices now.
    pub fn want(&mut self, now: f64) {
        self.wanted = now;
    }
    pub fn is_loading(&self) -> bool {
        self.started.is_some()
    }
    pub fn is_due(&self, now: f64) -> bool {
        now - self.updated >= UPDATE_INTERVAL_MS
            && (self.kept || now - self.wanted <= INTEREST_SPAN_MS)
            && now - self.failed >= FAILED_RETRY_MS
            // Asking joins a running download; only a stuck one starts over.
            && self.started.is_none_or(|at| now - at >= STUCK_DOWNLOAD_MS)
    }
    pub fn start(&mut self, now: f64) {
        self.started = Some(now);
    }
    /// `live`: when poe.ninja was asked for these prices. None: it failed, or
    /// gave stand-ins alone, which are asked for again soon.
    pub fn done(&mut self, live: Option<f64>, now: f64) {
        self.started = None;
        if let Some(at) = live {
            (self.updated, self.failed) = (at, f64::NEG_INFINITY);
        } else {
            self.failed = now;
        }
    }
    fn new_league(&mut self) {
        *self = Schedule { wanted: self.wanted, kept: self.kept, ..Default::default() };
    }
}

/// A league's prices, to go on with: after the game was started again, or on
/// the way back from another league. They count from when they were loaded.
#[derive(Clone)]
pub struct Last {
    league: String,
    pub poe2: bool,
    /// By the PC's clock: another client's runs from its own start.
    at: f64,
    book: Arc<PriceBook>,
}
impl Last {
    fn age(&self, clock: &dyn Clock) -> Option<f64> {
        Some(clock.wall() - self.at).filter(|age| (0.0..UPDATE_INTERVAL_MS).contains(age))
    }
}

struct State {
    schedule: Schedule,
    last: Option<Last>,
    /// The page brought newer lists: when to read them too.
    follow: Option<f64>,
    /// The league with prices to load, if the picked one has any.
    league: Option<String>,
    poe2: bool,
    book: Arc<PriceBook>,
    download: Cancel,
    stopped: bool,
}

struct Shared {
    client: Arc<Inner>,
    state: Mutex<State>,
    wake: Condvar,
    last_good: Mutex<HashMap<String, Vec<Row>>>,
    store_dir: PathBuf,
    data_dir: Mutex<PathBuf>,
    changed: Box<dyn Fn() + Send + Sync>,
    /// Where the hours everybody shares are kept; none: they aren't asked for.
    hours: Mutex<Option<PathBuf>>,
}

/// The app's one price store. Dropping it stops it.
pub struct Prices(Arc<Shared>);

impl Drop for Prices {
    fn drop(&mut self) {
        {
            let mut s = lock(&self.0.state);
            s.stopped = true;
            s.download.cancel();
        }
        self.0.wake.notify_all();
    }
}
impl State {
    /// The prices in use, to go on with later.
    fn keep(&mut self, clock: &dyn Clock) {
        let Some(league) = self.league.clone() else { return };
        let age = clock.now() - self.schedule.updated;
        if age < UPDATE_INTERVAL_MS && !self.book.is_empty() {
            self.last = Some(Last { league, poe2: self.poe2, at: clock.wall() - age, book: self.book.clone() });
        }
    }
}

impl Prices {
    /// `store_dir`: where PoE 2's daily record is kept. `data_dir`: the game
    /// data folder (renderer/public/data). `changed` is called from a worker
    /// thread when prices or `is_loading` change.
    pub fn new(client: &Client, store_dir: PathBuf, data_dir: PathBuf, changed: impl Fn() + Send + Sync + 'static) -> Self {
        let shared = Arc::new(Shared {
            client: client.0.clone(),
            state: Mutex::new(State { schedule: Schedule::default(), last: None, follow: None, league: None, poe2: false, book: Arc::default(), download: Cancel::default(), stopped: false }),
            wake: Condvar::new(),
            last_good: Mutex::default(),
            store_dir,
            data_dir: Mutex::new(data_dir),
            changed: Box::new(changed),
            hours: Mutex::default(),
        });
        let weak = Arc::downgrade(&shared);
        client.0.lists.on_heard(Box::new(move |path| {
            let Some(s) = weak.upgrade() else { return };
            let now = s.client.clock.now();
            let mut state = lock(&s.state);
            let ours = state.league.as_ref().is_some_and(|l| path.contains(&format!("?league={l}&")) && path.starts_with(if state.poe2 { "/poe2/" } else { "/poe1/" }));
            if ours && !state.schedule.is_loading() && now - state.schedule.updated > FOLLOW_MS {
                state.follow = Some(now + FOLLOW_MS);
            }
            drop(state);
            s.wake.notify_all();
        }));
        let ticking = shared.clone();
        let _ = std::thread::Builder::new().name("woke-prices".into()).spawn(move || tick(ticking));
        Prices(shared)
    }

    /// Downloads the prices of the hours the app was closed too, for the graphs (hours.rs).
    pub fn with_hours(self, kept: PathBuf) -> Self {
        *lock(&self.0.hours) = Some(kept);
        self
    }
    /// Whether prices are kept fresh with nothing open.
    pub fn keep(&self, on: bool) {
        let was = std::mem::replace(&mut lock(&self.0.state).schedule.kept, on);
        if on && !was {
            start(&self.0, false);
        }
    }
    /// Looks now whether the clock says it's time, as it does every four minutes.
    pub fn look(&self) {
        let _state = lock(&self.0.state);
        self.0.wake.notify_all();
    }
    /// Stops for good, whoever still holds it. The prices stay readable.
    pub fn stop(&self) {
        let mut s = lock(&self.0.state);
        s.stopped = true;
        s.download.cancel();
        drop(s);
        self.0.wake.notify_all();
    }
    /// What the next store can go on with, and going on with it. Before `play`.
    pub fn last(&self) -> Option<Last> {
        let mut s = lock(&self.0.state);
        s.keep(&*self.0.client.clock);
        s.last.clone()
    }
    pub fn go_on(&self, last: Option<Last>) {
        lock(&self.0.state).last = last;
    }

    /// The game and league to price in. Another one drops the old prices at once.
    pub fn play(&self, played: &Played) {
        let (league, poe2) = (played.priced.as_deref(), played.poe2());
        let kept = {
            let mut s = lock(&self.0.state);
            if s.league.as_deref() == league && s.poe2 == poe2 {
                return;
            }
            s.download.cancel();
            let clock = &self.0.client.clock;
            let last = s.last.take();
            s.keep(&**clock);
            s.league = league.map(String::from);
            s.poe2 = poe2;
            s.follow = None;
            s.schedule.new_league();
            // Loaded less than a refresh ago: as good as if they had never gone.
            let last = last.filter(|l| Some(l.league.as_str()) == league && l.poe2 == poe2);
            match last.and_then(|l| Some((l.age(&**clock)?, l.book))) {
                Some((age, book)) => {
                    s.schedule.updated = clock.now() - age;
                    s.book = book;
                    true
                }
                None => {
                    s.book = Arc::new(PriceBook::empty(league.unwrap_or(""), poe2));
                    false
                }
            }
        };
        (self.0.changed)();
        start(&self.0, !kept);
    }

    /// Newer game data, for the next load.
    pub fn read_from(&self, data_dir: PathBuf) {
        *lock(&self.0.data_dir) = data_dir;
    }

    /// Someone looks at prices: loads them if they are due.
    pub fn want(&self) {
        lock(&self.0.state).schedule.want(self.0.client.clock.now());
        start(&self.0, false);
    }

    /// The player asks for another try after one that failed: now, not at its next turn. Prices
    /// that are fresh stay, a running download is joined, and a pause of poe.ninja's is kept.
    pub fn again(&self) {
        if self.0.client.ninja_left() > 0. { return }
        {
            let mut s = lock(&self.0.state);
            s.schedule.want(self.0.client.clock.now());
            s.schedule.failed = f64::NEG_INFINITY;
        }
        start(&self.0, false);
    }

    /// The prices now; empty before the first load.
    pub fn book(&self) -> Arc<PriceBook> {
        lock(&self.0.state).book.clone()
    }

    pub fn is_loading(&self) -> bool {
        lock(&self.0.state).schedule.is_loading()
    }
}

/// Looks every four minutes whether prices are due, until the store is gone.
fn tick(s: Arc<Shared>) {
    let mut look = s.client.clock.now() + RETRY_INTERVAL_MS;
    loop {
        let mut state = lock(&s.state);
        if state.stopped {
            return;
        }
        let now = s.client.clock.now();
        let follow = state.follow.filter(|at| *at <= now).is_some();
        if follow {
            state.follow = None;
        }
        if follow || now >= look {
            let old = state.last.take_if(|l| l.age(&*s.client.clock).is_none());
            drop(state);
            drop(old);
            if now >= look {
                look = now + RETRY_INTERVAL_MS;
                s.client.lists.tidy(now);
            }
            start(&s, follow);
            continue;
        }
        let wait = state.follow.unwrap_or(look).min(look) - now;
        let _ = s.wake.wait_timeout(state, Duration::from_millis(wait.max(1.0) as u64));
    }
}

/// Prices never take their turn from the game or a price check.
fn behind_the_game() {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL};
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    }
}

/// `due`: whatever the schedule says.
fn start(shared: &Arc<Shared>, due: bool) {
    let (cancel, league, poe2) = {
        let mut s = lock(&shared.state);
        let now = shared.client.clock.now();
        let Some(league) = s.league.clone() else { return };
        // `due` or not, a running download brings the same.
        if due && s.schedule.is_loading() {
            return;
        }
        if s.stopped || !due && !s.schedule.is_due(now) {
            return;
        }
        s.download.cancel();
        s.download = Cancel::default();
        s.schedule.start(now);
        (s.download.clone(), league, s.poe2)
    };
    (shared.changed)();
    let s = shared.clone();
    let _ = std::thread::Builder::new().name("woke-prices".into()).spawn(move || {
        behind_the_game();
        let got = download(&s, &league, poe2, &cancel);
        // The old prices are let go of after the lock: that takes a moment, and a check asks for the new ones.
        let _old;
        {
            let mut state = lock(&s.state);
            // Replaced by a newer download, or the league changed.
            if cancel.is_cancelled() {
                return;
            }
            let now = s.client.clock.now();
            state.schedule.done(got.as_ref().ok().filter(|(_, b)| !b.not_live).map(|g| g.0), now);
            // The last good prices stay after a failure.
            if let Ok((_, mut book)) = got {
                // A missing Divine Orb row keeps the last rate.
                book.divine = book.divine.or(state.book.divine);
                book.exalt = book.exalt.or(state.book.exalt);
                _old = std::mem::replace(&mut state.book, Arc::new(book));
            }
        }
        (s.changed)();
        let hours = lock(&s.hours).clone();
        if let Some(kept) = hours { super::hours::refresh(&kept, &league, poe2, |r| s.client.transport.send(r)) }
    });
}

fn download(s: &Shared, league: &str, poe2: bool, cancel: &Cancel) -> Result<(f64, PriceBook), String> {
    let (at, text) = if poe2 { poe2_text(s, league, cancel)? } else { poe1_text(&s.client, league)? };
    // They may have come with the page's, a few minutes ago. In whole milliseconds, as today's app
    // has it: saved prices are found again by this number, and it names their file.
    let age = s.client.clock.now() - at;
    Ok((at, PriceBook::read(text, league, poe2, (s.client.clock.wall() - age).round())?))
}

fn poe1_text(c: &Inner, league: &str) -> Result<(f64, String), String> {
    let (at, answer) = c.lists.get(c, &Request::get(NINJA, poe1_path(league)), false)?;
    if !answer.ok() {
        return Err(format!("HTTP {}", answer.status));
    }
    Ok((at, String::from_utf8(answer.body).map_err(|e| e.to_string())?))
}

fn poe2_text(s: &Shared, league: &str, cancel: &Cancel) -> Result<(f64, String), String> {
    let oldest = Mutex::new(s.client.clock.now());
    let data_dir = lock(&s.data_dir).clone();
    let sources = poe2::sources(league, &poe2::read_groups(&data_dir));
    let next = AtomicUsize::new(0);
    let answers: Mutex<Vec<Option<Value>>> = Mutex::new(vec![None; sources.len()]);
    std::thread::scope(|scope| {
        for _ in 0..PARALLEL {
            scope.spawn(|| {
                behind_the_game();
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(source) = sources.get(i).filter(|_| !cancel.is_cancelled()) else { return };
                    let answer = s.client.lists.get(&s.client, &Request::get(NINJA, source.path.clone()), false).ok().filter(|a| a.1.ok()).and_then(|(at, a)| {
                        let mut oldest = lock(&oldest);
                        *oldest = oldest.min(at);
                        drop(oldest);
                        a.json().ok()
                    });
                    lock(&answers)[i] = answer;
                }
            });
        }
    });
    if cancel.is_cancelled() {
        return Err(CANCELLED.into());
    }
    let answers: Vec<_> = sources.into_iter().zip(answers.into_inner().unwrap_or_else(|e| e.into_inner())).collect();
    let now = s.client.clock.wall();
    let store = DaysStore(&s.store_dir);
    let mut days = store.load(league);
    let kinds: Vec<&str> = answers.iter().map(|a| &*a.0.kind).collect();
    store.fill(league, &mut days, &kinds, now);
    // Read only in a new league's first week.
    let day1 = crate::trade::leagues::poe2_league_start(league).and_then(|_| Day1Table::read(&data_dir));
    let text = poe2::overviews(league, &answers, &mut lock(&s.last_good), &mut days, day1.as_ref(), now)?;
    store.save(league, &days);
    store.prune(now);
    Ok((oldest.into_inner().unwrap_or_else(|e| e.into_inner()), text))
}
