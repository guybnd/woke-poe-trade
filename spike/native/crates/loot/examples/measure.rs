//! Time and memory of the default filter, for both games:
//! `cargo run --release -p woke-loot --example measure`
#[path = "../tests/common/mod.rs"]
mod common;
use common::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;
use woke_loot::compose::{self, Config, Input, Mods, Snapshot};
use woke_loot::{dust, id_mods, tuning::Game};

struct Counted;
static NOW: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let now = NOW.fetch_add(l.size(), Relaxed) + l.size();
        PEAK.fetch_max(now, Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        NOW.fetch_sub(l.size(), Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static HEAP: Counted = Counted;

fn mb(n: usize) -> f64 {
    n as f64 / 1_048_576.0
}

fn main() {
    for game in [Game::Poe1, Game::Poe2] {
        let poe2 = game == Game::Poe2;
        let from = Instant::now();
        let t = tables(game);
        println!("{game:?}: tables in {:.0} ms, {:.1} MB kept", from.elapsed().as_secs_f64() * 1000.0, mb(NOW.load(Relaxed)));
        let affixes: id_mods::AffixTable = woke_loot::ranks::json(&renderer().join("public/data/affix-tiers.json")).unwrap();
        let dust = dust::Table::load(&renderer().join("public")).unwrap();
        let set = prices::shaken(&[1.0]);
        let snap = if poe2 {
            Snapshot { divine: Some(prices::divine2()), two: set.two, ..Snapshot::default() }
        } else {
            Snapshot { divine: Some(174.0), items: set.items, clusters: set.clusters, ..Snapshot::default() }
        };
        let cfg = Config::fresh(game);
        for run in 0..3 {
            let before = NOW.load(Relaxed);
            PEAK.store(before, Relaxed);
            let from = Instant::now();
            let text = compose::build(&t, &cfg, &Input { prices: Some(&snap), mods: Some(Mods { table: &affixes, seed: None }), dust: Some(&dust), ..Input::default() }).text();
            println!(
                "  build {run}: {:.0} ms, {:.1} MB of text, peak {:.1} MB over {:.1} MB",
                from.elapsed().as_secs_f64() * 1000.0,
                mb(text.len()),
                mb(PEAK.load(Relaxed) - before),
                mb(before)
            );
        }
    }
}
