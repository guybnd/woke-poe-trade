//! The window alone, whatever is over it.
use crate::{Picture, Rect, device::Device, gdi};
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use windows::Foundation::Metadata::ApiInformation;
use windows::Graphics::Capture::*;
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::Security::Authorization::AppCapabilityAccess::AppCapabilityAccessStatus;
use windows::Win32::Foundation::{E_INVALIDARG, E_NOTIMPL, HWND, RECT};
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::WinRT::Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::core::{Error, HSTRING, Interface, Result, factory};

pub struct Window { device: Device, pool: Direct3D11CaptureFramePool, session: GraphicsCaptureSession, size: SizeInt32, first: bool }

/// Whether Windows can leave its yellow border out (Windows 11).
fn no_border() -> bool {
    ApiInformation::IsPropertyPresent(&HSTRING::from("Windows.Graphics.Capture.GraphicsCaptureSession"), &HSTRING::from("IsBorderRequired")).unwrap_or(false)
}

/// Whether we may leave it out. Windows says nothing when we may not: it takes
/// the setting and draws the border anyway. Asked once per run of the program.
pub fn may_go_without() -> std::result::Result<(), String> {
    static ASKED: OnceLock<std::result::Result<(), String>> = OnceLock::new();
    ASKED.get_or_init(|| match GraphicsCaptureAccess::RequestAccessAsync(GraphicsCaptureAccessKind::Borderless).and_then(|a| a.join()) {
        Ok(AppCapabilityAccessStatus::Allowed) => Ok(()),
        Ok(no) => Err(format!("Windows said no ({})", no.0)),
        Err(e) => Err(format!("asking failed: {e}")),
    }).clone()
}

impl Window {
    pub fn open(hwnd: HWND) -> Result<Window> {
        // A border round the game at every look is worse than a slower grab.
        if !no_border() { return Err(Error::new(E_NOTIMPL, "this Windows would draw a border")) }
        if let Err(why) = may_go_without() { return Err(Error::new(E_NOTIMPL, format!("Windows would draw a border: {why}"))) }
        let device = Device::any()?;
        unsafe {
            let item: GraphicsCaptureItem = factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?.CreateForWindow(hwnd)?;
            let size = item.Size()?;
            let ours: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&device.device.cast::<IDXGIDevice>()?)?.cast()?;
            // Two pictures: while they wait to be taken, Windows makes no more.
            let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&ours, DirectXPixelFormat::B8G8R8A8UIntNormalized, 2, size)?;
            let session = pool.CreateCaptureSession(&item)?;
            let me = Window { device, pool, session, size, first: true };
            me.session.SetIsBorderRequired(false)?;
            me.session.SetIsCursorCaptureEnabled(false)?;
            me.session.StartCapture()?;
            Ok(me)
        }
    }

    pub fn shot(&mut self, hwnd: HWND, part: Rect) -> Result<Picture> {
        // What waited here is from the last look: out with it. A new session's
        // first picture is of now.
        if !self.first { while let Ok(old) = self.pool.TryGetNextFrame() { old.Close()? } }
        let until = Instant::now() + Duration::from_millis(if self.first { 500 } else { 100 });
        let frame = loop {
            match self.pool.TryGetNextFrame() {
                Ok(f) => break f,
                // Nothing drawn for so long: a new session shows what's there.
                Err(e) if Instant::now() > until => return Err(if e.code().is_ok() { Error::new(E_INVALIDARG, "no picture came") } else { e }),
                Err(_) => std::thread::sleep(Duration::from_millis(1)),
            }
        };
        self.first = false;
        let size = frame.ContentSize()?;
        if size != self.size { let _ = frame.Close(); return Err(Error::new(E_INVALIDARG, "the window changed size")) }
        // The picture is the whole window; `part` counts from its inside.
        let mut all = RECT::default();
        unsafe { DwmGetWindowAttribute(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS, (&raw mut all).cast(), size_of::<RECT>() as u32)? };
        let (x, y) = gdi::corner(hwnd)?;
        let part = Rect { x: x - all.left + part.x, y: y - all.top + part.y, ..part };
        let out = unsafe { frame.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?.GetInterface::<ID3D11Texture2D>() }.and_then(|t| self.device.read(&t, part));
        frame.Close()?;
        out
    }
}
impl Drop for Window {
    fn drop(&mut self) { let _ = self.session.Close(); let _ = self.pool.Close(); }
}
