//! Our Ctrl + C: the player's own keys during it, and after.
use super::*;

/// Ctrl+C. A held Ctrl isn't pressed again, and a held Alt is let go. Both are put right by [`copy_ends`]: the game may
/// look at the keys only a while after they were sent.
pub(super) fn copy_keys(ctrl_held: bool, alt_held: bool) {
    // The hotkey's text says which were held; a quick player has let go by now. Pressing Alt again
    // would leave it stuck, and C without Ctrl is a key of the game's.
    let down = |vk: u16| unsafe { GetAsyncKeyState(vk as i32) } < 0;
    // First, so that no key goes up between the look at it and the hook.
    let ctrl_held = ctrl_held && down(0x11);
    if alt_held || !ctrl_held { hook_keys() }
    let (alt_is_up, copy_has_ctrl) = with(|s| (s.lifted.is_up(), s.lifted.has_ctrl()));
    let copying = Copying::of(held::Before { ctrl: ctrl_held, alt: alt_held, left_alt: down(VK_LMENU.0), right_alt: down(VK_RMENU.0), alt_is_up, copy_has_ctrl });
    let Copying { lift, press } = copying;
    // Without the hook nobody lets go of it before the player's next key.
    let stays = press && with(|s| s.key_hook.is_some());
    // The mouse too: a click beside it would be a Ctrl + click, which moves an item.
    // From here a key of the player's that comes by counts as among ours.
    with(|s| s.lifted.sends());
    if stays { let now = since_start(); with(|s| s.lifted.ctrl_down(now)); hook_mouse() }
    if lift { with(|s| s.lifted.alt_up()) }
    // The keys beside Alt are ours before it goes up.
    check_again();
    let vk = |k| match k { held::Key::LeftAlt => VK_LMENU.0, held::Key::Ctrl => 0x11, held::Key::C => b'C' as u16 };
    let k: Vec<INPUT> = copying.keys(stays).into_iter().map(|(k, down)| key(vk(k), down)).collect();
    let sent = send_keys(&k);
    // A key of the player's came by among ours, and Ctrl was let go of before ours was down.
    if with(|s| s.lifted.sent()) { send_keys(&[key(0x11, false)]); }
    if !sent && press { with(|s| s.lifted.ctrl_theirs()) }
    // It counts from here: Windows may have taken a while over the keys. A copy during the one before has its own time.
    else if with(|s| s.lifted.has_ctrl()) { let now = since_start(); with(|s| s.lifted.ctrl_down(now)) }
    // It didn't go up: a game that runs as administrator takes no keys of ours, and nobody would hear the player let go.
    if lift && (!sent || down(VK_LMENU.0)) { with(|s| s.lifted.forget(End::Refused)) }
    check_again();
}
/// The item is here, or won't come. `changed`: the clipboard did, after so long. `opens`: the overlay does now.
pub(super) fn copy_ends(changed: Option<Duration>, item: bool, opens: bool) {
    let playing = { let fg = unsafe { GetForegroundWindow() }.0 as isize; with(|s| fg != 0 && fg == s.game) };
    let (ctrl, end) = with(|s| (s.lifted.ctrl_ends(), s.lifted.ends(playing, opens)));
    let mut k = vec![];
    if ctrl { k.push(key(0x11, false)); with(|s| s.ctrl_owed = !playing) }
    if end == End::Press { k.push(key(VK_LMENU.0, true)) }
    send_keys(&k);
    unhook_mouse();
    // The keys beside Alt are the game's again only now that it's down.
    check_again();
    // Our press has come by, or takes a moment.
    if with(|s| s.key_hook.is_some()) && (end == End::Opens || !with(|s| s.lifted.listens())) { unhook_keys() }
    else if with(|s| s.key_hook.is_some()) {
        end_unhook_timer();
        let t = unsafe { SetTimer(None, TIMER_UNHOOK, 1000, None) };
        with(|s| s.unhook_timer = t);
    }
    if let Some((keys, _, right)) = with(|s| s.copy.take()) {
        let came = match changed { Some(t) => format!("the clipboard changed after {} ms{}", t.as_millis(), if item { "" } else { " and holds no item" }), None => "the clipboard didn't change".into() };
        log(format!("item key {keys}: {}, right Alt was {}, {came}", end.say(), if right { "down" } else { "up" }));
    }
}
/// The Ctrl of a copy goes up.
pub(super) fn ctrl_off() {
    if !with(|s| s.lifted.ctrl_ends()) { return }
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    with(|s| s.ctrl_owed = fg != s.game);
    send_keys(&[key(0x11, false)]);
    check_again();
}
fn hook_keys() {
    end_unhook_timer();
    if with(|s| s.key_hook.is_some()) { return }
    let h = timed("listening to the keys", || unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), None, 0) }).ok();
    with(|s| s.key_hook = h);
}
pub(super) fn unhook_keys() {
    end_unhook_timer();
    if let Some(h) = with(|s| s.key_hook.take()) { unsafe { let _ = UnhookWindowsHookEx(h); } }
}
pub(super) fn end_unhook_timer() {
    let t = with(|s| std::mem::take(&mut s.unhook_timer));
    if t != 0 { unsafe { let _ = KillTimer(None, t); } }
}

/// Only during a copy that changed the player's keys: it hears of each before the game does, and keeps none.
unsafe extern "system" fn on_key(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code >= 0 {
        let k = unsafe { &*(lp.0 as *const KBDLLHOOKSTRUCT) };
        Came::Key { vk: k.vkCode as u16, down: matches!(wp.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN), ours: k.dwExtraInfo == OURS }.take()
    }
    unsafe { CallNextHookEx(None, code, wp, lp) }
}
pub(super) fn key_in_copy(vk: u16, down: bool, ours: bool) {
    if vk == VK_LMENU.0 {
        // Our own press turning up after the player's release: Alt has to go up again, or it would stay stuck down.
        if with(|s| s.lifted.alt(down, ours)) { send_keys(&[key(VK_LMENU.0, false)]); }
        if !ours { check_again() }
    } else if !ours && down {
        // The player's own Ctrl from here on. And any other key goes to the game without ours.
        if vk == VK_LCONTROL.0 { with(|s| s.lifted.ctrl_theirs()) }
        else if ![VK_RCONTROL, VK_LSHIFT, VK_RSHIFT, VK_RMENU].iter().any(|m| m.0 == vk) && !taken_with_ctrl(vk) { ctrl_off() }
    } else if !ours && vk == VK_LCONTROL.0 { with(|s| s.lifted.ctrl_let_go()) }
}
