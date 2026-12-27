//! Which cursor the mouse has now, whoever set it: one of ours by the spot of it that points
//! (`crates/ui/src/cursors.rs`), else Windows' own by its name.
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// "gold 48": which of ours and how many pixels wide. "windows arrow" for one of Windows' own.
pub fn now() -> String {
    unsafe {
        let mut c = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..Default::default() };
        if GetCursorInfo(&mut c).is_err() || c.flags != CURSOR_SHOWING || c.hCursor.is_invalid() { return "none".into() }
        for (id, name) in [(IDC_ARROW, "arrow"), (IDC_HAND, "hand"), (IDC_IBEAM, "text"), (IDC_SIZEALL, "move"), (IDC_HELP, "help"), (IDC_CROSS, "cross"), (IDC_SIZEWE, "across"), (IDC_SIZENS, "down"), (IDC_SIZENWSE, "corner"), (IDC_SIZENESW, "corner"), (IDC_APPSTARTING, "busy"), (IDC_WAIT, "busy")] {
            if LoadCursorW(None, id).is_ok_and(|h| h == c.hCursor) { return format!("windows {name}") }
        }
        let mut i = ICONINFO::default();
        if GetIconInfo(HICON(c.hCursor.0), &mut i).is_err() { return "none".into() }
        let said = own(&i);
        for b in [i.hbmMask, i.hbmColor] { let _ = DeleteObject(b.into()); }
        said
    }
}
unsafe fn own(i: &ICONINFO) -> String {
    unsafe {
        let mut b = BITMAP::default();
        if i.hbmColor.is_invalid() || GetObjectW(i.hbmColor.into(), size_of::<BITMAP>() as i32, Some(&mut b as *mut _ as _)) == 0 { return "another".into() }
        let side = b.bmWidth;
        let (x, y) = (i.xHotspot as f32 * 32. / side as f32, i.yHotspot as f32 * 32. / side as f32);
        let near = |a: f32, b: f32| (x - a).abs() < 0.6 && (y - b).abs() < 0.6;
        let name = if near(2., 2.) { "dark" } else if near(4., 4.) { "gold" } else if near(12., 12.) { "a lens" } else if near(16., 16.) && held(side) { "an orb" } else if near(16., 16.) { middle(i, side) } else { "another" };
        format!("{name} {side}")
    }
}
/// A game's picture is 47 wide or more, our own drawings 32.
fn held(side: i32) -> bool { side >= 44 * unsafe { windows::Win32::UI::HiDpi::GetDpiForSystem() } as i32 / 96 }
/// The four that point with their middle: what is drawn at its left and its top.
unsafe fn middle(i: &ICONINFO, side: i32) -> &'static str {
    unsafe {
        let mut info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: side, biHeight: -side, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut px = vec![0u8; (side * side * 4) as usize];
        let screen = GetDC(None);
        let rows = GetDIBits(screen, i.hbmColor, 0, side as u32, Some(px.as_mut_ptr() as _), &mut info, DIB_RGB_COLORS);
        ReleaseDC(None, screen);
        if rows == 0 { return "another" }
        let at = |x: f32, y: f32| px[(((y * side as f32 / 32.) as i32 * side + (x * side as f32 / 32.) as i32) * 4 + 3) as usize] > 128;
        match (at(5., 16.), at(16., 5.)) { (true, false) => "across", (false, true) => "down", _ => "a hand" }
    }
}
