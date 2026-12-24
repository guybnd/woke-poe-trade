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
    format!("{:.0} MB ({})", found.iter().map(|f| f.1).sum::<f64>(), each.join(", "))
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
