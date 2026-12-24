//! Watches a column of the screen. Windows hands over each frame as it's shown,
//! with its time, and only copies it: taking pictures of the screen instead
//! (BitBlt) held both apps to some 16 frames a second. Where that isn't offered
//! (GitHub's machines) it still takes pictures.
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::Performance::*;
use windows::core::Interface;

/// Every third row is enough to tell pictures apart.
pub const ROWS: usize = 3;

pub struct Eye { x: i32, w: i32, h: i32, dup: Option<Dup>, latest: Vec<u8> }
struct Dup { ctx: ID3D11DeviceContext, out: IDXGIOutputDuplication, staging: ID3D11Texture2D }

pub type Seen = Vec<(Duration, Vec<u8>)>;
fn ticks() -> i64 { let mut t = 0; unsafe { let _ = QueryPerformanceCounter(&mut t); } t }
fn rate() -> f64 { let mut f = 0; unsafe { let _ = QueryPerformanceFrequency(&mut f); } f as f64 }

fn dup(w: i32, h: i32) -> windows::core::Result<Dup> {
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
        for a in 0.. {
            let adapter = factory.EnumAdapters1(a)?;
            for o in 0.. {
                let Ok(output) = adapter.EnumOutputs(o) else { break };
                let d = output.GetDesc()?;
                if (d.DesktopCoordinates.left, d.DesktopCoordinates.top) != (0, 0) || !d.AttachedToDesktop.as_bool() { continue }
                let (mut device, mut ctx) = (None, None);
                D3D11CreateDevice(&adapter, D3D_DRIVER_TYPE_UNKNOWN, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut device), None, Some(&mut ctx))?;
                let (device, ctx) = (device.unwrap(), ctx.unwrap());
                let out = output.cast::<IDXGIOutput1>()?.DuplicateOutput(&device)?;
                let desc = D3D11_TEXTURE2D_DESC {
                    Width: w as u32, Height: h as u32, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Usage: D3D11_USAGE_STAGING, BindFlags: 0, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, MiscFlags: 0,
                };
                let mut staging = None;
                device.CreateTexture2D(&desc, None, Some(&mut staging))?;
                return Ok(Dup { ctx, out, staging: staging.unwrap() });
            }
        }
        unreachable!()
    }
}
/// The fourth byte means nothing on a screen, and the two ways differ in it.
fn opaque(p: &mut [u8]) { for c in p.chunks_exact_mut(4) { c[3] = 255 } }
impl Dup {
    /// The next new picture and when it was shown, within `wait` ms.
    fn next(&self, x: i32, w: i32, h: i32, wait: u32) -> windows::core::Result<Option<(i64, Vec<u8>)>> {
        unsafe {
            let (mut info, mut res) = (DXGI_OUTDUPL_FRAME_INFO::default(), None);
            match self.out.AcquireNextFrame(wait, &mut info, &mut res) {
                Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => return Ok(None),
                r => r?,
            }
            // Only the mouse moved.
            if info.LastPresentTime == 0 { self.out.ReleaseFrame()?; return Ok(None) }
            let frame: ID3D11Texture2D = res.unwrap().cast()?;
            let part = D3D11_BOX { left: x as u32, top: 0, front: 0, right: (x + w) as u32, bottom: h as u32, back: 1 };
            self.ctx.CopySubresourceRegion(&self.staging, 0, 0, 0, 0, &frame, 0, Some(&part));
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            self.ctx.Map(&self.staging, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
            let mut p = Vec::with_capacity(w as usize * 4 * (h as usize / ROWS + 1));
            for y in (0..h as usize).step_by(ROWS) { p.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), w as usize * 4)) }
            self.ctx.Unmap(&self.staging, 0);
            opaque(&mut p);
            self.out.ReleaseFrame()?;
            Ok(Some((info.LastPresentTime, p)))
        }
    }
}
impl Eye {
    pub fn new(x: i32, w: i32, h: i32) -> Eye {
        let dup = if std::env::var_os("PRESS_BITBLT").is_some() { None } else { dup(w, h).map_err(|e| println!("no frame times here, taking pictures: {e}")).ok() };
        let mut eye = Eye { x, w, h, dup, latest: vec![] };
        eye.look();
        eye
    }
    pub fn exact(&self) -> bool { self.dup.is_some() }
    /// What's on screen now.
    pub fn look(&mut self) -> Vec<u8> {
        if let Some(d) = &self.dup {
            let first = self.latest.is_empty();
            while let Some((_, p)) = d.next(self.x, self.w, self.h, if first && self.latest.is_empty() { 500 } else { 0 }).expect("frame") { self.latest = p }
            if self.latest.is_empty() { self.latest = self.blt() }
            self.latest.clone()
        } else { self.blt() }
    }
    fn blt(&self) -> Vec<u8> {
        let row = self.w as usize * 4;
        let mut p: Vec<u8> = super::grab(self.x, 0, self.w, self.h).chunks_exact(row).step_by(ROWS).flatten().copied().collect();
        opaque(&mut p);
        p
    }
    /// Every change after `before`, timed from `t`: until nothing has changed
    /// for `still` ms, and a second at least, three at most. Also the pictures looked at.
    pub fn watch(&mut self, t: Instant, before: &[u8], still: u64) -> (Seen, usize) {
        let (zero, rate) = (ticks() as f64 - t.elapsed().as_secs_f64() * rate(), rate());
        let (mut seen, mut looks): (Seen, usize) = (vec![], 0);
        loop {
            let new = match &self.dup {
                Some(d) => d.next(self.x, self.w, self.h, 20).expect("frame").map(|(at, p)| (Duration::from_secs_f64(((at as f64 - zero) / rate).max(0.)), p)),
                None => { let p = self.blt(); std::thread::sleep(Duration::from_millis(1)); Some((t.elapsed(), p)) }
            };
            if let Some((at, p)) = new {
                looks += 1;
                if self.dup.is_some() { self.latest.clone_from(&p) }
                if p != *seen.last().map_or(before, |s| &s.1[..]) { seen.push((at, p)) }
            }
            let (now, last) = (t.elapsed(), seen.last().map_or(Duration::ZERO, |s| s.0));
            if now > Duration::from_secs(3) || !seen.is_empty() && now > Duration::from_secs(1) && now.saturating_sub(last) > Duration::from_millis(still) { return (seen, looks) }
        }
    }
}
