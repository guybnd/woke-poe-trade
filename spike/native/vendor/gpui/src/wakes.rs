//! Counts what wakes the app, to find what it does while nothing happens. (Ours: see
//! `vendor/idle.patch`.) Off, a count is one look at a flag. `crates/base` has the same file for
//! what knows nothing of GPUI.
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock, PoisonError};

static ON: AtomicBool = AtomicBool::new(false);
static COUNTS: Mutex<BTreeMap<String, u64>> = Mutex::new(BTreeMap::new());
static MISSED: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();

/// Starts counting.
pub fn start() {
    ON.store(true, Relaxed);
}

/// Whether it counts.
#[inline]
pub fn on() -> bool {
    ON.load(Relaxed)
}

/// One more of `what`.
#[inline]
pub fn count(what: &str) {
    if on() {
        add(what);
    }
}

#[cold]
fn add(what: &str) {
    let mut counts = COUNTS.lock().unwrap_or_else(PoisonError::into_inner);
    match counts.get_mut(what) {
        Some(n) => *n += 1,
        None => _ = counts.insert(what.to_string(), 1),
    }
}

/// A window's picture went to the screen.
#[inline]
pub fn frame_drawn(window: impl FnOnce() -> String) {
    if on() {
        add(&format!("frame drawn: {}", window()));
    }
}

/// What was counted since the last time, in the order of the names.
pub fn take() -> Vec<(String, u64)> {
    std::mem::take(&mut *COUNTS.lock().unwrap_or_else(PoisonError::into_inner)).into_iter().collect()
}

/// Told when a window needed a frame that nobody had asked for: it stood still for up to two seconds.
pub fn on_missed_frame(tell: impl Fn() + Send + Sync + 'static) {
    _ = MISSED.set(Box::new(tell));
}

/// A window needed a frame that nobody had asked for.
pub fn missed_frame() {
    count("frame nobody asked for");
    if let Some(tell) = MISSED.get() {
        tell();
    }
}
