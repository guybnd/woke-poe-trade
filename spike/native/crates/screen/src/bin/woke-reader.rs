//! Only the text reader, for an app that doesn't have it inside (see apart.rs).
#![cfg_attr(windows, windows_subsystem = "windows")]
fn main() {
    woke_screen::apart::run_if_asked();
    std::process::exit(2)
}
