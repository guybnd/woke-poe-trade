//! The threads of a process: who they are, and the processor time each has used so far. For
//! `WOKE_WAKES` (wakes.rs), and for `examples/cost.rs`, which reads any process from outside.
use std::collections::BTreeMap;
use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, HLOCAL, LocalFree};
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Threading::{GetCurrentThreadId, GetThreadDescription, GetThreadTimes, OpenThread, THREAD_QUERY_INFORMATION, THREAD_QUERY_LIMITED_INFORMATION};
use windows::Win32::System::WindowsProgramming::QueryThreadCycleTime;

#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtQueryInformationThread(thread: HANDLE, what: u32, into: *mut core::ffi::c_void, size: u32, needed: *mut u32) -> i32;
}

/// `ms`: as Windows' clock counts it, in steps of 15.6: a thread that wakes for a moment gets a
/// whole step or nothing, by luck. `cycles` tells such threads apart.
#[derive(Clone, Debug, PartialEq)]
pub struct Thread { pub name: String, pub ms: f64, pub cycles: u64 }

pub fn ms(t: FILETIME) -> f64 { (u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime)) as f64 / 1e4 }

/// By number, without the thread that asks. One nobody named goes by where it began: "unnamed ntdll.dll+2a3f0".
pub fn of(process: u32) -> BTreeMap<u32, Thread> {
    let mut all = BTreeMap::new();
    let mut programs = None;
    // SAFETY: the entry's size is given, every struct is ours to fill in, and every handle and text is given back.
    unsafe {
        let asks = GetCurrentThreadId();
        let Ok(shot) = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) else { return all };
        let mut e = THREADENTRY32 { dwSize: size_of::<THREADENTRY32>() as u32, ..Default::default() };
        let mut more = Thread32First(shot, &mut e).is_ok();
        while more {
            let id = e.th32ThreadID;
            if e.th32OwnerProcessID == process && id != asks && let Ok(t) = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, false, id) {
                let (mut cycles, [mut made, mut ended, mut kernel, mut user]) = (0, [FILETIME::default(); 4]);
                let _ = QueryThreadCycleTime(t, &mut cycles);
                let _ = GetThreadTimes(t, &mut made, &mut ended, &mut kernel, &mut user);
                let mut name = GetThreadDescription(t).map(|p| { let s = p.to_string().unwrap_or_default(); LocalFree(Some(HLOCAL(p.0.cast()))); s }).unwrap_or_default();
                let _ = CloseHandle(t);
                if name.is_empty() { name = format!("unnamed {}", place(began(id), programs.get_or_insert_with(|| loaded(process)))) }
                all.insert(id, Thread { name, ms: ms(kernel) + ms(user), cycles });
            }
            more = Thread32Next(shot, &mut e).is_ok();
        }
        let _ = CloseHandle(shot);
    }
    all
}
/// The address of a thread's first function, 0 when Windows won't say.
unsafe fn began(id: u32) -> usize {
    const START_ADDRESS: u32 = 9;
    let mut at = 0usize;
    // SAFETY: an address is what it answers with, and its size is given.
    unsafe {
        let Ok(t) = OpenThread(THREAD_QUERY_INFORMATION, false, id) else { return 0 };
        let said = NtQueryInformationThread(t, START_ADDRESS, (&raw mut at).cast(), size_of::<usize>() as u32, std::ptr::null_mut());
        let _ = CloseHandle(t);
        if said < 0 { 0 } else { at }
    }
}
/// The programs and libraries in a process: from, how long, and the file's name alone, as a path can hold the player's.
unsafe fn loaded(process: u32) -> Vec<(usize, usize, String)> {
    let mut all = vec![];
    // SAFETY: the entry's size is given, and the handle closed.
    unsafe {
        let Ok(shot) = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE, process) else { return all };
        let mut e = MODULEENTRY32W { dwSize: size_of::<MODULEENTRY32W>() as u32, ..Default::default() };
        let mut more = Module32FirstW(shot, &mut e).is_ok();
        while more {
            let name = String::from_utf16_lossy(&e.szModule[..e.szModule.iter().position(|c| *c == 0).unwrap_or(0)]);
            all.push((e.modBaseAddr as usize, e.modBaseSize as usize, name));
            more = Module32NextW(shot, &mut e).is_ok();
        }
        let _ = CloseHandle(shot);
    }
    all
}
fn place(at: usize, programs: &[(usize, usize, String)]) -> String {
    if at == 0 { return "somewhere".into() }
    programs.iter().find(|p| (p.0..p.0 + p.1).contains(&at)).map_or("outside every program".into(), |p| format!("{}+{:x}", p.2.replace([',', ' ', '/'], "_"), at - p.0))
}

/// Since the last reading, by name: ms by the clock and by the cycles, those that did something, the busiest first.
pub fn busiest(before: &BTreeMap<u32, Thread>, now: &BTreeMap<u32, Thread>, per_ms: f64) -> Vec<(String, f64, f64)> {
    let mut names = BTreeMap::<&str, (f64, f64)>::new();
    for (id, t) in now {
        let was = before.get(id).filter(|b| b.cycles <= t.cycles);
        let n = names.entry(&t.name).or_default();
        *n = (n.0 + (t.ms - was.map_or(0., |b| b.ms)).max(0.), n.1 + (t.cycles - was.map_or(0, |b| b.cycles)) as f64 / per_ms);
    }
    let mut all: Vec<_> = names.into_iter().filter(|(_, n)| n.0 > 0. || n.1 >= 0.05).map(|(name, n)| (name.to_string(), n.0, n.1)).collect();
    all.sort_by(|a, b| b.2.total_cmp(&a.2));
    all
}
pub fn told(threads: &[(String, f64, f64)]) -> String { threads.iter().map(|(name, ms, by)| format!("{name} {ms:.0}/{by:.1}")).collect::<Vec<_>>().join(", ") }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn where_a_thread_began() {
        let programs = [(0x1000, 0x500, "woke-app.exe".to_string()), (0x9000, 0x1000, "my lib.dll".to_string())];
        assert_eq!((place(0x1010, &programs), place(0x9fff, &programs), place(0x1500, &programs), place(0, &programs)), ("woke-app.exe+10".into(), "my_lib.dll+fff".into(), "outside every program".into(), "somewhere".into()));
    }
    #[test]
    fn those_of_one_name_together_and_a_number_used_again_from_nought() {
        let t = |name: &str, ms, cycles| Thread { name: name.into(), ms, cycles };
        let before = BTreeMap::from([(1, t("pool", 0., 100)), (2, t("pool", 15.6, 50)), (3, t("old", 90., 9000))]);
        let now = BTreeMap::from([(1, t("pool", 0., 150)), (2, t("pool", 31.2, 80)), (3, t("new", 0., 20)), (4, t("idle", 0., 0))]);
        assert_eq!(told(&busiest(&before, &now, 10.)), "pool 16/8.0, new 0/2.0");
    }
}
