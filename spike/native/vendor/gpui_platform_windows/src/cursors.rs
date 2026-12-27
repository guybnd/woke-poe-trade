//! Mouse cursors of the app's own drawing, made once for each kind and display scale.
//!
//! `draw_cursors` says how one is drawn; a kind it doesn't draw, and one that Windows won't make,
//! is Windows' own. A cursor made stays for as long as the app runs: Windows may still show one
//! that nothing here holds any more, and there are only as many as kinds, pictures and scales.
use std::{collections::HashMap, sync::OnceLock};

use gpui_util::ResultExt;
use parking_lot::Mutex;
use windows::{
    Win32::{Foundation::*, Graphics::Gdi::*, UI::HiDpi::*, UI::WindowsAndMessaging::*},
    core::Owned,
};

use crate::*;
use gpui::*;

/// A cursor as it stands on the screen, in its pixels.
pub struct CursorPicture {
    /// How wide and high it is.
    pub side: i32,
    /// The pixel that points.
    pub hot: (i32, i32),
    /// Red, green, blue and alpha, from the top, the colours not yet multiplied by the alpha.
    pub rgba: Vec<u8>,
}

/// Draws a cursor at a display scale (1.5 = 150 %).
pub type DrawCursor = fn(CursorStyle, f32) -> Option<CursorPicture>;

/// Which of its pictures a kind shows now: one is made for each. 0 for a kind with only one.
pub type WhichCursor = fn(CursorStyle) -> u32;

static DRAW: OnceLock<(DrawCursor, WhichCursor)> = OnceLock::new();
static MADE: Mutex<Option<HashMap<(CursorStyle, u32, u32), Option<SafeCursor>>>> = Mutex::new(None);

/// How the app's cursors are drawn. Said once, before the first window.
pub fn draw_cursors(draw: DrawCursor, which: WhichCursor) {
    let _ = DRAW.set((draw, which));
}

/// The cursor for this kind on the display `window` is on, for a window that isn't GPUI's.
pub fn cursor_for(style: CursorStyle, window: HWND) -> Option<HCURSOR> {
    load_cursor(style, unsafe { GetDpiForWindow(window) })
}

pub(crate) fn dpi_of(scale: f32) -> u32 {
    (scale * USER_DEFAULT_SCREEN_DPI as f32).round() as u32
}

/// The app's own, if it draws this kind.
pub(crate) fn own_cursor(style: CursorStyle, dpi: u32) -> Option<HCURSOR> {
    let (draw, which) = DRAW.get()?;
    // Windows says 0 for a window that is gone.
    let dpi = if dpi == 0 { USER_DEFAULT_SCREEN_DPI } else { dpi };
    let mut made = MADE.lock();
    let cursor = made
        .get_or_insert_default()
        .entry((style, which(style), dpi))
        .or_insert_with(|| {
            let picture = draw(style, dpi as f32 / USER_DEFAULT_SCREEN_DPI as f32)?;
            make(&picture).log_err().map(Into::into)
        });
    cursor.as_ref().map(|c| **c)
}

fn make(p: &CursorPicture) -> anyhow::Result<HCURSOR> {
    let pixels = p.side.max(0) as usize * p.side.max(0) as usize;
    anyhow::ensure!(pixels > 0 && p.rgba.len() == pixels * 4, "a cursor of {} pixels has {} bytes", pixels, p.rgba.len());
    unsafe {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: p.side,
                // Below zero: the first row is the top one.
                biHeight: -p.side,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let colour = Owned::new(CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)?);
        let to = std::slice::from_raw_parts_mut(bits as *mut u8, p.rgba.len());
        for (to, from) in to.chunks_exact_mut(4).zip(p.rgba.chunks_exact(4)) {
            to.copy_from_slice(&[from[2], from[1], from[0], from[3]]);
        }
        // Only read for a picture without alpha, but Windows wants one: all of it see-through.
        // One bit a pixel, each row a whole number of 16 bits.
        let mask = vec![0xffu8; (p.side as usize).div_ceil(16) * 2 * p.side as usize];
        let mask = CreateBitmap(p.side, p.side, 1, 1, Some(mask.as_ptr() as _));
        anyhow::ensure!(!mask.is_invalid(), "no mask for a cursor");
        let mask = Owned::new(mask);
        let icon = CreateIconIndirect(&ICONINFO {
            fIcon: false.into(),
            xHotspot: p.hot.0 as u32,
            yHotspot: p.hot.1 as u32,
            hbmMask: *mask,
            hbmColor: *colour,
        })?;
        Ok(HCURSOR(icon.0))
    }
}
