//! Private memory of this app and every process it started, by what each is,
//! for the log: "memory after launch: 312 MB (app 84, reader 30, browser 28, …)".
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Diagnostics::ToolHelp::*;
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

/// What this process holds, in MB: its heaps, the pieces of 4 MB and more
/// beside them, and what the graphics card keeps for it.
fn own() -> String {
    use windows::Win32::Graphics::Dxgi::*;
    use windows::Win32::System::Memory::*;
    use windows::core::Interface;
    let mb = |n: u64| n as f64 / 1048576.;
    // SAFETY: each call fills a struct of ours whose size it knows; the walk only asks about addresses.
    unsafe {
        let mut heaps = [HANDLE::default(); 64];
        let n = (GetProcessHeaps(&mut heaps) as usize).min(heaps.len());
        let (mut used, mut held) = (0, 0);
        for h in &heaps[..n] {
            let mut s = HEAP_SUMMARY { cb: size_of::<HEAP_SUMMARY>() as u32, ..Default::default() };
            if HeapSummary(*h, 0, &mut s).as_bool() { used += s.cbAllocated as u64; held += s.cbCommitted as u64 }
        }
        let (mut at, mut pieces) = (0usize, std::collections::BTreeMap::<usize, u64>::new());
        let mut info = MEMORY_BASIC_INFORMATION::default();
        while VirtualQuery(Some(at as *const _), &mut info, size_of::<MEMORY_BASIC_INFORMATION>()) != 0 {
            if info.State == MEM_COMMIT && info.Type == MEM_PRIVATE { *pieces.entry(info.AllocationBase as usize).or_default() += info.RegionSize as u64 }
            let Some(next) = (info.BaseAddress as usize).checked_add(info.RegionSize) else { break };
            at = next;
        }
        let mut big: Vec<u64> = pieces.values().copied().filter(|n| *n >= 4 << 20).collect();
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
        format!("app: heaps {:.0} of {:.0}, pieces {}, graphics card {}", mb(used), mb(held), big.join("+"), if card.is_empty() { "none".into() } else { card.join(", ") })
    }
}

/// Takes some 10 ms: not on the window's thread.
pub fn line() -> String {
    let me = unsafe { GetCurrentProcessId() };
    let mut all = vec![];
    // SAFETY: plain structs with their sizes set, and every handle closed.
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return "?".into() };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(snap, &mut e).is_ok();
        while more {
            all.push((e.th32ProcessID, e.th32ParentProcessID));
            more = Process32NextW(snap, &mut e).is_ok();
        }
        let _ = CloseHandle(snap);
    }
    let mut ours = vec![me];
    // Each found once: a reused id can't make a circle.
    let mut at = 0;
    while at < ours.len() {
        let from = ours[at];
        ours.extend(all.iter().filter(|(id, parent)| *parent == from && !ours.contains(id)).map(|p| p.0).collect::<Vec<_>>());
        at += 1;
    }
    let mut found: Vec<(&str, f64)> = ours.into_iter().filter_map(|id| unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
        let got = GetProcessMemoryInfo(p, (&raw mut m).cast::<PROCESS_MEMORY_COUNTERS>(), size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32).is_ok();
        let kind = name(id == me, &started_with(p));
        let _ = CloseHandle(p);
        got.then_some((kind, m.PrivateUsage as f64 / 1048576.))
    }).collect();
    found.sort_by(|a, b| b.1.total_cmp(&a.1));
    let each: Vec<String> = found.iter().map(|(n, mb)| format!("{n} {mb:.0}")).collect();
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
    }
}
