//! Every picture a test keeps comes through here: of the stand-in game's window and
//! nothing beside it (the rule is crates/desktop, shot.rs). Only that part is read off
//! the screen, so the rest is never even in memory. In both looks, before and after.
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use woke_desktop::shot::{Look, Over, Rect, part};

pub struct Picture { pub at: Rect, /** BGRA rows. */ pub pixels: Vec<u8> }

/// `ours`: whether a process is the test's.
pub fn take(game: HWND, ours: impl Fn(u32) -> bool) -> Result<Picture, String> {
    let at = place(game, &ours)?;
    let pixels = read(at)?;
    if place(game, &ours)? != at { return Err("the stand-in moved while the picture was taken".into()) }
    Ok(Picture { at, pixels })
}
/// What a picture may be of right now, or why there's none.
pub fn place(game: HWND, ours: &impl Fn(u32) -> bool) -> Result<Rect, String> { part(&look(game, ours)) }
/// Rows of 4 bytes a pixel, blue first.
pub fn write(file: &str, w: i32, pixels: &[u8]) -> Result<(), String> {
    let mut p = pixels.to_vec();
    for c in p.chunks_exact_mut(4) { c.swap(0, 2); c[3] = 255 }
    image::save_buffer(file, &p, w as u32, (p.len() / 4 / w as usize) as u32, image::ColorType::Rgba8).map_err(|e| e.to_string())
}
pub fn save(file: &str, game: HWND, ours: impl Fn(u32) -> bool) -> Result<(), String> {
    let p = take(game, ours)?;
    write(file, p.at.w, &p.pixels)
}
/// A process and everything it started.
pub fn tree(root: u32) -> Vec<u32> {
    use windows::Win32::System::Diagnostics::ToolHelp::*;
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).unwrap();
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut all = vec![];
        let mut on = Process32FirstW(snap, &mut e).is_ok();
        while on { all.push((e.th32ProcessID, e.th32ParentProcessID)); on = Process32NextW(snap, &mut e).is_ok() }
        let _ = CloseHandle(snap);
        let mut tree = vec![root];
        let mut i = 0;
        while i < tree.len() { let (p, from) = (tree[i], born(tree[i])); tree.extend(all.iter().filter(|a| a.1 == p && a.0 != p && from.is_some_and(|f| born(a.0).is_some_and(|b| b >= f))).map(|a| a.0)); i += 1 }
        tree
    }
}
/// When a process started. Windows gives numbers out again, so a child is only one if it's younger.
fn born(pid: u32) -> Option<u64> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut t = [FILETIME::default(); 4];
        let [made, gone, kernel, user] = &mut t;
        let ok = GetProcessTimes(h, made, gone, kernel, user).is_ok();
        let _ = CloseHandle(h);
        ok.then_some((t[0].dwHighDateTime as u64) << 32 | t[0].dwLowDateTime as u64)
    }
}

/// The top windows, the uppermost first. EnumWindows leaves out those of Windows itself, such as
/// a message that pops up. Cut short, the game isn't in it, and there's no picture.
pub fn windows() -> Vec<HWND> {
    let mut all: Vec<HWND> = vec![];
    while let Ok(h) = unsafe { FindWindowExW(None, all.last().copied(), None, None) } {
        // Moved up or down meanwhile.
        if h.is_invalid() || all.contains(&h) { break }
        all.push(h);
    }
    all
}
pub fn process(h: HWND) -> u32 { let mut id = 0; unsafe { GetWindowThreadProcessId(h, Some(&mut id)) }; id }

fn look(game: HWND, ours: &impl Fn(u32) -> bool) -> Look {
    let of = |n| unsafe { GetSystemMetrics(n) };
    let all = windows();
    let place = all.iter().position(|h| *h == game);
    let front = unsafe { GetForegroundWindow() };
    Look {
        game: place.and_then(|_| inside(game)),
        screen: Rect { x: of(SM_XVIRTUALSCREEN), y: of(SM_YVIRTUALSCREEN), w: of(SM_CXVIRTUALSCREEN), h: of(SM_CYVIRTUALSCREEN) },
        real: unsafe { GetAwarenessFromDpiAwarenessContext(GetThreadDpiAwarenessContext()) } == DPI_AWARENESS_PER_MONITOR_AWARE,
        front: !front.is_invalid() && (front == game || ours(process(front))),
        above: all[..place.unwrap_or(0)].iter().filter(|h| seen(**h)).filter_map(|h| { let id = process(*h); Some(Over { at: outside(*h)?, ours: ours(id), who: program(id) }) }).collect(),
    }
}
fn inside(h: HWND) -> Option<Rect> {
    let (mut r, mut p) = (RECT::default(), POINT::default());
    unsafe {
        if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() || GetClientRect(h, &mut r).is_err() || !ClientToScreen(h, &mut p).as_bool() { return None }
    }
    Some(Rect { x: p.x, y: p.y, w: r.right, h: r.bottom })
}
/// With its frame, without the unseen edge Windows lays around that.
fn outside(h: HWND) -> Option<Rect> {
    let mut r = RECT::default();
    unsafe {
        if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as *mut _, size_of::<RECT>() as u32).is_err() { GetWindowRect(h, &mut r).ok()? }
    }
    Some(Rect { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top })
}
/// Not one that Windows only keeps ready (cloaked), nor one that is all glass.
fn seen(h: HWND) -> bool {
    unsafe {
        if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() { return false }
        let mut hidden = 0u32;
        if DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut hidden as *mut _ as *mut _, 4).is_ok() && hidden != 0 { return false }
        let (mut alpha, mut how) = (255, LAYERED_WINDOW_ATTRIBUTES_FLAGS::default());
        let layered = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_LAYERED.0 != 0;
        !(layered && GetLayeredWindowAttributes(h, None, Some(&mut alpha), Some(&mut how)).is_ok() && how.contains(LWA_ALPHA) && alpha == 0)
    }
}
/// The file's name only: a window's title can say what somebody reads.
fn program(id: u32) -> String {
    let (mut path, mut n) = ([0u16; 1024], 1024);
    let got = unsafe {
        OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).is_ok_and(|p| {
            let ok = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, windows::core::PWSTR(path.as_mut_ptr()), &mut n).is_ok();
            let _ = CloseHandle(p);
            ok
        })
    };
    if got { String::from_utf16_lossy(&path[..n as usize]).rsplit('\\').next().unwrap_or_default().into() } else { "another program".into() }
}
/// The screen's pixels there, layered windows too: to measure with, never to write down. That's `take`.
pub fn read(at: Rect) -> Result<Vec<u8>, String> {
    let Rect { x, y, w, h } = at;
    let mut p = vec![0u8; w as usize * h as usize * 4];
    unsafe {
        let s = GetDC(None);
        let dc = CreateCompatibleDC(Some(s));
        let bmp = CreateCompatibleBitmap(s, w, h);
        let old = SelectObject(dc, bmp.into());
        let ok = BitBlt(dc, 0, 0, w, h, Some(s), x, y, SRCCOPY | CAPTUREBLT);
        let mut info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let rows = GetDIBits(dc, bmp, 0, h as u32, Some(p.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS);
        SelectObject(dc, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, s);
        if ok.is_err() || rows != h { return Err("the screen couldn't be read".into()) }
    }
    Ok(p)
}
