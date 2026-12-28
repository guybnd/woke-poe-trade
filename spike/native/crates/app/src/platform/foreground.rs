//! Who is in front now, and what follows from it.
use super::*;

pub(super) fn game_gone() {
    watcher::stop();
    woke_background::log::game_runs(false);
    crate::admin::game(0);
    with(|s| s.snip.back());
    if lock(&OPENING).end() { not_opened(false) }
    overlay_window::ask(false, |o| o.through = true);
    nobody_yet_over();
    ctrl_off();
    with(|s| { s.lifted.forget(End::Away); s.escape.let_go(); (s.site_told, s.site_again) = (false, None); s.game = 0; s.game_active = false; s.open = false; s.kept = false; s.typing = false; s.rect = Rect::default() });
    escape_as_kept();
    stop_track();
    unregister();
    listen();
    place();
    emit(Event::GameGone);
    // An event brings no message: without one nothing starts to look for the next game.
    wake();
}

pub(super) fn on_foreground() {
    let _taken_in = TakenIn::new();
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    watcher::seen(fg);
    let (game, overlay, was_game, was_open) = with(|s| (s.game, s.overlay, s.game_active, s.open));
    let is_game = game != 0 && fg == game;
    let mut friends = with(|s| s.friends.clone());
    friends.retain(|w| unsafe { IsWindow(Some(hwnd(*w))) }.as_bool());
    with(|s| s.friends = friends.clone());
    let is_overlay = overlay != 0 && fg == overlay || friends.contains(&fg);
    if fg != 0 { nobody_yet_over() }
    let slow = SLOW_FRONT.load(Ordering::Relaxed);
    if slow > 0 { std::thread::sleep(Duration::from_millis(slow as u64)) }
    if fg == overlay && fg != 0 {
        let last = LAST_FRONT.load(Ordering::SeqCst);
        if MAY_COME_LATE.swap(false, Ordering::SeqCst) && !was_open && last != 0 && !with(|s| s.touch.typing()) {
            log("the overlay came to the front long after it was asked for: it stays shut");
            // Refused, or closed since: then it is open, as in front it must not be unseen.
            if force_foreground(hwnd(last)) { return }
            // That took a moment, and the player may have gone on.
            if unsafe { GetForegroundWindow() }.0 as isize != fg { return on_foreground() }
        }
    } else if fg != 0 && !is_overlay { LAST_FRONT.store(fg, Ordering::SeqCst) }
    // It was to be ready for the game, and the player went elsewhere.
    if fg != 0 && !is_game && !is_overlay && with(|s| s.own_registered) { unregister() }
    // Before all that returns here: a snipping tool has an Escape of its own.
    if fg != 0 && !is_game { with(|s| s.escape.let_go()) }
    // On the lock screen, say: Ctrl may be let go there unheard, and D is the game's again after it. A click on a check
    // without the keyboard only gives it that.
    if !is_game && with(|s| s.kept) {
        if !is_overlay && fg != 0 { ctrl_ended("another program over a check without the keyboard") }
        with(|s| s.lifted.forget(End::Away));
    }
    if fg == 0 { with_nobody() }
    if is_game && with(|s| std::mem::take(&mut s.ctrl_owed)) && unsafe { GetAsyncKeyState(VK_CONTROL.0 as i32) } >= 0 { send_keys(&[key(0x11, false)]); }
    // Nothing of a copy stays down in another window, and Alt isn't pressed again there.
    if fg != 0 && !is_game {
        ctrl_off();
        if !is_overlay { with(|s| s.lifted.forget(End::Away)); ctrl_ended("another program in front") }
    }
    escape_as_kept();
    // From one of ours to another nothing below changes. And with the game in front it goes before the game's own come.
    site_key();
    if snipping(is_game, is_overlay, was_game, was_open || with(|s| s.typing)) { return }
    used(fg);
    if fg != 0 && !is_game && !is_overlay && process_of(hwnd(fg)) != std::process::id() && lock(&OPENING).left() { not_opened(false) }
    let minimised = unsafe { IsIconic(hwnd(game)) }.as_bool();
    let (was, now) = with(|s| (
        front::Seen { game: was_game, open: was_open, kept: s.kept, typing: s.typing },
        keyboard::Moment {
            front: if fg == 0 { front::Front::Nobody } else if is_game { front::Front::Game } else if is_overlay { front::Front::Ours } else { front::Front::Other },
            overlay: fg == overlay,
            boxed: s.touch.typing(),
            asked: s.asked_front.is_some(),
            coming: COMES.load(Ordering::SeqCst) || LEAVING.load(Ordering::SeqCst),
            minimised,
        },
    ));
    let turn = keyboard::turn(was, now);
    // The game's hotkeys stay on, the way back with nobody in front: see `game_from_nobody`.
    let Some(is) = turn else { return place() };
    if was.kept { with(|s| s.kept = false); if !is_game { unregister() } }
    escape_as_kept();
    // The overlay covers the whole game: in front, it would take their clicks. It may still be on its
    // way up: then `Cmd::Lift` follows.
    if fg == overlay {
        above::lift(&friends);
    }
    let (open, was_typing) = (is.open, was.typing);
    with(|s| s.typing = is.typing);
    if is == (front::Seen { kept: false, ..was }) { return place() }
    with(|s| { s.game_active = is_game; s.open = open });
    // By a click on a window of ours beside it, with no opening of its own.
    if open && !was_open { *lock(&OPENED) = Some(Instant::now()); with(|s| s.before.opens(was_game || was_typing)) }
    if was_open != open {
        click_through(!open);
        // A tool's window whose own thread is stuck doesn't hear that it is to go, and would lie over the game.
        if !open && !friends.is_empty() { overlay_window::out_of_the_way(friends, overlay_window::LATER) }
        // Windows may have told of the next one while that waited: the rest was done for it.
        if with(|s| (s.game_active, s.open)) != (is_game, open) {
            // But for the hotkeys: it took them for those of the one before.
            let (wants, has) = with(|s| (s.game_active || s.kept, s.registered > 0));
            if wants != has { if wants { register() } else { unregister() } }
            return
        }
    }
    // Asked by us, there is a line of who did it before this one.
    if was_open && !open && !with(|s| s.asked_front).is_some_and(|t| t.elapsed() < COMING) { log(format!("the overlay lost the front unasked, to {}", if is_game { "the game" } else if fg == 0 { "nobody" } else { "another program" })) }
    if !open { with(|s| (s.site_told, s.site_again) = (false, None)); site_key() }
    if is_game != was_game { if is_game { register() } else { unregister() } }
    // The Alt of the key that opened it may be held still.
    check_again();
    if is_game != was_game || open != was_open { listen() }
    if !is_game && !is_overlay { stop_track() }
    place();
    // Which window took the keyboard, and when, is what tells why a hotkey wasn't heard.
    log(format!("another one in front: {}", in_front()));
    if keyboard::is_told(was, is) { emit(Event::Focus { game: is_game, overlay: open }) }
}
