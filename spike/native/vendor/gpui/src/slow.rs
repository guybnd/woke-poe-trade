//! What held a thread for long, for the app's log: a key of the player's waits meanwhile. (Ours: see `vendor/slow.patch`.)
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Shorter ones aren't felt.
pub const LONG: Duration = Duration::from_millis(60);
/// What began this soon after the last line, or before it, isn't told.
const AFTER: Duration = Duration::from_millis(100);
static TOLD: Mutex<Option<(Instant, Duration)>> = Mutex::new(None);
static TELL: OnceLock<Box<dyn Fn(String) + Send + Sync>> = OnceLock::new();

/// Who hears of it. Called on the thread that was held.
pub fn tell(f: impl Fn(String) + Send + Sync + 'static) {
    let _ = TELL.set(Box::new(f));
}

/// Told if it took long.
#[inline]
pub fn timed<R>(what: impl FnOnce() -> String, f: impl FnOnce() -> R) -> R {
    let from = Instant::now();
    let r = f();
    let took = from.elapsed();
    if took >= LONG
        && let Some(tell) = TELL.get()
    {
        // The line itself may be slow to print, and what this was a part of is told of already.
        let mut told = TOLD.lock().unwrap_or_else(|e| e.into_inner());
        // One that was mostly something else still is.
        if told.is_some_and(|(at, long)| from < at + AFTER && took < long * 2) {
            return r;
        }
        *told = Some((Instant::now(), took));
        drop(told);
        tell(format!("slow: {} took {} ms", what(), took.as_millis()));
    }
    r
}
