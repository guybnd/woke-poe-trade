//! Private memory of this app and every process it started, by what each is,
//! for the log: "memory after launch: 312 MB (app 84, reader 30, browser 28, …)".
use std::time::Duration;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
use windows::Win32::System::Threading::{GetCurrentProcessId, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtQueryInformationProcess(process: HANDLE, what: u32, into: *mut u8, size: u32, needed: *mut u32) -> i32;
}
/// The command line it was started with.
fn started_with(p: HANDLE) -> String {
    const COMMAND_LINE: u32 = 60;
    // A UNICODE_STRING, its text behind it.
    let mut buf = vec![0u64; 8192];
    let mut needed = 0;
    // SAFETY: the size given is the buffer's; the text's length is checked against it.
    unsafe {
        if NtQueryInformationProcess(p, COMMAND_LINE, buf.as_mut_ptr().cast(), (buf.len() * 8) as u32, &mut needed) < 0 { return String::new() }
        let bytes = *buf.as_ptr().cast::<u16>() as usize;
        if 16 + bytes > buf.len() * 8 { return String::new() }
        String::from_utf16_lossy(std::slice::from_raw_parts(buf.as_ptr().cast::<u8>().add(16).cast::<u16>(), bytes / 2))
    }
}
fn name(own: bool, line: &str) -> &'static str {
    let is = |kind: &str| line.contains(&format!("--type={kind}"));
    if own { "app" } else if !line.contains("msedgewebview2") { "reader" } else if is("renderer") { "page" } else if is("gpu-process") { "graphics" }
    else if is("crashpad-handler") { "crash" } else if is("utility") { if line.contains("NetworkService") { "network" } else if line.contains("StorageService") { "storage" } else { "other" } } else { "browser" }
}

/// What our heaps have given out, and what they took from Windows for it, in bytes.
fn heaps() -> (u64, u64) {
    use windows::Win32::System::Memory::*;
    // Wine, where some of our own tests run, hasn't got the call.
    #[cfg(feature = "heap")]
    if std::env::var_os("WINEPREFIX").is_some() { return (0, 0) }
    let (mut all, mut used, mut held) = ([HANDLE::default(); 64], 0, 0);
    // SAFETY: each call fills a struct or list of ours whose size it knows.
    unsafe {
        let n = (GetProcessHeaps(&mut all) as usize).min(all.len());
        for h in &all[..n] {
            let mut s = HEAP_SUMMARY { cb: size_of::<HEAP_SUMMARY>() as u32, ..Default::default() };
            if HeapSummary(*h, 0, &mut s).as_bool() { used += s.cbAllocated as u64; held += s.cbCommitted as u64 }
        }
    }
    (used, held)
}

/// What this process holds, in MB: each kind of memory that counts as its own,
/// the pieces of 4 MB and more beside the heaps, and what the graphics card keeps for it.
fn own() -> String {
    use windows::Win32::Graphics::Dxgi::*;
    use windows::Win32::System::Memory::*;
    use windows::Win32::System::ProcessStatus::GetMappedFileNameW;
    use windows::Win32::System::Threading::GetCurrentProcess;
    use windows::core::Interface;
    let mb = |n: u64| n as f64 / 1048576.;
    // SAFETY: each call fills a struct of ours whose size it knows; the walk only asks about addresses.
    unsafe {
        let (used, held) = heaps();
        #[derive(Default)]
        struct Piece { size: u64, stack: bool, card: bool }
        let (mut at, mut pieces) = (0usize, std::collections::BTreeMap::<usize, Piece>::new());
        let mut programs = std::collections::BTreeMap::<usize, u64>::new();
        let mut info = MEMORY_BASIC_INFORMATION::default();
        while VirtualQuery(Some(at as *const _), &mut info, size_of::<MEMORY_BASIC_INFORMATION>()) != 0 {
            if info.State == MEM_COMMIT {
                let (base, size, how) = (info.AllocationBase as usize, info.RegionSize as u64, info.Protect.0);
                if info.Type == MEM_PRIVATE {
                    let p = pieces.entry(base).or_default();
                    p.size += size;
                    // Only a stack ends in a guard page; only a driver writes past the processor's cache.
                    p.stack |= how & PAGE_GUARD.0 != 0;
                    p.card |= how & PAGE_WRITECOMBINE.0 != 0;
                } else if info.Type == MEM_IMAGE && how & (PAGE_READWRITE.0 | PAGE_WRITECOPY.0 | PAGE_EXECUTE_READWRITE.0 | PAGE_EXECUTE_WRITECOPY.0) != 0 {
                    *programs.entry(base).or_default() += size;
                }
            }
            let Some(next) = (info.BaseAddress as usize).checked_add(info.RegionSize) else { break };
            at = next;
        }
        let of = |f: fn(&Piece) -> bool| pieces.values().filter(|p| f(p)).map(|p| p.size).sum::<u64>();
        let (stacks, card_side) = (of(|p| p.stack), of(|p| p.card && !p.stack));
        let rest = of(|_| true).saturating_sub(stacks + card_side + held);
        let threads = pieces.values().filter(|p| p.stack).count();
        let data = programs.values().sum::<u64>();
        let mut most: Vec<(usize, u64)> = programs.into_iter().collect();
        most.sort_unstable_by_key(|p| std::cmp::Reverse(p.1));
        let most: Vec<String> = most.iter().take(5).map(|(base, size)| {
            let mut path = [0u16; 512];
            let n = GetMappedFileNameW(GetCurrentProcess(), *base as *const _, &mut path) as usize;
            let path = String::from_utf16_lossy(&path[..n]);
            format!("{} {:.1}", path.rsplit('\\').next().unwrap_or_default(), mb(*size))
        }).collect();
        let mut big: Vec<u64> = pieces.values().map(|p| p.size).filter(|n| *n >= 4 << 20).collect();
        big.sort_unstable_by(|a, b| b.cmp(a));
        let big: Vec<String> = big.iter().take(12).map(|n| format!("{:.0}", mb(*n))).collect();
        let mut card = vec![];
        if let Ok(f) = CreateDXGIFactory1::<IDXGIFactory1>() {
            for i in 0.. {
                let Ok(a) = f.EnumAdapters1(i) else { break };
                let Ok(a) = a.cast::<IDXGIAdapter3>() else { continue };
                for (what, group) in [("its own", DXGI_MEMORY_SEGMENT_GROUP_LOCAL), ("shared", DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL)] {
                    let mut m = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
                    if a.QueryVideoMemoryInfo(0, group, &mut m).is_ok() && m.CurrentUsage > 0 { card.push(format!("{:.0} {what}", mb(m.CurrentUsage))) }
                }
            }
        }
        let (answers, bytes) = woke_web::body::held();
        format!("app: heaps {:.0} of {:.0}, stacks of {threads} threads {:.0}, for the card {:.0}, programs' data {:.0} ({}), rest {:.0}, pieces {}, graphics card {}, answers the page holds {answers} ({:.1})",
            mb(used), mb(held), mb(stacks), mb(card_side), mb(data), most.join(", "), mb(rest), big.join("+"), if card.is_empty() { "none".into() } else { card.join(", ") }, mb(bytes))
    }
}

/// What our heaps have given out, by size: the largest blocks one by one, in KB. A file somebody
/// keeps shows as its own size. Every heap stands still meanwhile, some 10 ms: only to measure.
fn blocks() -> String {
    use windows::Win32::System::Memory::*;
    const LARGE: usize = 32 << 10;
    // Room made before: with a heap locked and half walked, nothing may ask it for more.
    let (mut large, mut small, mut heaps) = (Vec::<usize>::with_capacity(8192), [(0usize, 0usize); 3], [HANDLE::default(); 64]);
    // SAFETY: each heap is locked while it's walked; one that can't be is left out.
    unsafe {
        let n = (GetProcessHeaps(&mut heaps) as usize).min(heaps.len());
        for h in &heaps[..n] {
            if HeapLock(*h).is_err() { continue }
            let mut e = PROCESS_HEAP_ENTRY::default();
            while HeapWalk(*h, &mut e).is_ok() {
                // PROCESS_HEAP_ENTRY_BUSY: given out.
                if e.wFlags & 4 == 0 { continue }
                let size = e.cbData as usize;
                if size >= LARGE && large.len() < large.capacity() { large.push(size); continue }
                let class = &mut small[if size < 256 { 0 } else if size < 4096 { 1 } else { 2 }];
                *class = (class.0 + 1, class.1 + size);
            }
            let _ = HeapUnlock(*h);
        }
    }
    let mb = |n: usize| n as f64 / 1048576.;
    let mut by = std::collections::BTreeMap::<usize, usize>::new();
    for size in &large { *by.entry(*size).or_default() += 1 }
    let mut by: Vec<(usize, usize)> = by.into_iter().collect();
    by.sort_unstable_by_key(|(size, n)| std::cmp::Reverse(size * n));
    let most: Vec<String> = by.iter().take(40).map(|(size, n)| format!("{:.1}{}", *size as f64 / 1024., if *n > 1 { format!("x{n}") } else { String::new() })).collect();
    let [tiny, middle, big] = small.map(|(n, size)| format!("{:.1} MB in {n}", mb(size)));
    format!("heap blocks under 256 bytes {tiny}, under 4 KB {middle}, under 32 KB {big}, larger {:.1} MB in {}: {}", mb(large.iter().sum()), large.len(), most.join(" "))
}

/// What came since the last look, of 1 MB and more: our heaps' own pieces ("heap")
/// and the others, which only a program that runs in ours can have asked for.
fn came() -> String {
    use windows::Win32::System::Memory::*;
    static SEEN: std::sync::Mutex<std::collections::BTreeMap<usize, u64>> = std::sync::Mutex::new(std::collections::BTreeMap::new());
    let (mut at, mut now) = (0usize, std::collections::BTreeMap::<usize, (u64, bool, u32)>::new());
    let mut info = MEMORY_BASIC_INFORMATION::default();
    // SAFETY: the walk only asks about addresses. What it reads is the first page of a piece, found
    // readable just before; through ReadProcessMemory, as another thread may give it back meanwhile.
    unsafe {
        while VirtualQuery(Some(at as *const _), &mut info, size_of::<MEMORY_BASIC_INFORMATION>()) != 0 {
            if info.State == MEM_COMMIT && info.Type == MEM_PRIVATE {
                let base = info.AllocationBase as usize;
                let p = now.entry(base).or_insert_with(|| {
                    let mut mark = 0u32;
                    let me = windows::Win32::System::Threading::GetCurrentProcess();
                    let read = windows::Win32::System::Diagnostics::Debug::ReadProcessMemory(me, (base + 16) as *const _, (&raw mut mark).cast(), 4, None).is_ok();
                    (0, read && matches!(mark, 0xffeeffee | 0xddeeddee), info.AllocationProtect.0)
                });
                p.0 += info.RegionSize as u64;
            }
            let Some(next) = (info.BaseAddress as usize).checked_add(info.RegionSize) else { break };
            at = next;
        }
    }
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    let mut new: Vec<(u64, bool, u32)> = now.iter().filter_map(|(base, p)| Some((p.0.checked_sub(seen.get(base).copied().unwrap_or(0)).filter(|n| *n >= 1 << 20)?, p.1, p.2))).collect();
    let small = now.values().filter(|p| !p.1 && p.0 < 1 << 20).map(|p| p.0).sum::<u64>() as f64 / 1048576.;
    *seen = now.into_iter().map(|(base, p)| (base, p.0)).collect();
    new.sort_unstable_by_key(|n| std::cmp::Reverse(n.0));
    let new: Vec<String> = new.iter().take(16).map(|(n, heap, how)| format!("{:.1}{}", *n as f64 / 1048576., if *heap { " heap".into() } else { format!(" ({how:#x})") })).collect();
    format!("new pieces {}; small ones outside the heaps {small:.1}", if new.is_empty() { "none".into() } else { new.join(", ") })
}

/// `WOKE_MEMORY` is set: somebody measures.
fn followed() -> bool {
    static ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("WOKE_MEMORY").is_some());
    *ON
}
/// While it's followed: what this process has just now, after a step of the start.
/// Beside the step before it, that is what the step cost.
pub fn step(what: &str) {
    if !followed() { return }
    let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
    let (used, held) = heaps();
    // SAFETY: the call fills a struct of ours whose size it knows.
    unsafe {
        let _ = GetProcessMemoryInfo(windows::Win32::System::Threading::GetCurrentProcess(), (&raw mut m).cast::<PROCESS_MEMORY_COUNTERS>(), size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32);
    }
    let mb = |n: u64| n as f64 / 1048576.;
    #[cfg(feature = "heap")]
    let ours = format!(", in Rust's hands {:.1}", mb(crate::heap::held() as u64));
    #[cfg(not(feature = "heap"))]
    let ours = "";
    let line = format!("memory at {what}: {:.1} MB, heaps {:.1} of {:.1}{ours}; {}", mb(m.PrivateUsage as u64), mb(used), mb(held), came());
    crate::faults::note(&line);
    println!("{line}");
}

/// Its line in the log every so many seconds, to see which tool takes what: `WOKE_MEMORY=5`.
pub fn follow() {
    let Some(each) = std::env::var("WOKE_MEMORY").ok().and_then(|s| s.parse().ok()).filter(|s| *s > 0) else { return };
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(each));
        let line = format!("memory now: {}; {}", now(), came());
        crate::faults::note(&line);
        println!("{line}");
    });
}

/// No window has been open for a while: the free parts of our heaps go back to
/// Windows, and so does what the graphics driver keeps for its next frames. On
/// the window's thread; a few ms. `WOKE_LET_GO=0` leaves it, to measure.
pub fn let_go() {
    if std::env::var("WOKE_LET_GO").is_ok_and(|v| v == "0") { return }
    use windows::Win32::System::Memory::*;
    gpui_renderer_d3d11::trim();
    // HEAP_OPTIMIZE_RESOURCES_INFORMATION: version 1, no flags. For every heap at once.
    let all = [1u32, 0];
    // SAFETY: the struct is the one that word asks for, and its size is given.
    unsafe {
        let _ = HeapSetInformation(None, HeapOptimizeResources, Some(all.as_ptr().cast()), size_of_val(&all));
        // Only the one we know is safe from every thread.
        if let Ok(heap) = GetProcessHeap() { HeapCompact(heap, HEAP_FLAGS(0)); }
    }
}

/// For the log. A build that knows who holds the memory (heap.rs) writes that
/// down in a file of its own, and names it. Not on the window's thread.
pub fn line() -> String {
    let line = if followed() { format!("{}; {}", now(), blocks()) } else { now() };
    #[cfg(feature = "heap")]
    let line = {
        static FILES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
        let name = format!("heap-{}-{}.txt", unsafe { GetCurrentProcessId() }, FILES.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
        let told = std::fs::write(crate::paths::kept().join(&name), crate::heap::list(&line)).map_or_else(|e| e.to_string(), |()| name);
        format!("{line}; {told}")
    };
    line
}

/// What each of our processes is, its processor ms so far, and the cycles: Windows counts the ms
/// in steps of 15.6, which says little of work that takes a few millionths of a second. Without
/// what the thread that asks has used: in play nobody asks.
pub fn busy() -> std::collections::BTreeMap<u32, (&'static str, f64, u64)> {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::Threading::{GetCurrentThread, GetProcessTimes, GetThreadTimes};
    use windows::Win32::System::WindowsProgramming::{QueryProcessCycleTime, QueryThreadCycleTime};
    let me = unsafe { GetCurrentProcessId() };
    // SAFETY: four plain structs to fill in, and every handle closed.
    woke_pages::desk::family(|_| true).into_iter().filter_map(|id| unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let [mut made, mut ended, mut kernel, mut user] = [FILETIME::default(); 4];
        let got = GetProcessTimes(p, &mut made, &mut ended, &mut kernel, &mut user).is_ok();
        let mut cycles = 0;
        let _ = QueryProcessCycleTime(p, &mut cycles);
        let kind = name(id == me, &started_with(p));
        let _ = CloseHandle(p);
        let ms = |t: FILETIME| ((t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64) as f64 / 1e4;
        let mut used = ms(kernel) + ms(user);
        if id == me {
            let mut mine = 0;
            if GetThreadTimes(GetCurrentThread(), &mut made, &mut ended, &mut kernel, &mut user).is_ok() { used -= ms(kernel) + ms(user) }
            if QueryThreadCycleTime(GetCurrentThread(), &mut mine).is_ok() { cycles = cycles.saturating_sub(mine) }
        }
        got.then_some((id, (kind, used, cycles)))
    }).collect()
}

/// The threads of this process but the one that asks: its name, and its cycles.
pub fn threads() -> std::collections::BTreeMap<u32, (String, u64)> {
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::System::Diagnostics::ToolHelp::*;
    use windows::Win32::System::Threading::{GetCurrentThreadId, GetThreadDescription, OpenThread, THREAD_QUERY_LIMITED_INFORMATION};
    use windows::Win32::System::WindowsProgramming::QueryThreadCycleTime;
    let mut all = std::collections::BTreeMap::new();
    // SAFETY: the entry's size is given, and every handle and text is given back.
    unsafe {
        let (me, asks) = (GetCurrentProcessId(), GetCurrentThreadId());
        let Ok(shot) = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) else { return all };
        let mut e = THREADENTRY32 { dwSize: size_of::<THREADENTRY32>() as u32, ..Default::default() };
        let mut more = Thread32First(shot, &mut e).is_ok();
        while more {
            if e.th32OwnerProcessID == me && e.th32ThreadID != asks && let Ok(t) = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, false, e.th32ThreadID) {
                let mut cycles = 0;
                let _ = QueryThreadCycleTime(t, &mut cycles);
                let name = GetThreadDescription(t).map(|p| { let s = p.to_string().unwrap_or_default(); LocalFree(Some(HLOCAL(p.0.cast()))); s }).unwrap_or_default();
                let _ = CloseHandle(t);
                all.insert(e.th32ThreadID, (if name.is_empty() { "unnamed".into() } else { name }, cycles));
            }
            more = Thread32Next(shot, &mut e).is_ok();
        }
        let _ = CloseHandle(shot);
    }
    all
}

/// What the largest page holds, in MB: the tools' own, unless a site in a tool holds more.
pub fn page() -> f64 { processes().into_iter().filter(|p| p.0 == "page").map(|p| p.1).fold(0., f64::max) }

/// Each process of ours by what it is, and its MB. Takes some 10 ms.
fn processes() -> Vec<(&'static str, f64)> {
    let me = unsafe { GetCurrentProcessId() };
    // SAFETY: a plain struct whose size is given, and every handle closed.
    woke_pages::desk::family(|_| true).into_iter().filter_map(|id| unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
        let got = GetProcessMemoryInfo(p, (&raw mut m).cast::<PROCESS_MEMORY_COUNTERS>(), size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32).is_ok();
        let kind = name(id == me, &started_with(p));
        let _ = CloseHandle(p);
        got.then_some((kind, m.PrivateUsage as f64 / 1048576.))
    }).collect()
}
fn now() -> String {
    let mut found = processes();
    found.sort_by(|a, b| b.1.total_cmp(&a.1));
    #[cfg_attr(not(feature = "heap"), expect(unused_mut))]
    let mut each: Vec<String> = found.iter().map(|(n, mb)| format!("{n} {mb:.0}")).collect();
    #[cfg(feature = "heap")]
    each.push(format!("in Rust's hands {:.1}", crate::heap::held() as f64 / 1048576.));
    format!("{:.0} MB ({}); {}", found.iter().map(|f| f.1).sum::<f64>(), each.join(", "), own())
}

#[cfg(test)]
mod tests {
    #[test]
    fn names() {
        for (line, kind) in [("\"C:\\x\\msedgewebview2.exe\" --embedded-browser-webview=1", "browser"), ("msedgewebview2.exe --type=renderer --lang=en", "page"), ("msedgewebview2.exe --type=utility --utility-sub-type=network.mojom.NetworkService", "network"), ("woke-app.exe --read", "reader")] {
            assert_eq!(super::name(false, line), kind);
        }
        assert!(super::line().contains("app "));
        let kept = vec![1u8; 777 << 10];
        let said = super::blocks();
        assert!(said.contains(" 777.0"), "{said}");
        drop(kept);
    }
}
