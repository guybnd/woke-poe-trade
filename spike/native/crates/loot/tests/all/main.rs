//! The loot filter's generator. One program, so it links once; by topic: `cargo test -p woke-loot --test all compose`.
#[path = "../common/mod.rs"]
mod common;
mod around;
mod base;
mod compose;
mod drops;
mod high_roll;
mod map_sound;
mod saved;
mod units;
mod unsure;
