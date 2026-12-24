//! Runs an example's parts one after another, each in a run of its own with a
//! new folder: one that fails, hangs or breaks its browser spoils no other.
//! Ends with a list of what passed, and with 1 when something didn't.
use std::cell::Cell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, FILETIME};
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Threading::{GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, TerminateProcess};

pub struct Part { pub name: String, /** Skipped if that one broke off; not for a check in it that failed. */ pub needs: Option<&'static str>, /** It is ended after this long. */ pub secs: u64, pub run: Box<dyn Fn(&Path)> }

/// Longer than anything on this PC takes.
pub const SLOW: Duration = Duration::from_secs(30);
thread_local! { static BAD: Cell<usize> = const { Cell::new(0) }; }

/// What the rest of the part needs: it ends here if this never comes.
pub fn wait(what: &str, ok: impl Fn() -> bool) { assert!(comes(ok), "never: {what}") }
pub fn comes(ok: impl Fn() -> bool) -> bool {
    let end = Instant::now() + SLOW;
    while !ok() { if Instant::now() > end { return false } std::thread::sleep(Duration::from_millis(50)) }
    true
}
/// Written down, and the part goes on either way.
pub fn check(what: &str, ok: bool) {
    println!("  {}  {what}", if ok { "ok    " } else { "FAILED" });
    if !ok { BAD.set(BAD.get() + 1) }
}

/// No file of a login is left. Prints those that are, by name.
pub fn is_signed_out(kept: &Path) -> bool {
    fn list(p: &Path, all: &mut Vec<PathBuf>) {
        if p.is_dir() { std::fs::read_dir(p).into_iter().flatten().flatten().for_each(|e| list(&e.path(), all)) }
        all.push(p.into());
    }
    let mut left = vec![];
    for e in std::fs::read_dir(kept).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        // The tools' own browser and the engine's loader stay.
        if name != "tools" && name != "engine" { list(&e.path(), &mut left) }
    }
    println!("  login.bin: {}, left: {}", if kept.join("login.bin").exists() { "still there" } else { "gone" }, left.len());
    for p in left.iter().take(12) { println!("    {}", p.strip_prefix(kept).unwrap_or(p).display()) }
    left.is_empty()
}

/// Number, parent, and whether it is Edge's engine.
pub fn all() -> Vec<(u32, u32, bool)> {
    let mut out = vec![];
    unsafe {
        let Ok(shot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(shot, &mut e).is_ok();
        while more {
            let name = String::from_utf16_lossy(&e.szExeFile);
            out.push((e.th32ProcessID, e.th32ParentProcessID, name.trim_end_matches('\0').eq_ignore_ascii_case("msedgewebview2.exe")));
            more = Process32NextW(shot, &mut e).is_ok();
        }
        let _ = CloseHandle(shot);
    }
    out
}
pub fn end_process(pid: u32) { unsafe { if let Ok(p) = OpenProcess(PROCESS_TERMINATE, false, pid) { let _ = TerminateProcess(p, 1); let _ = CloseHandle(p); } } }

/// When it started; 0 when that can't be read.
fn born(pid: u32) -> u64 {
    let mut t = [FILETIME::default(); 4];
    let [start, end, kernel, user] = &mut t;
    unsafe { if let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) { let _ = GetProcessTimes(p, start, end, kernel, user); let _ = CloseHandle(p); } }
    (t[0].dwHighDateTime as u64) << 32 | t[0].dwLowDateTime as u64
}

/// It came to its end, though not all of it was right.
const MINOR: &str = "FAILED, see above";

/// `args`: none runs all, names run those parts (and what they need).
pub fn run(title: &str, parts: Vec<Part>) {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [one, name, folder] = &args[..] && one == "--part" {
        let p = parts.iter().find(|p| p.name == *name).expect("a part of that name");
        (p.run)(Path::new(folder));
        // As the app ends.
        woke_web::end_all(Duration::from_secs(4));
        std::process::exit(if BAD.get() == 0 { 0 } else { 1 })
    }
    let is_wanted = |p: &Part| args.is_empty() || args.contains(&p.name) || parts.iter().any(|q| q.needs == Some(p.name.as_str()) && args.contains(&q.name));
    if let Some(no) = args.iter().find(|a| !parts.iter().any(|p| p.name == **a)) {
        println!("No part {no:?}. There are: {}", parts.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", "));
        std::process::exit(2)
    }
    let (at, mut done) = (Instant::now(), vec![]);
    for (n, p) in parts.iter().enumerate().filter(|(_, p)| is_wanted(p)) {
        println!("\n---- {} ----", p.name);
        let failed = |name: &str| done.iter().any(|(of, how): &(&str, String)| *of == name && how != "passed" && how != MINOR);
        let how = match p.needs.filter(|n| failed(n)) {
            Some(needs) => format!("skipped: {needs} didn't pass"),
            None => one(p, &std::env::temp_dir().join(format!("woke-{title}-{}-{n}", std::process::id()))),
        };
        println!("{how}");
        done.push((p.name.as_str(), how));
    }
    let count = |word: &str| done.iter().filter(|d| d.1.starts_with(word)).count();
    println!("\n==== {title}, {} s ====", at.elapsed().as_secs());
    for (name, how) in &done { println!("{name:<28} {how}") }
    let (failed, skipped) = (count("FAILED"), count("skipped"));
    println!("{} passed, {failed} failed, {skipped} skipped", count("passed"));
    if failed + skipped > 0 { std::process::exit(1) }
    println!("all good");
}

fn one(p: &Part, folder: &PathBuf) -> String {
    let start = Instant::now();
    let child = std::env::current_exe().and_then(|exe| Command::new(exe).args(["--part", &p.name]).arg(folder).spawn());
    let mut child = match child { Ok(c) => c, Err(e) => return format!("FAILED: it didn't start: {e}") };
    // All it starts, also what outlives it. Windows uses numbers again, so an
    // older process can seem to be its child: only younger ones are.
    let (me, since) = (child.id(), born(child.id()));
    let mut its = HashSet::from([me]);
    let mut look = || {
        let now = all();
        while now.iter().filter(|p| its.contains(&p.1) && !its.contains(&p.0) && since > 0 && born(p.0) >= since).map(|p| p.0).collect::<Vec<_>>().into_iter().filter(|p| its.insert(*p)).count() > 0 {}
        now.into_iter().filter(|p| p.0 != me && its.contains(&p.0) && born(p.0) >= since).map(|p| (p.0, p.2)).collect::<Vec<_>>()
    };
    let mut how = loop {
        look();
        match child.try_wait() {
            Ok(Some(code)) if code.success() => break "passed".to_string(),
            Ok(Some(code)) if code.code() == Some(1) => break MINOR.to_string(),
            Ok(Some(code)) => break format!("FAILED, code {}", code.code().unwrap_or(-1)),
            Err(e) => break format!("FAILED: {e}"),
            Ok(None) if start.elapsed().as_secs() >= p.secs => break format!("FAILED: not done after {} s", p.secs),
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
        }
    };
    let _ = child.kill();
    let _ = child.wait();
    // Another run it started doesn't end by itself; its browsers do.
    look().iter().filter(|p| !p.1).for_each(|p| end_process(p.0));
    let end = Instant::now() + Duration::from_secs(15);
    while !look().is_empty() && Instant::now() < end { std::thread::sleep(Duration::from_millis(200)) }
    let left = look();
    if !left.is_empty() {
        left.iter().for_each(|p| end_process(p.0));
        println!("  FAILED  {} browser processes stayed behind and were ended", left.len());
        if how == "passed" { how = MINOR.to_string() }
    }
    for _ in 0..50 { if std::fs::remove_dir_all(folder).is_ok() || !folder.exists() { break } std::thread::sleep(Duration::from_millis(100)) }
    how
}
