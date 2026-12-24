//! What only Windows can do for these pages.
use std::path::Path;

pub trait Desk: Send + Sync {
    /// Opens a web address in the player's browser.
    fn open_link(&self, url: &str) -> Result<(), String>;
    fn open_folder(&self, folder: &Path) -> Result<(), String>;
    fn copy(&self, text: &str) -> Result<(), String>;
    /// "Windows 10.0.26100 x64", for a problem report.
    fn system(&self) -> String;
    /// The player's own folder and name, to take out of reports.
    fn player(&self) -> (Option<String>, Option<String>);
    /// This app's processes: a kind, its id, processor time used so far in ms, private memory in bytes.
    fn processes(&self) -> Vec<Process>;
}
#[derive(Clone, Debug, PartialEq)]
pub struct Process { pub kind: &'static str, pub id: u32, pub busy_ms: f64, pub memory: u64 }

/// Only web addresses are ever opened: anything else could start a program.
pub fn is_web(url: &str) -> bool {
    let low = url.get(..8).unwrap_or(url).to_ascii_lowercase();
    (low.starts_with("https://") || low.starts_with("http://")) && !url.contains(['\0', '\n', '\r', '"', ' '])
}

#[cfg(windows)]
pub use win::{Windows, family};
#[cfg(windows)]
mod win {
    use super::*;
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Foundation::{CloseHandle, FILETIME, GlobalFree, HANDLE};
    use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
    use windows::Win32::System::Diagnostics::ToolHelp::*;
    use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
    use windows::Win32::System::Threading::{GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows::core::{PCWSTR, w};

    pub struct Windows;
    fn start(what: &std::ffi::OsStr) -> Result<(), String> {
        let wide: Vec<u16> = what.encode_wide().chain([0]).collect();
        let r = unsafe { ShellExecuteW(None, w!("open"), PCWSTR(wide.as_ptr()), None, None, SW_SHOWNORMAL) };
        if r.0 as usize > 32 { Ok(()) } else { Err("Windows couldn't open it".into()) }
    }
    /// When a process started.
    fn born(id: u32) -> Option<u64> {
        unsafe {
            let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
            let mut t = [FILETIME::default(); 4];
            let [made, ended, kernel, user] = &mut t;
            let times = GetProcessTimes(p, made, ended, kernel, user);
            let _ = CloseHandle(p);
            times.ok()?;
            Some((u64::from(t[0].dwHighDateTime) << 32) | u64::from(t[0].dwLowDateTime))
        }
    }
    /// This process and every one it started, and those started, whose
    /// program's name fits. Windows gives a number out again once its process
    /// ended, so a child that is older than its parent is somebody else's.
    pub fn family(fits: impl Fn(&str) -> bool) -> Vec<u32> {
        let mut all = vec![];
        unsafe {
            let Ok(shot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return vec![std::process::id()] };
            let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            let mut more = Process32FirstW(shot, &mut e).is_ok();
            while more {
                let name = String::from_utf16_lossy(&e.szExeFile[..e.szExeFile.iter().position(|c| *c == 0).unwrap_or(0)]);
                if fits(&name) { all.push((e.th32ProcessID, e.th32ParentProcessID)) }
                more = Process32NextW(shot, &mut e).is_ok();
            }
            let _ = CloseHandle(shot);
        }
        let mut mine = vec![std::process::id()];
        let mut at = 0;
        while at < mine.len() {
            let parent = mine[at];
            let from = born(parent);
            for (id, _) in all.iter().filter(|p| p.1 == parent) {
                if !mine.contains(id) && born(*id).is_some_and(|b| from.is_some_and(|f| b >= f)) { mine.push(*id) }
            }
            at += 1;
        }
        mine
    }
    impl Desk for Windows {
        fn open_link(&self, url: &str) -> Result<(), String> { if is_web(url) { start(url.as_ref()) } else { Err("Not a web address".into()) } }
        fn open_folder(&self, folder: &Path) -> Result<(), String> { if folder.is_dir() { start(folder.as_os_str()) } else { Err("No such folder".into()) } }
        fn copy(&self, text: &str) -> Result<(), String> {
            let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
            unsafe {
                // Another program can hold it for a moment.
                let mut tries = 0;
                while let Err(e) = OpenClipboard(None) {
                    tries += 1;
                    if tries == 10 { return Err(e.message()) }
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                let put = || -> windows::core::Result<()> {
                    EmptyClipboard()?;
                    let place = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2)?;
                    let at = GlobalLock(place) as *mut u16;
                    if at.is_null() { let _ = GlobalFree(Some(place)); return Err(windows::core::Error::from_thread()) }
                    std::ptr::copy_nonoverlapping(wide.as_ptr(), at, wide.len());
                    let _ = GlobalUnlock(place);
                    const TEXT: u32 = 13;
                    if let Err(e) = SetClipboardData(TEXT, Some(HANDLE(place.0))) { let _ = GlobalFree(Some(place)); return Err(e) }
                    Ok(())
                };
                let done = put();
                let _ = CloseClipboard();
                done.map_err(|e| e.message())
            }
        }
        fn system(&self) -> String {
            let mut v = windows::Win32::System::SystemInformation::OSVERSIONINFOW { dwOSVersionInfoSize: size_of::<windows::Win32::System::SystemInformation::OSVERSIONINFOW>() as u32, ..Default::default() };
            let _ = unsafe { windows::Wdk::System::SystemServices::RtlGetVersion(&mut v) };
            format!("Windows {}.{}.{} x64", v.dwMajorVersion, v.dwMinorVersion, v.dwBuildNumber)
        }
        fn player(&self) -> (Option<String>, Option<String>) { (std::env::var("USERPROFILE").ok(), std::env::var("USERNAME").ok()) }
        fn processes(&self) -> Vec<Process> {
            let own = std::process::id();
            // The browser's processes come under its first, which is ours.
            let mine = family(|name| name.eq_ignore_ascii_case("msedgewebview2.exe"));
            mine.into_iter().filter_map(|id| unsafe {
                let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
                let mut t = [FILETIME::default(); 4];
                let [made, ended, kernel, user] = &mut t;
                let times = GetProcessTimes(p, made, ended, kernel, user);
                let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
                let memory = GetProcessMemoryInfo(p, (&raw mut m).cast::<PROCESS_MEMORY_COUNTERS>(), size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32);
                let _ = CloseHandle(p);
                times.ok()?;
                memory.ok()?;
                let ms = |f: &FILETIME| ((u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime)) as f64 / 10_000.;
                Some(Process { kind: if id == own { "App" } else { "Browser" }, id, busy_ms: ms(kernel) + ms(user), memory: m.PrivateUsage as u64 })
            }).collect()
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_web_addresses() {
        for ok in ["https://poe.ninja/x?y=%20", "HTTP://a.b"] { assert!(super::is_web(ok), "{ok}") }
        for bad in ["file:///c:/x", "ms-settings:", "javascript:1", "https://a b", "C:\\x.exe", "", "é", "https:/é"] { assert!(!super::is_web(bad), "{bad}") }
    }
}
