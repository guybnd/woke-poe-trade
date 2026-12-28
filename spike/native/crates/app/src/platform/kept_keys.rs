//! Escape and the check's key while the overlay lies over the game, and the hotkeys with Alt during a copy.
use super::*;

/// Escape is ours only while the overlay lies over the game without the keyboard, and till that press is over: held
/// for longer it would open the game's menu.
#[track_caller]
pub(super) fn escape_as_kept() {
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    let (wants, on) = with(|s| { let kept = s.kept && (fg == s.game || fg == 0); s.escape.kept(kept); s.again.kept(kept); (s.escape.wants(), s.escape_on) });
    check_again();
    if wants == on { return }
    let mut on = false;
    for (id, held) in [(ESCAPE_ID, HOT_KEY_MODIFIERS(0)), (SHIFT_ESCAPE_ID, MOD_SHIFT)] {
        if !wants { unsafe { let _ = UnregisterHotKey(None, id); } continue }
        match unsafe { RegisterHotKey(None, id, held | MOD_NOREPEAT, VK_ESCAPE.0 as u32) } {
            Ok(()) => on = true,
            Err(e) => log(format!("Escape can't be taken: {e}")),
        }
    }
    with(|s| s.escape_on = on);
}
/// The player holds the Ctrl of the check's key, or the Alt of an item's, and Windows counts it as up.
static CTRL_LIFTED: AtomicBool = AtomicBool::new(false);
/// A letter then is the check's key once more, and nothing typed.
pub fn ctrl_lifted() -> bool { CTRL_LIFTED.load(Ordering::SeqCst) }
/// For examples/acts.rs: the log tells of each step of the check's key alone, as with the keys logged.
pub static BARE_TOLD: AtomicBool = AtomicBool::new(false);
/// One in many second presses reaches the game, and only the order of these tells why. Never of a key in another program.
pub(super) fn bare_says(what: impl FnOnce() -> String) {
    let ms = since_key().as_millis();
    if ms > 3000 || !with(|s| (s.log_keys || BARE_TOLD.load(Ordering::Relaxed)) && (s.game_active || s.open)) { return }
    log(format!("the check's key alone, {ms} ms after the hotkey: {}", what()))
}
/// The player let go of the check's Ctrl, pressed it anew, or may have without a word.
pub(super) fn ctrl_ended(by: &str) {
    let was = with(|s| { let was = s.again.is_lifted(); s.again.ctrl(); was });
    bare_says(|| format!("Ctrl is the player's again by {by}{}", if was { "" } else { ", as before" }))
}
/// The check's key for as long as [`front::Again`] says, and back in the game while that Ctrl is still held.
#[track_caller]
pub(super) fn check_again() {
    let by = std::panic::Location::caller().line();
    CTRL_LIFTED.store(with(|s| s.again.is_lifted() || s.lifted.is_up()), Ordering::SeqCst);
    alt_keys();
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    let leaving = LEAVING.load(Ordering::SeqCst);
    let (on, keys) = with(|s| {
        s.again.game(s.game != 0 && (fg == s.game || fg == 0 && (s.game_active || leaving)));
        (s.again_on, s.check.as_ref().and_then(|c| parse_keys(&c.shortcut)))
    });
    let Some((held, vk)) = keys else { return };
    let wants = with(|s| s.again.wants(s.hotkeys.iter().any(|h| parse_keys(&h.shortcut) == Some((MOD_NOREPEAT, vk)))));
    let one = |id: i32, held: HOT_KEY_MODIFIERS, wants: bool, on: bool| {
        if wants == on { return on }
        let done = unsafe { if wants { RegisterHotKey(None, id, held | MOD_NOREPEAT, vk) } else { UnregisterHotKey(None, id) } };
        let which = if id == BARE_ID { "it" } else { "the one with Ctrl" };
        bare_says(|| format!("{which} is {}, by line {by}, in front {fg:#x}{}", if wants { "taken" } else { "given back" }, done.as_ref().map_or_else(|e| format!(", refused: {e}"), |_| String::new())));
        // With its Ctrl it can't be beside the hotkey itself, and is tried once more.
        if let Err(e) = &done && wants && id == BARE_ID { log(format!("the check's key alone can't be taken: {e}")) }
        wants && done.is_ok()
    };
    let on = (one(BARE_ID, HOT_KEY_MODIFIERS(0), wants.0, on.0), one(AGAIN_ID, held, wants.1, on.1));
    with(|s| s.again_on = on);
}
/// The Alt the player holds, also while it's up for a copy.
pub(super) fn alt_down() -> bool { with(|s| s.lifted.is_up()) || unsafe { GetAsyncKeyState(VK_MENU.0 as i32) < 0 } }
/// The hotkeys with Alt in them, without it, for as long as the player holds an Alt that is up: a plain F is a skill or a flask.
fn alt_keys() {
    let (wants, ctrl, on) = with(|s| (s.lifted.is_up() && (s.game_active || s.kept || s.again.wants(false).1), s.lifted.has_ctrl(), !s.alt_on.is_empty()));
    if wants == on && (!on || with(|s| s.alt_with_ctrl) == ctrl) { return }
    for (id, ..) in with(|s| std::mem::take(&mut s.alt_on)) { unsafe { let _ = UnregisterHotKey(None, id); } }
    if !wants { return }
    let (keys, by) = with(|s| (s.hotkeys.clone(), s.alt_by.clone()));
    let mut on = vec![];
    let read: Vec<_> = keys.iter().map(|h| parse_keys(&h.shortcut)).collect();
    let all: Vec<held::Hotkey> = keys.iter().zip(&read).map(|(h, k)| {
        // One Windows can't take has no Alt either, and is passed over.
        let (m, vk) = k.unwrap_or_default();
        held::Hotkey { mods: held::Mods { ctrl: m.contains(MOD_CONTROL), shift: m.contains(MOD_SHIFT), alt: m.contains(MOD_ALT) }, c: vk == b'C' as u32, last: by.as_ref() == Some(h), keeps: h.keep_mod_keys }
    }).collect();
    let taken = held::without_alt(&all, ctrl);
    for t in taken {
        let Some((_, vk)) = read[t.i] else { continue };
        let mut m = MOD_NOREPEAT;
        if t.mods.ctrl { m |= MOD_CONTROL }
        if t.mods.shift { m |= MOD_SHIFT }
        let id = if t.our_ctrl { CTRL_ALT_ID } else { ALT_ID } + t.i as i32;
        // One taken by another of ours: see `with_its_alt`.
        if unsafe { RegisterHotKey(None, id, m, vk) }.is_ok() { on.push((id, vk as u16, t.mods.shift)) }
    }
    with(|s| (s.alt_on, s.alt_with_ctrl) = (on, ctrl));
}
/// This key is one of those, with what else is held: our Ctrl beside it does no harm.
pub(super) fn taken_with_ctrl(vk: u16) -> bool {
    let shift = unsafe { GetAsyncKeyState(VK_SHIFT.0 as i32) < 0 };
    with(|s| s.alt_on.iter().any(|k| k.0 >= CTRL_ALT_ID && (k.1, k.2) == (vk, shift)))
}
/// A hotkey that came while Alt is held and up: the one with Alt, if there is one.
pub(super) fn with_its_alt(hk: Shortcut) -> Shortcut {
    if !with(|s| s.lifted.is_up()) { return hk }
    let Some((m, vk)) = parse_keys(&hk.shortcut) else { return hk };
    let all = with(|s| s.hotkeys.clone());
    all.into_iter().find(|h| parse_keys(&h.shortcut) == Some((m | MOD_ALT, vk))).unwrap_or(hk)
}
pub(super) fn escape_pressed() {
    if !with(|s| s.escape.pressed()) {
        // It got the front between the press and here: Windows had taken the key from both by then.
        if with(|s| s.open && !s.kept && !s.escape.wants()) { log("Escape, as the overlay got the keyboard: it shuts"); stop_track(); focus_game_now() }
        return
    }
    log("Escape: the overlay without the keyboard shuts, and the game doesn't get it");
    // What the overlay is still at for this one doesn't open it again.
    let waited = lock(&OPENING).let_go(since_start());
    all_is_back();
    if waited { not_opened(false) }
    let t = unsafe { SetTimer(None, TIMER_ESCAPE, 50, None) };
    let old = with(|s| std::mem::replace(&mut s.escape_timer, t));
    if old != 0 && old != t { let _ = unsafe { KillTimer(None, old) }; }
    stop_track();
    focus_game();
}
/// Its end may not be told: let go at Windows' own screens, or in a game that runs as administrator.
pub(super) fn escape_tick() {
    if unsafe { GetAsyncKeyState(VK_ESCAPE.0 as i32) } < 0 && with(|s| s.escape_on) { return }
    let _ = unsafe { KillTimer(None, with(|s| std::mem::take(&mut s.escape_timer))) };
    // The keyboard tells it first, as a rule.
    if with(|s| s.escape.is_held()) { log("Escape counts as up for Windows, and the keyboard told of no let-go: the next is the game's") }
    with(|s| s.escape.let_go());
    escape_as_kept();
}
/// Lines end with an Escape of the app's own, which is the game's. One that waited is typed over an overlay that
/// opened since: that shuts, as for a line just asked for.
/// True: something was done about it, which may have taken a while.
pub(super) fn escape_is_the_games() -> bool {
    if !with(|s| s.escape_on) { return false }
    shut_kept();
    with(|s| s.escape.let_go());
    escape_as_kept();
    true
}
