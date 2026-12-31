//! Hotkeys: their names, taking them from Windows and giving them back, and what each does.
use super::*;

fn vk_of(k: &str) -> Option<u32> {
    Some(match k {
        "Space" => 0x20, "Enter" => 0x0D, "Tab" => 0x09, "Backspace" => 0x08, "Escape" => 0x1B, "PageUp" => 0x21,
        "PageDown" => 0x22, "End" => 0x23, "Home" => 0x24, "ArrowLeft" => 0x25, "ArrowUp" => 0x26, "ArrowRight" => 0x27,
        "ArrowDown" => 0x28, "Insert" => 0x2D, "Delete" => 0x2E, "Semicolon" => 0xBA, "Equal" => 0xBB, "Comma" => 0xBC,
        "Minus" => 0xBD, "Period" => 0xBE, "Slash" => 0xBF, "Backquote" => 0xC0, "BracketLeft" => 0xDB,
        "Backslash" => 0xDC, "BracketRight" => 0xDD, "Quote" => 0xDE, "CapsLock" => 0x14,
        "NumpadMultiply" => 0x6A, "NumpadAdd" => 0x6B, "NumpadSubtract" => 0x6D, "NumpadDecimal" => 0x6E, "NumpadDivide" => 0x6F,
        _ if k.len() == 1 && k.as_bytes()[0].is_ascii_alphanumeric() => k.as_bytes()[0].to_ascii_uppercase() as u32,
        _ => {
            if let Some(n) = k.strip_prefix("Numpad").and_then(|n| n.parse::<u32>().ok()).filter(|n| *n < 10) { return Some(0x60 + n) }
            let n = k.strip_prefix('F')?.parse::<u32>().ok().filter(|n| (1..=24).contains(n))?;
            0x6F + n
        }
    })
}

/// "key F5", or "a key" for one that types: no line ever holds its name.
pub(super) fn key_for_log(vk: u16, down: bool, extended: bool) -> String {
    use woke_desktop::typing::Mods;
    let held = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } < 0;
    let now = Mods { ctrl: held(VK_CONTROL), shift: held(VK_SHIFT), alt: held(VK_MENU) };
    let named = with(|s| {
        let hotkeys: Vec<(Mods, u16)> = s.hotkeys.iter().filter_map(|h| parse_keys(&h.shortcut)).map(|(m, vk)| (Mods { ctrl: m.contains(MOD_CONTROL), shift: m.contains(MOD_SHIFT), alt: m.contains(MOD_ALT) }, vk as u16)).collect();
        s.keys_named.named(vk, down, extended, now, &hotkeys)
    });
    if named { format!("key {}", name_of(vk as u32)) } else { "a key".into() }
}

/// The other way round, for the log.
fn name_of(vk: u32) -> String {
    const NAMED: [&str; 32] = ["Space", "Enter", "Tab", "Backspace", "Escape", "PageUp", "PageDown", "End", "Home", "ArrowLeft", "ArrowUp", "ArrowRight", "ArrowDown", "Insert", "Delete", "Semicolon", "Equal", "Comma",
        "Minus", "Period", "Slash", "Backquote", "BracketLeft", "Backslash", "BracketRight", "Quote", "CapsLock", "NumpadMultiply", "NumpadAdd", "NumpadSubtract", "NumpadDecimal", "NumpadDivide"];
    match vk {
        0x10 | 0xA0 | 0xA1 => "Shift".into(),
        0x11 | 0xA2 | 0xA3 => "Ctrl".into(),
        0x12 | 0xA4 | 0xA5 => "Alt".into(),
        0x30..=0x39 | 0x41..=0x5A => (vk as u8 as char).to_string(),
        0x60..=0x69 => format!("Numpad{}", vk - 0x60),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        _ => NAMED.iter().find(|n| vk_of(n) == Some(vk)).map_or_else(|| format!("{vk:#04x}"), |n| n.to_string()),
    }
}

/// The key that a key event is about, by the settings' name, what is held beside it aside: what it
/// types doesn't tell the keys of the number pad. "" for one the settings have no name for. And whether Shift is down.
pub fn key_now() -> Option<(String, bool)> {
    let name = Some(name_of(gpui_platform_windows::key_told()?.into())).filter(|n| !n.starts_with("0x")).unwrap_or_default();
    Some((name, unsafe { GetKeyState(VK_SHIFT.0.into()) } < 0))
}

/// "Ctrl + Alt + D" to what Windows takes. None: a key it can't use.
pub fn parse_keys(s: &str) -> Option<(HOT_KEY_MODIFIERS, u32)> {
    let (mut m, mut vk) = (MOD_NOREPEAT, None);
    for k in s.split(" + ") {
        match k {
            "Ctrl" => m |= MOD_CONTROL, "Shift" => m |= MOD_SHIFT, "Alt" => m |= MOD_ALT,
            k => vk = Some(vk_of(k)?),
        }
    }
    Some((m, vk?))
}

pub(super) fn site_key() {
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    // Nobody has it for a moment, on the way from one window to the next: whoever comes says it.
    if fg == 0 && with(|s| s.open) { return }
    // While the game's hotkeys are on, this one is among them: `unregister` comes back here.
    let new = with(|s| { let ours = !s.kept && s.registered == 0 && !s.own_registered && s.game != 0 && fg != 0 && fg != s.game && fg != s.overlay && s.friends.contains(&fg); s.site_key.turn(fg, ours) });
    let Some(key) = new else { return };
    unsafe { let _ = UnregisterHotKey(None, SITE_ID); }
    let Some((m, vk)) = key.as_deref().and_then(parse_keys) else { return };
    if unsafe { RegisterHotKey(None, SITE_ID, m, vk) }.is_err() {
        with(|s| s.site_key.refused());
        log(format!("{} doesn't work on a site: taken", key.unwrap_or_default()))
    }
}
/// Never twice: the second would find every key taken, by ourselves.
pub(super) fn register() {
    unregister();
    let keys: Vec<String> = with(|s| s.hotkeys.iter().map(|h| h.shortcut.clone()).collect());
    let mut failed = vec![];
    for (i, k) in keys.iter().enumerate() {
        let ok = parse_keys(k).is_some_and(|(m, vk)| unsafe { RegisterHotKey(None, FIRST_ID + i as i32, m, vk) }.is_ok());
        if !ok { failed.push(k.clone()) }
    }
    // The overlay's log names those that are refused.
    for k in with(|s| std::mem::replace(&mut s.refused, failed.clone())) { if !failed.contains(&k) && keys.contains(&k) { log(format!("hotkey {k} is free again, and ours")) } }
    with(|s| (s.registered, s.tries) = (keys.len(), 0));
    // After the player's own: one on the same key goes first.
    tick_keys();
    refused_later();
    // None too: the warning about a taken key goes once it is free, or another was picked.
    emit(Event::HotkeysFailed(failed));
}
/// Another program may give a key back a moment later, or never.
fn refused_later() {
    let (tries, refused) = with(|s| { s.tries += 1; (s.tries, s.refused.clone()) });
    // One that no key stands for never comes.
    watcher::keys_in(if refused.iter().any(|k| parse_keys(k).is_some()) { front::next_try(tries) } else { 0 });
}
/// Tries only those another program had, while ours are on.
pub(super) fn refused_again() {
    let (on, game, keys, refused) = with(|s| (s.registered > 0 && (s.game_active || s.kept), s.game, s.hotkeys.clone(), s.refused.clone()));
    if !on || refused.is_empty() { return }
    let (mut left, mut asked) = (refused.clone(), false);
    // The player may have left, and nobody told yet: then not now.
    if unsafe { GetForegroundWindow() }.0 as isize == game {
        for (i, k) in keys.iter().map(|h| &h.shortcut).enumerate().filter(|(_, k)| refused.contains(k)) {
            let Some((m, vk)) = parse_keys(k) else { continue };
            // Held down now it was pressed for that other program: ours begins with the next press.
            if unsafe { GetAsyncKeyState(vk as i32) } < 0 { continue }
            asked = true;
            if unsafe { RegisterHotKey(None, FIRST_ID + i as i32, m, vk) }.is_ok() {
                log(format!("hotkey {k} is free again, and ours"));
                left.retain(|l| l != k);
            }
        }
    }
    if left != refused {
        with(|s| s.refused = left.clone());
        emit(Event::HotkeysFailed(left));
    }
    // Not a try: the next one doesn't wait longer for it.
    if asked { refused_later() } else { watcher::keys_in(front::next_try(2)) }
}
/// The check's own keys, on only with the hotkeys and a check open.
pub(super) fn tick_keys() {
    let keys = with(|s| if s.registered > 0 { s.tick_keys.clone() } else { Default::default() });
    for (id, key) in TICK_IDS.into_iter().zip(keys) {
        unsafe { let _ = UnregisterHotKey(None, id); }
        let Some((m, vk)) = key.as_deref().and_then(parse_keys) else { continue };
        if unsafe { RegisterHotKey(None, id, m, vk) }.is_err() { log(format!("{} doesn't tick mods: taken", key.unwrap_or_default())) }
    }
}
pub(super) fn unregister() {
    watcher::keys_in(0);
    if with(|s| std::mem::take(&mut s.own_registered)) && let Some(i) = with(|s| s.own_place()) { unsafe { let _ = UnregisterHotKey(None, FIRST_ID + i as i32); } }
    for i in 0..with(|s| std::mem::take(&mut s.registered)) { unsafe { let _ = UnregisterHotKey(None, FIRST_ID + i as i32); } }
    tick_keys();
    // Until here that key was taken, by ourselves.
    site_key()
}

pub(super) fn key(vk: u16, down: bool) -> INPUT {
    let scan = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) } as u16;
    let mut flags = if down { KEYBD_EVENT_FLAGS::default() } else { KEYEVENTF_KEYUP };
    // Else they're the number pad's.
    if matches!(VIRTUAL_KEY(vk), VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT | VK_HOME | VK_END | VK_DELETE | VK_INSERT | VK_PRIOR | VK_NEXT | VK_DIVIDE | VK_RCONTROL | VK_RMENU) { flags |= KEYEVENTF_EXTENDEDKEY }
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT {
        wVk: VIRTUAL_KEY(vk), wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: OURS,
    } } }
}
/// False: not all of them got through. What did go down goes up again.
pub(super) fn send_keys(list: &[INPUT]) -> bool {
    if list.is_empty() { return true }
    let sent = timed("handing Windows our keys", || unsafe { SendInput(list, size_of::<INPUT>() as i32) }) as usize;
    if sent == list.len() { return true }
    let up: Vec<INPUT> = list[..sent.min(list.len())].iter().map(|i| unsafe { i.Anonymous.ki }).filter(|k| !k.dwFlags.contains(KEYEVENTF_KEYUP)).map(|k| key(k.wVk.0, false)).collect();
    if !up.is_empty() { unsafe { SendInput(&up, size_of::<INPUT>() as i32); } }
    false
}
fn mod_vk(k: &str) -> Option<u16> { match k { "Ctrl" => Some(0x11), "Shift" => Some(0x10), "Alt" => Some(0x12), _ => None } }

/// `at`: the hotkey's own time.
pub(super) fn pressed(hk: &Shortcut, at: u32, actions: &mut GameActions, pc: &mut Windows) {
    crate::updates::used();
    let at_press = Instant::now();
    let parts: Vec<&str> = hk.shortcut.split(" + ").collect();
    let main = parts.iter().find(|k| mod_vk(k).is_none()).and_then(|k| vk_of(k)).unwrap_or(0) as u16;
    let own = matches!(hk.action, Action::ToggleOverlay);
    if own { with(|s| s.check_at = None) }
    // Its key may have been let go right before, which Windows hands out after the hotkey.
    catch_up(at, actions, pc);
    if HEARS.load(Ordering::Relaxed) { actions.hears() }
    hotkey_ends_look(at);
    let repeats = actions.repeats(&hk.shortcut, main, at, ticks() as u32);
    if if own { !own_hotkey_acts(repeats, at) } else { repeats } {
        if own { own_ignored(repeats, at) }
        return
    }
    let keys: Vec<u16> = parts.iter().filter_map(|k| mod_vk(k).or(vk_of(k).map(|v| v as u16))).collect();
    let now = since_start();
    with(|s| { s.hotkey = (now, keys); s.plays_on.hotkey(main, at) });
    LAST_KEY.store(now.as_millis() as u64, Ordering::Relaxed);
    let copies = matches!(hk.action, Action::CopyItem { .. });
    // The Ctrl that is down is that of a copy under way.
    let ours = with(|s| s.lifted.has_ctrl());
    let ups = held::lets_go(&parts, hk.keep_mod_keys, copies, ours);
    let up: Vec<INPUT> = ups.iter().filter_map(|k| mod_vk(k).or(vk_of(k).map(|v| v as u16))).map(|v| key(v, false)).collect();
    // Alt among them: it isn't pressed again.
    if !hk.keep_mod_keys && !copies { with(|s| s.lifted.forget(End::Taken)); check_again() }
    send_keys(&up);
    if unsafe { GetAsyncKeyState(main as i32) } < 0 { actions.not_let_go(main) }
    if matches!(hk.action, Action::PasteInChat { .. } | Action::StashSearch { .. }) { shut_kept() }
    match hk.action.clone() {
        Action::PasteInChat { text, send } => done(actions.pressed(What::Chat { text, send }, pc)),
        Action::StashSearch { text } => done(actions.pressed(What::Stash(text), pc)),
        Action::ToggleOverlay => own_key_pressed(at),
        Action::TriggerEvent { target, focus_overlay } => {
            let focus_overlay = focus_overlay == Some(true);
            if focus_overlay { with(|s| s.check_at = Some(at)) }
            let came = came(if focus_overlay { stop_track(); open_overlay(true) } else { None });
            emit(Event::Trigger { target, focus_overlay, came });
        }
        Action::CopyItem { target, focus_overlay } => {
            let focus_overlay = focus_overlay == Some(true);
            let kept = hk.keep_mod_keys && focus_overlay && target == woke_settings::keys::PRICE_CHECK && hk.shortcut.starts_with("Ctrl + ");
            with(|s| s.ctrl_kept = kept);
            if focus_overlay || target == woke_settings::keys::PRICE_CHECK {
                // With the same time nothing tells which of the two came first. Said for each one near, so that a check
                // that opens in spite of an Escape, with no line about it, means that Windows never told of that key.
                let before = with(|s| { s.check_at = Some(at); s.escape_at }).map(|e| at.wrapping_sub(e)).filter(|ms| *ms <= 100);
                if let Some(ms) = before { log(format!("Escape {ms} ms before the check's key by Windows' clock: taken for the earlier one")) }
            }
            // Taken under the one before: that goes first.
            if focus_overlay && !with(|s| s.check.as_ref() == Some(hk)) { ctrl_ended("another check's key"); check_again(); with(|s| s.check = Some(hk.clone())) }
            let mut pt = POINT::default();
            unsafe { let _ = GetCursorPos(&mut pt); }
            let held = |k: &str| (hk.keep_mod_keys || k == "Alt") && parts.contains(&k);
            with(|s| s.alt_by = Some(hk.clone()));
            let ask = Ask { target, focus_overlay, at: (pt.x, pt.y), pressed: at_press };
            // It goes into the log at the copy's end, so that it's said there for each of its keys.
            let right = unsafe { GetAsyncKeyState(VK_RMENU.0 as i32) } < 0;
            // Handled late, it may have been pressed while the copy before was under way.
            let late = Duration::from_millis((ticks() as u32).wrapping_sub(at).min(60_000) as u64);
            if let Some(told) = actions.too_late(&ask, late, pc.now()) {
                log(format!("hotkey {} belongs to the copy that just ended: handled {} ms late", hk.shortcut, late.as_millis()));
                return done(told)
            }
            let before = with(|s| s.copy.take());
            if before.is_none() { with(|s| s.lifted.begins()) }
            with(|s| s.copy = Some(match before.clone() { Some((keys, from, was)) => (format!("{keys}, {}", hk.shortcut), from, was || right), None => (hk.shortcut.clone(), at_press, right) }));
            actions.press_late = late;
            if !actions.copy(ask, held("Ctrl"), held("Alt"), pc) {
                with(|s| s.copy = before);
                log("no item copied: the game doesn't have the keyboard")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Every key the settings can hold is one Windows takes.
    #[test]
    fn todays_default_keys_all_register() {
        for game in [woke_settings::Game::Poe1, woke_settings::Game::Poe2] {
            let s = woke_settings::Settings::new(game, woke_settings::Book::of(game).default.clone());
            let keys = s.shortcuts();
            assert!(keys.len() > 5);
            for k in keys { assert!(parse_keys(&k.shortcut).is_some(), "{}", k.shortcut) }
        }
    }
    #[test]
    fn hotkeys_read_as_today_writes_them() {
        assert_eq!(parse_keys("Ctrl + Alt + D"), Some((MOD_NOREPEAT | MOD_CONTROL | MOD_ALT, 0x44)));
        assert_eq!(parse_keys("Shift + Space"), Some((MOD_NOREPEAT | MOD_SHIFT, 0x20)));
        assert_eq!(parse_keys("F5"), Some((MOD_NOREPEAT, 0x74)));
        for k in ["CapsLock", "NumpadAdd", "NumpadSubtract", "NumpadMultiply", "NumpadDivide", "NumpadDecimal", "Numpad5"] { assert_eq!(parse_keys(k).map(|(_, vk)| name_of(vk)).as_deref(), Some(k)) }
        assert_eq!(parse_keys("Ctrl + Nope"), None);
        assert_eq!(parse_keys("Ctrl"), None);
    }
}
