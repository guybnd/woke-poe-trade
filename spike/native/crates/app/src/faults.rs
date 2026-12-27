//! What happens when something breaks. A panic costs the part it was in
//! (vendor/gpui/src/fault.rs) and leaves a report, once for each place. What
//! ends the app is seen by the process that watches it, which starts it again.
use crate::paths;
use std::collections::HashSet;
use std::process::Command;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use woke_pages::log::{Goes, Log, entry};
use woke_pages::reports::Reports;

static LOG: OnceLock<Arc<Log>> = OnceLock::new();
type Hears = Box<dyn Fn(String, Goes) + Send + Sync>;
static HEARS: OnceLock<Hears> = OnceLock::new();
static REPORTS: OnceLock<Arc<Reports>> = OnceLock::new();

/// The app's one log: its own lines and the pages'. Settings › Debug shows
/// it, the last 60 lines go with a report, and `native-log.txt` keeps it.
pub fn log() -> Arc<Log> { LOG.get_or_init(|| Arc::new(Log::new(Arc::new(|line, goes| {
    // The starter has the last of it for a crash report.
    if goes <= Goes::ThisPc && woke_install::guard::join().is_some() { woke_install::guard::log(line.trim_end()) }
    if let Some(h) = HEARS.get() { h(entry(line), goes) }
})))).clone() }
/// `--log`: a test hears the app by its lines. The one place that prints what is noted, so a line
/// isn't printed beside its `note`. A console that is gone costs nothing.
pub fn print() {
    use std::io::Write;
    log().print(|line| {
        let from = std::time::Instant::now();
        let _ = writeln!(std::io::stdout(), "{line}");
        // The overlay's thread says most of them: a test that is slow to read holds it.
        let took = from.elapsed().as_millis();
        if took >= 60 { let _ = writeln!(std::io::stdout(), "slow: the console took {took} ms for the line before"); }
    })
}
/// The open pages: each new line goes there too.
pub fn heard_by(pages: impl Fn(String, Goes) + Send + Sync + 'static) { let _ = HEARS.set(Box::new(pages)); }
pub fn note(line: &str) {
    // Something was put on the screen: the player is using it.
    if line.starts_with("shown ") { crate::updates::used() }
    log().write(&format!("info [app] {line}"))
}
/// The app's name where only we and testers must tell two of them apart: a test build, and a copy
/// that no setup put here. The one players have is just the app.
pub fn name() -> String {
    let mark = if woke_made_up::TEST { " (test build)" } else if woke_made_up::WINE { " (Wine build)" } else if woke_install::guard::join().is_none() { " (native)" } else { "" };
    format!("Woke PoE Trade{mark}")
}
/// Only for the one copy that runs: a second one would take its file away.
pub fn keep_log() {
    woke_base::links::noted_by(note);
    log().keep(paths::kept(), "native-log", format!("{} {}, started {}", name(), crate::updates::version(), woke_pages::time::iso(woke_pages::time::now_ms())));
}

/// The game being played: 1 or 2, and 0 before there is one.
static GAME: AtomicU8 = AtomicU8::new(0);
pub fn playing(poe2: bool) { GAME.store(if poe2 { 2 } else { 1 }, Relaxed) }
/// The one picked in Settings, or else played last. Only read, and by itself: a
/// report may be of what reads it.
fn last_was_poe2() -> bool {
    let saved: serde_json::Value = std::fs::read(paths::kept().join("apt-data/woke-app.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    match saved["game"].as_str() { Some("poe1") => false, Some("poe2") => true, _ => saved["lastGame"] == "poe2" }
}

/// From here on a fault anywhere leaves a report. `args`: the app's own.
pub fn report(args: &[String]) {
    let reports = Reports::new(&paths::kept(), false, crate::updates::version(), Arc::new(woke_pages::desk::Windows), log(), Box::new(|| true));
    let last = last_was_poe2();
    let reports = Arc::new(reports.with_game(move || match GAME.load(Relaxed) { 0 => last, g => g == 2 }));
    let _ = REPORTS.set(reports.clone());
    if let Some(code) = after(args, AFTER_CRASH) { reports.last_run_broke("process-gone", "The app stopped by itself and was started again", &format!("Its last process ended with {code}.")) }
    let (seen, usual) = (Mutex::new(HashSet::new()), std::panic::take_hook());
    std::panic::set_hook(Box::new(move |info| {
        let place = info.location().map_or(String::new(), |l| l.to_string());
        // A part that can't be drawn fails again with every picture of it.
        if !seen.lock().unwrap_or_else(|e| e.into_inner()).insert(place.clone()) { return }
        reports.broke("main-error", &format!("Error in the app: {}", said(info)), &format!("{place}\n{}", std::backtrace::Backtrace::force_capture()));
        usual(info);
    }));
}
/// The tools' page or its browser stopped: a report, as today's app leaves one.
pub fn tools_ended(why: &str) { if let Some(r) = REPORTS.get() { r.broke("overlay-gone", &format!("The tools stopped: {why}"), why) } }
fn said(info: &std::panic::PanicHookInfo) -> String {
    let p = info.payload();
    p.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.downcast_ref::<String>().cloned()).unwrap_or_default()
}

/// Held until the overlay is there. A fault before that ends the app: it would
/// run on with nothing to see, and a new version like that would count as good.
/// The one that watches starts it again, or goes back a version.
pub struct Starting;
impl Drop for Starting {
    // The report is written: the hook has run.
    fn drop(&mut self) { if std::thread::panicking() { std::process::exit(101) } }
}

/// The watched app's own flag, and the one that says how its last process ended.
const WATCHED: &str = "--watched";
const AFTER_CRASH: &str = "--after-crash";
const MOST: usize = 3;
const WITHIN: Duration = Duration::from_secs(300);

fn after(args: &[String], flag: &str) -> Option<String> { args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned() }

/// Windows' own codes for a fault (0xC0000005...), and Rust's for one in `main`.
/// Task Manager's "End task" gives 1: that one is meant.
fn crashed(code: i32) -> bool { code as u32 >= 0xC000_0000 || code == 101 }

/// A run by hand to try or measure something. What isn't known here, an option of the app before
/// this one say, is a player's start like any other.
pub fn is_try(args: &[String]) -> bool {
    let test = args.iter().any(|a| a == woke_home::TEST);
    args.iter().any(|a| match a.as_str() { "--offline" | "--no-setup" | "--title" | "--rig" | "--key" | "--try-folders" => true, "--log" | "--quits" => !test, _ => false })
}

/// Runs the app as a second process and starts it again when it breaks. True:
/// that is done, and this process has nothing left to do. Only for the app as a
/// player starts it: a test or a measurement runs without the second process.
pub fn watch(args: &[String]) -> bool {
    // What a test hears by goes along, and only a test's.
    let test = args.iter().any(|a| a == woke_home::TEST);
    let told = move |a: &String| a == woke_home::TEST || test && ["--log", "--quits"].contains(&a.as_str());
    let Ok(exe) = std::env::current_exe() else { return false };
    if is_try(args) || args.iter().any(|a| a == WATCHED) { return false }
    let (mut args, mut ends): (Vec<String>, Vec<Instant>) = (args.to_vec(), vec![]);
    loop {
        let Ok(status) = Command::new(&exe).args(&args).arg(WATCHED).status() else { return !ends.is_empty() };
        let Some(code) = status.code().filter(|c| crashed(*c)) else { return true };
        ends.retain(|e| e.elapsed() < WITHIN);
        ends.push(Instant::now());
        if ends.len() > MOST { return true }
        args.retain(|a| a.starts_with("--listen") || told(a));
        args.extend([AFTER_CRASH.into(), format!("{:#x}", code as u32)]);
    }
}

/// The arguments to start the app again with, as the player started it.
pub fn plain(args: impl Iterator<Item = String>) -> Vec<String> {
    let mut args: Vec<String> = args.filter(|a| a != WATCHED && a != "--setup").collect();
    for flag in ["--after", AFTER_CRASH] { if let Some(at) = args.iter().position(|a| a == flag) { args.drain(at..(at + 2).min(args.len())); } }
    args
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_try_runs_without_the_one_that_watches() {
        let of = |a: &[&str]| is_try(&a.iter().map(|a| a.to_string()).collect::<Vec<_>>());
        for player in [&[][..], &["--setup"], &["--no-updates"], &["--no-overlay", "--what"], &["C:\\x.txt"], &["--after", "12"], &["--listen=1"], &[woke_home::TEST, "--log", "--quits"]] { assert!(!of(player), "{player:?}") }
        for ours in [&["--log"][..], &["--offline"], &["--title", "Woke 1"], &["--no-updates", "--no-setup"], &["--key", "a.b=C"]] { assert!(of(ours), "{ours:?}") }
    }
}
