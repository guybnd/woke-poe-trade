//! Settings › Performance: how much the app uses, read every 15 seconds.
//! Ported from main/src/woke/perf.ts.
use crate::desk::{Desk, Process};
use crate::time::now_ms;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const EVERY: Duration = Duration::from_secs(15);
const SAMPLES: usize = 40;
/// A long session: one every 5 minutes for a day. Not the first minute, when memory peaks.
const HISTORY: (usize, usize, usize) = (20, 288, 4);
const TIMINGS: usize = 50;

#[derive(Default)]
struct Series { count: u64, max: f64, recent: Vec<f64> }
#[derive(Default)]
struct Kept { marks: Vec<(String, u64)>, series: Vec<(String, Series)>, samples: Vec<Value>, history: Vec<Value>, taken: usize, before: HashMap<u32, f64> }

pub struct Perf { started: Instant, started_at: i64, kept: Mutex<Kept>, /** The game has the keyboard. */ pub game: AtomicBool, stop: Mutex<Option<Sender<()>>> }
fn round1(n: f64) -> f64 { (n * 10.).round() / 10. }

impl Default for Perf {
    fn default() -> Perf { Perf { started: Instant::now(), started_at: now_ms(), kept: Mutex::default(), game: AtomicBool::new(false), stop: Mutex::default() } }
}
impl Perf {
    /// A step of the start, once.
    pub fn mark(&self, name: &str) {
        let ms = self.started.elapsed().as_millis() as u64;
        let mut k = self.kept.lock().unwrap_or_else(|e| e.into_inner());
        if !k.marks.iter().any(|m| m.0 == name) { k.marks.push((name.into(), ms)) }
    }
    pub fn record(&self, name: &str, ms: f64) {
        let mut k = self.kept.lock().unwrap_or_else(|e| e.into_inner());
        let i = k.series.iter().position(|s| s.0 == name).unwrap_or_else(|| { k.series.push((name.into(), Series::default())); k.series.len() - 1 });
        let s = &mut k.series[i].1;
        s.count += 1;
        s.max = s.max.max(ms);
        s.recent.push(ms);
        if s.recent.len() > TIMINGS { s.recent.remove(0); }
    }
    /// Reads the processes from now on, until `self` goes.
    pub fn watch(self: &Arc<Self>, desk: Arc<dyn Desk>) {
        let (stop, stopped) = channel::<()>();
        {
            let mut kept = self.stop.lock().unwrap_or_else(|e| e.into_inner());
            // Dropping the one that is there would end its reading.
            if kept.is_some() { return }
            *kept = Some(stop);
        }
        let this = Arc::downgrade(self);
        let _ = std::thread::Builder::new().name("performance".into()).spawn(move || {
            let mut last = Instant::now();
            if let Some(p) = this.upgrade() { p.take(&desk.processes(), None) }
            while stopped.recv_timeout(EVERY) == Err(std::sync::mpsc::RecvTimeoutError::Timeout) {
                woke_base::wakes::count("performance reading");
                let Some(p) = this.upgrade() else { return };
                p.take(&desk.processes(), Some(last.elapsed().as_secs_f64() * 1000.));
                last = Instant::now();
            }
        });
    }
    /// `over`: ms since the last reading; none for the first, which only counts from.
    fn take(&self, now: &[Process], over: Option<f64>) {
        let cores = std::thread::available_parallelism().map_or(1., |n| n.get() as f64);
        let mut k = self.kept.lock().unwrap_or_else(|e| e.into_inner());
        let mut kinds: Vec<(&str, f64, f64)> = vec![];
        for p in now {
            // One new since the last reading used all of its time in between.
            let busy = p.busy_ms - k.before.get(&p.id).copied().unwrap_or(0.);
            let i = kinds.iter().position(|t| t.0 == p.kind).unwrap_or_else(|| { kinds.push((p.kind, 0., 0.)); kinds.len() - 1 });
            // A share of the whole PC, as Chromium counts it.
            kinds[i].1 += busy.max(0.) / over.unwrap_or(f64::INFINITY).max(1.) / cores * 100.;
            kinds[i].2 += p.memory as f64 / 1_048_576.;
        }
        k.before = now.iter().map(|p| (p.id, p.busy_ms)).collect();
        if over.is_none() { return }
        let list: Vec<Value> = kinds.iter().map(|t| json!({ "type": t.0, "cpuPercent": round1(t.1), "memoryMb": t.2.round() })).collect();
        let cpu = round1(kinds.iter().map(|t| round1(t.1)).sum());
        let memory: f64 = kinds.iter().map(|t| t.2.round()).sum();
        let at = now_ms();
        k.samples.push(json!({ "at": at, "gameFocused": self.game.load(Ordering::Relaxed), "cpuPercent": cpu, "memoryMb": memory, "byType": list }));
        if k.samples.len() > SAMPLES { k.samples.remove(0); }
        let (every, most, skip) = HISTORY;
        if k.taken >= skip && (k.taken - skip) % every == 0 {
            let pages = kinds.iter().find(|t| t.0 == "Browser").map_or(0., |t| t.2.round());
            k.history.push(json!({ "at": at, "cpuPercent": cpu, "memoryMb": memory, "overlayMb": pages }));
            if k.history.len() > most { k.history.remove(0); }
        }
        k.taken += 1;
    }
    pub fn snapshot(&self) -> Value {
        let k = self.kept.lock().unwrap_or_else(|e| e.into_inner());
        let timings: Vec<Value> = k.series.iter().map(|(name, s)| {
            let mut sorted = s.recent.clone();
            sorted.sort_by(f64::total_cmp);
            let at = |q: f64| sorted.get(((q * sorted.len() as f64) as usize).min(sorted.len().saturating_sub(1))).copied().unwrap_or(0.);
            json!({ "name": name, "count": s.count, "last": round1(s.recent.last().copied().unwrap_or(0.)), "median": round1(at(0.5)), "p95": round1(at(0.95)), "max": round1(s.max) })
        }).collect();
        let marks: Vec<Value> = k.marks.iter().map(|m| json!({ "name": m.0, "ms": m.1 })).collect();
        json!({ "startedAt": self.started_at, "marks": marks, "timings": timings, "processes": k.samples, "history": k.history })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_what_was_used_since_the_last_reading() {
        let p = Perf::default();
        let cores = std::thread::available_parallelism().unwrap().get() as f64;
        let read = |busy: f64| [Process { kind: "App", id: 1, busy_ms: busy, memory: 52_428_800 }, Process { kind: "Browser", id: 2, busy_ms: 0., memory: 104_857_600 }];
        p.take(&read(500.), None);
        for i in 1..=30 { p.take(&read(500. + 1000. * cores * i as f64), Some(10_000.)) }
        p.record("x", 3.);
        p.record("x", 1.);
        let s = p.snapshot();
        assert_eq!(s["processes"].as_array().unwrap().len(), 30);
        assert_eq!((&s["processes"][0]["cpuPercent"], &s["processes"][0]["memoryMb"]), (&json!(10.0), &json!(150.0)));
        assert_eq!(s["history"].as_array().unwrap().len(), 2);
        assert_eq!(s["history"][0]["overlayMb"], json!(100.0));
        assert_eq!((&s["timings"][0]["count"], &s["timings"][0]["median"], &s["timings"][0]["max"]), (&json!(2), &json!(3.0), &json!(3.0)));
    }
}
