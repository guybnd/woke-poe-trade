//! Windows tells when the graphics device is lost (Windows 10, 1703 and later), so the refresh
//! thread needn't ask it every two seconds. (Ours: see `vendor/idle.patch`.)
use std::ffi::c_void;
use std::sync::Arc;

use windows::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::Graphics::Direct3D11::{ID3D11Device, ID3D11Device4};
use windows::Win32::System::Threading::{
    CreateEventW, INFINITE, RegisterWaitForSingleObject, UnregisterWaitEx, WT_EXECUTEONLYONCE,
};
use windows::core::Interface;

type OnLost = Arc<dyn Fn() + Send + Sync>;

/// Listens for as long as it lives.
pub(crate) struct Told {
    device: ID3D11Device4,
    cookie: u32,
    event: HANDLE,
    wait: HANDLE,
    on_lost: *mut OnLost,
}
// SAFETY: the device may be used from any thread, and so may the handles; `on_lost` is only read
// by the pool's thread until `drop` has waited for it.
unsafe impl Send for Told {}

unsafe extern "system" fn lost(on_lost: *mut c_void, _timed_out: bool) {
    // SAFETY: what `by` gave the wait, which lives until the wait has ended.
    unsafe { (*on_lost.cast::<OnLost>())() }
}

impl Told {
    /// None where Windows can't tell.
    pub(crate) fn by(device: &ID3D11Device, on_lost: &OnLost) -> Option<Self> {
        let device: ID3D11Device4 = device.cast().ok()?;
        // SAFETY: every handle is given back on each way out, and the boxed function outlives the wait.
        unsafe {
            let event = CreateEventW(None, true, false, None).ok()?;
            let Ok(cookie) = device.RegisterDeviceRemovedEvent(event) else {
                let _ = CloseHandle(event);
                return None;
            };
            let on_lost = Box::into_raw(Box::new(on_lost.clone()));
            let mut wait = HANDLE::default();
            if RegisterWaitForSingleObject(&mut wait, event, Some(lost), Some(on_lost.cast()), INFINITE, WT_EXECUTEONLYONCE).is_err() {
                device.UnregisterDeviceRemoved(cookie);
                let _ = CloseHandle(event);
                drop(Box::from_raw(on_lost));
                return None;
            }
            Some(Self { device, cookie, event, wait, on_lost })
        }
    }
}

impl Drop for Told {
    fn drop(&mut self) {
        // SAFETY: the first call returns once no callback runs or can still come.
        unsafe {
            let ended = UnregisterWaitEx(self.wait, Some(INVALID_HANDLE_VALUE)).is_ok();
            self.device.UnregisterDeviceRemoved(self.cookie);
            let _ = CloseHandle(self.event);
            if ended {
                drop(Box::from_raw(self.on_lost));
            }
        }
    }
}
