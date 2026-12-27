//! The PC's clock, as today's app writes it.
pub use woke_base::time::{iso, now_ms};

/// The time of day where the player is, for the log.
#[cfg(windows)]
pub fn clock() -> String {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    format!("{:02}:{:02}:{:02}", t.wHour, t.wMinute, t.wSecond)
}
#[cfg(not(windows))]
pub fn clock() -> String { iso(now_ms())[11..19].into() }
