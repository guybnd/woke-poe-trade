//! When the screen refresh thread may rest, and what wakes it. (Ours: see `vendor/idle.patch`.)
//!
//! The published crate asks every window to paint at every refresh of the screen, 240 times
//! a second on a fast one, whether or not anything changed. Here a window says that it wants
//! a frame (`FrameWish::want`, called by GPUI's frame waker and by the window procedure), and
//! it says so until a draw has served it. With no window wanting one the thread sleeps, but
//! for a look once every `TICK` at what Windows tells nobody of.
//!
//! No Windows call in here, so that `crates/ui/tests/rest.rs` can prove it anywhere.
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// A lost device, a window cloaked or shown with no message, a wake-up that was missed.
pub const TICK: Duration = Duration::from_secs(2);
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

    /// Sleeps till something is wanted, at most for `tick`.
    pub fn rest(&self, tick: Duration) -> Next {
        let until = Instant::now() + tick;
        let mut state = self.state();
        loop {
            if state.stopped {
                return Next::Stop;
            }
            if state.asked {
                state.resting = false;
                return Next::Refresh;
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                state.resting = false;
                return Next::Look;
            }
            state.resting = true;
            state = self.wake.wait_timeout(state, left).unwrap_or_else(PoisonError::into_inner).0;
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
        if !self.wanted.swap(true, SeqCst) {
            self.unserved.store(0, SeqCst);
        }
        if self.hidden.load(SeqCst) && self.drawn_hidden.load(SeqCst) >= HIDDEN_MOST {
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
