//! One lock for the whole program, held around every read, change and write of
//! `apt-data/woke-app.json`. `crates/setup` and `crates/background` each keep
//! some of its settings: without it, one's write could undo the other's.
use std::sync::{Mutex, MutexGuard, PoisonError};

static FILE: Mutex<()> = Mutex::new(());

/// Read the file after this, not before, and keep the answer until it is
/// written. Never twice on one thread: the second would wait for ever.
#[must_use = "the lock is let go at once"]
pub fn hold() -> MutexGuard<'static, ()> {
    FILE.lock().unwrap_or_else(PoisonError::into_inner)
}
