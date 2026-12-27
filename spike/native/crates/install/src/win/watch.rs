//! The starter: opens the version in use, stays beside it, writes down a crash
//! from outside, opens the app again after one, and leaves a new version that
//! doesn't start.
use super::before::{self as back, Why};
use super::{Handle, event, mutex, name, say, signal, system};
use crate::guard::{APP_ID, ASKED, ASKS, DONE, GUARD, KEPT, MAGIC, PANICKED, QUITS, REOPENED, ROOT, Shared, Slot, UP, VERSION, WORKS};
use crate::identity::Identity;
use crate::layout::Root;
use crate::pack::Manifest;
use crate::report::{self, Crash};
use crate::{Version, now_ms};
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::{Acquire, Relaxed, Release}};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows::Win32::System::Diagnostics::Debug::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Threading::*;
use windows::Win32::Storage::FileSystem::{REPLACE_FILE_FLAGS, ReplaceFileW};
use windows::core::{HSTRING, PCWSTR};

/// A new version that ran this long starts on this PC.
const RUNS: Duration = Duration::from_secs(60);
/// Bringing over what a player had may take this long.
const LONG: Duration = Duration::from_secs(1800);
/// A new version that isn't up by then: the player is asked whether to wait for it.
/// After the second it is left without an answer, when there is something to go back to.
const SLOW: (Duration, Duration) = (Duration::from_secs(90), Duration::from_secs(300));
/// Shorter in a build that is only for trying.
fn slow() -> (Duration, Duration) {
    let own = (woke_made_up::TEST || woke_made_up::WINE).then(|| std::env::var("WOKE_SLOW").ok()?.parse().ok()).flatten().map(Duration::from_secs);
    own.map_or(SLOW, |s| (s, s * 2))
}
/// Crashes within this time that still open the app again.
const AGAIN: (usize, Duration) = (3, Duration::from_secs(300));
/// The starter as each version brings it.
pub const STARTER: &str = "woke-start.exe";
/// Waits for the copy that started this one to go.
pub const AFTER: &str = "--woke-after";

enum End { Quit, Restart, Crashed, Failed, /** Said once the starter has let go. */ Broken(String) }

/// Shared memory and the bell for one run of the app.
struct Guard { name: String, _map: Handle, bell: Handle, shared: &'static Shared }
impl Drop for Guard { fn drop(&mut self) { let _ = unsafe { UnmapViewOfFile(MEMORY_MAPPED_VIEW_ADDRESS { Value: (self.shared as *const Shared as *mut Shared).cast() }) }; } }
fn guard(n: u32) -> Option<Guard> {
    let name = format!("Local\\woke-guard-{}-{n}", std::process::id());
    let map = Handle(unsafe { CreateFileMappingW(windows::Win32::Foundation::INVALID_HANDLE_VALUE, None, PAGE_READWRITE, 0, size_of::<Shared>() as u32, &HSTRING::from(&name)) }.ok()?);
    let shared = super::guard::map(map.0)?;
    shared.magic.store(MAGIC, Release);
    Some(Guard { bell: event(&HSTRING::from(format!("{name}-crash")), false)?, name, _map: map, shared })
}

pub fn run(root: &Root, args: Vec<String>) -> i32 {
    let who = match Identity::at(&root.0) { Ok(w) => w, Err(e) => { say("Woke PoE Trade", &format!("{e}\n\nRun setup again. Your settings stay."), false); return 2 } };
    let blocked = || { say(&who.name, "It runs already, but this copy can't reach it. It may have been opened as administrator, or by another program: close it there and try again.", false); 2 };
    let after = args.iter().any(|a| a == AFTER);
    // To the starter this one takes over from: this one works here.
    if after { signal(&name(&who.id, "-took")); }
    let Some(one) = mutex(&name(&who.id, "")) else { return blocked() };
    if !one.wait(if after { 20_000 } else { 0 }) {
        // It runs already: that copy shows itself.
        signal(&name(&who.id, "-again"));
        return 0;
    }
    let (Some(quit), Some(_again)) = (event(&name(&who.id, "-quit"), true), event(&name(&who.id, "-again"), false)) else { return blocked() };
    let _ = unsafe { ResetEvent(quit.0) };
    // An app whose starter was ended still runs: it goes first, or there would be two.
    if !orphan(&who, &quit) { let _ = unsafe { ReleaseMutex(one.0) }; say(&who.name, "An earlier copy of it still runs and doesn't close. End it in Task Manager and try again.", false); return 2 }
    let _ = unsafe { ResetEvent(quit.0) };
    let mut args: Vec<String> = args.into_iter().filter(|a| a != AFTER).collect();
    let mut crashes: Vec<Instant> = vec![];
    let (mut code, mut last, mut words) = (0, None, None::<String>);
    // The app before this one, for a player who can't use this one.
    let before = || crate::before::offered(root, &who, back::app_data().as_deref());
    let (mut hangs, mut leaves) = (false, true);
    for n in 0.. {
        let stuck = root.is_stuck();
        if leaves && (root.state().leave || stuck) && before().is_some() {
            match back::go(root, &who, if hangs { Why::Hangs } else if stuck { Why::Stuck } else { Why::Asked }) {
                Ok(()) => break,
                // This one goes on as it can.
                Err(e) => { leaves = false; let _ = root.change(|s| s.leave = false); let title = who.name.clone(); std::thread::spawn(move || say(&title, &format!("Couldn't go back to the version before:\n{e}\n\nNothing has changed. Try again from Settings."), false)); }
            }
        }
        // Not on top of a start that is slow already: a few seconds, and only when a version waits to go in.
        let waits = crate::update::waits(root, &who, crate::fetch::web(), Duration::from_secs(4));
        let v = match root.choose_now(waits) {
            Ok(Some(v)) => v,
            Ok(None) => { words = Some("Its files are missing: a cleaner or antivirus may have taken them.\n\nRun setup again. Your settings stay.".into()); code = 2; break }
            Err(e) => { words = Some(format!("It can't start.\n\n{e}")); code = 2; break }
        };
        if last.replace(v) != Some(v) { crashes.clear() }
        if renew(root, &who, v, &args) { break }
        let end = once(root, &who, v, &args, &quit, n, !crashes.is_empty(), before(), &mut hangs);
        // Only the first start of them all.
        args.retain(|a| a != "--setup");
        match end {
            End::Quit => break,
            End::Restart => {}
            End::Broken(w) => { words = Some(w); code = 1; break }
            End::Failed if root.state().trying.is_none_or(|t| t.version != v) => { code = 1; break }
            // A new version that has ended badly often enough is left by `choose`
            // before this count is full; this one also holds when the disk takes no state.
            End::Crashed | End::Failed => {
                crashes.retain(|t| t.elapsed() < AGAIN.1);
                crashes.push(Instant::now());
                if crashes.len() > AGAIN.0 {
                    words = Some("It stopped several times in a few minutes, so it stays closed now. A report was saved on this PC.\n\nStart it again when you like.".into());
                    code = 1;
                    break;
                }
                // Something it needs may still be going away.
                std::thread::sleep(Duration::from_secs(1));
            }
        }
    }
    let _ = unsafe { ReleaseMutex(one.0) };
    // Only now: setup and another start wait for the mutex, and a box can stay open for hours.
    if let Some(w) = words {
        match before() {
            Some(v) => if say(&who.name, &format!("{w}\n\nGo back to {v}, the version you had before? It is as you left it."), true) && let Err(e) = back::go(root, &who, Why::Asked) { say(&who.name, &format!("Couldn't go back to {v}:\n{e}"), false); },
            None => { say(&who.name, &w, false); }
        }
    }
    code
}

/// Waits for an app without a starter to go. True: there is none.
fn orphan(who: &Identity, quit: &Handle) -> bool {
    let Some(app) = mutex(&name(&who.id, "-app")) else { return false };
    let free = app.wait(0) || { let _ = unsafe { SetEvent(quit.0) }; app.wait(QUITS.as_millis() as u32 + 2000) };
    if free { let _ = unsafe { ReleaseMutex(app.0) }; }
    free
}

/// The starter of a newer version takes this one's place. True: it did, and goes on from here.
fn renew(root: &Root, who: &Identity, v: Version, args: &[String]) -> bool {
    let (new, own) = (root.version(v).join(STARTER), root.0.join(who.starter()));
    let Ok(bytes) = std::fs::read(&new) else { return false };
    let mark = root.0.join("starter.json");
    // Not on going back: a newer starter knows older versions.
    if std::fs::read_to_string(&mark).ok().and_then(|t| Version::read(t.trim())).is_some_and(|had| had >= v) { return false }
    if std::fs::read(&own).is_ok_and(|b| b == bytes) { let _ = crate::write_whole(&mark, v.to_string().as_bytes()); return false }
    if put_starter(&bytes, &own).is_err() { return false }
    // Also when it turns out not to work here: this version's isn't tried again.
    let _ = crate::write_whole(&mark, v.to_string().as_bytes());
    let took = event(&name(&who.id, "-took"), true);
    let mut new = std::process::Command::new(&own).arg(AFTER).args(args).spawn();
    let works = match (&mut new, &took) {
        (Ok(c), Some(t)) => (0..100).any(|_| t.wait(200) || c.try_wait().is_ok_and(|e| e.is_some())) && t.wait(0),
        _ => false,
    };
    if works { return true }
    // Blocked, taken by antivirus, or broken: this one stays.
    if let Ok(c) = &mut new { let _ = c.kill(); let _ = c.wait(); }
    let (bad, old) = (own.with_extension("new"), own.with_extension("old"));
    if old.exists() {
        let _ = std::fs::remove_file(&bad);
        let _ = crate::patient(|| std::fs::rename(&own, &bad));
        let _ = crate::patient(|| std::fs::rename(&old, &own));
        // Rather one that may not work than shortcuts that lead nowhere.
        if own.exists() { let _ = std::fs::remove_file(&bad); } else { let _ = crate::patient(|| std::fs::rename(&bad, &own)); }
    }
    false
}
/// A program that runs can be renamed, not overwritten.
pub(super) fn put_starter(bytes: &[u8], own: &Path) -> Result<(), String> {
    let (half, old) = (own.with_extension("new"), own.with_extension("old"));
    let _ = std::fs::remove_file(&old);
    crate::write_whole(&half, bytes)?;
    // Windows' own swap leaves no moment without a starter, where it works.
    let (o, h, b) = (super::wide(own), super::wide(&half), super::wide(&old));
    if own.exists() && unsafe { ReplaceFileW(PCWSTR(o.as_ptr()), PCWSTR(h.as_ptr()), PCWSTR(b.as_ptr()), REPLACE_FILE_FLAGS(0), None, None) }.is_ok() { return Ok(()) }
    if own.exists() { crate::patient(|| std::fs::rename(own, &old)).map_err(|e| crate::said("Couldn't replace", own, e))? }
    if let Err(e) = crate::patient(|| std::fs::rename(&half, own)) {
        let _ = std::fs::rename(&old, own);
        return Err(crate::said("Couldn't replace", own, e));
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn once(root: &Root, who: &Identity, v: Version, args: &[String], quit: &Handle, n: u32, reopened: bool, before: Option<Version>, hangs: &mut bool) -> End {
    let dir = root.version(v);
    let Ok(m) = Manifest::at(&dir) else { return End::Failed };
    if !Root::may_run(&dir.join(&m.exe)) { return End::Broken(format!("{}: version {v} isn't one, so it isn't started.", woke_made_up::MARK)) }
    let Ok(local) = super::local() else { return End::Failed };
    let (data, moved) = who.settle_data(&local);
    let guard = guard(n);
    // A full disk is no reason not to open.
    let uncounted = root.starting(v).err();
    let mut go = std::process::Command::new(dir.join(&m.exe));
    // Not in the version's folder: a program opened from the app would keep it from being removed.
    go.args(args).current_dir(&local).env(ROOT, &root.0).env(VERSION, v.to_string()).env(APP_ID, &who.id).env(KEPT, &data);
    if reopened { go.env(REOPENED, "1"); } else { go.env_remove(REOPENED); }
    match &guard { Some(g) => go.env(GUARD, &g.name), None => go.env_remove(GUARD) };
    // Before the app has the memory to itself.
    if let Some(g) = &guard { for m in moved.into_iter().chain(uncounted) { g.shared.note(&format!("info [Start] {m}")) } }
    let started = (Instant::now(), now_ms());
    let mut child = match go.spawn() {
        Ok(c) => c,
        Err(e) => return if root.state().trying.is_none() { End::Broken(format!("It can't start: {e}\n\nRun setup again. Your settings stay.")) } else { End::Failed },
    };
    let process = HANDLE(child.as_raw_handle());
    // This one only waits from here on.
    let _ = unsafe { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX) };
    let about = |s: &Shared| Crash { version: v.to_string(), os: system(), log: s.last_log(60), session: started.1, poe2: s.poe2.load(Relaxed) == 1, ..Default::default() };
    let (mut told, mut well, mut leaving) = (false, false, None::<Instant>);
    let is_new = root.state().trying.is_some_and(|t| t.version == v);
    let ready = || guard.as_ref().map_or(UP, |g| g.shared.ready.load(Acquire));
    // Somewhere to go: only then is one that hangs ended.
    let other = before.is_some() || root.state().previous.is_some_and(|p| root.is_usable(p));
    let ((ask, end), mut since, answer) = (slow(), Instant::now(), Arc::new(AtomicU32::new(0)));
    loop {
        let bell = guard.as_ref().map(|g| g.bell.0).unwrap_or(process);
        let all = [process, bell, quit.0];
        let ms = match leaving { Some(t) => QUITS.saturating_sub(t.elapsed()).as_millis() as u32, None if !well || answer.load(Acquire) == 1 => 500, None => INFINITE };
        // Once asked to go, the lasting signal is left out.
        let got = unsafe { WaitForMultipleObjects(if leaving.is_some() { &all[..2] } else { &all }, false, ms) };
        // It came up while the question was open, and the player wants to go back all the same: it quits first.
        if leaving.is_none() && answer.load(Acquire) == 2 && ready() == UP { let _ = unsafe { SetEvent(quit.0) }; leaving = Some(Instant::now()); continue }
        match got {
            WAIT_TIMEOUT if leaving.is_some() => { let _ = child.kill(); let _ = child.wait(); if answer.load(Acquire) == 2 { break } return End::Quit }
            WAIT_TIMEOUT if well => {}
            // Neither up nor gone: it may hang.
            WAIT_TIMEOUT if is_new && ready() != UP => {
                if ready() == ASKS || ready() == WORKS && started.0.elapsed() < LONG { since = Instant::now(); continue }
                if answer.load(Acquire) == 0 && since.elapsed() >= ask && let Some(b) = before {
                    answer.store(1, Release);
                    let (to, title) = (answer.clone(), who.name.clone());
                    std::thread::spawn(move || if say(&title, &format!("The new version is taking long to start.\n\nGo back to {b}, the version you had before? It is as you left it.\n\nNo waits a few minutes more."), true) { to.store(2, Release) });
                }
                if other && (answer.load(Acquire) == 2 || since.elapsed() >= end) {
                    *hangs = true;
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = root.never_ready(v);
                    if answer.load(Acquire) == 2 { let _ = root.change(|s| s.leave = true); }
                    return End::Restart;
                }
            }
            WAIT_TIMEOUT if started.0.elapsed() < RUNS => {}
            WAIT_TIMEOUT => {
                well = true;
                let _ = root.runs_well(v);
                super::place::set_version(who, v);
                root.tidy();
                crate::before::tidy(root, who, &local);
                let _ = std::fs::remove_file(root.0.join(who.starter()).with_extension("old"));
            }
            e if e.0 == WAIT_OBJECT_0.0 + 1 => if let Some(g) = &guard {
                for s in g.shared.slots.iter().filter(|s| s.state.load(Acquire) == ASKED) {
                    let own = s.process.load(Relaxed) == child.id();
                    fault(s, own, &data, about(g.shared));
                    told |= own;
                    s.state.store(DONE, Release);
                }
                for s in g.shared.slots.iter().filter(|s| s.state.load(Acquire) == PANICKED) {
                    let (at, words) = (now_ms(), g.shared.other_panic());
                    let c = Crash { kind: "process-gone", title: format!("Error in another part of the app: {}", first(&words)), detail: words, ..about(g.shared) };
                    let _ = report::write(&data, &report::new_id(at, c.kind), at, &c);
                    s.state.store(DONE, Release);
                }
            },
            e if e.0 == WAIT_OBJECT_0.0 + 2 => leaving = Some(Instant::now()),
            _ => break,
        }
    }
    if answer.swap(3, Release) == 2 {
        let _ = child.wait();
        let _ = unsafe { ResetEvent(quit.0) };
        let _ = root.change(|s| s.leave = true);
        return End::Restart;
    }
    let code = child.wait().ok().and_then(|s| s.code()).unwrap_or(0) as u32;
    let shared = guard.as_ref().map(|g| g.shared);
    if told || report::is_crash(code) {
        if let (false, Some(s)) = (told, shared) {
            let at = s.panicked.load(Acquire);
            let panic = (at > 0 && now_ms().saturating_sub(at) < 15_000).then(|| s.panic());
            // The app may have written this one down itself: in this run, not the one that crashed just before.
            if panic.is_none() || !report::since(&data, at.saturating_sub(3000).max(started.1)) { ended(code, panic, &data, about(s)) }
        }
        return if leaving.is_some() { End::Quit } else { End::Crashed };
    }
    if shared.is_some_and(|s| s.restart.load(Acquire) == 1) && leaving.is_none() { let _ = root.ended_well(v); return End::Restart }
    // A test build that found a folder of the player's: no other version is tried.
    if woke_made_up::TEST && code == woke_made_up::STOPPED as u32 { return End::Quit }
    // Task Manager's "End task", and Windows signing out: meant, and no fault of a new version.
    // One that never came up was ended because of that: it counts.
    if matches!(code, 0 | 1 | 0x4001_0004) { if code != 1 || ready() == UP { let _ = root.ended_well(v); } return End::Quit }
    if leaving.is_some() { End::Quit } else { End::Failed }
}

/// The words of "panicked at file:line:\nwords".
fn first(p: &str) -> String { p.lines().nth(1).unwrap_or(p).chars().take(200).collect() }

/// It ended with no word before.
fn ended(code: u32, panic: Option<String>, data: &Path, mut c: Crash) {
    let at = now_ms();
    c.kind = if panic.is_some() { "main-error" } else { "native-crash" };
    match &panic {
        Some(p) => {
            c.title = format!("Error in the app: {}", first(p));
            c.detail = p.clone();
        }
        None => {
            c.title = "The app closed unexpectedly".into();
            c.detail = format!("ended with 0x{code:08X}{}", Some(report::code_name(code)).filter(|n| !n.is_empty()).map_or(String::new(), |n| format!(" ({n})")));
        }
    }
    let _ = report::write(data, &report::new_id(at, c.kind), at, &c);
}

/// A process of the app stands still in its crash, waiting: it is read from here.
fn fault(s: &Slot, own: bool, data: &Path, mut c: Crash) {
    let (id, thread, pointers) = (s.process.load(Relaxed), s.thread.load(Relaxed), s.pointers.load(Relaxed));
    let Ok(p) = (unsafe { OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ | PROCESS_DUP_HANDLE, false, id) }) else { return };
    let p = Handle(p);
    let at = now_ms();
    c.kind = if own { "native-crash" } else { "process-gone" };
    c.title = if own { "The app closed unexpectedly".into() } else { "Another part of the app stopped (crashed)".to_string() };
    let read = |from: u64, to: *mut std::ffi::c_void, n: usize| unsafe { ReadProcessMemory(p.0, from as _, to, n, None).is_ok() };
    let (mut both, mut r) = (EXCEPTION_POINTERS::default(), EXCEPTION_RECORD::default());
    c.detail = if read(pointers, (&raw mut both).cast(), size_of_val(&both)) && read(both.ExceptionRecord as u64, (&raw mut r).cast(), size_of_val(&r)) {
        let code = r.ExceptionCode.0 as u32;
        let place = r.ExceptionAddress as u64;
        let doing = if code == 0xC000_0005 && r.NumberParameters >= 2 { format!(", {} 0x{:X}", match r.ExceptionInformation[0] { 0 => "reading", 1 => "writing", _ => "running" }, r.ExceptionInformation[1]) } else { String::new() };
        format!("0x{code:08X} ({}) at {}{doing}, thread {thread}", report::code_name(code), module(id, place))
    } else { "no details could be read".into() };
    let name = report::new_id(at, c.kind);
    let file = data.join(report::FOLDER).join(format!("{name}.dmp"));
    if std::fs::create_dir_all(data.join(report::FOLDER)).is_ok() && dump(&p, id, thread, pointers, &file) { c.detail += &format!("\nminidump: {name}.dmp") } else { let _ = std::fs::remove_file(&file); }
    let _ = report::write(data, &name, at, &c);
}
/// "woke-app.exe+1a2b".
fn module(process: u32, at: u64) -> String {
    unsafe {
        if let Ok(shot) = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE, process).map(Handle) {
            let mut e = MODULEENTRY32W { dwSize: size_of::<MODULEENTRY32W>() as u32, ..Default::default() };
            let mut more = Module32FirstW(shot.0, &mut e).is_ok();
            while more {
                let base = e.modBaseAddr as u64;
                if (base..base + e.modBaseSize as u64).contains(&at) { return format!("{}+{:x}", String::from_utf16_lossy(&e.szModule[..e.szModule.iter().position(|c| *c == 0).unwrap_or(0)]), at - base) }
                more = Module32NextW(shot.0, &mut e).is_ok();
            }
        }
    }
    format!("{at:x}")
}
/// Stacks, registers and modules. dbghelp is only loaded for this.
fn dump(p: &Handle, id: u32, thread: u32, pointers: u64, file: &Path) -> bool {
    use windows::Win32::System::LibraryLoader::*;
    type Write = unsafe extern "system" fn(HANDLE, u32, HANDLE, i32, *const MINIDUMP_EXCEPTION_INFORMATION, *const std::ffi::c_void, *const std::ffi::c_void) -> i32;
    let Ok(out) = std::fs::File::create(file) else { return false };
    unsafe {
        let Ok(lib) = LoadLibraryExW(windows::core::w!("dbghelp.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) else { return false };
        let Some(f) = GetProcAddress(lib, windows::core::s!("MiniDumpWriteDump")) else { return false };
        let f: Write = std::mem::transmute(f);
        let e = MINIDUMP_EXCEPTION_INFORMATION { ThreadId: thread, ExceptionPointers: pointers as *mut _, ClientPointers: true.into() };
        f(p.0, id, HANDLE(out.as_raw_handle()), (MiniDumpWithThreadInfo | MiniDumpWithUnloadedModules).0, &e, std::ptr::null(), std::ptr::null()) != 0
    }
}
