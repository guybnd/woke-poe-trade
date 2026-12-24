#![cfg_attr(windows, windows_subsystem = "windows")]
//! The program at the fixed place. By itself it opens the app. Setup and the
//! uninstaller call it with a word:
//!
//! `--woke-install <folder>` puts a release in; `--woke-remove <folder>` takes the app of its `install.json` away;
//! `--woke-web-view [--quiet]` adds Microsoft's web view when it's missing;
//! `--woke-stop` closes the running app.
#[cfg(windows)]
fn main() {
    use woke_install::{identity::Identity, layout::Root, win};
    woke_made_up::no_links();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let own = std::env::current_exe().ok().and_then(|p| Some(Root(p.parent()?.to_path_buf())));
    let Some(root) = own else { std::process::exit(2) };
    let end = |r: Result<(), String>| match r { Ok(()) => 0, Err(e) => { println!("{e}"); 1 } };
    let code = match args.first().map(String::as_str) {
        Some("--woke-install") => end(win::setup::install(std::path::Path::new(args.get(1).map_or("", String::as_str))).map(|r| println!("In {}", r.0.display()))),
        Some("--woke-remove") => end(win::setup::remove(std::path::Path::new(args.get(1).map_or("", String::as_str)))),
        Some("--woke-web-view") => win::setup::web_view(args.iter().any(|a| a == "--quiet")),
        Some("--woke-stop") => end(Identity::at(&root.0).and_then(|w| if win::stop(&w.id).is_some() { Ok(()) } else { Err("It is still running".into()) })),
        _ => win::watch::run(&root, args),
    };
    std::process::exit(code);
}
#[cfg(not(windows))]
fn main() { eprintln!("Only on Windows") }
