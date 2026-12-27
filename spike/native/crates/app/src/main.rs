#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! The native overlay: price check, loot filter and dock, with no
//! browser engine until a page of the site or a tool that isn't native is opened.
//!
//! `woke-app` runs it over the game. `woke-app bench <poe1|poe2> <items folder>`
//! times a check of each item text without a game; `draw` draws one, `look` with its listings;
//! `loot <poe1|poe2>` opens the loot filter in a window of its own;
//! `--listen` lets a browser tab be opened from other devices (crates/tab/README.md).
//! `sign-out` forgets the pathofexile.com login.
//! `sign-in` opens the sign-in window with no game open; `signed-in` says whether it still counts.
mod admin;
mod again;
mod asked;
mod boss_runs;
mod items;
mod sessions;
mod bench;
mod draw;
mod game_actions;
mod faults;
mod features;
mod held;
#[cfg(feature = "heap")]
mod heap;
mod host;
mod look;
mod map_mods;
mod life;
mod loot;
mod lost_lines;
mod missed;
mod next;
mod made_up;
mod memory;
mod overlay;
mod paths;
mod performance;
#[allow(dead_code)]
mod platform;
mod renew;
mod scrying;
mod sight;
mod sign_in;
mod tab;
mod tools;
mod touch;
mod threads;
mod tray;
mod typed;
mod updates;
mod verdict;
mod wakes;
mod web;

/// A switch of the drawing toolkit's, which other programs drawn with it know too (Zed): with it no window is see-through,
/// and the whole game is black behind the overlay. A PC may have it set for one of those. Only Wine can't do without.
/// Whether it was set, for the log.
fn see_through() -> bool {
    use windows::{Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress}, core::{s, w}};
    const OFF: &str = "GPUI_DISABLE_DIRECT_COMPOSITION";
    // SAFETY: ntdll is in every process, and at the start of `main` there is no other thread yet.
    unsafe {
        if std::env::var_os(OFF).is_none() || GetModuleHandleW(w!("ntdll.dll")).is_ok_and(|m| GetProcAddress(m, s!("wine_get_version")).is_some()) { return false }
        std::env::remove_var(OFF);
    }
    true
}

fn main() {
    // A test build makes its made-up PC, or ends here.
    woke_made_up::begin();
    let was_off = see_through();
    // A copy setup put here has a starter beside it, which writes down a crash of
    // any process of the app and opens it again: first, so nothing is missed.
    let here = woke_install::guard::join();
    if let Some(h) = &here { woke_feature::facts::runs(h.version.to_string()) }
    woke_net::client::app_version(updates::version());
    // The text reader's own process is this program too.
    woke_screen::apart::run_if_asked();
    // A test stops here rather than use a real folder.
    woke_home::check();
    let args: Vec<String> = std::env::args().skip(1).collect();
    made_up::check(&args);
    gpui_platform_windows::draw_cursors(|style, scale| {
        let p = woke_ui::cursors::draw(style, scale)?;
        Some(gpui_platform_windows::CursorPicture { side: p.side as i32, hot: (p.hot.0 as i32, p.hot.1 as i32), rgba: p.rgba })
    }, woke_ui::cursors::which);
    if args.first().is_some_and(|a| a == "bench") { return bench::run(&args[1..]) }
    if args.first().is_some_and(|a| a == "draw") { return draw::run(&args[1..]) }
    if args.first().is_some_and(|a| a == "look") { return look::run(&args[1..]) }
    if args.first().is_some_and(|a| a == "sign-out") { return if let Err(e) = web::login().and_then(|l| l.sign_out()) { eprintln!("{e}") } }
    if args.first().is_some_and(|a| a == "loot") { return loot::run(&args[1..]) }
    if args.first().is_some_and(|a| a == "sign-in" || a == "signed-in") { return sign_in::run(args[0] == "signed-in") }
    if args.iter().any(|a| a == "--log") { faults::print() }
    performance::all();
    // It may ask for rights first.
    if woke_install::guard::asks(|| admin::at_start(&args)) { return }
    if here.is_none() && faults::watch(&args) { return }
    faults::report(&args);
    again::wait_for_last(&args);
    if !args.iter().any(|a| a == "--title") {
        if !again::is_first() { return tray::tell_first() }
        if !again::alone() { return }
    }
    faults::keep_log();
    if was_off { faults::note("GPUI_DISABLE_DIRECT_COMPOSITION is set on this PC: not followed, the game would be black behind the overlay") }
    memory::step("the program's own start");
    memory::follow();
    wakes::follow();
    web::end_left();
    #[cfg(any(feature = "test-build", feature = "wine-build"))]
    made_up::without_window();
    // A start for a try, by hand and without a made-up home, keeps its filters to itself.
    let tries = args.iter().any(|a| matches!(a.as_str(), "--offline" | "--no-setup" | "--key"));
    if woke_home::is_test() || !tries { loot::plays() }
    overlay::run(&args);
}
