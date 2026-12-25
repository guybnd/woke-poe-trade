//! What woke the app and what it cost, to see that it does nothing while nothing happens:
//! `WOKE_WAKES=1` writes one line a minute, `WOKE_WAKES=10` one every ten seconds. Off, a count
//! is one look at a flag, and this thread isn't there.
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

/// A frame that nobody asked for is a fault of ours (vendor/gpui_platform_windows/src/rest.rs):
/// said once a run, counted or not.
fn tell_missed() {
    static TOLD: std::sync::Once = std::sync::Once::new();
    gpui::wakes::on_missed_frame(|| TOLD.call_once(|| say("fault: a window needed a frame that nobody asked for")));
}
fn say(line: &str) {
    crate::faults::note(line);
    println!("{line}");
}

pub fn follow() {
    tell_missed();
    let Some(each) = std::env::var("WOKE_WAKES").ok().and_then(|s| s.parse::<u64>().ok()).filter(|s| *s > 0) else { return };
    let each = Duration::from_secs(if each == 1 { 60 } else { each });
    gpui::wakes::start();
    woke_base::wakes::start();
    let _ = std::thread::Builder::new().name("wakes".into()).spawn(move || {
        // SAFETY: only reads the processor's clock.
        let clock = || unsafe { std::arch::x86_64::_rdtsc() };
        let (mut before, mut threads, mut from) = (crate::memory::busy(), crate::threads::of(std::process::id()), (Instant::now(), clock()));
        loop {
            std::thread::sleep(each);
            let (now, now_threads, to) = (crate::memory::busy(), crate::threads::of(std::process::id()), (Instant::now(), clock()));
            let per_ms = to.1.wrapping_sub(from.1) as f64 / (to.0 - from.0).as_secs_f64() / 1000.;
            say(&line(each, &spent(&before, &now, per_ms), &crate::threads::busiest(&threads, &now_threads, per_ms), &[gpui::wakes::take(), woke_base::wakes::take()].concat()));
            (before, threads, from) = (now, now_threads, to);
        }
    });
}

type Busy = BTreeMap<u32, (&'static str, f64, u64)>;
/// Processor ms by kind of process since the last reading, as Windows says and by the cycles, the
/// busiest first. What a process that ended had used since then is lost.
fn spent(before: &Busy, now: &Busy, per_ms: f64) -> Vec<(&'static str, f64, f64)> {
    let mut kinds = BTreeMap::<&'static str, (f64, f64)>::new();
    for (id, (kind, ms, cycles)) in now {
        let (_, was, turned) = before.get(id).copied().unwrap_or((kind, 0., 0));
        let k = kinds.entry(kind).or_default();
        *k = (k.0 + (ms - was).max(0.), k.1 + cycles.saturating_sub(turned) as f64 / per_ms);
    }
    let mut all: Vec<_> = kinds.into_iter().map(|(kind, (ms, by))| (kind, ms, by)).collect();
    all.sort_by(|a, b| b.2.total_cmp(&a.2));
    all
}

/// Read by tools/test/parts/idle-cost.mjs.
fn line(over: Duration, spent: &[(&str, f64, f64)], threads: &[(String, f64, f64)], counts: &[(String, u64)]) -> String {
    let each: Vec<String> = spent.iter().map(|(kind, ms, by)| format!("{kind} {ms:.0}/{by:.1}")).collect();
    let counts: Vec<String> = counts.iter().map(|(what, n)| format!("{what} {n}")).collect();
    let sum = |f: fn(&(&str, f64, f64)) -> f64| spent.iter().map(f).sum::<f64>();
    format!("wakes in {} s: {:.0} ms, by cycles {:.1} ({}; threads: {}); {}", over.as_secs(), sum(|s| s.1), sum(|s| s.2), each.join(", "), crate::threads::told(threads), if counts.is_empty() { "nothing woke".into() } else { counts.join(", ") })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_line() {
        let before = BTreeMap::from([(1, ("app", 100., 1000)), (2, ("page", 50., 0))]);
        let now = BTreeMap::from([(1, ("app", 130., 1250)), (2, ("page", 50., 0)), (3, ("page", 4., 30))]);
        assert_eq!(line(Duration::from_secs(60), &spent(&before, &now, 10.), &[("looks".into(), 15.6, 20.), ("main".into(), 0., 5.)], &[("log look".into(), 600)]), "wakes in 60 s: 34 ms, by cycles 28.0 (app 30/25.0, page 4/3.0; threads: looks 16/20.0, main 0/5.0); log look 600");
        assert_eq!(line(Duration::from_secs(60), &[], &[], &[]), "wakes in 60 s: 0 ms, by cycles 0.0 (; threads: ); nothing woke");
    }
}
