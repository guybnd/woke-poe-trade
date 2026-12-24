//! The screen the window is on, as Windows last drew it.
use crate::{Picture, Rect, device::Device, gdi};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{E_INVALIDARG, HWND, RECT};
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_MODE_ROTATION_IDENTITY, DXGI_MODE_ROTATION_UNSPECIFIED};
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::{HMONITOR, MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
use windows::core::{Error, Interface, Result};

pub struct Desktop { device: Device, copy: IDXGIOutputDuplication, monitor: HMONITOR, at: RECT, fresh: bool }

impl Desktop {
    pub fn open(hwnd: HWND) -> Result<Desktop> {
        unsafe {
            let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
            // The device must be on the card that drives the window's screen.
            for a in 0.. {
                let Ok(adapter) = factory.EnumAdapters1(a) else { break };
                for o in 0.. {
                    let Ok(output) = adapter.EnumOutputs(o) else { break };
                    let desc = output.GetDesc()?;
                    if desc.Monitor != monitor { continue }
                    let device = Device::on(Some(&adapter.cast()?))?;
                    let output: IDXGIOutput5 = output.cast()?;
                    // In plain colours: Windows turns an HDR screen into them.
                    let copy = output.DuplicateOutput1(&device.device, 0, &[DXGI_FORMAT_B8G8R8A8_UNORM])?;
                    let d = copy.GetDesc();
                    if d.Rotation != DXGI_MODE_ROTATION_IDENTITY && d.Rotation != DXGI_MODE_ROTATION_UNSPECIFIED { return Err(Error::new(E_INVALIDARG, "a turned screen")) }
                    return Ok(Desktop { device, copy, monitor, at: desc.DesktopCoordinates, fresh: true });
                }
            }
            Err(Error::new(E_INVALIDARG, "no screen for this window"))
        }
    }

    pub fn shot(&mut self, hwnd: HWND, part: Rect) -> Result<Picture> {
        unsafe {
            if MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) != self.monitor { return Err(Error::new(E_INVALIDARG, "the window moved to another screen")) }
            let (x, y) = gdi::corner(hwnd)?;
            let part = Rect { x: x + part.x - self.at.left, y: y + part.y - self.at.top, ..part };
            let until = Instant::now() + Duration::from_millis(100);
            loop {
                let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
                let mut got = None;
                // Nothing drawn since the last one: an error here, and a new
                // copy, which starts with the whole screen.
                self.copy.AcquireNextFrame(until.saturating_duration_since(Instant::now()).as_millis() as u32, &mut info, &mut got)?;
                // Only the mouse moved: no picture came with it.
                let picture = info.LastPresentTime != 0 || !self.fresh && info.AccumulatedFrames > 0;
                let out = if picture { Some(got.unwrap().cast::<ID3D11Texture2D>().and_then(|t| self.device.read(&t, part))) } else { None };
                self.copy.ReleaseFrame()?;
                if let Some(out) = out { self.fresh = false; return out }
            }
        }
    }
}
