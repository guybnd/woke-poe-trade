//! Keeps the picked league's prices loaded: every half hour while someone
//! prices things, sooner after a failure.

use super::book::{PriceBook, Row, poe1_path};
use super::poe2::{self, DaysStore, Day1Table};
use crate::client::{Client, Inner};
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

const NINJA: &str = "poe.ninja";

/// When to download. Times are ms on a clock that only runs forward.
#[derive(Clone, Debug)]
pub struct Schedule {
    updated: f64,
    failed: f64,
    wanted: f64,
    started: Option<f64>,
}

impl Default for Schedule {
    fn default() -> Self {
        const NEVER: f64 = f64::NEG_INFINITY;
        Schedule { updated: NEVER, failed: NEVER, wanted: NEVER, started: None }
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
            && now - self.wanted <= INTEREST_SPAN_MS
            && now - self.failed >= FAILED_RETRY_MS
            // Asking joins a running download; only a stuck one starts over.
            && self.started.is_none_or(|at| now - at >= STUCK_DOWNLOAD_MS)
    }
    pub fn start(&mut self, now: f64) {
        self.started = Some(now);
    }
    /// `live`: poe.ninja answered with prices; stand-ins alone are asked for again soon.
    pub fn done(&mut self, live: bool, now: f64) {
        self.started = None;
        if live {
            (self.updated, self.failed) = (now, f64::NEG_INFINITY);
        } else {
            self.failed = now;
        }
    }
    fn new_league(&mut self) {
        *self = Schedule { wanted: self.wanted, ..Default::default() };
    }
}

struct State {
    schedule: Schedule,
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

impl Prices {
    /// `store_dir`: where PoE 2's daily record is kept. `data_dir`: the game
    /// data folder (renderer/public/data). `changed` is called from a worker
    /// thread when prices or `is_loading` change.
    pub fn new(client: &Client, store_dir: PathBuf, data_dir: PathBuf, changed: impl Fn() + Send + Sync + 'static) -> Self {
        let shared = Arc::new(Shared {
            client: client.0.clone(),
            state: Mutex::new(State { schedule: Schedule::default(), league: None, poe2: false, book: Arc::default(), download: Cancel::default(), stopped: false }),
            wake: Condvar::new(),
            last_good: Mutex::default(),
            store_dir,
            data_dir: Mutex::new(data_dir),
            changed: Box::new(changed),
        });
        let ticking = shared.clone();
        let _ = std::thread::Builder::new().name("woke-prices".into()).spawn(move || tick(ticking));
        Prices(shared)
    }

    /// The league to price in: None for a private or Ruthless one. A change
    /// drops the old league's prices at once.
    pub fn set_league(&self, league: Option<&str>, poe2: bool) {
        {
            let mut s = lock(&self.0.state);
            if s.league.as_deref() == league && s.poe2 == poe2 {
                return;
            }
            s.download.cancel();
            s.league = league.map(String::from);
            s.poe2 = poe2;
            s.book = Arc::new(PriceBook::empty(league.unwrap_or(""), poe2));
            s.schedule.new_league();
        }
        (self.0.changed)();
        start(&self.0, true);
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
    loop {
        let wake = Duration::from_millis(RETRY_INTERVAL_MS as u64);
        let (guard, _) = s.wake.wait_timeout_while(lock(&s.state), wake, |s| !s.stopped).unwrap_or_else(|e| e.into_inner());
        if guard.stopped {
            return;
        }
        drop(guard);
        start(&s, false);
    }
}

fn start(shared: &Arc<Shared>, force: bool) {
    let (cancel, league, poe2) = {
        let mut s = lock(&shared.state);
        let now = shared.client.clock.now();
        let Some(league) = s.league.clone() else { return };
        if !force && !s.schedule.is_due(now) {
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
        let got = download(&s, &league, poe2, &cancel);
        {
            let mut state = lock(&s.state);
            // Replaced by a newer download, or the league changed.
            if cancel.is_cancelled() {
                return;
            }
            let now = s.client.clock.now();
            state.schedule.done(got.as_ref().is_ok_and(|b| !b.not_live), now);
            // The last good prices stay after a failure.
            if let Ok(mut book) = got {
                // A missing Divine Orb row keeps the last rate.
                book.divine = book.divine.or(state.book.divine);
                book.exalt = book.exalt.or(state.book.exalt);
                state.book = Arc::new(book);
            }
        }
        (s.changed)();
    });
}

fn download(s: &Shared, league: &str, poe2: bool, cancel: &Cancel) -> Result<PriceBook, String> {
    let text = if poe2 { poe2_text(s, league, cancel)? } else { poe1_text(&s.client, league)? };
    PriceBook::read(text, league, poe2, s.client.clock.wall())
}

fn poe1_text(c: &Inner, league: &str) -> Result<String, String> {
    let answer = c.transport.send(&Request::get(NINJA, poe1_path(league)))?;
    if !answer.ok() {
        return Err(format!("HTTP {}", answer.status));
    }
    String::from_utf8(answer.body).map_err(|e| e.to_string())
}

fn poe2_text(s: &Shared, league: &str, cancel: &Cancel) -> Result<String, String> {
    let data_dir = lock(&s.data_dir).clone();
    let sources = poe2::sources(league, &poe2::read_groups(&data_dir));
    let next = AtomicUsize::new(0);
    let answers: Mutex<Vec<Option<Value>>> = Mutex::new(vec![None; sources.len()]);
    std::thread::scope(|scope| {
        for _ in 0..PARALLEL {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(source) = sources.get(i).filter(|_| !cancel.is_cancelled()) else { return };
                    let answer = s.client.transport.send(&Request::get(NINJA, source.path.clone())).ok().filter(|a| a.ok()).and_then(|a| a.json().ok());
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
    // Read only in a new league's first week.
    let day1 = crate::trade::leagues::poe2_league_start(league).and_then(|_| Day1Table::read(&data_dir));
    let text = poe2::overviews(league, &answers, &mut lock(&s.last_good), &mut days, day1.as_ref(), now)?;
    store.save(league, &days);
    store.prune(now);
    Ok(text)
}
