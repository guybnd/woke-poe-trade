//! Asking Windows to bring a window to the front.
use super::*;

/// False: Windows refused.
pub(super) fn force_foreground(target: HWND) -> bool {
    let a = timed("asking Windows for the front", || ask_front(target));
    if let Asked { given: false, gone: false, .. } = a { log(format!("Windows refused to change who is in front: {}; {}", in_front(), a.how())) }
    a.given
}
/// A call for the front that was given up still runs, and may bring the overlay there once the game goes on.
pub(super) static MAY_COME_LATE: AtomicBool = AtomicBool::new(false);
/// The last window in front that isn't the overlay.
pub(super) static LAST_FRONT: AtomicIsize = AtomicIsize::new(0);
/// The ordinary way was refused. Only for a press of the player's that is still wanted, and with the game in front.
pub(super) fn ask_as_the_game(ov: isize) -> bool {
    let left = lock(&OPENING).pressed(since_start());
    let game = with(|s| s.game);
    let (Some(left), true) = (left, game != 0 && unsafe { GetForegroundWindow() }.0 as isize == game) else { return false };
    let from = Instant::now();
    // Windows tells of the game once more after a refusal, and that may come while this waits: it's open all the same.
    with(|s| s.kept = true);
    let said = shared::ask(game, ov, left);
    with(|s| s.kept = false);
    if said == shared::Said::TooLong { MAY_COME_LATE.store(true, Ordering::SeqCst) }
    log(format!("the overlay {}, {} ms", said.words(), from.elapsed().as_millis()));
    said == shared::Said::Given
}
/// What came of asking. `gone`: somebody else came to the front meanwhile, so nobody was asked.
struct Asked { given: bool, joined: bool, answered: bool, error: u32, gone: bool }
impl Asked {
    /// For the log: how it was asked, and how long after the hotkey that wanted it.
    fn how(&self) -> String {
        let now = since_start();
        let (since, keys) = with(|s| (now.saturating_sub(s.hotkey.0), s.hotkey.1.clone()));
        let held = keys.iter().any(|k| unsafe { GetAsyncKeyState(*k as i32) } < 0);
        let key = if keys.is_empty() { "no hotkey before it".into() } else { format!("{} ms after a hotkey, {}", since.as_millis(), if held { "still held" } else { "let go by now" }) };
        format!("{}, error {}, {key}", if self.joined { "joined to its thread" } else if self.answered { "not joined to its thread" } else { "its thread not asked, or no answer" }, self.error)
    }
}
fn ask_front(target: HWND) -> Asked {
    unsafe {
        let me = GetCurrentThreadId();
        let (front, mut pid) = (GetForegroundWindow(), 0);
        let fg = GetWindowThreadProcessId(front, Some(&mut pid));
        // Joining its thread waits for it. From a window of ours no joining is needed: Windows lets
        // the program in front say who is next. Only one that answers is joined: a game that hangs would hold
        // every key with it. A game that loads or draws slowly gets longer, as without joining Windows may refuse.
        let ours = pid == std::process::id();
        let mut given = ours && SetForegroundWindow(target).as_bool();
        let answers = !given && fg != 0 && fg != me && overlay_window::answers(front, if ours { 50 } else { 250 });
        // The player may have gone elsewhere in that time.
        if !ours && GetForegroundWindow() != front { return Asked { given: false, joined: false, answered: answers, error: 0, gone: true } }
        let attach = answers && AttachThreadInput(me, fg, true).as_bool();
        let mut error = 0;
        if !given {
            SetLastError(WIN32_ERROR(0));
            given = SetForegroundWindow(target).as_bool();
            error = GetLastError().0;
        }
        // `BringWindowToTop`, without waiting for whose it is.
        let _ = SetWindowPos(target, Some(HWND_TOP), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS);
        if attach { let _ = AttachThreadInput(me, fg, false); }
        Asked { given, joined: attach, answered: answers, error, gone: false }
    }
}
