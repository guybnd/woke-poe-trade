//! The starter: opens the version in use, stays beside it, writes down a crash
//! from outside, opens the app again after one, and leaves a new version that
//! doesn't start.
use super::{Handle, event, name, say, signal, system};
use crate::guard::{APP_ID, ASKED, DONE, GUARD, KEPT, MAGIC, ROOT, Shared, Slot, VERSION};
use crate::identity::Identity;
use crate::layout::Root;
use crate::pack::Manifest;
use crate::report::{self, Crash};
use crate::{Version, now_ms};
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::sync::atomic::Ordering::{Acquire, Relaxed, Release};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows::Win32::System::Diagnostics::Debug::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Threading::*;
use windows::core::HSTRING;

/// A new version that ran this long starts on this PC.
const RUNS: Duration = Duration::from_secs(60);
/// Crashes within this time that still open the app again.
const AGAIN: (usize, Duration) = (3, Duration::from_secs(300));
/// The starter as each version brings it.
pub const STARTER: &str = "woke-start.exe";
/// Waits for the copy that started this one to go.
pub const AFTER: &str = "--woke-after";

enum End { Quit, Restart, Crashed, Failed }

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
    let Ok(one) = (unsafe { CreateMutexW(None, false, &name(&who.id, "")) }) else { return 2 };
    let one = Handle(one);
    let after = args.iter().any(|a| a == AFTER);
    if !one.wait(if after { 20_000 } else { 0 }) {
        // It runs already: that copy shows itself.
        signal(&name(&who.id, "-again"));
        return 0;
    }
    let (Some(quit), Some(_again)) = (event(&name(&who.id, "-quit"), true), event(&name(&who.id, "-again"), false)) else { return 2 };
    let _ = unsafe { ResetEvent(quit.0) };
    let mut args: Vec<String> = args.into_iter().filter(|a| a != AFTER).collect();
    let mut crashes: Vec<Instant> = vec![];
    let mut code = 0;
    for n in 0.. {
        let v = match root.choose() {
            Ok(Some(v)) => v,
            Ok(None) => { say(&who.name, "Its files are missing: a cleaner or antivirus may have taken them.\n\nRun setup again. Your settings stay.", false); code = 2; break }
            Err(e) => { say(&who.name, &format!("It can't start.\n\n{e}"), false); code = 2; break }
        };
        if renew(root, &who, v) {
            // The new starter goes on from here.
            let go = std::process::Command::new(root.0.join(who.starter())).arg(AFTER).args(&args).spawn();
            if go.is_ok() { break }
        }
        let end = once(root, &who, v, &args, &quit, n);
        // Only the first start of them all.
        args.retain(|a| a != "--setup");
        match end {
            End::Quit => break,
            End::Restart => {}
            End::Failed if root.state().trying.is_some_and(|t| t.version == v) => {}
            End::Failed => { code = 1; break }
            End::Crashed => {
                // A new version has its own count, and then the old one is back.
                if root.state().trying.is_some_and(|t| t.version == v) { continue }
                crashes.retain(|t| t.elapsed() < AGAIN.1);
                crashes.push(Instant::now());
                if crashes.len() > AGAIN.0 {
                    say(&who.name, "It stopped several times in a few minutes, so it stays closed now. A report was saved on this PC.\n\nStart it again when you like.", false);
                    code = 1;
                    break;
                }
                // Something it needs may still be going away.
                std::thread::sleep(Duration::from_secs(1));
            }
        }
    }
    let _ = unsafe { ReleaseMutex(one.0) };
    code
}

/// The starter of a newer version takes this one's place. True: it did.
fn renew(root: &Root, who: &Identity, v: Version) -> bool {
    let (new, own) = (root.version(v).join(STARTER), root.0.join(who.starter()));
    let Ok(bytes) = std::fs::read(&new) else { return false };
    let mark = root.0.join("starter.json");
    // Not on going back: a newer starter knows older versions.
    if std::fs::read_to_string(&mark).ok().and_then(|t| Version::read(t.trim())).is_some_and(|had| had >= v) { return false }
    if std::fs::read(&own).is_ok_and(|b| b == bytes) { let _ = crate::write_whole(&mark, v.to_string().as_bytes()); return false }
    if put_starter(&bytes, &own).is_err() { return false }
    let _ = crate::write_whole(&mark, v.to_string().as_bytes());
    true
}
/// A program that runs can be renamed, not overwritten.
pub(super) fn put_starter(bytes: &[u8], own: &Path) -> Result<(), String> {
    let (half, old) = (own.with_extension("new"), own.with_extension("old"));
    let _ = std::fs::remove_file(&old);
    crate::write_whole(&half, bytes)?;
    if own.exists() { crate::patient(|| std::fs::rename(own, &old)).map_err(|e| crate::said("Couldn't replace", own, e))? }
    if let Err(e) = crate::patient(|| std::fs::rename(&half, own)) {
        let _ = std::fs::rename(&old, own);
        return Err(crate::said("Couldn't replace", own, e));
    }
    let _ = std::fs::remove_file(&old);
    Ok(())
}

fn once(root: &Root, who: &Identity, v: Version, args: &[String], quit: &Handle, n: u32) -> End {
    let dir = root.version(v);
    let Ok(m) = Manifest::at(&dir) else { return End::Failed };
    let Ok(local) = super::local() else { return End::Failed };
    let (data, moved) = who.settle_data(&local);
    let guard = guard(n);
    if let Err(e) = root.starting(v) { say(&who.name, &format!("It can't start.\n\n{e}"), false); return End::Failed }
    let mut go = std::process::Command::new(dir.join(&m.exe));
    // Not in the version's folder: a program opened from the app would keep it from being removed.
    go.args(args).current_dir(&local).env(ROOT, &root.0).env(VERSION, v.to_string()).env(APP_ID, &who.id).env(KEPT, &data);
    match &guard { Some(g) => go.env(GUARD, &g.name), None => go.env_remove(GUARD) };
    let started = (Instant::now(), now_ms());
    let mut child = match go.spawn() {
        Ok(c) => c,
        Err(e) => { if root.state().trying.is_none() { say(&who.name, &format!("It can't start: {e}\n\nRun setup again. Your settings stay."), false); } return End::Failed }
    };
    if let (Some(g), Some(m)) = (&guard, moved) { g.shared.note(&format!("info [Start] {m}")) }
    let process = HANDLE(child.as_raw_handle());
    // This one only waits from here on.
    let _ = unsafe { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX) };
    let about = |s: &Shared| Crash { version: v.to_string(), os: system(), log: s.last_log(60), session: started.1, poe2: s.poe2.load(Relaxed) == 1, ..Default::default() };
    let (mut told, mut well, mut leaving) = (false, false, None::<Instant>);
    loop {
        let bell = guard.as_ref().map(|g| g.bell.0).unwrap_or(process);
        let all = [process, bell, quit.0];
        let ms = match leaving { Some(t) => Duration::from_secs(10).saturating_sub(t.elapsed()).as_millis() as u32, None if !well => RUNS.saturating_sub(started.0.elapsed()).as_millis() as u32, None => INFINITE };
        // Once asked to go, the lasting signal is left out.
        let got = unsafe { WaitForMultipleObjects(if leaving.is_some() { &all[..2] } else { &all }, false, ms) };
        match got {
            WAIT_TIMEOUT if leaving.is_some() => { let _ = child.kill(); let _ = child.wait(); return End::Quit }
            WAIT_TIMEOUT => {
                well = true;
                let _ = root.runs_well(v);
                super::place::set_version(who, v);
                root.tidy();
                let _ = std::fs::remove_file(root.0.join(who.starter()).with_extension("old"));
            }
            e if e.0 == WAIT_OBJECT_0.0 + 1 => if let Some(g) = &guard {
                for s in g.shared.slots.iter().filter(|s| s.state.load(Acquire) == ASKED) {
                    let own = s.process.load(Relaxed) == child.id();
                    fault(s, own, &data, about(g.shared));
                    told |= own;
                    s.state.store(DONE, Release);
                }
            },
            e if e.0 == WAIT_OBJECT_0.0 + 2 => leaving = Some(Instant::now()),
            _ => break,
        }
    }
    let code = child.wait().ok().and_then(|s| s.code()).unwrap_or(0) as u32;
    let shared = guard.as_ref().map(|g| g.shared);
    if told || report::is_crash(code) {
        if let (false, Some(s)) = (told, shared) {
            let at = s.panicked.load(Acquire);
            let panic = (at > 0 && now_ms().saturating_sub(at) < 15_000).then(|| s.panic());
            // The app may have written this one down itself.
            if panic.is_none() || !report::since(&data, at.saturating_sub(3000)) { ended(code, panic, &data, about(s)) }
        }
        return if leaving.is_some() { End::Quit } else { End::Crashed };
    }
    if shared.is_some_and(|s| s.restart.load(Acquire) == 1) && leaving.is_none() { let _ = root.ended_well(v); return End::Restart }
    if code == 0 { let _ = root.ended_well(v); return End::Quit }
    if leaving.is_some() { End::Quit } else { End::Failed }
}

/// It ended with no word before.
fn ended(code: u32, panic: Option<String>, data: &Path, mut c: Crash) {
    let at = now_ms();
    c.kind = if panic.is_some() { "main-error" } else { "native-crash" };
    match &panic {
        Some(p) => {
            // "thread panicked at file:line:\nwords"
            c.title = format!("Error in the app: {}", p.lines().nth(1).unwrap_or(p).chars().take(200).collect::<String>());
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
