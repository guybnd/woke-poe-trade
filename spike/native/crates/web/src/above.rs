//! Keeps the browser windows over the overlay's. The overlay covers the whole game, so one that
//! gets behind it is out of sight, and its clicks and keys go to the overlay.
//!
//! A tool of the page's comes to the front as it opens, but a site in a native window has no
//! reason to take the keyboard, and showing a window (`SW_SHOWNOACTIVATE`) leaves it where it is
//! in the pile. The overlay goes to the top of that when it's opened, at a time of its own: when its
//! thread gets to it, in the middle of its first drawing. So the others are lifted once it has moved
//! ([`rose`]), not when it was asked to.
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Gdi::{CreateRectRgn, DeleteObject, GetWindowRgn, PtInRegion, RGN_ERROR};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::BOOL;

fn hwnd(w: isize) -> HWND { HWND(w as _) }

/// Of WM_WINDOWPOSCHANGED: the window has another place in the pile.
///
/// # Safety
/// `l` is that message's own.
pub unsafe fn rose(l: LPARAM) -> bool { !unsafe { (*(l.0 as *const WINDOWPOS)).flags }.contains(SWP_NOZORDER) }
/// `window` is somewhere over `under`.
pub fn is_over(window: isize, under: isize) -> bool {
    let mut next = unsafe { GetWindow(hwnd(under), GW_HWNDPREV) };
    // A pile that changes meanwhile could go round for ever.
    for _ in 0..10_000 {
        let Ok(w) = next else { return false };
        if w.0 as isize == window { return true }
        next = unsafe { GetWindow(w, GW_HWNDPREV) };
    }
    false
}
/// For the log, of a site at this place: whether the browser window is cut out in its middle, what a click there
/// reaches, and how the window lies.
pub fn told(window: isize, under: isize, [x, y, w, h]: [i32; 4]) -> String {
    let (mut r, mut name) = (RECT::default(), [0u16; 64]);
    unsafe {
        let _ = GetWindowRect(hwnd(window), &mut r);
        let hit = WindowFromPoint(POINT { x: r.left + x + w / 2, y: r.top + y + h / 2 });
        let top = GetAncestor(hit, GA_ROOT).0 as isize;
        let n = GetClassNameW(hit, &mut name).max(0) as usize;
        // Ours by name, which part of it: the window's own class there means that the site's isn't in it.
        let who = if top == window { format!("the browser window's ({})", String::from_utf16_lossy(&name[..n])) } else if top == under { "the overlay's".into() } else { "another window's".to_string() };
        let region = CreateRectRgn(0, 0, 0, 0);
        let cut = GetWindowRgn(hwnd(window), region) != RGN_ERROR && !PtInRegion(region, x + w / 2, y + h / 2).as_bool();
        let _ = DeleteObject(region.into());
        let astray = astray(hwnd(window)).map(|w| format!(", but {w}")).unwrap_or_default();
        format!("its middle is {who}{}{astray}; the browser window is {}, {} the overlay, at {},{} {}x{}", if cut { ", cut out of the browser window" } else { "" }, if IsWindowVisible(hwnd(window)).as_bool() { "shown" } else { "hidden" }, if is_over(window, under) { "over" } else { "under" }, r.left, r.top, r.right - r.left, r.bottom - r.top)
    }
}
/// A window of a browser's in one of the frames of `sites` (woke_pages) that doesn't start at that frame's corner. Each
/// is as large as its frame, so it was put where the frame had been: they are another thread's, or another program's.
unsafe fn astray(window: HWND) -> Option<String> {
    unsafe extern "system" fn each(w: HWND, all: LPARAM) -> BOOL {
        unsafe { (*(all.0 as *mut Vec<HWND>)).push(w) }
        true.into()
    }
    let inside = |w: HWND| {
        let mut all: Vec<HWND> = vec![];
        let _ = unsafe { EnumChildWindows(Some(w), Some(each), LPARAM(&raw mut all as isize)) };
        all.retain(|w| unsafe { IsWindowVisible(*w) }.as_bool());
        all
    };
    let name = |w: HWND| {
        let mut name = [0u16; 64];
        let n = unsafe { GetClassNameW(w, &mut name) }.max(0) as usize;
        String::from_utf16_lossy(&name[..n])
    };
    let corner = |w: HWND| {
        let mut r = RECT::default();
        let _ = unsafe { GetWindowRect(w, &mut r) };
        (r.left, r.top)
    };
    inside(window).into_iter().filter(|w| name(*w) == "woke-site").find_map(|frame| {
        let at = corner(frame);
        let w = inside(frame).into_iter().find(|w| corner(*w) != at)?;
        let is = corner(w);
        Some(format!("its {} stands {},{} from its frame's corner", name(w), is.0 - at.0, is.1 - at.1))
    })
}
/// All of them, the last on top. Waits for none.
pub fn lift(windows: &[isize]) {
    for w in windows { unsafe { let _ = SetWindowPos(hwnd(*w), Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS); } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Options, Place, window::{fill_frame, is_at_corner, make_window}};
    use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicUsize, Ordering::SeqCst};
    use std::sync::mpsc::channel;
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::{LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext};
    use windows::core::w;

    /// How often the overlay moved in the pile, and whether anyone does something about it.
    static ROSE: AtomicUsize = AtomicUsize::new(0);
    static LIFTS: AtomicBool = AtomicBool::new(false);
    static TOOLS: AtomicIsize = AtomicIsize::new(0);
    const DRAWS: u32 = WM_APP + 7;
    unsafe extern "system" fn overlay(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        if m == DRAWS { std::thread::sleep(Duration::from_millis(w.0 as u64)); return LRESULT(0) }
        if m == WM_WINDOWPOSCHANGED && unsafe { rose(l) } {
            ROSE.fetch_add(1, SeqCst);
            if LIFTS.load(SeqCst) { lift(&[TOOLS.load(SeqCst)]) }
        }
        unsafe { DefWindowProcW(h, m, w, l) }
    }
    fn on_a_thread(make: impl FnOnce() -> HWND + Send + 'static) -> isize {
        let (tell, made) = channel();
        std::thread::spawn(move || unsafe {
            tell.send(make().0 as isize).unwrap();
            let mut m = MSG::default();
            while GetMessageW(&mut m, None, 0, 0).as_bool() { let _ = TranslateMessage(&m); DispatchMessageW(&m); }
        });
        made.recv().unwrap()
    }
    fn until(what: impl Fn() -> bool) -> bool {
        let from = Instant::now();
        while from.elapsed() < Duration::from_secs(3) { if what() { return true } std::thread::sleep(Duration::from_millis(10)) }
        false
    }
    fn settled() { std::thread::sleep(Duration::from_millis(400)) }

    /// A start on the laptop (25 Dec): the overlay's window is there for the dock and the tools' browser over
    /// it, then the overlay is opened, and draws. Lifted only when it was asked to come, the browser ends under
    /// it. Hiding and showing it is left out: Wine puts a window on top with that, Windows doesn't.
    #[test]
    fn the_browser_window_ends_over_the_overlay() {
        let at = [100, 100, 600, 400];
        let under = on_a_thread(move || unsafe {
            let module = GetModuleHandleW(None).unwrap();
            RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(overlay), hInstance: module.into(), lpszClassName: w!("woke-test-overlay"), ..Default::default() });
            CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED, w!("woke-test-overlay"), None, WS_POPUP | WS_VISIBLE, at[0], at[1], at[2], at[3], None, None, Some(module.into()), None).unwrap()
        });
        let tools = on_a_thread(move || unsafe {
            make_window(&Options { title: "Tools".into(), url: String::new(), place: Place::Over { x: at[0], y: at[1], w: at[2], h: at[3] }, data: Default::default(), new_windows_here: false, login: None, own: None }).unwrap()
        });
        TOOLS.store(tools, SeqCst);
        assert!(is_over(tools, under) && !is_over(under, tools), "made last, it's on top");
        for lifts in [false, true] {
            LIFTS.store(lifts, SeqCst);
            lift(&[tools]);
            settled();
            assert!(is_over(tools, under));
            unsafe {
                // The overlay opens (`force_foreground`) while it draws, and the others are lifted at once (`on_foreground`).
                let was = ROSE.load(SeqCst);
                let _ = PostMessageW(Some(hwnd(under)), DRAWS, WPARAM(150), LPARAM(0));
                std::thread::sleep(Duration::from_millis(30));
                let _ = SetWindowPos(hwnd(under), Some(HWND_TOP), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS);
                lift(&[tools]);
                assert!(until(|| ROSE.load(SeqCst) > was), "the overlay went up when it had drawn");
                settled();
            }
            eprintln!("{}", told(tools, under, [50, 50, 100, 100]));
            assert_eq!(is_over(tools, under), lifts, "lifted when the overlay had moved: {lifts}");
        }
    }

    /// The trade site's first opening on the laptop (25 Dec), in 7 of 10: its frame was moved to its place while the
    /// browser's window in it was made, and that stood at the screen's corner. How often it does by itself is only printed.
    #[test]
    fn a_window_stands_in_its_frame_though_that_moves_as_it_is_made() {
        let mut wrong = 0;
        for n in 0..80 {
            unsafe {
                SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
                let module = GetModuleHandleW(None).unwrap();
                let around = CreateWindowExW(WS_EX_TOOLWINDOW, w!("STATIC"), None, WS_POPUP, 0, 0, 1200, 800, None, None, Some(module.into()), None).unwrap();
                let frame = CreateWindowExW(WS_EX_NOPARENTNOTIFY, w!("STATIC"), None, WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN, 0, 0, 0, 0, Some(around), None, Some(module.into()), None).unwrap().0 as isize;
                let (tell, told) = channel();
                std::thread::spawn(move || {
                    SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
                    let window = make_window(&Options { title: String::new(), url: String::new(), place: Place::Inside { parent: frame }, data: Default::default(), new_windows_here: false, login: None, own: None }).unwrap();
                    let first = is_at_corner(window);
                    // What `Cmd::Size` does, with the frame still on the move.
                    let all = (0..20).all(|i| fill_frame(window, 300 + i, 200));
                    tell.send((first, all, window.0 as isize)).unwrap();
                    let mut m = MSG::default();
                    while GetMessageW(&mut m, None, 0, 0).as_bool() { DispatchMessageW(&m); }
                });
                let (from, mut i) = (Instant::now(), 0);
                let (first, all, window) = loop {
                    i += 1;
                    let _ = SetWindowPos(hwnd(frame), None, 100 + i % 300, 50 + i % 200, 400, 300, SWP_NOZORDER | SWP_NOACTIVATE);
                    let mut m = MSG::default();
                    while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&m); }
                    if let Ok(said) = told.try_recv() { break said }
                    assert!(from.elapsed() < Duration::from_secs(10), "it was never made");
                };
                wrong += usize::from(!first);
                assert!(all && is_at_corner(hwnd(window)), "turn {n}: it stands elsewhere than its frame");
                let _ = PostMessageW(Some(hwnd(window)), WM_QUIT, WPARAM(0), LPARAM(0));
                let _ = DestroyWindow(around);
            }
        }
        eprintln!("made while its frame moved, it stood elsewhere in {wrong} of 80");
    }
}
