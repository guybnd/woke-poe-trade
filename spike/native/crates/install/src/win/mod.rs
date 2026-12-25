//! What only Windows can do.
pub mod before;
pub mod guard;
pub mod place;
pub mod setup;
pub mod trust;
pub mod watch;

use std::path::PathBuf;
use windows::Win32::Foundation::{CloseHandle, HANDLE, HLOCAL, LocalFree, WAIT_ABANDONED, WAIT_OBJECT_0};
use windows::Win32::Security::Authorization::*;
use windows::Win32::Security::{GetTokenInformation, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER, TokenUser};
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_LocalAppData, FOLDERID_Programs, FOLDERID_RoamingAppData, KF_FLAG_DEFAULT, SHGetKnownFolderPath};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{GUID, HSTRING, PWSTR, w};

pub(crate) struct Handle(pub HANDLE);
impl Drop for Handle { fn drop(&mut self) { let _ = unsafe { CloseHandle(self.0) }; } }
unsafe impl Send for Handle {}
unsafe impl Sync for Handle {}
impl Handle {
    /// Signalled, or ours, within that time.
    pub fn wait(&self, ms: u32) -> bool { matches!(unsafe { WaitForSingleObject(self.0, ms) }, WAIT_OBJECT_0 | WAIT_ABANDONED) }
}

pub fn known(id: &GUID) -> Option<PathBuf> {
    if woke_home::is_test() {
        return woke_home::at(match *id { i if i == FOLDERID_LocalAppData => woke_home::LOCAL, i if i == FOLDERID_Programs => woke_home::PROGRAMS, i if i == FOLDERID_RoamingAppData => woke_home::ROAMING, i if i == FOLDERID_Desktop => woke_home::DESKTOP, _ => woke_home::stop("asked for another folder") });
    }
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
/// Open to this Windows user whether the app runs as administrator or not:
/// without this, a copy opened normally can't even see one opened as administrator.
fn open_to_user<T>(f: impl FnOnce(Option<*const SECURITY_ATTRIBUTES>) -> T) -> T {
    unsafe {
        let words = (|| {
            let mut token = HANDLE::default();
            OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
            let token = Handle(token);
            let (mut buf, mut n) = ([0u64; 32], 0);
            GetTokenInformation(token.0, TokenUser, Some(buf.as_mut_ptr().cast()), size_of_val(&buf) as u32, &mut n).ok()?;
            let mut sid = PWSTR::null();
            ConvertSidToStringSidW((*buf.as_ptr().cast::<TOKEN_USER>()).User.Sid, &mut sid).ok()?;
            let text = sid.to_string().ok();
            LocalFree(Some(HLOCAL(sid.0.cast())));
            Some(format!("D:(A;;GA;;;{})(A;;GA;;;SY)(A;;GA;;;BA)S:(ML;;NW;;;ME)", text?))
        })();
        let mut d = PSECURITY_DESCRIPTOR::default();
        if words.is_none_or(|w| ConvertStringSecurityDescriptorToSecurityDescriptorW(&HSTRING::from(w), SDDL_REVISION_1, &mut d, None).is_err()) { return f(None) }
        let a = SECURITY_ATTRIBUTES { nLength: size_of::<SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: d.0, bInheritHandle: false.into() };
        let out = f(Some(&a));
        LocalFree(Some(HLOCAL(d.0)));
        out
    }
}
pub(crate) fn event(name: &HSTRING, stays: bool) -> Option<Handle> { open_to_user(|a| unsafe { CreateEventW(a, stays, false, name) }).ok().map(Handle) }
pub(crate) fn mutex(name: &HSTRING) -> Option<Handle> { open_to_user(|a| unsafe { CreateMutexW(a, false, name) }).ok().map(Handle) }
pub(crate) fn signal(name: &HSTRING) -> bool {
    unsafe { OpenEventW(EVENT_MODIFY_STATE, false, name).ok().map(Handle).is_some_and(|e| SetEvent(e.0).is_ok()) }
}
/// One at a time, over all programs of this Windows user.
pub(crate) struct Turn(Handle);
impl Turn { pub fn take(name: &str, ms: u32) -> Option<Turn> { mutex(&HSTRING::from(name)).filter(|m| m.wait(ms)).map(Turn) } }
impl Drop for Turn { fn drop(&mut self) { let _ = unsafe { ReleaseMutex(self.0.0) }; } }

/// The starter and the app are closed, and can't be opened, while this is held.
/// For the thread that got it only.
pub struct Closed([Handle; 2]);
impl Drop for Closed { fn drop(&mut self) { for m in &self.0 { let _ = unsafe { ReleaseMutex(m.0) }; } } }
/// The app is open: its starter runs.
pub fn is_open(id: &str) -> bool { mutex(&name(id, "")).is_none_or(|m| { let free = m.wait(0); if free { let _ = unsafe { ReleaseMutex(m.0) }; } !free }) }
/// Asks what runs to close, and waits for it: its starter ends one that takes longer than `QUITS`. None: it still runs.
pub fn stop(id: &str) -> Option<Closed> {
    let end = std::time::Instant::now() + crate::guard::QUITS + std::time::Duration::from_secs(10);
    // Asked again and again: one just starting doesn't hear the first time.
    let wait = |what: &str| {
        let m = mutex(&name(id, what))?;
        while !m.wait(0) {
            if std::time::Instant::now() >= end { return None }
            signal(&name(id, "-quit"));
            if m.wait(500) { break }
        }
        Some(m)
    };
    // The app has one of its own: it may run on after its starter was ended.
    let starter = wait("")?;
    match wait("-app") { Some(app) => Some(Closed([starter, app])), None => { let _ = unsafe { ReleaseMutex(starter.0) }; None } }
}
/// One spelling of a path, to compare.
pub(crate) fn known_path(p: &std::path::Path) -> String { std::fs::canonicalize(p).unwrap_or_else(|_| p.into()).to_string_lossy().to_lowercase() }
pub(crate) use woke_base::text::wide;
