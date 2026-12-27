//! What Settings › Performance shows of the app itself: the steps of the start
//! and how long the item hotkey takes. One for the whole run, whichever game.
//! The processes are read every 15 seconds, as today's app does.
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Arc, LazyLock};
use std::time::Duration;
use woke_pages::perf::Perf;

static PERF: LazyLock<Arc<Perf>> = LazyLock::new(Arc::default);
/// The first call starts the clock.
pub fn all() -> Arc<Perf> { PERF.clone() }
pub fn watch() { PERF.watch(Arc::new(woke_pages::desk::Windows)) }
pub fn mark(step: &str) { PERF.mark(step) }
pub fn took(what: &str, time: Duration) { PERF.record(what, time.as_secs_f64() * 1000.) }
pub fn in_game(on: bool) { PERF.game.store(on, Relaxed) }
