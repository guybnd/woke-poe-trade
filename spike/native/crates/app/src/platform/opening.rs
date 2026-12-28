//! The overlay opens, or doesn't: each step of it.
use super::*;

/// The player may have gone to another program since they asked for it. `again`: by a key, see [`Opening::ask`].
pub(super) fn open_overlay(again: bool) -> Option<u32> {
    if elsewhere() { log(format!("the overlay stays shut: {}", in_front())); return None }
    ask_to_open(again, false)
}
/// The overlay opens in [`opens`], once its thread has said that it's there: it gets the mouse from the thread
/// that asks, and the front here. Until then the game has all of it, and its keys work. Some: the opening's number.
pub(super) fn ask_to_open(again: bool, anywhere: bool) -> Option<u32> {
    let (ov, open) = with(|s| (s.overlay, s.open && !s.kept));
    if ov == 0 || open { return None }
    let new = again || !lock(&OPENING).waits();
    let n = lock(&OPENING).ask(again, anywhere, since_start());
    if new {
        let now = since_start();
        with(|s| { s.own_opens = false; s.opening = (now, s.check_at.filter(|_| again && !anywhere)) });
        end_opens_timer();
        let t = unsafe { SetTimer(None, TIMER_OPENS, answers::LATE.as_millis() as u32 + 20, None) };
        with(|s| s.opens_timer = t);
        overlay_window::ask(false, |o| { o.through = false; o.opens = n });
    }
    Some(n)
}
fn end_opens_timer() {
    let old = with(|s| std::mem::take(&mut s.opens_timer));
    if old != 0 { let _ = unsafe { KillTimer(None, old) }; }
}
/// The overlay's thread has answered.
pub(super) fn opens(n: u32) {
    let Some(anywhere) = lock(&OPENING).answered(n, since_start()) else { return };
    end_opens_timer();
    overlay_window::settled();
    if !anywhere && elsewhere() {
        log(format!("the overlay stays shut: {}", in_front()));
        return not_opened(false)
    }
    open_now()
}
pub(super) fn too_late() {
    if !lock(&OPENING).late(since_start()) { return }
    all_is_back();
    log(format!("the overlay didn't answer within {} ms: it stays shut, and the game keeps its keys and clicks", answers::LATE.as_millis()));
    not_opened(true);
    stop_track();
}
/// The same where the overlay's thread said so itself: it knows, and may be at the next key's item by now. True: the
/// overlay takes no clicks from here on.
pub(super) fn nothing_opens() -> bool {
    end_opens_timer();
    let through = !with(|s| s.open);
    overlay_window::ask(false, |o| { o.through = through; o.opens = 0 });
    through
}
/// An opening is over without one: nothing of it stays, nor comes later.
pub(super) fn not_opened(late: bool) {
    let through = nothing_opens();
    if late { overlay_window::nobody_waits() }
    // It answered, was given the mouse, and hung right then.
    if through && overlay_window::takes_clicks() { overlay_window::out_of_the_way(with(|s| s.friends.clone()), overlay_window::SOON) }
    emit(Event::NotOpened { late });
}
/// For examples/acts.rs: Windows refuses the overlay the front from now on, or no longer.
pub static REFUSES: AtomicBool = AtomicBool::new(false);
/// Or only the ordinary way.
pub static REFUSES_PLAIN: AtomicBool = AtomicBool::new(false);
/// See `heard`.
pub static HOTKEYS_ONLY: AtomicBool = AtomicBool::new(false);
fn open_now() {
    let (ov, open) = with(|s| (s.overlay, s.open));
    if ov == 0 || open && !with(|s| s.kept) { return }
    if !open { KNOWS_AT.store(0, Ordering::SeqCst) }
    // Not by who is in front: with the menu by the clock that is a window of ours.
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    with(|s| { let played = s.game_active || s.kept || s.typing || s.game != 0 && s.game == fg; s.before.opens(played) });
    // The bare key is ours before Ctrl goes up, so that one more press isn't the game's.
    let kept = with(|s| std::mem::take(&mut s.ctrl_kept));
    // Late, over a player who plays on: shown, and the keys stay the game's, that Ctrl too.
    let late = since_start().saturating_sub(with(|s| s.opening.0));
    let plays_on = with(|s| s.opening.1.is_some_and(|key| s.plays_on.since(key, late)));
    if plays_on { log(format!("the overlay comes {} ms late, and another key was pressed since: the game keeps the keyboard", late.as_millis())) }
    let lifts = kept && !plays_on && unsafe { GetAsyncKeyState(VK_CONTROL.0 as i32) } < 0;
    if kept && !lifts && !plays_on { log("Ctrl is up already as the overlay opens") }
    with(|s| {
        // Without the listener nobody hears that Ctrl is let go. With it, one that is up for Windows and still held
        // stays so: over a check without the keyboard, or pressed for the next item once that check was shut.
        if s.listener == 0 { s.again.ctrl() } else if lifts { s.again.lifted() }
        s.again.opens(true)
    });
    bare_says(|| format!("the overlay opens, Ctrl held for it {kept}, let go by us {lifts}, heard {}", with(|s| s.listener != 0)));
    check_again();
    if lifts { send_keys(&[key(0x11, false)]); }
    // Clickable and on screen before it's focused.
    *lock(&OPENED) = Some(Instant::now());
    with(|s| { s.open = true; s.show = true; s.game_active = false; s.typing = false; s.kept = false; s.asked_front = None });
    click_through(false);
    unregister_others();
    // Once more: with its Ctrl it couldn't be taken beside the hotkey itself.
    check_again();
    listen();
    place();
    nobody_yet_over();
    let busy = BUSY_OPENING.load(Ordering::Relaxed);
    if busy > 0 { emit(Event::Busy(busy)); std::thread::sleep(Duration::from_millis(busy as u64 / 4)) }
    let given = !plays_on && !REFUSES.load(Ordering::Relaxed) && (!REFUSES_PLAIN.load(Ordering::Relaxed) && force_foreground(hwnd(ov)) || ask_as_the_game(ov));
    let (game, fg) = (with(|s| s.game), unsafe { GetForegroundWindow() }.0 as isize);
    let front = if fg == 0 { front::Front::Nobody } else if fg == game { front::Front::Game } else if elsewhere() { front::Front::Other } else { front::Front::Ours };
    let came = keyboard::opened(given, front, game != 0);
    // Known before the bare key is given back: over the game it stays ours, without a moment between.
    let stays = came == Opened::Kept;
    with(|s| { s.again.opens(false); if stays && s.open { s.kept = true; s.again.kept(true) } });
    check_again();
    // The game closed or the player went elsewhere while that waited, and it is shut.
    if !with(|s| s.open) { return on_foreground() }
    let own = with(|s| std::mem::take(&mut s.own_opens));
    with(|s| (s.own_front, s.check_front) = (own.then_some(ticks() as u32), (!own).then_some(ticks() as u32)));
    if stays {
        register();
        log("the overlay is open without the keyboard: Escape shuts it, a click on it takes the keyboard");
    } else {
        unregister();
        if came == Opened::Elsewhere { return on_foreground() }
    }
    escape_as_kept();
    // An Escape until here was the game's, and still shuts it.
    with(|s| if s.kept { *if own { &mut s.own_front } else { &mut s.check_front } = Some(ticks() as u32) });
    COMES.store(came == Opened::Comes, Ordering::SeqCst);
    // Refused the front, or on top already, the overlay's window hears of no move.
    send(Cmd::Lift);
    // Looked at once more, should Windows have said yes and done nothing.
    watcher::seen(-1);
    if !open { emit(Event::Focus { game: false, overlay: true }) }
}
