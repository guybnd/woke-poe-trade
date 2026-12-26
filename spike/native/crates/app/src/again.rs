//! One app at a time: starting again after a setting that needs it, a second
//! copy, and the app from before native. After a fault: faults.rs.
use std::process::Command;

/// The app as it was started, once this one has ended: two at a time would
/// fight over the hotkeys.
pub fn start() {
    // The starter does it, on the version that is ready.
    if woke_install::guard::restart_after_quit() || crate::next::start() { return }
    let Ok(exe) = std::env::current_exe() else { return };
    let args = crate::faults::plain(std::env::args().skip(1));
    let _ = Command::new(exe).args(args).args(["--after".into(), std::process::id().to_string()]).spawn();
}

/// `--after <process>`: waits for it to end, 5 s at most.
pub fn wait_for_last(args: &[String]) {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
    let Some(id) = args.iter().position(|a| a == "--after").and_then(|i| args.get(i + 1)?.parse().ok()) else { return };
    // SAFETY: a handle of our own, closed again. One that has ended can't be opened.
    unsafe {
        let Ok(last) = OpenProcess(PROCESS_SYNCHRONIZE, false, id) else { return };
        WaitForSingleObject(last, 5000);
        let _ = CloseHandle(last);
    }
}

/// Whether no other copy runs: a second one would fight over the hotkeys.
/// Windows forgets it with the process.
pub fn is_first() -> bool {
    use windows::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, GetLastError};
    use windows::Win32::System::Threading::CreateMutexW;
    // A test build and the real app aren't copies of each other.
    let name = std::env::var(woke_install::guard::APP_ID).ok().filter(|_| woke_install::guard::join().is_some()).map_or("woke-native-overlay".into(), |id| format!("woke-native-overlay-{id}"));
    // SAFETY: the handle is kept open on purpose until the process ends.
    // One that runs as admin doesn't let this one have it at all.
    unsafe { match CreateMutexW(None, false, &windows::core::HSTRING::from(name)) { Err(e) => e.code() != ERROR_ACCESS_DENIED.to_hresult(), Ok(_) => GetLastError() != ERROR_ALREADY_EXISTS } }
}

/// Today's app runs: it wants the same hotkeys, and only one of two gets them.
/// Its window for a second start of itself (Chromium's) is named after its folder.
fn todays_app_runs() -> bool {
    if woke_made_up::TEST { return its_window() }
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, HWND_MESSAGE};
    use windows::core::{HSTRING, w};
    let Some(folder) = woke_setup::windows::todays_folder() else { return false };
    // SAFETY: only looks.
    unsafe { FindWindowExW(Some(HWND_MESSAGE), None, w!("Chrome_MessageWindow"), &HSTRING::from(folder.as_os_str())).is_ok_and(|w| !w.is_invalid()) }
}
/// The same for a test build, which isn't told where that folder is: by its name alone.
fn its_window() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, GetWindowTextW, HWND_MESSAGE};
    use windows::core::{PCWSTR, w};
    let mut last = None;
    // SAFETY: only looks.
    while let Ok(at) = unsafe { FindWindowExW(Some(HWND_MESSAGE), last, w!("Chrome_MessageWindow"), PCWSTR::null()) } {
        if at.is_invalid() { break }
        let mut text = [0u16; 512];
        let n = unsafe { GetWindowTextW(at, &mut text) } as usize;
        if String::from_utf16_lossy(&text[..n]).to_lowercase().ends_with(r"\woke-poe-trade") { return true }
        last = Some(at);
    }
    false
}
/// Asks to quit it first. False: the player would rather not start this one.
pub fn alone() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{IDRETRY, MB_ICONINFORMATION, MB_RETRYCANCEL, MB_SETFOREGROUND, MB_TOPMOST, MessageBoxW};
    use windows::core::w;
    while todays_app_runs() {
        // SAFETY: a box of Windows' own; it returns once it's answered.
        let answer = woke_install::guard::asks(|| unsafe { MessageBoxW(None, w!("The Woke PoE Trade you already had is running, and both use the same keys.\n\nQuit it first: right-click its icon by the clock and pick Quit. Then press Retry."), &windows::core::HSTRING::from(crate::faults::name()), MB_RETRYCANCEL | MB_ICONINFORMATION | MB_SETFOREGROUND | MB_TOPMOST) });
        if answer != IDRETRY { return false }
    }
    true
}
