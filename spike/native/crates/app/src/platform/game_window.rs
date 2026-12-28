//! The game's window: which it is, and what Windows tells of it.
use super::*;

pub(super) fn title_of(w: HWND) -> String {
    let mut b = [0u16; 256];
    let n = unsafe { GetWindowTextW(w, &mut b) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}

fn class_of(w: HWND) -> String {
    let mut b = [0u16; 256];
    let n = unsafe { GetClassNameW(w, &mut b) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}

pub(super) fn find_game() {
    for t in with(|s| s.titles.clone()) {
        let wide: Vec<u16> = t.encode_utf16().chain([0]).collect();
        // All of that title: a folder can have the game's name too.
        let mut last = None;
        while let Ok(h) = unsafe { FindWindowExW(None, last, None, PCWSTR(wide.as_ptr())) } && !h.is_invalid() {
            if !front::stands_in(&class_of(h)) && front::is_one(&named(h), unsafe { GetForegroundWindow() } == h) {
                set_game(h);
                on_foreground();
                return;
            }
            last = Some(h);
        }
    }
}
/// A window's title, and whether one of the game's programs has it. Yes too when
/// Windows doesn't say.
pub(super) fn named(w: HWND) -> front::Named { front::Named { title: title_of(w), real: program_of(w).is_none_or(|exe| woke_install::rules::is_game(&exe)) } }
pub(super) fn program_of(w: HWND) -> Option<String> {
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
    let (mut path, mut n) = ([0u16; 1024], 1024);
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_of(w)).ok()?;
        let got = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, windows::core::PWSTR(path.as_mut_ptr()), &mut n);
        let _ = CloseHandle(p);
        got.ok()?;
    }
    String::from_utf16_lossy(&path[..n as usize]).rsplit('\\').next().map(Into::into)
}
pub(super) fn process_of(w: HWND) -> u32 {
    let mut id = 0;
    unsafe { GetWindowThreadProcessId(w, Some(&mut id)) };
    id
}
/// The player went to this window: is it the game from now on? As when it was
/// started twice, or a folder of its name was taken for it.
pub(super) fn follow(w: HWND) {
    let game = hwnd(with(|s| s.game));
    // A window of ours is never the game, and it would answer from its own thread: one that hangs would hold
    // this one, with the hotkeys and the mouse hook.
    if w.0.is_null() || w == game || process_of(w) == std::process::id() { return }
    let title = title_of(w);
    if !with(|s| s.titles.contains(&title)) || front::stands_in(&class_of(w)) { return }
    let old = (!game.0.is_null() && unsafe { IsWindow(Some(game)) }.as_bool()).then(|| named(game));
    if front::follows(old.as_ref(), &named(w)) { set_game(w) }
}
/// Another program has the front: not the game, nobody, or any window of this app.
pub(super) fn elsewhere() -> bool {
    let fg = unsafe { GetForegroundWindow() };
    !fg.0.is_null() && !in_game_or_ours() && process_of(fg) != std::process::id()
}
fn in_game_or_ours() -> bool {
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    fg != 0 && with(|s| fg == s.game || fg == s.overlay || s.friends.contains(&fg))
}

fn set_game(w: HWND) {
    if with(|s| std::mem::replace(&mut s.game, w.0 as isize)) == w.0 as isize { return }
    emit(Event::GameFound { title: title_of(w) });
    // One before it, if the player only went to another: its size isn't this one's.
    with(|s| s.rect = Rect::default());
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(w, Some(&mut pid)) };
    watcher::again(w.0 as isize, pid);
    woke_background::log::game_runs(true);
    crate::admin::game(w.0 as isize);
    unsafe {
        for old in with(|s| std::mem::take(&mut s.game_hooks)) { if old != 0 { let _ = UnhookWinEvent(HWINEVENTHOOK(old as *mut _)); } }
        // From the game's process only, and one for each: a range would bring all that lies between.
        let hooks = [EVENT_OBJECT_DESTROY, EVENT_OBJECT_LOCATIONCHANGE].map(|ev| SetWinEventHook(ev, ev, None, Some(on_win_event), pid, 0, WINEVENT_OUTOFCONTEXT).0 as isize);
        with(|s| s.game_hooks = hooks);
    }
}

pub(super) unsafe extern "system" fn on_win_event(_h: HWINEVENTHOOK, ev: u32, w: HWND, obj: i32, _c: i32, _t: u32, _ms: u32) { Came::Event { ev, w: w.0 as isize, obj }.take() }
pub(super) fn win_event(ev: u32, w: HWND, obj: i32) {
    let game = with(|s| s.game);
    gpui::wakes::count(match ev { EVENT_OBJECT_DESTROY => "event: gone", EVENT_OBJECT_LOCATIONCHANGE => "event: moved", _ => "event: front" });
    match ev {
        EVENT_SYSTEM_FOREGROUND | EVENT_SYSTEM_MINIMIZEEND => {
            // The event's own window may not be in front yet, or no more.
            if game == 0 || w == unsafe { GetForegroundWindow() } { follow(w) }
            on_foreground();
        }
        // To or from a screen of Windows' own, an admin prompt say: what was let go there nobody heard.
        EVENT_SYSTEM_DESKTOPSWITCH => { ctrl_ended("a screen of Windows' own"); with(|s| s.lifted.forget(End::Away)); check_again() }
        EVENT_OBJECT_LOCATIONCHANGE if w.0 as isize == game && obj == OBJID_WINDOW.0 => if !game_minimised() { place() },
        EVENT_OBJECT_DESTROY if w.0 as isize == game && obj == OBJID_WINDOW.0 => game_gone(),
        _ => {}
    }
}
/// Nobody in front, and not by us: a screen of Windows' own, where Ctrl or Alt may be let go unheard.
pub(super) fn with_nobody() {
    if COMES.load(Ordering::SeqCst) || LEAVING.load(Ordering::SeqCst) || with(|s| s.asked_front).is_some_and(|t| t.elapsed() < COMING) { return }
    with(|s| { s.lifted.forget(End::Away); s.again.unheard() });
    bare_says(|| "nobody in front".into());
    check_again();
}
/// This one is in front: the overlay goes back there, opened from the menu by the clock.
pub(super) fn used(fg: isize) {
    if fg == 0 || with(|s| fg == s.overlay || s.friends.contains(&fg)) { return }
    let game = with(|s| s.game) == fg;
    if !game && front::passes_by(&class_of(hwnd(fg))) { return }
    with(|s| s.before.front(if game { Last::Game } else { Last::Program(fg) }))
}
/// Puts right what no event told, see `front::missed`.
pub(super) fn look_front() {
    if with(|s| s.game) == 0 { return }
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    watcher::seen(fg);
    if !with(|s| s.snip.watches()) { follow(hwnd(fg)) }
    let (who, seen, snips) = with(|s| (
        if fg == 0 { front::Front::Nobody } else if fg == s.game { front::Front::Game } else if fg == s.overlay || s.friends.contains(&fg) { front::Front::Ours } else { front::Front::Other },
        front::Seen { game: s.game_active, open: s.open, kept: s.kept, typing: s.typing },
        s.snip.watches(),
    ));
    if fg == 0 { with_nobody() }
    if snips {
        if front::counts_in_a_snip(who, seen, with(|s| s.snip.waits())) { on_foreground() }
        return
    }
    // From one program to another nothing else is to be put right.
    used(fg);
    if !front::missed(who, seen) { return }
    log(format!("no event told who is in front: {who:?}, the app had {seen:?}"));
    on_foreground();
}
/// The game's end that no event told.
pub(super) fn look_gone() {
    let game = with(|s| s.game);
    if game == 0 || !watcher::is_gone() { return }
    log("no event told that the game's window is gone");
    game_gone();
}
/// The overlay keeps clicks or keys from the game: open, typed in, or with the mouse on the dock. Not while a window
/// beside it has the keyboard, on a thread of its own: what is typed there mustn't end up in the game.
pub(super) fn takes(fg: isize) -> bool {
    let mine = fg == 0 || fg == overlay_window::get() || fg == now().window;
    mine && (IS_OPEN.load(Ordering::SeqCst) || TYPING.load(Ordering::SeqCst)) || catcher::ON.load(Ordering::SeqCst)
}
