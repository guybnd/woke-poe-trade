//! When the screen refresh thread may rest, and what wakes it. (Ours: see `vendor/idle.patch`.)
//!
//! The published crate asks every window to paint at every refresh of the screen, 240 times
//! a second on a fast one, whether or not anything changed. Here a window says that it wants
//! a frame (`FrameWish::want`, called by GPUI's frame waker and by the window procedure), and
//! it says so until a draw has served it. With no window wanting one the thread sleeps. While
//! one is on the screen it looks now and then at what Windows tells nobody of (`Pace`): after
//! `TICK`, and while nothing happens ever later, to `TICK_MOST`. With none on the screen there is
//! nothing to look at, and it sleeps till one is shown or wants a frame.
//!
//! No Windows call in here, so that `crates/ui/tests/rest.rs` can prove it anywhere.
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// A lost device, a window cloaked or shown with no message, a wake-up that was missed.
pub const TICK: Duration = Duration::from_secs(2);
/// How late a look may come when the ones before it found nothing.
pub const TICK_MOST: Duration = Duration::from_secs(32);
/// Refreshes with nothing wanted before it rests. While it's awake every frame waits for the
/// screen, so a fast mouse can't have the app draw more often than the screen shows.
pub const LINGER: u32 = 4;
/// Refreshes a window may be asked to paint without doing so (it has no area, Windows sends no
/// paint for what is covered, or the app is busy). Then it's asked once a `TICK`. What was asked
/// stays with Windows till it's drawn, so nothing is lost by resting.
const UNSERVED_MOST: u32 = 240;
/// Frames a hidden window may draw one after the other: what is new on it is there when it's
/// shown. More than that, something moving, it draws once a `TICK` till it's shown.
const HIDDEN_MOST: u32 = 8;

#[derive(Default)]
struct State {
    /// Something was wanted since the thread last looked.
    asked: bool,
    /// Something is there to be looked at, now or (`soon`) within a `TICK`.
    look: bool,
    soon: bool,
    resting: bool,
    stopped: bool,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Next {
    /// A window wants a frame.
    Refresh,
    /// Nothing does: the look once in a while.
    Look,
    Stop,
}

#[derive(Default)]
pub struct FrameRest {
    state: Mutex<State>,
    wake: Condvar,
}

impl FrameRest {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Answers whether the thread was resting: then the caller draws at once, not a refresh later.
    fn ask(&self) -> bool {
        let mut state = self.state();
        state.asked = true;
        let rested = std::mem::take(&mut state.resting);
        drop(state);
        if rested {
            self.wake.notify_all();
        }
        rested
    }

    /// Windows told of something that only a look can put right: the graphics device is lost.
    pub fn look_now(&self) {
        self.state().look = true;
        self.wake.notify_all();
    }

    /// A look is due within a `TICK`, however long the rest was to be.
    fn look_soon(&self) {
        self.state().soon = true;
        self.wake.notify_all();
    }

    pub fn stop(&self) {
        self.state().stopped = true;
        self.wake.notify_all();
    }

    pub fn stopped(&self) -> bool {
        self.state().stopped
    }

    /// Whether anything was asked since this was last called.
    pub fn take_asked(&self) -> bool {
        std::mem::take(&mut self.state().asked)
    }

    /// Sleeps till something is wanted, at most for `tick`; with none, for as long as it takes.
    pub fn rest(&self, tick: Option<Duration>) -> Next {
        let mut until = tick.map(|t| Instant::now() + t);
        let mut state = self.state();
        loop {
            if state.stopped {
                return Next::Stop;
            }
            if state.asked {
                state.resting = false;
                return Next::Refresh;
            }
            if std::mem::take(&mut state.soon) {
                let soon = Instant::now() + TICK;
                until = Some(until.map_or(soon, |u| u.min(soon)));
            }
            let left = until.map(|u| u.saturating_duration_since(Instant::now()));
            if std::mem::take(&mut state.look) || left.is_some_and(|l| l.is_zero()) {
                state.resting = false;
                return Next::Look;
            }
            state.resting = true;
            state = match left {
                Some(left) => self.wake.wait_timeout(state, left).unwrap_or_else(PoisonError::into_inner).0,
                None => self.wake.wait(state).unwrap_or_else(PoisonError::into_inner),
            };
        }
    }
}

/// One window's: wanted from the moment it's said until a draw begins that serves it.
pub struct FrameWish {
    wanted: AtomicBool,
    unserved: AtomicU32,
    hidden: AtomicBool,
    drawn_hidden: AtomicU32,
    rest: Arc<FrameRest>,
}

impl FrameWish {
    pub fn new(rest: Arc<FrameRest>) -> Self {
        Self { wanted: AtomicBool::new(false), unserved: AtomicU32::new(0), hidden: AtomicBool::new(false), drawn_hidden: AtomicU32::new(0), rest }
    }

    /// Answers whether the thread was resting: then the caller asks for the paint itself.
    pub fn want(&self) -> bool {
        // Asked for once more while the last is still unserved, it gets no new patience: a window
        // that shows and never paints would keep the thread awake with every tick of its timers.
        let new = !self.wanted.swap(true, SeqCst);
        if new {
            self.unserved.store(0, SeqCst);
        }
        if self.hidden.load(SeqCst) && self.drawn_hidden.load(SeqCst) >= HIDDEN_MOST {
            if new {
                self.rest.look_soon();
            }
            return false;
        }
        self.rest.ask()
    }

    /// As the thread sees it. Answers whether it's to be asked for a paint now.
    pub fn seen(&self, shows: bool, next: Next) -> bool {
        self.hidden.store(!shows, SeqCst);
        if shows || next == Next::Look {
            self.drawn_hidden.store(0, SeqCst);
        }
        self.wanted() && (shows || self.drawn_hidden.load(SeqCst) < HIDDEN_MOST)
    }

    /// It comes on the screen, and has its frames from here on.
    pub fn shown(&self) {
        self.hidden.store(false, SeqCst);
        self.drawn_hidden.store(0, SeqCst);
        self.unserved.store(0, SeqCst);
    }

    pub fn wanted(&self) -> bool {
        self.wanted.load(SeqCst)
    }

    /// A draw begins. What is wanted during it is for the next one.
    pub fn serve(&self) {
        self.wanted.store(false, SeqCst);
        self.unserved.store(0, SeqCst);
        if self.hidden.load(SeqCst) {
            self.drawn_hidden.fetch_add(1, SeqCst);
        }
    }

    /// The window is asked to paint. Answers whether the next refresh is worth staying awake for.
    pub fn asked_to_paint(&self) -> bool {
        self.unserved.fetch_add(1, SeqCst) < UNSERVED_MOST
    }
}

/// Counts the refreshes since a frame was wanted.
#[derive(Default)]
pub struct Linger(u32);

impl Linger {
    /// After a refresh: whether to rest now.
    pub fn over(&mut self, wanted: bool) -> bool {
        self.0 = if wanted { 0 } else { self.0 + 1 };
        self.0 >= LINGER
    }
}

/// What a look found, all windows together.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Default)]
pub enum Found {
    /// No window is on the screen. One that comes there says so itself.
    #[default]
    Nothing,
    /// One is, or Windows only keeps it from being seen, and nothing is wanted.
    Still,
    /// It wants a frame that wasn't painted yet.
    Waiting,
}

/// How long to rest.
pub struct Pace(Duration);

impl Default for Pace {
    fn default() -> Self {
        Self(TICK)
    }
}

impl Pace {
    /// `after`: what the thread just did. `tells`: the graphics device says by itself when it's lost;
    /// one that doesn't is looked at every `TICK` while a window shows.
    pub fn rest(&mut self, after: Next, found: Found, tells: bool) -> Option<Duration> {
        self.0 = match (after, found) {
            // Something was drawn, or was to be: what went wrong with it shows soon after.
            (Next::Refresh, _) | (_, Found::Waiting) => TICK,
            (_, Found::Nothing) => {
                self.0 = TICK;
                return None;
            }
            (_, Found::Still) => if tells { (self.0 * 2).min(TICK_MOST) } else { TICK },
        };
        Some(self.0)
    }
}
