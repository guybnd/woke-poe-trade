//! The overlay's window over the game's picture.
use super::*;

/// The overlay has the keyboard, for the window's own thread.
pub(super) static IS_OPEN: AtomicBool = AtomicBool::new(false);
/// It has the keyboard for a box on the dock.
pub(super) static TYPING: AtomicBool = AtomicBool::new(false);
/// Over the game's picture, on screen only with something to show while the
/// game or the overlay has focus.
pub(super) fn place() {
    let (game, overlay, show, last) = with(|s| (s.game, s.overlay, (s.show || s.quiet) && !gone(s) && (s.game_active || s.open || s.typing), s.rect));
    IS_OPEN.store(with(|s| s.open), Ordering::SeqCst);
    TYPING.store(with(|s| s.typing), Ordering::SeqCst);
    touch_state();
    // While the dock is up all game long nothing comes after this that needs it done.
    let wait = !with(|s| s.quiet);
    unsafe {
        let mut r = last;
        if game != 0 && !IsIconic(hwnd(game)).as_bool() {
            let mut rc = RECT::default();
            let mut pt = POINT::default();
            if GetClientRect(hwnd(game), &mut rc).is_ok() && ClientToScreen(hwnd(game), &mut pt).as_bool() && rc.right > 0 && rc.bottom > 0 {
                r = Rect { x: pt.x, y: pt.y, w: rc.right, h: rc.bottom };
            }
        }
        // Windows' scaling can change with the game standing where it was.
        let dpi = if r.w > 0 { GetDpiForWindow(hwnd(game)).max(96) } else { 0 };
        let scaled = dpi != 0 && game != 0 && with(|s| std::mem::replace(&mut s.dpi, dpi)) != dpi;
        if (r != last || scaled) && r.w > 0 {
            with(|s| s.rect = r);
            if overlay != 0 { overlay_window::ask(wait, |o| o.at = Some(r)) }
            emit(Event::GameRect { rect: r, scale: dpi as f32 / 96.0 });
        }
        *NOW.lock().unwrap_or_else(|e| e.into_inner()) = with(|s| Now { window: s.game, game: (s.game != 0).then_some(s.rect), focused: s.game_active, open: s.open });
        if overlay == 0 { return }
        if show && !IsWindowVisible(hwnd(overlay)).as_bool() { crate::overlay::mark("window shown") }
    }
    let typing = with(|s| s.typing);
    overlay_window::ask(wait, |o| (o.shown, o.typing) = (show, typing));
}

/// What was pressed on the overlay before the game got everything back, or long ago with the overlay shut by now.
fn from_before() -> bool {
    let at = unsafe { GetMessageTime() } as u32;
    // Windows' clock starts over after 49 days: only what is near counts.
    let since = |t: u32| t.wrapping_sub(at) as i32;
    let let_go = LET_GO.load(Ordering::SeqCst);
    let_go != 0 && (1..600_000).contains(&since(let_go))
        || !IS_OPEN.load(Ordering::SeqCst) && !TYPING.load(Ordering::SeqCst) && since(ticks() as u32) > answers::LATE.as_millis() as i32
}
/// On the window's own thread. A hidden window stays "to be painted" whatever
/// the toolkit says, and Windows asks again at once: a whole core, all the
/// time the app waits in the background. Only a real paint ends it.
pub fn calm(window: isize) {
    use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, PAINTSTRUCT};
    use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
    unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
        // A click on the dock with the game in front: the game keeps the keyboard.
        if msg == WM_MOUSEACTIVATE && !IS_OPEN.load(Ordering::SeqCst) {
            log(format!("the overlay ({:#x}) got a real click while shut: {}", h.0 as isize, in_front()));
            return LRESULT(MA_NOACTIVATE as isize);
        }
        if msg == WM_ACTIVATE && w.0 & 0xFFFF != 0 && !IS_OPEN.load(Ordering::SeqCst) { log(format!("the overlay ({:#x}) is made active while shut: {}", h.0 as isize, in_front())) }
        // It hung, and the game has long had everything back: what was pressed on it then does nothing now.
        if matches!(msg, WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_RBUTTONDOWN | WM_RBUTTONDBLCLK | WM_MBUTTONDOWN | WM_MBUTTONDBLCLK | WM_XBUTTONDOWN | WM_XBUTTONDBLCLK | WM_KEYDOWN | WM_SYSKEYDOWN | WM_CHAR | WM_MOUSEWHEEL)
            && from_before() { return LRESULT(0) }
        if msg == WM_KEYDOWN && w.0 == VK_ESCAPE.0 as usize && ESCAPE_DONE.load(Ordering::SeqCst) == unsafe { GetMessageTime() } as u32 { return LRESULT(0) }
        // What it types comes with the same time.
        if (matches!(msg, WM_KEYDOWN | WM_SYSKEYDOWN) && w.0 == OWN_DONE_KEY.load(Ordering::SeqCst) as usize || msg == WM_CHAR)
            && match OWN_DONE.load(Ordering::SeqCst) { 0 => false, at => at == unsafe { GetMessageTime() } as u32 } { return LRESULT(0) }
        if msg == PING { lock(&BEAT).answered(); return LRESULT(0) }
        // Opened, it goes up when this thread gets to it: after the others were lifted, if it was drawing.
        if msg == WM_WINDOWPOSCHANGED && unsafe { above::rose(l) } { send(Cmd::Lift) }
        if msg == catcher::HANDED { return unsafe { catcher::handed(h, |m, w, l| DefSubclassProc(h, m, w, l)) } }
        if msg == WM_MOUSEMOVE { catcher::AGAIN.heard(l.0) }
        // The real mouse is over the catcher: that's no leaving.
        if msg == WM_MOUSELEAVE && catcher::ON.load(Ordering::SeqCst) { return LRESULT(0) }
        unsafe {
            let from = Instant::now();
            let done = DefSubclassProc(h, msg, w, l);
            if from.elapsed() >= SLOW { log(format!("slow: the overlay's window took {} ms for message {msg:#x}", from.elapsed().as_millis())) }
            if msg == WM_PAINT && !IsWindowVisible(h).as_bool() {
                let mut p = PAINTSTRUCT::default();
                BeginPaint(h, &mut p);
                let _ = EndPaint(h, &p);
            }
            done
        }
    }
    unsafe { let _ = SetWindowSubclass(hwnd(window), Some(proc), 1, 0); }
}

pub(super) fn click_through(on: bool) { overlay_window::ask(true, |o| o.through = on) }
