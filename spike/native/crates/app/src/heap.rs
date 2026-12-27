//! For measuring only, built with `--features heap`: who asked for the memory
//! this app still holds. One allocation in so many bytes is remembered with the
//! calls that led to it, until it is freed; `write` lists the largest. What the
//! graphics driver, the fonts and the browser's part take for themselves isn't
//! Rust's, so it is what is missing between `held` and the heaps in the log.
//! It needs the program's symbols, so a build that keeps them: `dev`, not `release`.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::HashMap;
use std::fmt::Write;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard};

const EACH: usize = 32 << 10;
pub struct Counted;
#[global_allocator]
static COUNTED: Counted = Counted;
static HELD: AtomicUsize = AtomicUsize::new(0);
/// Bytes it stands for, and the calls.
static SEEN: Mutex<Option<HashMap<usize, (usize, Vec<usize>)>>> = Mutex::new(None);
/// How many remembered ones share a slot: a free of any other is over at once.
static SLOTS: [AtomicU32; 1 << 16] = [const { AtomicU32::new(0) }; 1 << 16];
thread_local! {
    static SINCE: Cell<usize> = const { Cell::new(0) };
    /// In here already: its own memory isn't counted.
    static BUSY: Cell<bool> = const { Cell::new(false) };
}
fn slot(at: usize) -> &'static AtomicU32 { &SLOTS[(at >> 4).wrapping_mul(0x9E37_79B1) >> 8 & 0xFFFF] }
fn seen() -> MutexGuard<'static, Option<HashMap<usize, (usize, Vec<usize>)>>> { SEEN.lock().unwrap_or_else(|e| e.into_inner()) }
/// `f`, unless this thread is in here already.
fn alone<T>(f: impl FnOnce() -> T) -> Option<T> {
    BUSY.try_with(|b| (!b.replace(true)).then(|| { let got = f(); b.set(false); got })).ok().flatten()
}

fn came(at: usize, size: usize) {
    HELD.fetch_add(size, Relaxed);
    let since = SINCE.try_with(|s| { let n = s.get() + size; s.set(if n >= EACH { 0 } else { n }); n }).unwrap_or(0);
    if since < EACH { return }
    alone(|| {
        let mut calls = Vec::with_capacity(40);
        // SAFETY: only reads the addresses; nothing is looked up here.
        unsafe { backtrace::trace_unsynchronized(|f| { calls.push(f.ip() as usize); calls.len() < 40 }) };
        slot(at).fetch_add(1, Relaxed);
        seen().get_or_insert_default().insert(at, (since, calls));
    });
}
/// Before it is really freed: the next one may get the same address.
fn goes(at: usize, size: usize) {
    HELD.fetch_sub(size, Relaxed);
    if slot(at).load(Relaxed) > 0 { alone(|| if seen().as_mut().is_some_and(|s| s.remove(&at).is_some()) { slot(at).fetch_sub(1, Relaxed); }); }
}
// SAFETY: every call goes to the system's allocator as it came.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { let p = unsafe { System.alloc(l) }; if !p.is_null() { came(p as usize, l.size()) } p }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 { let p = unsafe { System.alloc_zeroed(l) }; if !p.is_null() { came(p as usize, l.size()) } p }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { goes(p as usize, l.size()); unsafe { System.dealloc(p, l) } }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, size: usize) -> *mut u8 {
        goes(p as usize, l.size());
        let new = unsafe { System.realloc(p, l, size) };
        if new.is_null() { came(p as usize, l.size()) } else { came(new as usize, size) }
        new
    }
}

pub fn held() -> usize { HELD.load(Relaxed) }

/// The calls behind an address, the innermost first, those that say something:
/// not Rust's own steps on the way to an allocation, nor the ones in here.
fn names(ip: usize) -> Vec<String> {
    let mut all = vec![];
    backtrace::resolve(ip.saturating_sub(1) as *mut _, |s| {
        let file = s.filename().map(|f| f.to_string_lossy().replace('\\', "/")).unwrap_or_default();
        if file.is_empty() || ["/rustc/", "/library/", "/backtrace-", "/hashbrown-", "/serde", "src/heap.rs"].iter().any(|p| file.contains(p)) { return }
        // The crate and what is in it: `crates/ui/src/art.rs`, `taffy-0.9.1/src/tree.rs`.
        let parts: Vec<&str> = file.split('/').collect();
        let from = parts.iter().rposition(|p| *p == "src").map_or(parts.len().saturating_sub(2), |i| i.saturating_sub(if parts.contains(&"crates") { 2 } else { 1 }));
        all.push(format!("{} {}:{}", s.name().map(|n| n.to_string()).unwrap_or_default().chars().take(90).collect::<String>(), parts[from..].join("/"), s.lineno().unwrap_or(0)));
    });
    all
}
/// The list, largest first, by the nearest calls that say something. Takes seconds.
pub fn list(title: &str) -> String {
    let now = held();
    alone(|| {
        let mut known: HashMap<usize, Vec<String>> = HashMap::new();
        let mut found: HashMap<Vec<String>, (usize, usize)> = HashMap::new();
        // Copied first: the lock mustn't be held while symbols load.
        let all: Vec<(usize, Vec<usize>)> = seen().iter().flat_map(|s| s.values().cloned()).collect();
        for (bytes, calls) in all {
            let calls: Vec<String> = calls.into_iter().flat_map(|ip| known.entry(ip).or_insert_with(|| names(ip)).clone()).take(10).collect();
            let of = found.entry(calls).or_default();
            *of = (of.0 + bytes, of.1 + 1);
        }
        let mb = |n: usize| n as f64 / 1048576.;
        let mut out = format!("{title}\nRust holds {:.1} MB; seen {:.1} MB\n", mb(now), mb(found.values().map(|f| f.0).sum()));
        let mut first: HashMap<&str, usize> = HashMap::new();
        for (calls, (bytes, _)) in &found { *first.entry(calls.iter().find(|c| c.contains(" crates/")).or(calls.first()).map_or("(no name)", |c| c.as_str())).or_default() += bytes }
        let mut first: Vec<_> = first.into_iter().collect();
        first.sort_unstable_by_key(|f| std::cmp::Reverse(f.1));
        for (name, bytes) in first.iter().take(40) { let _ = writeln!(out, "{:7.2} {name}", mb(*bytes)); }
        let mut found: Vec<_> = found.into_iter().collect();
        found.sort_unstable_by_key(|f| std::cmp::Reverse(f.1.0));
        for (calls, (bytes, times)) in found.iter().take(80) { let _ = writeln!(out, "\n{:.2} MB, {times} seen\n    {}", mb(*bytes), calls.join("\n    ")); }
        out
    }).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    #[test]
    fn counts_what_is_still_held() {
        let of = |title: &str| super::list(title).lines().nth(1).and_then(|l| l.rsplit_once("seen ")?.1.split(' ').next()?.parse::<f64>().ok()).unwrap();
        let before = of("before");
        let kept: Vec<Vec<u8>> = (0..5000).map(|i| vec![1; 1000 + i % 7]).collect();
        let with = of("with");
        drop(kept);
        assert!((3.5..6.5).contains(&(with - before)), "{before} {with}");
        assert!((of("without") - before).abs() < 1.);
    }
}
