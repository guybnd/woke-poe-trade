//! The dock's places, while the game has the keyboard.
use super::*;

/// From the window's top left, as the areas are.
pub(super) fn in_window(p: POINT) -> (i32, i32) { with(|s| (p.x - s.rect.x, p.y - s.rect.y)) }
pub(super) fn mouse_at() -> (i32, i32) {
    let mut p = POINT::default();
    unsafe { let _ = GetCursorPos(&mut p); }
    in_window(p)
}
/// When a browser window was last found under the overlay, in Windows' ticks.
pub(super) static LIFTED: AtomicU32 = AtomicU32::new(0);
/// The overlay's window.
pub fn overlay() -> isize { overlay_window::get() }
/// Of the screen, for any thread.
pub fn mouse_now() -> (i32, i32) {
    let mut p = POINT::default();
    unsafe { let _ = GetCursorPos(&mut p); }
    (p.x, p.y)
}
pub(super) fn buttons_down() -> Vec<Button> {
    [(VK_LBUTTON, Button::Left), (VK_RBUTTON, Button::Right), (VK_MBUTTON, Button::Other(0)), (VK_XBUTTON1, Button::Other(1)), (VK_XBUTTON2, Button::Other(2))]
        .into_iter().filter(|(vk, _)| unsafe { GetAsyncKeyState(vk.0 as i32) } < 0).map(|b| b.1).collect()
}
/// Called from the hook too, so nothing in here waits.
pub(super) fn touched(acts: Vec<Act>) {
    for a in acts {
        match a {
            // The catcher follows below. The window itself lets every click through.
            Act::Take | Act::Give => {}
            Act::Over(ids) => emit(Event::MouseOver(ids)),
            Act::Pressed { id, right } => emit(Event::Pressed { id, right }),
            // Never from the hook. The box opened a moment ago, so its thread is all but sure to answer at once.
            Act::TakeKeys => take_keys(),
            Act::GiveKeys => keys_to_game(),
            Act::KeysLost => emit(Event::KeyboardLost),
            Act::Alt(down) => emit(Event::Alt(down)),
        }
    }
    catcher::follow();
    if with(|s| s.touch.live()) { hook_mouse() } else { unhook_mouse() }
}
/// Who is in front or what is shown may have changed.
pub(super) fn touch_state() {
    let (front, shown) = with(|s| (if s.open { touch::Front::Open } else if s.typing { touch::Front::Typing } else if s.game_active { touch::Front::Game } else { touch::Front::Away }, s.overlay != 0 && (s.show || s.quiet) && !gone(s) && !overlay_window::hangs()));
    let (at, down) = (mouse_at(), buttons_down());
    touched(with(|s| s.touch.state(front, shown, at, &down, clock())));
}
/// The overlay comes to the front for a box, if its thread answers. Else it is asked again soon, as long as the box waits.
fn take_keys() {
    let ov = with(|s| s.overlay);
    let there = elsewhere() || overlay_window::answers(hwnd(ov), 50);
    with(|s| s.take_again = !there);
    if there && !elsewhere() { force_foreground(hwnd(ov)); }
}
/// The game gets the keyboard from a box, unless the player is somewhere else by now.
fn keys_to_game() {
    let (game, overlay, open) = with(|s| (s.game, s.overlay, s.open));
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    if open || game == 0 || fg != overlay && fg != 0 { return }
    with(|s| s.asked_front = Some(Instant::now()));
    force_foreground(hwnd(game));
}
pub(super) fn watch_keys() {
    let down = |vk: u16| unsafe { GetAsyncKeyState(vk as i32) } < 0;
    // The keys only: the first few are the mouse's buttons.
    let any = with(|s| s.touch.typing()) && (0x08..0xFF).any(down);
    let alt = alt_down();
    // Not with a key held: its end would go to the overlay, and the game would think it still down.
    if with(|s| { let again = s.take_again && s.touch.coming(); s.take_again = again; again }) && !any { take_keys() }
    touched(with(|s| s.touch.keys(any, alt, clock())));
}
/// An area has the mouse: does it still? And did the window hear that it hasn't?
pub(super) fn watch() {
    // The mouse is on the dock: no update restarts the app now.
    if catcher::ON.load(Ordering::SeqCst) { crate::updates::used() }
    let acts = { let at = mouse_at(); with(|s| s.touch.check(at, clock())) };
    if !acts.is_empty() {
        log("clicks go back to the game: the mouse is off every area and no hook said so");
        // Windows dropped the hook: it's put in again.
        if let Some(h) = with(|s| s.mouse_hook.take()) { unsafe { let _ = UnhookWindowsHookEx(h); } }
    }
    touched(acts);
    watch_keys();
}

/// For the log: who has the front, and whether that's the game or the overlay.
pub(super) fn in_front() -> String {
    let fg = unsafe { GetForegroundWindow() };
    let who = if fg.0.is_null() { "nobody" } else if fg.0 as isize == overlay_window::get() { "the overlay" } else if fg.0 as isize == now().window { "the game" } else { "another window" };
    format!("in front is {who} ({:#x}), the overlay is {}", fg.0 as isize, if IS_OPEN.load(Ordering::SeqCst) { "open" } else { "shut" })
}
