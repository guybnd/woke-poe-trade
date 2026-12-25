//! What held a thread for long, for the app's log: a key of the player's waits meanwhile. (Ours: see `vendor/slow.patch`.)
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// Shorter ones aren't felt.
pub const LONG: Duration = Duration::from_millis(60);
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
        tell(format!("slow: {} took {} ms", what(), took.as_millis()));
    }
    r
}
