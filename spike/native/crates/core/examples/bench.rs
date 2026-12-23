//! Load time, parse times and memory, per game:
//! `cargo run --release -p woke-core --example bench`

use flate2::read::GzDecoder;
use std::alloc::{GlobalAlloc, Layout, System};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};
use woke_core::{Game, GameData, parse};

/// Counts the bytes held.
struct Counting;
static HELD: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let held = HELD.fetch_add(layout.size(), Relaxed) + layout.size();
        PEAK.fetch_max(held, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        HELD.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(ptr, layout) }
    }
}
#[global_allocator]
static ALLOCATOR: Counting = Counting;

const RUNS: usize = 15;

fn median(mut times: Vec<Duration>) -> Duration {
    times.sort();
    times[times.len() / 2]
}

fn main() {
    let native = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let public = native.join("../../renderer/public");
    for (game, file) in [(Game::Poe1, "parser-poe1"), (Game::Poe2, "parser-poe2")] {
        let before = HELD.load(Relaxed);
        PEAK.store(before, Relaxed);
        let start = Instant::now();
        let data = GameData::load(&public, game).expect("game data");
        let first = start.elapsed();
        let held = HELD.load(Relaxed) - before;
        let peak = PEAK.load(Relaxed) - before;
        let again = median((0..RUNS).map(|_| time(|| GameData::load(&public, game).expect("game data"))).collect());
        println!("{game:?}");
        println!("  load: {first:.1?} the first time, {again:.1?} after");
        println!("  memory: {:.2} MB held, {:.2} MB at most while loading", mb(held), mb(peak));

        let goldens = File::open(native.join(format!("goldens/{file}.ndjson.gz"))).expect("goldens");
        let texts: Vec<(String, String)> = BufReader::new(GzDecoder::new(goldens))
            .lines()
            .skip(1)
            .map(|line| {
                let golden: serde_json::Value = serde_json::from_str(&line.expect("line")).expect("golden");
                let field = |key: &str| golden[key].as_str().expect("text").to_owned();
                (field("id"), field("text"))
            })
            .collect();
        let ready = HELD.load(Relaxed);
        // The first item ever read, before anything is warm.
        let cold = time(|| parse(&data, &texts[0].1));
        let mut times: Vec<(Duration, &str)> = texts
            .iter()
            .map(|(id, text)| (median((0..RUNS).map(|_| time(|| parse(&data, text))).collect()), id.as_str()))
            .collect();
        times.sort();
        println!("  parse, {} items: {:.1?} the very first, {:.1?} in the middle", times.len(), cold, times[times.len() / 2].0);
        for (time, id) in times.iter().rev().take(3) {
            println!("    slowest: {time:.1?} {id}");
        }
        println!("  memory all that parsing left: {:.2} MB more", mb(HELD.load(Relaxed) - ready - size_of_val(&*times)));
    }
}

fn time<T>(work: impl FnOnce() -> T) -> Duration {
    let start = Instant::now();
    let done = work();
    let took = start.elapsed();
    drop(done);
    took
}

fn mb(bytes: usize) -> f64 {
    bytes as f64 / 1024.0 / 1024.0
}
