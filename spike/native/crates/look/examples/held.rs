//! What each part of the app's data holds once it's read, in MB: as the app
//! reads it after a start, a game at a time. `held <poe1|poe2>`.
use std::alloc::{GlobalAlloc, Layout, System};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use woke_filter_ui::Market;
use woke_filter_ui::store::{Tables, make};
use woke_loot::tuning::Game;

struct Counted;
#[global_allocator]
static COUNTED: Counted = Counted;
static HELD: AtomicUsize = AtomicUsize::new(0);
static MOST: AtomicUsize = AtomicUsize::new(0);
fn came(n: usize) { MOST.fetch_max(HELD.fetch_add(n, Relaxed) + n, Relaxed); }
// SAFETY: every call goes to the system's allocator as it came.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { came(l.size()); unsafe { System.alloc(l) } }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { HELD.fetch_sub(l.size(), Relaxed); unsafe { System.dealloc(p, l) } }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, size: usize) -> *mut u8 { HELD.fetch_sub(l.size(), Relaxed); came(size); unsafe { System.realloc(p, l, size) } }
}

fn part<T>(what: &str, f: impl FnOnce() -> T) -> T {
    let before = HELD.load(Relaxed);
    MOST.store(before, Relaxed);
    let got = f();
    let mb = |n: usize| (n as f64 - before as f64) / 1048576.;
    println!("{what:44} holds {:6.2}   most on the way {:6.2}", mb(HELD.load(Relaxed)), mb(MOST.load(Relaxed)));
    got
}

fn main() {
    let two = std::env::args().nth(1).as_deref() == Some("poe2");
    let public: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
    let (game, theirs) = if two { (Game::Poe2, woke_core::Game::Poe2) } else { (Game::Poe1, woke_core::Game::Poe1) };
    let data = part("items and stats", || Arc::new(woke_core::GameData::load(&public, theirs).unwrap()));
    let _tables = part("price check's tables", || woke_price::tables::Tables::load(&public.join("data"), theirs).unwrap());
    let _tiers = part("mod tiers", || woke_price::actions::tiers::Tiers::load(&public.join("data"), theirs).unwrap());
    let tips = part("the side list's tips", || woke_net::related::Tips::load(&public, &data));
    let json = |f: &str| serde_json::from_slice::<serde_json::Value>(&std::fs::read(public.join("data").join(f)).unwrap()).unwrap();
    let gems = if two { part("a gem's tooltip: texts and levels as JSON", || (json("poe2/item-text.json")["gems"].take(), json("poe2/gem-levels.json"))) } else { part("(gems.json as JSON, not as the app has it)", || (json("tips/gems.json"), serde_json::Value::Null)) };
    drop((tips, gems));
    let texts = part("the filter's tooltip words", || woke_filter_ui::texts::Texts::load(&public, two));
    let tables = part("the filter's tables", || Tables::load(&public, game).unwrap());
    let cfg = woke_loot::compose::Config::fresh(game);
    let built = part("a filter as it's built", || make(&tables, &cfg, &Market::default(), None, true, 1.));
    part("the same as text", || println!("{} letters", built.text().len()));
    drop((data, texts));
}
