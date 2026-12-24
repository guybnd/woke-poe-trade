//! Inside the app: says where it crashed, and waits for the starter to write it down.
use super::{Handle, event, mutex, name};
use crate::guard::{APP_ID, ASKED, Asked, DONE, GUARD, MAGIC, PANICKED, Shared, Slot};
use std::sync::OnceLock;
use std::sync::atomic::Ordering::{AcqRel, Acquire, Relaxed, Release};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Diagnostics::Debug::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Threading::*;
use windows::core::{HSTRING, PCWSTR};

struct Line { slot: &'static Slot, bell: Handle }
static LINE: OnceLock<Line> = OnceLock::new();

pub(crate) fn map(h: HANDLE) -> Option<&'static Shared> {
    let at = unsafe { MapViewOfFile(h, FILE_MAP_READ | FILE_MAP_WRITE, 0, 0, size_of::<Shared>()) };
    unsafe { at.Value.cast::<Shared>().as_ref() }
}

/// True: this is the app itself, not another process of it. The first one to
/// come has a mark for as long as it lives, which setup waits for too.
pub(crate) fn join() -> bool {
    let id = std::env::var(APP_ID).unwrap_or_default();
    if !id.is_empty() { let _ = unsafe { windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(&id)) }; }
    static APP: OnceLock<Handle> = OnceLock::new();
    let main = mutex(&name(&id, "-app")).filter(|m| m.wait(0)).is_some_and(|m| APP.set(m).is_ok());
    line();
    main
}
fn line() {
    let Ok(guard) = std::env::var(GUARD) else { return };
    // Kept open for good: the memory must be there in any crash.
    let Some(shared) = (unsafe { OpenFileMappingW((FILE_MAP_READ | FILE_MAP_WRITE).0, false, &HSTRING::from(&guard)) }).ok().and_then(map).filter(|s| s.magic.load(Acquire) == MAGIC) else { return };
    let Ok(bell) = (unsafe { OpenEventW(EVENT_MODIFY_STATE, false, &HSTRING::from(format!("{guard}-crash"))) }) else { return };
    let own = std::process::id();
    // A place whose process has gone is free again: the app may start its helper many times.
    let Some(slot) = shared.slots.iter().find(|s| { let had = s.process.load(Acquire); (had == 0 || gone(had)) && s.process.compare_exchange(had, own, AcqRel, Relaxed).is_ok() }) else { return };
    slot.thread.store(0, Relaxed);
    slot.state.store(0, Release);
    let _ = LINE.set(Line { slot, bell: Handle(bell) });
    unsafe {
        SetUnhandledExceptionFilter(Some(fault));
        // C and C++ parts end this way, past the filter.
        signal(SIGABRT, aborted);
    }
    crate::guard::_share(shared);
}

/// In the panic hook of another process of the app. Only its first: a part
/// that fails again and again is one report.
pub(crate) fn tell_panic() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| if let Some(l) = LINE.get() {
        l.slot.state.store(PANICKED, Release);
        let _ = unsafe { SetEvent(l.bell.0) };
        for _ in 0..100 { if l.slot.state.load(Acquire) == DONE { break } unsafe { Sleep(20) } }
    });
}
fn gone(id: u32) -> bool {
    match unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, id) } { Ok(h) => Handle(h).wait(0), Err(_) => true }
}

const SIGABRT: i32 = 22;
unsafe extern "C" { fn signal(what: i32, f: unsafe extern "C" fn(i32)) -> usize; }

/// Nothing here may take memory or a lock: either may be what broke.
unsafe extern "system" fn fault(p: *const EXCEPTION_POINTERS) -> i32 {
    if let Some(l) = LINE.get() {
        unsafe {
            // One crash at a time; a second thread's waits for the end.
            if l.slot.thread.compare_exchange(0, GetCurrentThreadId(), AcqRel, Relaxed).is_ok() {
                l.slot.pointers.store(p as u64, Relaxed);
                l.slot.state.store(ASKED, Release);
                let _ = SetEvent(l.bell.0);
                let mut left = 750;
                while l.slot.state.load(Acquire) != DONE && left > 0 { Sleep(20); left -= 1; }
            } else { Sleep(15_000) }
        }
    }
    // Ends the process with the fault's own code, with no box of Windows'.
    1
}
unsafe extern "C" fn aborted(_: i32) {
    unsafe {
        let mut context = std::mem::zeroed::<CONTEXT>();
        RtlCaptureContext(&mut context);
        let mut record = EXCEPTION_RECORD { ExceptionCode: windows::Win32::Foundation::NTSTATUS(0xC000_0409u32 as i32), ExceptionAddress: context.Rip as _, ..Default::default() };
        fault(&EXCEPTION_POINTERS { ExceptionRecord: &mut record, ContextRecord: &mut context });
        let _ = TerminateProcess(GetCurrentProcess(), 0xC000_0409);
    }
}

pub(crate) fn stack() -> String {
    let mut at = [std::ptr::null_mut(); 40];
    let n = unsafe { RtlCaptureStackBackTrace(0, &mut at, None) } as usize;
    let base = unsafe { GetModuleHandleW(PCWSTR::null()) }.map_or(0, |m| m.0 as usize);
    let list: Vec<String> = at[..n].iter().map(|p| *p as usize).filter(|p| (base..base + (1 << 30)).contains(p)).map(|p| format!("+{:x}", p - base)).collect();
    format!("at {}", list.join(" "))
}

pub(crate) fn on_ask(f: impl Fn(Asked) + Send + 'static) {
    let Ok(id) = std::env::var(APP_ID) else { return };
    let (Some(quit), Some(again)) = (event(&name(&id, "-quit"), true), event(&name(&id, "-again"), false)) else { return };
    let _ = std::thread::Builder::new().name("woke-asked".into()).spawn(move || loop {
        let (quit, again) = (&quit, &again);
        match unsafe { WaitForMultipleObjects(&[quit.0, again.0], false, INFINITE) }.0 { 0 => return f(Asked::Quit), 1 => if !crate::guard::comes_back() { f(Asked::Show) }, _ => return }
    });
}
