//! What the player does in the game: which keys are heard, when they last typed, Alt held to see the game, and Ctrl + wheel.
use super::*;

/// The keyboard tells of keys let go, whoever has it.
pub(super) static HEARS: AtomicBool = AtomicBool::new(false);
fn hear(usage: u16, on: bool) {
    let window = with(|s| s.listener);
    if window == 0 { return }
    let d = RAWINPUTDEVICE { usUsagePage: 1, usUsage: usage, dwFlags: if on { RIDEV_INPUTSINK } else { RIDEV_REMOVE }, hwndTarget: if on { hwnd(window) } else { HWND::default() } };
    let done = unsafe { RegisterRawInputDevices(&[d], size_of::<RAWINPUTDEVICE>() as u32) };
    if usage == 6 { HEARS.store(on && done.is_ok(), Ordering::Relaxed) }
    if let Err(e) = done { log(format!("input listener: {e}")) }
}
/// The mouse only while Ctrl is down: it says a thing on every move.
fn hear_wheel(on: bool) {
    if with(|s| std::mem::replace(&mut s.wheel_on, on)) != on { hear(2, on) }
}
/// A key of the player's while the game has the keyboard. Any other key ends the
/// wait: Alt + D is a hotkey, not a look at the game. So does the right Alt, which
/// types letters on many keyboards.
pub(super) fn peek_key(vk: u16, down: bool, right: bool, at: u32) {
    let held = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } < 0;
    if vk == VK_MENU.0 && down && !right && !held(VK_SHIFT) && !held(VK_CONTROL) {
        if mouse::ROLLS.load(Ordering::SeqCst) { return }
        if with(|s| s.through.alt(at) && s.peek_timer == 0 && (s.show || s.quiet)) { let t = unsafe { SetTimer(None, TIMER_PEEK, PEEK_AFTER, None) }; with(|s| s.peek_timer = t) }
    } else if down { peek_over() }
    else if vk == VK_MENU.0 { peek_over() }
}
/// A hotkey: of its press Windows may tell nothing else.
pub(super) fn hotkey_ends_look(at: u32) {
    with(|s| s.through.hotkey(at));
    peek_over();
}
/// Goes on while the game is seen: a let go that nobody told of ends it too.
pub(super) fn peek_tick() {
    if !alt_down() { return peek_over() }
    if !with(|s| std::mem::replace(&mut s.peek, true)) { peeked(true) }
}
/// The whole window is away, not only what isn't left over the game.
pub(super) fn gone(s: &State) -> bool { s.peek && !s.touch.stays() }
fn peeked(on: bool) {
    mouse::PEEKS.store(on, Ordering::SeqCst);
    let (at, down) = (mouse_at(), buttons_down());
    touched(with(|s| s.touch.peek(on, at, &down, clock())));
    if !on || with(|s| s.touch.stays()) { emit(Event::Peek(on)) }
    place();
}
fn peek_over() {
    let (timer, was) = with(|s| (std::mem::take(&mut s.peek_timer), std::mem::take(&mut s.peek)));
    if timer != 0 { let _ = unsafe { KillTimer(None, timer) }; }
    if was { peeked(false) }
}

/// Print Screen counts with the overlay open too. "Log keys" is about every program, as today.
/// Windows' own "Animation effects", which a browser's pages follow too.
pub fn windows_moves() -> bool {
    let mut on = windows::core::BOOL(1);
    let read = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some((&raw mut on).cast()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)) };
    read.is_err() || on.as_bool()
}
pub(super) fn hear_keys() {
    let on = with(|s| s.game_active || s.open || s.log_keys);
    // It may be let go unheard.
    if !on { with(|s| { s.own_key = quick::OwnKey::default(); s.beside = quick::Beside::default(); s.plays_on.unheard() }); OWN_HELD.store(false, Ordering::SeqCst); ctrl_ended("the keyboard isn't heard any more"); with(|s| s.lifted.forget(End::Away)); check_again() }
    hear(6, on)
}
/// Which keys are heard. Called as the game or the overlay gets the keyboard.
pub(super) fn listen() {
    peek_over();
    let on = with(|s| s.game_active);
    hear_keys();
    hear_wheel(on && with(|s| s.stash_scroll) && unsafe { GetAsyncKeyState(VK_CONTROL.0 as i32) } < 0);
}
/// A key: which, whether it went down, whether this app sent it, and whether it's the right one of two.
pub(super) fn on_input(h: HRAWINPUT) -> Option<(u16, bool, bool, bool)> {
    let mut raw = RAWINPUT::default();
    let mut size = size_of::<RAWINPUT>() as u32;
    let got = unsafe { GetRawInputData(h, RID_INPUT, Some(&mut raw as *mut _ as *mut _), &mut size, size_of::<RAWINPUTHEADER>() as u32) };
    if got == 0 || got == u32::MAX {
        let error = unsafe { windows::Win32::Foundation::GetLastError() }.0;
        // The mouse says a thing on every move: not for each of them.
        static UNREAD: AtomicU32 = AtomicU32::new(0);
        if UNREAD.fetch_add(1, Ordering::Relaxed) < 20 { log(format!("a key was told of and can't be read: {error}")) }
        return None
    }
    if raw.header.dwType == RIM_TYPEKEYBOARD.0 {
        let k = unsafe { raw.data.keyboard };
        let down = k.Flags as u32 & RI_KEY_BREAK == 0;
        let ours = k.ExtraInformation == OURS as u32;
        if k.VKey == VK_MENU.0 && !ours && k.Flags as u32 & RI_KEY_E0 == 0 {
            // During a copy the hook has told already, and a press comes late here. A release counts all the same: Windows may
            // have dropped the hook, or it went in after it.
            if !down { if with(|s| s.lifted.alt_let_go()) && unsafe { GetAsyncKeyState(VK_LMENU.0 as i32) } < 0 { send_keys(&[key(VK_LMENU.0, false)]); } }
            else if with(|s| s.key_hook.is_none() && s.lifted.is_up()) { with(|s| s.lifted.alt(true, false)); }
            check_again();
        }
        if k.VKey == VK_CONTROL.0 {
            if !down { with(|s| s.ctrl_kept = false) }
            if k.ExtraInformation != OURS as u32 { ctrl_ended(if down { "the keyboard: Ctrl down" } else { "the keyboard: Ctrl up" }); check_again() }
            else { bare_says(|| format!("the keyboard: our own Ctrl {}", if down { "down" } else { "up" })) }
            // Not for a copy's own: the wheel stays the game's.
            hear_wheel(down && !ours && with(|s| s.game_active && s.stash_scroll));
        }
        return Some((k.VKey, down, ours, k.Flags as u32 & RI_KEY_E0 != 0));
    } else if raw.header.dwType == RIM_TYPEMOUSE.0 {
        let m = unsafe { raw.data.mouse.Anonymous.Anonymous };
        if m.usButtonFlags as u32 & RI_MOUSE_WHEEL == 0 { return None }
        let mut at = POINT::default();
        unsafe { let _ = GetCursorPos(&mut at); }
        if !with(|s| s.game_active) || over_stash(at, with(|s| s.rect)) { return None }
        let vk = if (m.usButtonData as i16) < 0 { VK_RIGHT } else { VK_LEFT };
        send_keys(&tap(vk.0));
    }
    None
}
/// The game turns the wheel over an open stash itself.
fn over_stash(at: POINT, game: Rect) -> bool {
    let side = (game.h as f64 * 370. / 600.).round() as i32;
    let (x, y, h) = (at.x - game.x, (at.y - game.y) as f64, game.h as f64);
    x <= side && y > h * 154. / 1600. && y < h * 1192. / 1600.
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_wheel_over_the_stash_is_the_games() {
        let game = Rect { x: 100, y: 50, w: 1920, h: 1080 };
        let over = |x, y| over_stash(POINT { x, y }, game);
        assert!(over(400, 500) && over(766, 500));
        assert!(!over(767, 500) && !over(400, 100) && !over(400, 900));
    }
}
