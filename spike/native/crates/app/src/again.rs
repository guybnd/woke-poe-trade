//! Starting again: after a setting that needs it, and after a fault.
use std::process::Command;

/// The app as it was started, once this one has ended: two at a time would
/// fight over the hotkeys.
pub fn start() {
    let Ok(exe) = std::env::current_exe() else { return };
    let mut args: Vec<String> = std::env::args().skip(1).filter(|a| a != "--setup").collect();
    if let Some(at) = args.iter().position(|a| a == "--after") { args.drain(at..(at + 2).min(args.len())); }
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
    use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows::Win32::System::Threading::CreateMutexW;
    // SAFETY: the handle is kept open on purpose until the process ends.
    unsafe { CreateMutexW(None, false, windows::core::w!("woke-native-overlay")).is_err() || GetLastError() != ERROR_ALREADY_EXISTS }
}
