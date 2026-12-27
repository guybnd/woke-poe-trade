#![cfg_attr(windows, windows_subsystem = "windows")]
//! The program at the fixed place. By itself it opens the app. Setup and the
//! uninstaller call it with a word:
//!
//! `--woke-install <folder>` puts a release in; `--woke-remove <folder>` takes the app of its `install.json` away;
//! `--woke-web-view [--quiet]` adds Microsoft's web view when it's missing;
//! `--woke-back <folder> <why>` goes back to the app before, from a copy elsewhere (win/before.rs);
//! `--woke-mend` puts back what a power cut left half moved; `--woke-stop` closes the running app.
#[cfg(windows)]
fn main() {
    use woke_install::{identity::Identity, layout::Root, win};
    woke_made_up::no_links();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let own = std::env::current_exe().ok().and_then(|p| Some(Root(p.parent()?.to_path_buf())));
    let Some(root) = own else { std::process::exit(2) };
    let end = |r: Result<(), String>| match r { Ok(()) => 0, Err(e) => { println!("{e}"); 1 } };
    // Also in a file that setup and the uninstaller read, in the folder they unpacked.
    let told = |r: Result<(), String>| {
        if let (Err(e), Some(at)) = (&r, args.get(1)) {
            let _ = std::fs::write(std::path::Path::new(at).join("said.txt"), format!("{}\r\n\r\n{}", e.replace('\n', "\r\n"), win::before::how_it_is(std::path::Path::new(at))).encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<u8>>());
        }
        end(r)
    };
    let code = match args.first().map(String::as_str) {
        Some("--woke-install") => told(win::setup::install(std::path::Path::new(args.get(1).map_or("", String::as_str)), args.iter().any(|a| a == "--updated")).map(|r| println!("In {}", r.0.display()))),
        Some("--woke-remove") => told(win::setup::remove(std::path::Path::new(args.get(1).map_or("", String::as_str)), args.iter().any(|a| a == "--updated"))),
        Some(win::before::BACK) => win::before::back(&Root(args.get(1).map_or("", String::as_str).into()), args.get(2).map_or("", String::as_str)),
        Some("--woke-mend") => end(win::local().and_then(|l| mend(&l))),
        Some("--woke-web-view") => win::setup::web_view(args.iter().any(|a| a == "--quiet")),
        Some("--woke-stop") => end(Identity::at(&root.0).and_then(|w| if win::stop(&w.id).is_some() { Ok(()) } else { Err("It is still running".into()) })),
        _ => win::watch::run(&root, args),
    };
    std::process::exit(code);
}
/// From beside the folder, `<folder>-mend.exe`: what is described there may be in either.
#[cfg(windows)]
fn mend(local: &std::path::Path) -> Result<(), String> {
    use woke_install::{identity::Identity, win};
    let own = std::env::current_exe().map_err(|e| e.to_string())?;
    let folder = own.file_stem().and_then(|s| s.to_str()?.strip_suffix("-mend")).ok_or("Not where it belongs")?.to_string();
    let who = ["", "-new", "-left"].iter().find_map(|end| Identity::at(&local.join("Programs").join(format!("{folder}{end}"))).ok()).ok_or("Nothing to put back")?;
    // Windows has forgotten it already: noted again until it has worked.
    let _ = win::place::next_sign_in(&who, Some(&own));
    let end = std::time::Instant::now() + std::time::Duration::from_secs(180);
    loop {
        let done = win::before::turn(&who, 5000).ok_or_else(|| "A setup of it is at work".to_string()).and_then(|_turn| win::before::mend(&who, local));
        match done {
            Ok(moved) => { println!("{}", if moved { "Put back" } else { "Nothing was moved" }); step_aside(&own); return Ok(()) }
            Err(e) if std::time::Instant::now() >= end => {
                win::say(&who.name, &format!("Its files were being moved when this PC went off, and they couldn't be put back:\n{e}\n\nIt is tried again when you sign in to Windows the next time. Your settings and saved files are untouched."), false);
                return Err(e)
            }
            // At a sign-in everything is busy.
            Err(_) => std::thread::sleep(std::time::Duration::from_secs(3)),
        }
    }
}
/// No program can delete its own file, but it may be moved: to where the next way back, or Windows, tidies up.
#[cfg(windows)]
fn step_aside(own: &std::path::Path) {
    let dir = std::env::temp_dir().join(format!("woke-back-{}-{}", std::process::id(), woke_install::now_ms()));
    let _ = std::fs::create_dir(&dir).and_then(|_| std::fs::rename(own, dir.join("done.exe")));
}
#[cfg(not(windows))]
fn main() { eprintln!("Only on Windows") }
