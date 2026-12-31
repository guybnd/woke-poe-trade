//! The thread itself: its loop, what the others ask of it, and the keys as the keyboard tells them.
use super::*;

pub(super) fn run(titles: Vec<String>) {
    unsafe {
        let mut msg = MSG::default();
        // Makes the message queue exist before anyone posts to it.
        let _ = PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE);
        THREAD.store(GetCurrentThreadId(), Ordering::SeqCst);
        with(|s| s.titles = titles);
        for ev in [EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_DESKTOPSWITCH] {
            SetWinEventHook(ev, ev, None, Some(on_win_event), 0, 0, WINEVENT_OUTOFCONTEXT);
        }
        let (m, vk) = parse_keys(RESCUE).unwrap();
        if RegisterHotKey(None, RESCUE_ID, m, vk).is_err() { log(format!("rescue hotkey {RESCUE} is taken")) }
        // Tells this thread the moment the clipboard changes: a timer only ticks every 16 ms.
        let listener = CreateWindowExW(WINDOW_EX_STYLE(0), windows::core::w!("STATIC"), PCWSTR::null(), WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None);
        match listener {
            Ok(w) => {
                with(|s| s.listener = w.0 as isize);
                if let Err(e) = AddClipboardFormatListener(w) { log(format!("clipboard listener: {e}")) }
            }
            Err(e) => log(format!("listener window: {e}")),
        }
        let mut pc = Windows { start: Instant::now() };
        let mut actions = GameActions::default();
        // Ticks while something is on its way to the game or back, and how often.
        let (mut timer, mut every) = (0usize, None);
        let (mut watch_timer, mut watch_every) = (0usize, None);
        let mut find_timer = 0usize;
        woke_background::log::game_runs(false);
        find_game();
        wake();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            if gpui::wakes::on() { count_wake(&msg, [("game", find_timer), ("touch", watch_timer), ("actions", timer)]) }
            match msg.message {
                WM_CMD => {
                    loop {
                        let Some((c, at)) = CMDS.lock().anyway().pop_front() else { break };
                        command(c, at, &mut actions, &mut pc);
                    }
                }
                WM_HOTKEY => {
                    let id = msg.wParam.0 as i32;
                    let late = (ticks() as u32).wrapping_sub(msg.time);
                    if (SLOW.as_millis() as u32..60_000).contains(&late) { log(format!("slow: a hotkey is handled {late} ms after the press")) }
                    if HOTKEYS_ONLY.load(Ordering::Relaxed) { with(|s| { s.eaten.truncate(7); s.eaten.insert(0, ((msg.lParam.0 >> 16) as u16, msg.time)) }) }
                    if id == RESCUE_ID { rescue() }
                    else if id == ESCAPE_ID || id == SHIFT_ESCAPE_ID { actions.escaped(); escape_pressed() }
                    else if id == BARE_ID {
                        catch_up(msg.time, &mut actions, &mut pc);
                        // With Ctrl let go since, it was no press of the check's.
                        if with(|s| s.again.wants(false).0) && let Some(hk) = with(|s| s.check.clone()) {
                            log("the check's key again, with Ctrl held all along");
                            pressed(&hk, msg.time, &mut actions, &mut pc)
                        }
                        else if with(|s| s.again.is_lifted()) { bare_says(|| "it came as the overlay opened: it does nothing, and isn't the game's".into()) }
                    }
                    // Its Alt is held, and up for a copy. With the overlay about to open it does nothing, and isn't the game's.
                    else if id >= ALT_ID {
                        if let Some(hk) = with(|s| s.hotkeys.get((id % ALT_ID) as usize).filter(|_| s.game_active || s.kept).cloned()) {
                            pressed(&hk, msg.time, &mut actions, &mut pc);
                            log(format!("hotkey {}, its Alt up for a copy", hk.shortcut));
                        }
                    }
                    // The check is about to open: one more press does nothing, and isn't the game's.
                    else if id == AGAIN_ID {}
                    else if let Some(i) = TICK_IDS.iter().position(|t| *t == id) {
                        hotkey_ends_look(msg.time);
                        emit(Event::Ticks { best: i == 1 })
                    }
                    else if id == SITE_ID {
                        catch_up(msg.time, &mut actions, &mut pc);
                        // The overlay's thread shuts it, and may take a moment: one more press opens it again after that.
                        if own_hotkey_acts(false, msg.time) {
                            log("the overlay's key in a site");
                            if LEAVING.load(Ordering::SeqCst) || !with(|s| s.open) { own_key_pressed(msg.time) }
                            else if with(|s| if s.site_told { s.site_again = if s.site_again.is_some() { None } else { Some(msg.time) }; false } else { s.site_told = true; true }) { emit(Event::SiteKey) }
                        } else { own_ignored(false, msg.time) }
                    }
                    else if let Some(hk) = with(|s| s.hotkeys.get((id - FIRST_ID) as usize).cloned()) {
                        let hk = with_its_alt(hk);
                        pressed(&hk, msg.time, &mut actions, &mut pc);
                        log(format!("hotkey {}", hk.shortcut));
                    }
                }
                WM_FRONT => look_front(),
                WM_GONE => look_gone(),
                WM_KEYS => refused_again(),
                WM_HUNG => hung(),
                WM_OPENS => opens(msg.wParam.0 as u32),
                // The overlay was found hung, or is back: its places on the dock go or come with it.
                WM_THERE => touch_state(),
                WM_TIMER if with(|s| s.opens_timer != 0 && s.opens_timer == msg.wParam.0) => too_late(),
                // An item is here the moment the game wrote it; the timer ends a copy that never came.
                WM_CLIPBOARDUPDATE => {
                    let late = Duration::from_millis((ticks() as u32).wrapping_sub(msg.time).min(60_000) as u64);
                    let at = pc.now().saturating_sub(late);
                    catch_up(msg.time, &mut actions, &mut pc);
                    actions.written(at);
                    done(actions.tick(&mut pc))
                }
                WM_TIMER if timer != 0 && msg.wParam.0 == timer => {
                    done(actions.tick(&mut pc));
                    let now = since_start();
                    if with(|s| s.lifted.ctrl_due(now)) { ctrl_off() }
                }
                WM_TIMER if msg.wParam.0 == with(|s| s.unhook_timer) => {
                    end_unhook_timer();
                    // One more copy may be under way.
                    if with(|s| s.copy.is_none()) { unhook_keys() }
                }
                WM_TIMER if watch_timer != 0 && msg.wParam.0 == watch_timer => watch(),
                WM_TIMER if with(|s| s.peek_timer != 0 && s.peek_timer == msg.wParam.0) => peek_tick(),
                WM_TIMER if with(|s| s.escape_timer != 0 && s.escape_timer == msg.wParam.0) => escape_tick(),
                WM_INPUT => {
                    heard(&msg, &mut actions, &mut pc);
                    DispatchMessageW(&msg);
                }
                WM_TIMER if with(|s| s.snip_timer != 0 && s.snip_timer == msg.wParam.0) => snip_tick(),
                WM_TIMER if find_timer != 0 && msg.wParam.0 == find_timer => {
                    if with(|s| s.game) == 0 { find_game() }
                }
                _ => { let _ = TranslateMessage(&msg); DispatchMessageW(&msg); }
            }
            if !with(|s| s.game_active || s.kept) { actions.keys_unseen() }
            match (with(|s| s.game) == 0, find_timer) {
                (true, 0) => find_timer = SetTimer(None, TIMER_FIND, 2000, None),
                (false, t) if t != 0 => { let _ = KillTimer(None, std::mem::take(&mut find_timer)); }
                _ => {}
            }
            let watched = with(|s| s.touch.watch());
            if watched != watch_every {
                if watch_timer != 0 { let _ = KillTimer(None, std::mem::take(&mut watch_timer)); }
                if let Some(t) = watched { watch_timer = SetTimer(None, TIMER_WATCH, t, None) }
                watch_every = watched;
            }
            let next = actions.wait();
            if next != every {
                if timer != 0 { let _ = KillTimer(None, std::mem::take(&mut timer)); }
                if let Some(t) = next { timer = SetTimer(None, TIMER_ACTIONS, t.as_millis() as u32, None) }
                every = next;
            }
        }
    }
}

/// For `WOKE_WAKES`: which message it was, never what was in it.
fn count_wake(msg: &MSG, timers: [(&str, usize); 3]) {
    let what = match msg.message {
        WM_CMD => "command",
        WM_FRONT => "someone else in front",
        WM_OPENS => "the overlay opens",
        WM_GONE => "the game is gone",
        WM_KEYS => "a taken hotkey",
        WM_INPUT => "key or wheel",
        WM_HOTKEY => "hotkey",
        WM_CLIPBOARDUPDATE => "clipboard",
        WM_TIMER => return gpui::wakes::count(&format!("platform: timer {}", timers.iter().find(|t| t.1 == msg.wParam.0).map_or("other", |t| t.0))),
        m => return gpui::wakes::count(&format!("platform: message {m:#x}")),
    };
    gpui::wakes::count(&format!("platform: {what}"));
}

/// What came of the game's keys.
pub(super) fn done(list: Vec<Out>) {
    for o in list {
        match o {
            // The player went elsewhere during the copy: nothing of ours opens there.
            Out::Item(a, _) | Out::NoItem(a) if elsewhere() => log(format!("the item for {} is dropped: another program is in front", a.target)),
            Out::Item(a, text) => {
                stop_track();
                let came = came(if a.focus_overlay { open_overlay(true) } else { None });
                emit(Event::ItemText { target: a.target, focus_overlay: a.focus_overlay, text, at: a.at, pressed: a.pressed, came });
            }
            Out::NoItem(a) => {
                let held = clipboard::say_holder();
                emit(Event::ItemFailed { target: a.target, at: a.at, came: came(None), held });
            }
            Out::Lost(l) => {
                if l.busy { clipboard::say_holder(); }
                emit(Event::Lost(l));
            }
            Out::Line(number, sent) => emit(Event::Line { number, sent }),
            Out::Log(line) => log(line),
        }
    }
}

fn command(c: Cmd, at: u32, actions: &mut GameActions, pc: &mut Windows) {
    match c {
        // The game may have been found before the window was made: place it over the game now.
        Cmd::Overlay(h) => { with(|s| { s.overlay = h; s.rect = Rect::default() }); overlay_window::is(h); place(); }
        Cmd::Friend(w) => {
            with(|s| s.friends.push(w));
            on_foreground();
        }
        Cmd::Lift => {
            let (open, overlay, friends) = with(|s| (s.open, s.overlay, s.friends.clone()));
            let friends: Vec<isize> = friends.into_iter().filter(|w| unsafe { IsWindow(Some(hwnd(*w))) }.as_bool()).collect();
            if !open || overlay == 0 || friends.iter().all(|w| above::is_over(*w, overlay)) { return }
            // Once a second at most, if its thread takes its time.
            let now = ticks() as u32;
            if now.wrapping_sub(LIFTED.swap(now, Ordering::SeqCst)) > 1000 { log("a browser window lay under the overlay, and goes over it") }
            above::lift(&friends);
        }
        Cmd::Titles(titles) => {
            if with(|s| s.titles == titles) { return }
            let title = title_of(hwnd(with(|s| s.game)));
            let other = with(|s| s.game != 0) && !titles.contains(&title);
            with(|s| s.titles = titles);
            if other { game_gone() }
            if with(|s| s.game) == 0 { find_game() }
        }
        Cmd::Hotkeys(list) => {
            let picked = woke_settings::keys::pick(list);
            // Every save of the settings comes by here, also one right after a tool is left for the
            // game. A key pressed while they're all let go and taken again would be the game's.
            if with(|s| s.hotkeys == picked.keep) { return }
            unregister();
            ctrl_ended("other hotkeys");
            with(|s| s.lifted.forget(End::Taken));
            check_again();
            with(|s| s.hotkeys = picked.keep);
            for k in &picked.reserved { log(format!("hotkey {k} is the game's own, so it stays off")) }
            for k in &picked.clash { log(format!("hotkey {k} is on more than one action; only one works")) }
            if with(|s| s.game_active || s.kept) { register() }
        }
        Cmd::Show(on) => {
            // Said for the moment the overlay was shut, between two quick presses.
            if !on && with(|s| s.open && s.own_front.is_some_and(|front| quick::before(at, front.wrapping_add(500)))) { return }
            with(|s| s.show = on);
            place();
        }
        // Open already, and refused the front: only a click or a key of the player's asks for that again.
        Cmd::OpenOverlay { .. } if with(|s| s.kept) => {}
        Cmd::OpenOverlay { heard } => {
            if heard == lock(&OPENING).times() { open_overlay(false); } else { log("the overlay stays shut: the game got everything back since that was asked for") }
        }
        Cmd::OpenFromMenu => { ask_to_open(true, true); }
        Cmd::Front => {
            let fg = unsafe { GetForegroundWindow() }.0 as isize;
            if with(|s| s.open && s.friends.contains(&fg)) { force_foreground(hwnd(with(|s| s.overlay))); }
        }
        Cmd::FrontFrom(window) => {
            let fg = unsafe { GetForegroundWindow() }.0 as isize;
            if window != 0 && fg == window && with(|s| s.open) { force_foreground(hwnd(with(|s| s.overlay))); }
        }
        Cmd::FocusGame => {
            let again = with(|s| std::mem::take(&mut s.site_again));
            if with(|s| s.own_asked.is_some_and(|press| quick::outdated(at, press))) {
                log("back to the game was asked for before the overlay's key opened it: it stays");
                // Its thread thinks it shut.
                if with(|s| s.open) { emit(Event::Focus { game: false, overlay: true }) }
            }
            else {
                // Nothing to show for an item or a key: the overlay is on its way for it, and may lie over the game
                // already without the keyboard.
                let off = lock(&OPENING).called_off(BACK_FROM.load(Ordering::SeqCst));
                if off { nothing_opens(); log("nothing to show for that key: the overlay stays shut") }
                // Or Escape, right after the overlay's key.
                if !own_opening_ends() { focus_game_now() }
            }
            GOING.fetch_sub(1, Ordering::SeqCst);
            if let Some(at) = again { own_key_pressed(at) }
        }
        Cmd::OwnKey { repeats } => {
            catch_up(at, actions, pc);
            if own_acts(repeats, at) { log("the overlay's own key, pressed while the overlay came or went"); own_key_pressed(at) }
            else {
                own_ignored(repeats, at)
            }
        }
        Cmd::OwnKeyTook => { catch_up(at, actions, pc); own_acts(false, at); }
        Cmd::MouseAgain { slipped } => if with(|s| s.open) { catcher::mouse_again(slipped) },
        // Late, with the game in front again: its own hotkeys are on.
        Cmd::SiteKey(key) => { with(|s| s.site_key.held(key)); site_key() }
        Cmd::Sites(window, key) => { with(|s| s.site_key.sites(window, key)); site_key() }
        Cmd::TrackAlso(also) => with(|s| if let Some(t) = &mut s.track { t.also = also }),
        Cmd::Track { from, area, also, close_px, hold, rolls } => {
            mouse::ROLLS.store(rolls, Ordering::SeqCst);
            with(|s| s.track = Some(Track { from, area, also, close_px, hold }));
            hook_mouse();
        }
        Cmd::Zone(zone) => {
            let on = zone.is_some();
            // One that only changed its size keeps the mouse it has.
            with(|s| { s.in_zone &= on && s.zone.is_some(); s.zone = zone });
            if on { hook_mouse() } else { unhook_mouse() }
        }
        Cmd::StopTrack => stop_track(),
        Cmd::PcWoke => if let Some(h) = with(|s| s.mouse_hook.take()) {
            unsafe { let _ = UnhookWindowsHookEx(h); }
            hook_mouse();
            log("the PC was asleep: the mouse is listened to anew");
        },
        Cmd::HitAreas(list) => {
            let (at, down) = (mouse_at(), buttons_down());
            touched(with(|s| s.touch.areas(&list, at, &down, clock())));
        }
        Cmd::ShownWithoutFocus(on) => if with(|s| std::mem::replace(&mut s.quiet, on)) != on { place() },
        Cmd::AskKeyboard(id) => {
            touched(with(|s| s.touch.ask(id, clock())));
            // At once, unless a key is held.
            watch_keys();
        }
        Cmd::GiveBackKeyboard => { with(|s| s.touch.done(clock())); watch_keys() }
        Cmd::Line { what, idle, version, who } => {
            if !idle { shut_kept() }
            done(actions.asked(what, idle, version.as_deref(), who, pc))
        }
        Cmd::LogKeys(on) => { with(|s| { s.log_keys = on; s.keys_named = Default::default() }); hear_keys() }
        Cmd::TickKeys(keys) => { with(|s| s.tick_keys = keys); tick_keys() }
        Cmd::StashScroll(on) => { with(|s| s.stash_scroll = on); listen() }
        Cmd::RestoreClipboard(on) => actions.restore = on,
    }
}

/// A key, or the wheel with Ctrl held: wherever the player is.
pub(super) fn heard(msg: &MSG, actions: &mut GameActions, pc: &mut Windows) {
    let key = on_input(HRAWINPUT(msg.lParam.0 as *mut _));
    // For the tests: as if Windows told of a hotkey's press only as a hotkey.
    if let Some((vk, true, false, _)) = key && with(|s| s.eaten.iter().any(|e| e.0 == vk && e.1.abs_diff(msg.time) <= 16)) { return }
    if let Some((vk, down, false, _)) = key { with(|s| s.plays_on.key(vk, down, msg.time)); own_key_told(vk, down, msg.time, actions) }
    if let Some((vk, down, false, _)) = key { snip_key(vk, down) }
    if let Some((vk, down, ours, right)) = key.filter(|_| with(|s| s.log_keys)) {
        let line = format!("{} {}{}", key_for_log(vk, down, right), if down { "down" } else { "up" }, if ours { ", sent by the app" } else { "" });
        let fg = unsafe { GetForegroundWindow() }.0 as isize;
        // Not the sign-in window either: what is typed there is nobody's.
        emit(if ours || with(|s| fg != 0 && (fg == s.game || fg == s.overlay)) { Event::Key(line) } else { Event::KeyElsewhere(line) });
    }
    // In the overlay or another program the rest isn't about the game.
    if let Some((vk, down, ours, right)) = key.filter(|_| with(|s| s.game_active || s.kept)) {
        // It may be down since before the game had the keyboard.
        if down && unsafe { GetAsyncKeyState(VK_CONTROL.0 as i32) } < 0 { actions.ctrl_down() }
        actions.key(vk, down, ours, pc.now());
        if !down && !ours { actions.let_go(vk, msg.time) }
        if vk == VK_MENU.0 && !ours { touched(with(|s| s.touch.alt(down))) }
        if !ours && !with(|s| s.open) { peek_key(vk, down, right, msg.time) }
    }
}
/// What the keyboard told until `at` and nobody took yet: Windows hands out a hotkey and a word of ours before it.
pub(super) fn catch_up(at: u32, actions: &mut GameActions, pc: &mut Windows) {
    let mut msg = MSG::default();
    unsafe {
        while PeekMessageW(&mut msg, None, WM_INPUT, WM_INPUT, PM_NOREMOVE).as_bool() && quick::before(msg.time, at) && PeekMessageW(&mut msg, None, WM_INPUT, WM_INPUT, PM_REMOVE).as_bool() {
            heard(&msg, actions, pc);
            DispatchMessageW(&msg);
        }
    }
}
