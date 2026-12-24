//! What only Windows can do.
pub mod guard;
pub mod place;
pub mod setup;
pub mod trust;
pub mod watch;

use std::path::PathBuf;
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_ABANDONED, WAIT_OBJECT_0};
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::{FOLDERID_LocalAppData, KF_FLAG_DEFAULT, SHGetKnownFolderPath};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{GUID, HSTRING, PCWSTR, w};

pub(crate) struct Handle(pub HANDLE);
impl Drop for Handle { fn drop(&mut self) { let _ = unsafe { CloseHandle(self.0) }; } }
unsafe impl Send for Handle {}
unsafe impl Sync for Handle {}
impl Handle {
    /// Signalled, or ours, within that time.
    pub fn wait(&self, ms: u32) -> bool { matches!(unsafe { WaitForSingleObject(self.0, ms) }, WAIT_OBJECT_0 | WAIT_ABANDONED) }
}

pub fn known(id: &GUID) -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let path = PathBuf::from(p.to_hstring().to_os_string());
        windows::Win32::System::Com::CoTaskMemFree(Some(p.0.cast()));
        Some(path)
    }
}
/// `%LOCALAPPDATA%`, wherever it is.
pub fn local() -> Result<PathBuf, String> { known(&FOLDERID_LocalAppData).ok_or_else(|| "Windows didn't say where your app folder is".into()) }

pub fn running() -> Option<Vec<(u32, String)>> {
    unsafe {
        let shot = Handle(CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?);
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut all = vec![];
        let mut more = Process32FirstW(shot.0, &mut e).is_ok();
        while more {
            all.push((e.th32ProcessID, String::from_utf16_lossy(&e.szExeFile[..e.szExeFile.iter().position(|c| *c == 0).unwrap_or(0)])));
            more = Process32NextW(shot.0, &mut e).is_ok();
        }
        (!all.is_empty()).then_some(all)
    }
}
/// Either game. None: Windows couldn't say.
pub fn game_runs() -> Option<bool> { Some(running()?.iter().any(|(_, n)| crate::rules::is_game(n))) }

/// "Windows 10.0.26100 x64".
pub fn system() -> String {
    type Get = unsafe extern "system" fn(*mut windows::Win32::System::SystemInformation::OSVERSIONINFOW) -> i32;
    let mut v = windows::Win32::System::SystemInformation::OSVERSIONINFOW { dwOSVersionInfoSize: size_of::<windows::Win32::System::SystemInformation::OSVERSIONINFOW>() as u32, ..Default::default() };
    unsafe {
        let nt = windows::Win32::System::LibraryLoader::GetModuleHandleW(w!("ntdll.dll")).ok();
        if let Some(f) = nt.and_then(|n| windows::Win32::System::LibraryLoader::GetProcAddress(n, windows::core::s!("RtlGetVersion"))) { std::mem::transmute::<unsafe extern "system" fn() -> isize, Get>(f)(&mut v); }
    }
    format!("Windows {}.{}.{} x64", v.dwMajorVersion, v.dwMinorVersion, v.dwBuildNumber)
}

/// Words in a box. `ask`: with Yes and No; true is Yes.
pub fn say(title: &str, words: &str, ask: bool) -> bool {
    let kind = if ask { MB_YESNO | MB_ICONQUESTION } else { MB_OK | MB_ICONWARNING };
    unsafe { MessageBoxW(None, &HSTRING::from(words), &HSTRING::from(title), kind | MB_SETFOREGROUND | MB_TOPMOST) == IDYES }
}

/// One name for the whole app, so two copies of it never run.
pub(crate) fn name(id: &str, what: &str) -> HSTRING { HSTRING::from(format!("Local\\woke-{id}{what}")) }
pub(crate) fn event(name: &HSTRING, stays: bool) -> Option<Handle> { unsafe { CreateEventW(None, stays, false, name) }.ok().map(Handle) }
pub(crate) fn signal(name: &HSTRING) -> bool {
    unsafe { OpenEventW(EVENT_MODIFY_STATE, false, name).ok().map(Handle).is_some_and(|e| SetEvent(e.0).is_ok()) }
}
/// Asks the running app to close, and waits. True: nothing runs any more.
pub fn stop(id: &str) -> bool {
    let Ok(m) = (unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, &name(id, "")) }) else { return true };
    let m = Handle(m);
    signal(&name(id, "-quit"));
    let free = m.wait(20_000);
    if free { let _ = unsafe { ReleaseMutex(m.0) }; }
    free
}
pub(crate) fn wide(p: &std::path::Path) -> Vec<u16> { use std::os::windows::ffi::OsStrExt; p.as_os_str().encode_wide().chain([0]).collect() }
pub(crate) fn ptr(w: &[u16]) -> PCWSTR { PCWSTR(w.as_ptr()) }
