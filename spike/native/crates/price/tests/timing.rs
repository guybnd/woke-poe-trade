//! How long one check takes: `cargo test -p woke-price --test timing -- --ignored --nocapture`.
#[allow(dead_code)]
mod saved;

use std::path::Path;
use std::time::{Duration, Instant};
use woke_core::{Game, GameData};
use woke_price::actions::{Edits, Panel, Tiers};
use woke_price::tables::Tables;
use woke_price::trade::search_body;
use woke_price::*;

fn best(mut f: impl FnMut()) -> Duration {
    (0..20).map(|_| { let t = Instant::now(); f(); t.elapsed() }).min().unwrap_or_default()
}

