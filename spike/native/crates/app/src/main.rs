#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! The native overlay: price check and loot filter, no browser engine.
//!
//! `woke-app` runs it over the game. `woke-app bench <poe1|poe2> <items folder>`
//! times a check of each item text without a game; `draw` draws one, `look` with its listings;
//! `loot <poe1|poe2>` opens the loot filter in a window of its own;
//! `sign-out` forgets the pathofexile.com login.
mod bench;
mod draw;
mod look;
mod loot;
mod overlay;
mod paths;
#[allow(dead_code)]
mod platform;
mod verdict;
mod web;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "bench") { return bench::run(&args[1..]) }
    if args.first().is_some_and(|a| a == "draw") { return draw::run(&args[1..]) }
    if args.first().is_some_and(|a| a == "look") { return look::run(&args[1..]) }
    if args.first().is_some_and(|a| a == "sign-out") { return if let Err(e) = web::sign_out() { eprintln!("{e}") } }
    if args.first().is_some_and(|a| a == "loot") { return loot::run(&args[1..]) }
    overlay::run(&args);
}
