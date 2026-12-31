//! The mouse hook: while a quick check is up, or the dock has places to click.
use super::*;

/// The low-level mouse hook runs only while a check is tracked or pinned, or the
/// dock is on screen with places to click. It never waits for the drawing thread.
pub(super) fn hook_mouse() {
    if with(|s| s.mouse_hook.is_some()) { return }
    let h = unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), None, 0) }.ok();
    with(|s| s.mouse_hook = h);
}
pub(super) fn unhook_mouse() {
    let hook = with(|s| if s.track.is_none() && s.zone.is_none() && !s.touch.live() && !s.lifted.has_ctrl() { s.mouse_hook.take() } else { None });
    if let Some(h) = hook { unsafe { let _ = UnhookWindowsHookEx(h); } }
}
/// The check that is tracked takes Alt + wheel. Alt held doesn't hide it then.
pub(super) static ROLLS: AtomicBool = AtomicBool::new(false);
/// It's hidden, for a look at the game.
pub(super) static PEEKS: AtomicBool = AtomicBool::new(false);
/// Whether this turn of the wheel is the check's and not the game's. Within the hook: it asks nothing of the state, which may be held.
fn turns_rolls(p: POINT, data: u32) -> bool {
    static TURNED: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
    let down = |vk: VIRTUAL_KEY| unsafe { GetAsyncKeyState(vk.0 as i32) } < 0;
    let now = now();
    // The dock and the kept tooltips have their own use for it.
    if !ROLLS.load(Ordering::SeqCst) || catcher::ON.load(Ordering::SeqCst) || PEEKS.load(Ordering::SeqCst) || !now.focused || now.open || !now.game.is_some_and(|g| g.has(p.x, p.y)) || !down(VK_MENU) || down(VK_CONTROL) { return false }
    // Some wheels tell of less than a notch at a time.
    let by = (data >> 16) as i16 as i32;
    let was = TURNED.load(Ordering::Relaxed);
    let sum = if was.signum() == -by.signum() { by } else { was + by };
    let whole = sum.abs() >= WHEEL_DELTA as i32;
    TURNED.store(if whole { 0 } else { sum }, Ordering::Relaxed);
    if whole { emit(Event::Wheel(sum > 0)) }
    true
}
pub(super) fn stop_track() {
    ROLLS.store(false, Ordering::SeqCst);
    with(|s| s.track = None);
    unhook_mouse();
}

unsafe extern "system" fn on_mouse(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code >= 0 {
        let e = unsafe { &*(lp.0 as *const MSLLHOOKSTRUCT) };
        if wp.0 as u32 == WM_MOUSEWHEEL && turns_rolls(e.pt, e.mouseData) { return LRESULT(1) }
        Came::Mouse { m: wp.0 as u32, at: e.pt, data: e.mouseData }.take();
    }
    unsafe { CallNextHookEx(None, code, wp, lp) }
}
pub(super) fn mouse(m: u32, p: POINT, data: u32) {
    // No Ctrl + click of a copy's making.
    if m != WM_MOUSEMOVE { ctrl_off() }
    let down = |vk: VIRTUAL_KEY| unsafe { GetAsyncKeyState(vk.0 as i32) } < 0;
    let crossed = with(|s| {
        let z = s.zone.filter(|_| m == WM_MOUSEMOVE)?;
        (z.has(p.x, p.y) != s.in_zone).then(|| { s.in_zone = !s.in_zone; s.in_zone })
    });
    if let Some(on) = crossed { emit(Event::InZone(on)) }
    let held = if m != WM_MOUSEMOVE || with(|s| s.track.is_none()) { None } else if down(VK_CONTROL) && !with(|s| s.lifted.has_ctrl()) { Some(Hold::Ctrl) } else if alt_down() { Some(Hold::Alt) } else { None };
    let mut left = false;
    let heard = lock(&OPENING).times();
    // Decided here, done after the hook has answered: Windows drops a slow hook.
    let next = with(|s| {
        // The mouse is a snipping tool's while the overlay waits for it.
        let Some(t) = s.track.as_ref().filter(|_| !s.snip.waits()) else { return vec![] };
        let inside = t.area.has(p.x, p.y) || t.also.is_some_and(|a| a.has(p.x, p.y));
        if m == WM_MOUSEMOVE {
            if !s.open && held != Some(t.hold) {
                let d = f64::hypot((p.x - t.from.0) as f64, (p.y - t.from.1) as f64);
                if d > t.close_px { (s.track, left) = (None, true); return vec![Cmd::StopTrack] }
                vec![]
            } else if inside { if s.open { vec![] } else { vec![Cmd::OpenOverlay { heard }] } }
            // Off the window again: the game gets the mouse back.
            else if s.open { vec![Cmd::StopTrack, Cmd::FocusGame] } else { vec![] }
        } else if matches!(m, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN) && inside {
            // A click in the window means it's in use: leaving it no longer closes it.
            vec![Cmd::StopTrack, Cmd::OpenOverlay { heard }]
        } else { vec![] }
    });
    if left { emit(Event::HideExclusive) }
    for c in next { send(c) }
    if with(|s| s.touch.live() && !s.snip.waits()) {
        let (at, now) = (in_window(p), clock());
        let side = Button::Other((data >> 16) as u8);
        let any = m == WM_MOUSEMOVE && with(|s| s.touch.holds()) && !buttons_down().is_empty();
        touched(with(|s| match m {
            WM_MOUSEMOVE => s.touch.moved(at, || any, now),
            WM_LBUTTONDOWN => s.touch.pressed(Button::Left, at, now),
            WM_RBUTTONDOWN => s.touch.pressed(Button::Right, at, now),
            WM_MBUTTONDOWN => s.touch.pressed(Button::Other(0), at, now),
            WM_XBUTTONDOWN => s.touch.pressed(side, at, now),
            WM_LBUTTONUP => s.touch.released(Button::Left, at, now),
            WM_RBUTTONUP => s.touch.released(Button::Right, at, now),
            WM_MBUTTONUP => s.touch.released(Button::Other(0), at, now),
            WM_XBUTTONUP => s.touch.released(side, at, now),
            _ => vec![],
        }));
    }
}
