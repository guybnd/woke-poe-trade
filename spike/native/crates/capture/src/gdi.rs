use crate::{Picture, Rect};
use windows::Win32::Foundation::{E_FAIL, HWND, POINT};
use windows::Win32::Graphics::Gdi::*;
use windows::core::{Error, Result};

/// Where the window's inside starts on the screen.
pub fn corner(hwnd: HWND) -> Result<(i32, i32)> {
    let mut p = POINT::default();
    unsafe { ClientToScreen(hwnd, &mut p).ok()? };
    Ok((p.x, p.y))
}

pub fn shot(hwnd: HWND, part: Rect) -> Result<Picture> {
    let (x, y) = corner(hwnd)?;
    let bytes = part.w as usize * part.h as usize * 4;
    let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: part.w, biHeight: -part.h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() }, ..Default::default() };
    unsafe {
        let from = GetDC(None);
        let to = CreateCompatibleDC(Some(from));
        let mut bits = std::ptr::null_mut();
        let made = CreateDIBSection(Some(from), &info, DIB_RGB_COLORS, &mut bits, None, 0);
        let out = match made {
            Ok(bmp) => {
                let was = SelectObject(to, bmp.into());
                let copied = BitBlt(to, 0, 0, part.w, part.h, Some(from), x + part.x, y + part.y, SRCCOPY);
                let _ = GdiFlush();
                let data = if bits.is_null() { vec![] } else { std::slice::from_raw_parts(bits.cast::<u8>(), bytes).to_vec() };
                SelectObject(to, was);
                let _ = DeleteObject(bmp.into());
                copied.and_then(|()| if data.is_empty() { Err(Error::new(E_FAIL, "no picture")) } else { Ok(Picture { w: part.w, h: part.h, data }) })
            }
            Err(e) => Err(e),
        };
        let _ = DeleteDC(to);
        ReleaseDC(None, from);
        out
    }
}
