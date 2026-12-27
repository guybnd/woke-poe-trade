//! What only Windows can do for these pages.
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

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

static CHANGED: Mutex<Option<Instant>> = Mutex::new(None);
/// A browser or a site starts, or somebody looks at the numbers: the next readings go through all processes again.
pub fn changed() { *CHANGED.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now()) }
/// Whether our processes, found at `looked`, are to be looked for again. Going through every process on
/// the PC is most of what a reading costs, and ours hardly change. A browser starts its own within seconds.
#[cfg_attr(not(windows), allow(dead_code))]
fn is_old(looked: Instant, changed: Option<Instant>, now: Instant) -> bool {
    changed.is_some_and(|c| looked < c + Duration::from_secs(10)) || now.saturating_duration_since(looked) > Duration::from_secs(300)
}

/// Only web addresses are ever opened: anything else could start a program.
pub fn is_web(url: &str) -> bool {
    let low = url.get(..8).unwrap_or(url).to_ascii_lowercase();
    (low.starts_with("https://") || low.starts_with("http://")) && !url.contains(['\0', '\n', '\r', '"', ' '])
}

#[cfg(windows)]
pub use win::{Windows, family, ours};
#[cfg(windows)]
mod win {
    use super::*;
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use std::sync::MutexGuard;
    use windows::Win32::Foundation::{CloseHandle, FILETIME, GlobalFree, HANDLE, STILL_ACTIVE};
    use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
    use windows::Win32::System::Diagnostics::ToolHelp::*;
    use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
    use windows::Win32::System::Threading::{GetExitCodeProcess, GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows::core::{PCWSTR, w};

    pub struct Windows;
    /// Our processes, held open, and when they were looked for.
    struct Family { looked: Instant, all: Vec<(u32, OwnedHandle)> }
    static FAMILY: Mutex<Option<Family>> = Mutex::new(None);
    fn runs(p: &OwnedHandle) -> bool {
        let mut code = 0;
        unsafe { GetExitCodeProcess(HANDLE(p.as_raw_handle()), &mut code) }.is_ok() && code == STILL_ACTIVE.0 as u32
    }
    fn start(what: &std::ffi::OsStr) -> Result<(), String> {
        let wide = woke_base::text::wide(what);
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
    /// This process and the browser's, looked for again only when they may have changed.
    fn known() -> MutexGuard<'static, Option<Family>> {
        let changed = *CHANGED.lock().unwrap_or_else(|e| e.into_inner());
        let mut kept = FAMILY.lock().unwrap_or_else(|e| e.into_inner());
        if !kept.as_ref().is_some_and(|f| !is_old(f.looked, changed, Instant::now()) && f.all.iter().all(|p| runs(&p.1))) {
            // The browser's processes come under its first, which is ours.
            let mine = family(|name| name.eq_ignore_ascii_case("msedgewebview2.exe"));
            let all = mine.into_iter().filter_map(|id| unsafe { Some((id, OwnedHandle::from_raw_handle(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?.0))) }).collect();
            *kept = Some(Family { looked: Instant::now(), all });
        }
        kept
    }
    /// Those, by their ids: without going through every process on the PC, as a rule.
    pub fn ours() -> Vec<u32> { known().iter().flat_map(|f| &f.all).map(|p| p.0).collect() }
    impl Desk for Windows {
        fn open_link(&self, url: &str) -> Result<(), String> { if is_web(url) { if woke_base::links::may_open(url) { start(url.as_ref()) } else { Ok(()) } } else { Err("Not a web address".into()) } }
        fn open_folder(&self, folder: &Path) -> Result<(), String> { if folder.is_dir() { start(folder.as_os_str()) } else { Err("No such folder".into()) } }
        fn copy(&self, text: &str) -> Result<(), String> {
            let wide = woke_base::text::wide(text);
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
            known().iter().flat_map(|f| &f.all).filter_map(|(id, p)| unsafe {
                let (id, p) = (*id, HANDLE(p.as_raw_handle()));
                let mut t = [FILETIME::default(); 4];
                let [made, ended, kernel, user] = &mut t;
                let times = GetProcessTimes(p, made, ended, kernel, user);
                let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
                let memory = GetProcessMemoryInfo(p, (&raw mut m).cast::<PROCESS_MEMORY_COUNTERS>(), size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32);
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
    fn processes_are_looked_for_again_when_they_may_have_changed() {
        let (from, s) = (std::time::Instant::now(), std::time::Duration::from_secs);
        assert!(!super::is_old(from, None, from + s(290)));
        assert!(super::is_old(from, None, from + s(301)));
        // The browser is still starting its own at the first look after it.
        assert!(super::is_old(from, Some(from + s(5)), from + s(15)));
        assert!(super::is_old(from + s(15), Some(from + s(6)), from + s(30)));
        assert!(!super::is_old(from + s(30), Some(from + s(6)), from + s(45)));
    }
    #[test]
    fn only_web_addresses() {
        for ok in ["https://poe.ninja/x?y=%20", "HTTP://a.b"] { assert!(super::is_web(ok), "{ok}") }
        for bad in ["file:///c:/x", "ms-settings:", "javascript:1", "https://a b", "C:\\x.exe", "", "é", "https:/é"] { assert!(!super::is_web(bad), "{bad}") }
    }
}
