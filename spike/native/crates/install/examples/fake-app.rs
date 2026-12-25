//! Stands in for the app in the tests of the starter and setup: opens no
//! window, writes down what it was given, and does what `do.txt` in its data
//! folder says: quit, fault, overflow, panic, thread, abort, c-abort, fail, update, back,
//! restart-soon, quit-soon, begin, wait, helper, helper-panic, today, hang.
use std::sync::Arc;
use std::time::Duration;
use woke_install::{fetch, guard, identity::Identity, update::{App, Updater}};

struct It;
impl App for It {
    fn tell(&self, what: &'static str, s: serde_json::Value) { say(&format!("{what} {s}")) }
    fn notify(&self, t: &str, b: &str) { say(&format!("notify {t}: {b}")) }
    fn log(&self, l: &str) { guard::log(l); say(&format!("log {l}")) }
    fn app_data(&self) -> Option<std::path::PathBuf> { std::env::var_os("APPDATA").map(Into::into).filter(|_| woke_made_up::WINE) }
    fn game_runs(&self) -> Option<bool> { Some(false) }
    fn in_use(&self) -> bool { false }
    fn unused_for(&self) -> Option<Duration> { Some(Duration::ZERO) }
    fn restart(&self) { say("restarting"); leave(); guard::restart_after_quit(); std::process::exit(0) }
}
fn say(line: &str) {
    use std::io::Write;
    if let Some(h) = guard::join() { let _ = std::fs::File::options().create(true).append(true).open(h.data.join("said.txt")).and_then(|mut f| f.write_all(format!("{} {line}\n", h.version).as_bytes())); }
}
/// Quits as the app does: what it still has open goes first, for as many seconds as `slow.txt` says.
fn leave() {
    guard::quitting();
    let secs = guard::join().and_then(|h| std::fs::read_to_string(h.data.join("slow.txt")).ok()?.trim().parse().ok()).unwrap_or(0);
    if secs > 0 { std::thread::sleep(Duration::from_secs(secs)); say("browsers gone") }
}
#[allow(unconditional_recursion)]
fn deep(n: u64) -> u64 { let a = [n; 64]; std::hint::black_box(&a); deep(n + 1) + a[3] }

fn main() {
    std::hint::black_box((woke_made_up::MARK, woke_made_up::WINE_MARK));
    woke_made_up::no_links();
    let Some(here) = guard::join() else { eprintln!("not opened by the starter"); std::process::exit(9) };
    let _ = std::fs::create_dir_all(&here.data);
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--helper") { if args.len() > 1 { panic!("a helper's panic") } unsafe { std::ptr::null_mut::<u8>().write_volatile(1) } }
    guard::log("info [App] up");
    guard::game(true);
    say(&format!("up {} {args:?}", std::process::id()));
    guard::on_ask(|a| { say(&format!("asked {a:?}")); if a == guard::Asked::Quit { leave(); std::process::exit(0) } });
    // One line for each start; the last one stays.
    let file = here.data.join("do.txt");
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let (what, rest) = text.split_once('\n').unwrap_or((&text, ""));
    if !rest.is_empty() { let _ = std::fs::write(&file, rest); }
    let updater = || Updater::new(here.root.clone(), Identity::at(&here.root.0).unwrap(), here.version, fetch::web().unwrap(), Arc::new(It), true, false);
    let wait = || std::thread::sleep(Duration::from_secs(600));
    if what.trim() != "hang" { guard::ready() }
    match what.trim() {
        "hang" => wait(),
        // To the app before this one, as the click in Settings does.
        "today" => { let u = updater(); u.answer("rollback-today", &serde_json::Value::Null); while !["failed", "ready"].contains(&u.rollback_state()["phase"].as_str().unwrap_or("")) { std::thread::sleep(Duration::from_millis(50)) } if u.rollback_state()["phase"] == "ready" { say("restarting"); leave(); guard::restart_after_quit(); } else { wait() } }
        "fault" => unsafe { std::ptr::null_mut::<u8>().write_volatile(1) },
        "overflow" => println!("{}", deep(0)),
        "panic" => panic!("a test of panics"),
        "thread" => { let _ = std::thread::spawn(|| panic!("in a thread")).join(); wait() }
        "abort" => std::process::abort(),
        "c-abort" => { unsafe extern "C" { fn abort() -> !; } unsafe { abort() } }
        "fail" => std::process::exit(7),
        "helper" | "helper-panic" => { let _ = std::process::Command::new(std::env::current_exe().unwrap()).arg("--helper").args((what.trim() != "helper").then_some("panic")).status(); say("helper ended"); wait() }
        "update" => { let u = updater(); u.begin(); while u.state()["state"] != "update-downloaded" { std::thread::sleep(Duration::from_millis(50)) } if u.rollback_state()["phase"] == "ready" { say("restarting"); leave(); guard::restart_after_quit(); } else { wait() } }
        "back" => {
            let u = updater();
            u.answer("rollback-start", &serde_json::Value::Null);
            while u.rollback_state()["phase"] != "ready" { std::thread::sleep(Duration::from_millis(50)) }
            say("restarting");
            leave();
            guard::restart_after_quit();
        }
        "quit-soon" => { std::thread::sleep(Duration::from_secs(1)); say("quitting"); leave(); std::process::exit(0) }
        "restart-soon" => { std::thread::sleep(Duration::from_secs(4)); say("restarting"); guard::restart_after_quit(); }
        "begin" => { let u = updater(); u.begin(); wait() }
        "wait" => wait(),
        _ => {}
    }
    say("quit");
}
