//! Over the place under the mouse, while the game has the keyboard, lies a small
//! window nobody sees. It takes the clicks there and hands them to the overlay,
//! which lets every real click through. So a click never makes Windows turn to
//! the overlay's thread, and the game keeps the keyboard; and with that thread
//! hung, only the place itself is dead: this one belongs to the platform thread.
use super::*;
use windows::Win32::Graphics::Gdi::{BLACK_BRUSH, GetStockObject, HBRUSH, MapWindowPoints};
thread_local!(static AT: Cell<(isize, Option<Rect>)> = const { Cell::new((0, None)) });
/// The mouse on a place is on the window here, not on the overlay's.
pub static ON: AtomicBool = AtomicBool::new(false);
/// What the overlay has yet to take, one [`HANDED`] for each. Of moves only the
/// newest since the last button waits, not the hundreds behind a slow drawing.
static WAITING: Mutex<VecDeque<(u32, usize, isize, Duration)>> = Mutex::new(VecDeque::new());
pub const HANDED: u32 = WM_APP + 0x3A1;
pub static AGAIN: woke_desktop::again::Again = woke_desktop::again::Again::new();
/// What the overlay shows as the mouse's pointer.
static POINTER: AtomicIsize = AtomicIsize::new(0);
/// The window here, for the overlay's thread.
static CATCHER: AtomicIsize = AtomicIsize::new(0);

fn overlay() -> HWND { hwnd(overlay_window::get()) }
const WM_PICKED: u32 = WM_APP + 1;
fn hand(m: u32, w: usize, l: isize) {
    let mut waiting = WAITING.lock().unwrap_or_else(|e| e.into_inner());
    let now = super::since_start();
    if m == WM_MOUSEMOVE && let Some(last) = waiting.back_mut().filter(|e| e.0 == m) { return *last = (m, w, l, now) }
    waiting.push_back((m, w, l, now));
    if unsafe { PostMessageW(Some(overlay()), HANDED, WPARAM(0), LPARAM(0)) }.is_err() { waiting.pop_back(); }
}
/// Where the clicks are ours may have changed.
pub fn follow() {
    let (mut window, was) = AT.get();
    // A press that landed on it is still down: Windows brings its end here too, as long as it lies there.
    let pressed = window != 0 && unsafe { GetCapture() } == hwnd(window) && !buttons_down().is_empty();
    let (next, from, open) = with(|s| (s.touch.catch(was, pressed), s.rect, s.open));
    if next == was { return }
    unsafe {
        if window == 0 {
            match make() { Ok(w) => window = w.0 as isize, Err(e) => { log(format!("the window for clicks on the dock: {e}")); return } }
        }
        AT.set((window, next));
        match next {
            Some(r) => {
                ON.store(true, Ordering::SeqCst);
                let _ = SetWindowPos(hwnd(window), Some(HWND_TOPMOST), from.x + r.x, from.y + r.y, r.w, r.h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            }
            None => {
                let _ = ShowWindow(hwnd(window), SW_HIDE);
                ON.store(false, Ordering::SeqCst);
                // Its end goes elsewhere: a drag ends here, and nothing was clicked.
                if pressed && !open { hand(WM_LBUTTONUP, 0, 0xFFFF_FFFF) }
                // Nothing on it is under the mouse any more. The toolkit only puts a button
                // out on a move, and an open overlay gets real ones.
                if !open { hand(WM_MOUSEMOVE, 0, 0xFFFF_FFFF) }
                hand(WM_MOUSELEAVE, 0, 0);
            }
        }
    }
}
/// The overlay has opened. While the game was played it heard nothing of the mouse, and the toolkit
/// takes a move to where it last saw it for none: what is there now would never know. So it hears that
/// the mouse was away, and where it is, if nothing lies over it there. The overlay asks for it once it knows
/// that it's open and has drawn itself so: told sooner, it would take the mouse for one over the game.
/// Nothing is said to one that has moved since: what a real move opened there stays as it is.
pub fn mouse_again(slipped: bool) {
    if !AGAIN.wanted(slipped) { return }
    let mut at = POINT::default();
    unsafe {
        if !buttons_down().is_empty() || GetCursorPos(&mut at).is_err() { return }
        let on = WindowFromPoint(at);
        log(format!("the overlay is open, the mouse is on {}", if on == overlay() { "it" } else if on == hwnd(AT.get().0) { "the window for clicks on the dock" } else if on.0 as isize == with(|s| s.game) { "the game" } else { "another window" }));
        if on != overlay() { return }
        let mut on = [at];
        MapWindowPoints(None, Some(overlay()), &mut on);
        let at = (on[0].y as u16 as isize) << 16 | on[0].x as u16 as isize;
        AGAIN.told(at);
        hand(WM_MOUSELEAVE, 0, 0);
        hand(WM_MOUSEMOVE, 0, at);
    }
}
unsafe fn make() -> windows::core::Result<HWND> {
    unsafe {
        let class = windows::core::w!("WokeCatcher");
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), lpszClassName: class, hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0), ..Default::default() });
        let w = CreateWindowExW(WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_LAYERED, class, PCWSTR::null(), WS_POPUP, 0, 0, 0, 0, None, None, None, None)?;
        // The least that Windows still counts as there: at 0 clicks go through.
        SetLayeredWindowAttributes(w, COLORREF(0), 1, LWA_ALPHA)?;
        CATCHER.store(w.0 as isize, Ordering::SeqCst);
        POINTER.store(gpui_platform_windows::cursor_for(gpui::CursorStyle::Arrow, overlay()).map_or(0, |c| c.0 as isize), Ordering::SeqCst);
        Ok(w)
    }
}
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
            // It was picked after Windows asked for one, on the overlay's thread, and only this one can put it on the mouse.
            WM_PICKED => {
                let mut at = POINT::default();
                if GetCursorPos(&mut at).is_ok() && WindowFromPoint(at) == h { SetCursor(Some(HCURSOR(POINTER.load(Ordering::SeqCst) as *mut _))); }
                return LRESULT(0);
            }
            WM_SETCURSOR => { SetCursor(Some(HCURSOR(POINTER.load(Ordering::SeqCst) as *mut _))); return LRESULT(1) }
            WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN | WM_RBUTTONUP | WM_MBUTTONDOWN | WM_MBUTTONUP | WM_XBUTTONDOWN | WM_XBUTTONUP => {
                let mut at = [POINT { x: l.0 as i16 as i32, y: (l.0 >> 16) as i16 as i32 }];
                MapWindowPoints(Some(h), Some(overlay()), &mut at);
                let l = LPARAM((at[0].y as u16 as isize) << 16 | at[0].x as u16 as isize);
                if matches!(m, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN) { SetCapture(h); }
                // Windows' own buttons still down, in the low word: a drag goes on until the last.
                else if m != WM_MOUSEMOVE && w.0 & 0x73 == 0 { let _ = ReleaseCapture(); }
                hand(m, w.0, l.0);
                if matches!(m, WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP | WM_XBUTTONUP) && w.0 & 0x73 == 0 { follow() }
                if m == WM_LBUTTONUP { {
                    // The last one lies on top.
                    let on = with(|s| s.touch.clicked().last().copied()).map_or("none".into(), |id| if id >= crate::touch::KEPT { "a tooltip".into() } else { woke_dock::play::Spot::of(id).map_or(format!("{id}"), |s| s.name()) });
                    log(format!("click on a place ({on}): {}", in_front()))
                } }
                return LRESULT(if matches!(m, WM_XBUTTONDOWN | WM_XBUTTONUP) { 1 } else { 0 });
            }
            // In the screen's pixels already.
            WM_MOUSEWHEEL | WM_MOUSEHWHEEL => { hand(m, w.0, l.0); return LRESULT(0) }
            _ => {}
        }
        DefWindowProcW(h, m, w, l)
    }
}
/// On the overlay's thread: a mouse message handed on, done as if it were a real one.
pub unsafe fn handed(h: HWND, then: impl Fn(u32, WPARAM, LPARAM) -> LRESULT) -> LRESULT {
    let next = WAITING.lock().unwrap_or_else(|e| e.into_inner()).pop_front();
    let Some((m, w, l, at)) = next.map(|(m, w, l, at)| (m, WPARAM(w), LPARAM(l), at)) else { return LRESULT(0) };
    // The overlay hung since: what a click asked for then would come over a game that has long gone on.
    if matches!(m, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN | WM_MOUSEWHEEL | WM_MOUSEHWHEEL) && !lock(&OPENING).fresh(at, super::since_start()) { return LRESULT(0) }
    if m == WM_MOUSELEAVE { return then(m, w, l) }
    unsafe {
        // Windows tells a thread of Shift and its like only along with real input. That record of the keys is
        // only read around here, never written: a Space that closed the overlay and was let go in the game
        // would stay down in it, and the next Shift + Space would count as one held.
        let done = if GetForegroundWindow() == h { then(m, w, l) } else { gpui_platform_windows::with_keys_as_held(|| then(m, w, l)) };
        // The toolkit takes the mouse for a drag. The catcher has it.
        if GetCapture() == h { let _ = ReleaseCapture(); }
        if m == WM_MOUSEMOVE {
            AGAIN.heard(l.0);
            then(WM_SETCURSOR, WPARAM(h.0 as usize), LPARAM((WM_MOUSEMOVE as isize) << 16 | HTCLIENT as isize));
            let now = GetCursor().0 as isize;
            if POINTER.swap(now, Ordering::SeqCst) != now { let _ = PostMessageW(Some(hwnd(CATCHER.load(Ordering::SeqCst))), WM_PICKED, WPARAM(0), LPARAM(0)); }
        }
        done
    }
}
