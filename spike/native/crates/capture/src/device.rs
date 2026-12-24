use crate::{Picture, Rect};
use windows::Win32::Foundation::{E_INVALIDARG, HMODULE};
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::IDXGIAdapter;
use windows::core::{Error, Result};

/// A graphics device, and the small texture its pictures are read back through.
pub struct Device { pub device: ID3D11Device, context: ID3D11DeviceContext, back: Option<(ID3D11Texture2D, i32, i32)> }

impl Device {
    pub fn any() -> Result<Device> { Device::on(None) }
    pub fn on(adapter: Option<&IDXGIAdapter>) -> Result<Device> {
        let (mut device, mut context) = (None, None);
        let kind = if adapter.is_some() { D3D_DRIVER_TYPE_UNKNOWN } else { D3D_DRIVER_TYPE_HARDWARE };
        unsafe { D3D11CreateDevice(adapter, kind, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut device), None, Some(&mut context))? };
        Ok(Device { device: device.unwrap(), context: context.unwrap(), back: None })
    }

    /// A part of a texture on the graphics card; only that part is read back.
    pub fn read(&mut self, from: &ID3D11Texture2D, part: Rect) -> Result<Picture> {
        unsafe {
            let mut d = D3D11_TEXTURE2D_DESC::default();
            from.GetDesc(&mut d);
            if d.Format != DXGI_FORMAT_B8G8R8A8_UNORM { return Err(Error::new(E_INVALIDARG, "a picture in colours it can't read")) }
            if part.x < 0 || part.y < 0 || part.x + part.w > d.Width as i32 || part.y + part.h > d.Height as i32 { return Err(Error::new(E_INVALIDARG, "outside the picture")) }
            if self.back.as_ref().is_none_or(|b| (b.1, b.2) != (part.w, part.h)) {
                let desc = D3D11_TEXTURE2D_DESC { Width: part.w as u32, Height: part.h as u32, MipLevels: 1, ArraySize: 1, Format: d.Format, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_STAGING, BindFlags: 0, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, MiscFlags: 0 };
                let mut made = None;
                self.device.CreateTexture2D(&desc, None, Some(&mut made))?;
                self.back = Some((made.unwrap(), part.w, part.h));
            }
            let back = &self.back.as_ref().unwrap().0;
            let area = D3D11_BOX { left: part.x as u32, top: part.y as u32, front: 0, right: (part.x + part.w) as u32, bottom: (part.y + part.h) as u32, back: 1 };
            self.context.CopySubresourceRegion(back, 0, 0, 0, 0, from, 0, Some(&area));
            let mut map = D3D11_MAPPED_SUBRESOURCE::default();
            self.context.Map(back, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
            let row = part.w as usize * 4;
            let mut data = Vec::with_capacity(row * part.h as usize);
            for y in 0..part.h as usize { data.extend_from_slice(std::slice::from_raw_parts(map.pData.cast::<u8>().add(y * map.RowPitch as usize), row)) }
            self.context.Unmap(back, 0);
            Ok(Picture { w: part.w, h: part.h, data })
        }
    }
}
