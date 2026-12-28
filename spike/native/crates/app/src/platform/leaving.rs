//! Back to the game: the overlay goes, and the game, or the program it was opened over, has the front again.
use super::*;

/// Opened over another program, from the menu by the clock: the overlay goes, and the player is back in that one, not in
/// the game. False: it isn't open, or was opened over the game.
fn back_to_theirs() -> bool {
    // Without the keyboard it lies over the game, however it came there.
    if with(|s| !s.open || s.kept) { return false }
    let theirs = match with(|s| s.before.back()) { Last::Game => return false, Last::Program(w) => w, Last::Nobody => 0 };
    with(|s| (s.site_told, s.own_asked) = (false, None));
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    // The player is somewhere else by now: nothing is brought up. Nobody in front is the overlay's own way in.
    let ours = with(|s| fg == s.overlay || s.friends.contains(&fg)) || fg == 0 && COMES.load(Ordering::SeqCst);
    if !ours { on_foreground(); return true }
    let there = theirs != 0 && on_screen(hwnd(theirs));
    // Closed or minimised since: the desktop has the keyboard then, as Windows would pick the next one by itself, maybe
    // the game. That brings no window up.
    let to = if there { hwnd(theirs) } else { unsafe { GetShellWindow() } };
    shut_for(to, &format!("the overlay was opened over another program: {}", if there { "back to that one" } else { "that one is gone or minimised, so nothing is brought up" }));
    true
}
/// The overlay goes, and this one has the front in place of the game.
fn shut_for(to: HWND, why: &str) {
    click_through(true);
    // From a window of ours Windows lets us say who is next: nothing is joined.
    let given = !to.0.is_null() && unsafe { SetForegroundWindow(to) }.as_bool();
    log(format!("{why}{}", if given { "" } else { ", which Windows refused" }));
    // Not when Windows tells of it: a program that is slow to answer isn't in front yet, and the overlay would lie over it.
    nobody_yet_over();
    let friends = with(|s| { (s.open, s.site_told, s.site_again) = (false, false, None); s.friends.clone() });
    if !friends.is_empty() { overlay_window::out_of_the_way(friends, overlay_window::LATER) }
    stop_track();
    site_key();
    check_again();
    listen();
    place();
    emit(Event::Focus { game: false, overlay: false });
    if unsafe { GetForegroundWindow() } == to { on_foreground() }
}
/// When the overlay last opened.
pub(super) static OPENED: Mutex<Option<Instant>> = Mutex::new(None);
/// The game was minimised under the open overlay, by Windows + M say. The overlay has the front then, so Windows tells of
/// nobody new, and it would stay over the desktop. Not one that goes down by itself as the overlay opens, as a game in
/// fullscreen does: the player has just asked for the overlay.
pub(super) fn game_minimised() -> bool {
    let (game, open) = with(|s| (s.game, s.open));
    if !open || game == 0 || !unsafe { IsIconic(hwnd(game)) }.as_bool() { return false }
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    if !with(|s| fg == s.overlay || s.friends.contains(&fg)) || lock(&OPENED).is_some_and(|t| t.elapsed() < Duration::from_secs(1)) { return false }
    if !back_to_theirs() { shut_for(unsafe { GetShellWindow() }, "the game was minimised under the open overlay, which goes with it") }
    true
}
/// Where the player can see it: not closed, hidden, minimised or on another desktop of Windows'.
fn on_screen(w: HWND) -> bool {
    use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
    let mut cloaked = 0u32;
    unsafe {
        let _ = DwmGetWindowAttribute(w, DWMWA_CLOAKED, (&raw mut cloaked).cast(), size_of::<u32>() as u32);
        IsWindow(Some(w)).as_bool() && IsWindowVisible(w).as_bool() && !IsIconic(w).as_bool() && cloaked == 0
    }
}
/// The game's hotkeys are back at once, not when Windows gets round to telling that it is in front.
pub(super) fn focus_game_now() {
    let (game, open) = with(|s| (s.game, s.open));
    if !open || back_to_theirs() || game == 0 { return }
    if !elsewhere() { register_own() }
    with(|s| (s.site_told, s.own_asked) = (false, None));
    // With Ctrl held all along the check's key is ours before the game can hear it.
    let leaves = |on: bool| { with(|s| s.again.leaves(on)); check_again() };
    if !elsewhere() { leaves(true) }
    focus_game();
    if !with(|s| s.open) { return leaves(false) }
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    if fg == game { on_foreground(); return leaves(false) }
    // Given, and the game has yet to take it: the key stays ours meanwhile.
    if fg == 0 { LEAVING.store(true, Ordering::SeqCst); return leaves(false) }
    leaves(false);
    // Refused. A site still has its key.
    unregister();
}

/// A line is on its way to the game, and the overlay is open over it without the
/// front: it shuts first, as it does with the front.
pub(super) fn shut_kept() { if with(|s| s.kept) { focus_game() } }

pub(super) fn focus_game() {
    let (game, open) = with(|s| (s.game, s.open));
    if !open || game == 0 { return }
    // The player went to another program: it stays in front, the overlay just goes.
    if elsewhere() { return on_foreground() }
    with(|s| s.asked_front = Some(Instant::now()));
    click_through(true);
    // It never left the front, so Windows has nothing to say.
    if with(|s| s.kept) && unsafe { GetForegroundWindow() }.0 as isize == game { return on_foreground() }
    force_foreground(hwnd(game));
    // The rest follows from Windows saying the game has focus (on_foreground).
}

/// A click on another program's overlay that refuses the front leaves it to nobody,
/// with the game the last that had it: no key reaches the game then. Windows gives
/// it back only after a hotkey of ours or a click on a window of ours (measured with
/// examples/front.rs). Attaching to the game's thread would work without, but then a
/// game that hangs holds us too. False: refused. With a window in front nothing is asked
/// (a box of ours may be giving the keyboard back right now).
pub(super) fn game_from_nobody() -> bool {
    let game = with(|s| if s.game_active || s.kept { s.game } else { 0 });
    if game == 0 || !unsafe { GetForegroundWindow() }.0.is_null() { return true }
    let given = unsafe { SetForegroundWindow(hwnd(game)) }.as_bool();
    if given { with(|s| s.asked_front = Some(Instant::now())) }
    log(format!("nobody had the front, so the game was asked back: SetForegroundWindow returned {given}"));
    given
}

pub(super) fn rescue() {
    log("rescue hotkey: clicks go back to the game");
    let_go();
}
/// It hung as [`watcher`] looked. Does it still, with something of the player's?
pub(super) fn hung() {
    if !lock(&BEAT).hangs() || !takes(unsafe { GetForegroundWindow() }.0 as isize) { return }
    log("the overlay hasn't answered for a second: clicks and keys go back to the game");
    let_go();
}
/// The game gets everything, whatever the overlay is at. Nothing here waits for it.
pub(super) fn let_go() {
    let waited = lock(&OPENING).let_go(since_start());
    all_is_back();
    if waited { not_opened(false) }
    overlay_window::ask(false, |o| o.through = true);
    // It may be what hangs: what follows would wait for the clicks to go through.
    overlay_window::nobody_waits();
    touched(with(|s| s.touch.rescue(clock())));
    stop_track();
    if !back_to_theirs() { focus_game() }
    overlay_window::out_of_the_way(with(|s| s.friends.clone()), overlay_window::SOON);
}
