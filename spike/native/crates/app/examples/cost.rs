//! What a program that runs costs, read from outside and by the same yardstick for any: the native
//! app and today's. Nothing is changed in it or sent to it.
//!
//! `cost <number, or part of the program's name> [minutes, 5]`
//!
//! It goes by a program and every process it started. For each kind of process, and each thread of
//! the first one, the ms of processor time in one minute, twice: as Windows' clock counts it, in
//! steps of 15.6, and by the processor's cycles, which tell 16 from 5.
//!
//! Only files' names are printed: a path can hold the player's.
#[path = "../src/threads.rs"]
#[allow(dead_code)]
mod threads;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, FILETIME};
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Threading::{GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::System::WindowsProgramming::QueryProcessCycleTime;

struct Runs { id: u32, parent: u32, name: String }
fn runs() -> Vec<Runs> {
    let mut all = vec![];
    // SAFETY: the entry's size is given, and the handle closed.
    unsafe {
        let Ok(shot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return all };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(shot, &mut e).is_ok();
        while more {
            let name = String::from_utf16_lossy(&e.szExeFile[..e.szExeFile.iter().position(|c| *c == 0).unwrap_or(0)]);
            all.push(Runs { id: e.th32ProcessID, parent: e.th32ParentProcessID, name });
            more = Process32NextW(shot, &mut e).is_ok();
        }
        let _ = CloseHandle(shot);
    }
    all
}
/// When it began, the ms and the cycles so far.
fn used(id: u32) -> Option<(u64, f64, u64)> {
    // SAFETY: plain structs to fill in, and the handle closed.
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let [mut made, mut ended, mut kernel, mut user] = [FILETIME::default(); 4];
        let times = GetProcessTimes(p, &mut made, &mut ended, &mut kernel, &mut user);
        let mut cycles = 0;
        let turned = QueryProcessCycleTime(p, &mut cycles);
        let _ = CloseHandle(p);
        times.ok()?;
        turned.ok()?;
        Some((u64::from(made.dwHighDateTime) << 32 | u64::from(made.dwLowDateTime), threads::ms(kernel) + threads::ms(user), cycles))
    }
}
/// It and all it started, and those started. A number is given out again: a child is younger than its parent.
fn family(first: u32) -> Vec<(u32, String)> {
    let all = runs();
    let mut mine = vec![first];
    let mut at = 0;
    while at < mine.len() {
        let parent = mine[at];
        let from = used(parent).map(|u| u.0);
        for r in all.iter().filter(|r| r.parent == parent && r.id != 0) {
            if !mine.contains(&r.id) && used(r.id).is_some_and(|u| from.is_some_and(|f| u.0 >= f)) { mine.push(r.id) }
        }
        at += 1;
    }
    all.into_iter().filter(|r| mine.contains(&r.id)).map(|r| (r.id, r.name)).collect()
}
fn read(first: u32) -> BTreeMap<u32, threads::Thread> {
    family(first).into_iter().filter_map(|(id, name)| used(id).map(|(_, ms, cycles)| (id, threads::Thread { name: if id == first { format!("{name} itself") } else { name }, ms, cycles }))).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(which), minutes) = (args.first(), args.get(1).and_then(|m| m.parse::<u64>().ok()).unwrap_or(5).max(1)) else { eprintln!("cost <number, or part of the program's name> [minutes]"); std::process::exit(2) };
    let me = std::process::id();
    let found: Vec<Runs> = runs().into_iter().filter(|r| r.id != me && which.parse::<u32>().map_or_else(|_| r.name.to_lowercase().contains(&which.to_lowercase()), |id| r.id == id)).collect();
    // Those whose parent fits too come under it.
    let firsts: Vec<&Runs> = found.iter().filter(|r| !found.iter().any(|p| p.id == r.parent)).collect();
    let [first] = firsts[..] else {
        eprintln!("{} fit: {}", firsts.len(), firsts.iter().map(|r| format!("{} {}", r.id, r.name)).collect::<Vec<_>>().join(", "));
        std::process::exit(1)
    };
    // SAFETY: only reads the processor's clock.
    let clock = || unsafe { std::arch::x86_64::_rdtsc() };
    let now = || (read(first.id), threads::of(first.id), Instant::now(), clock());
    let from = now();
    std::thread::sleep(Duration::from_secs(60 * minutes));
    let to = now();
    let took = (to.2 - from.2).as_secs_f64();
    if to.0.is_empty() { eprintln!("it ended meanwhile"); std::process::exit(1) }
    // The cycles of one ms.
    let per_ms = to.3.wrapping_sub(from.3) as f64 / took / 1000.;
    let a_minute = |list: Vec<(String, f64, f64)>| list.into_iter().map(|(n, ms, by)| (n, ms * 60. / took, by * 60. / took)).collect::<Vec<_>>();
    let processes = a_minute(threads::busiest(&from.0, &to.0, per_ms));
    let sum = |f: fn(&(String, f64, f64)) -> f64| processes.iter().map(f).sum::<f64>();
    println!("{} over {minutes} minutes, ms in one: by the clock {:.1}, by cycles {:.1}", first.name, sum(|p| p.1), sum(|p| p.2));
    for (what, list) in [("processes", &processes), ("threads of the first", &a_minute(threads::busiest(&from.1, &to.1, per_ms)))] {
        println!("{what}:");
        for (name, ms, by) in list { println!("  {ms:6.1} {by:7.2}  {name}") }
    }
}
