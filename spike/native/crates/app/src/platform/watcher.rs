//! Looks who is in front, only while there is a game and with the look at its log
//! (`woke_base::pulse`): one read of a number each time. The platform thread hears of
//! it when it's someone else than that thread last saw, twice within 15 ms, so one on
//! its way is mostly left alone; if not, that thread finds nothing amiss. Today's app
//! looks every 83 ms; here a change nobody told of is put right within 250: 220 and at
//! most 14 later to share a waking, then 15. Within 263 when the look before came early,
//! with one at the log that was asked for at once. Windows may add a few ms to each.
use super::*;
use woke_base::pulse;
const EVERY: Duration = Duration::from_millis(220);
const AGAIN: Duration = Duration::from_millis(15);
const NAME: &str = "front look";
static SEEN: AtomicIsize = AtomicIsize::new(-1);
static ON: AtomicBool = AtomicBool::new(false);
/// The game's window and its process: Windows gives a window's number out again.
static GAME: AtomicIsize = AtomicIsize::new(0);
static PROCESS: AtomicU32 = AtomicU32::new(0);
/// Looks until the refused hotkeys are tried again. 0: there are none.
static KEYS: AtomicU32 = AtomicU32::new(0);
static LOOK: OnceLock<pulse::Look> = OnceLock::new();

pub fn seen(front: isize) { SEEN.store(front, Ordering::Relaxed) }
pub fn keys_in(looks: u32) { KEYS.store(looks, Ordering::Relaxed) }
pub fn is_gone() -> bool {
    let now = process_of(hwnd(GAME.load(Ordering::Relaxed)));
    now == 0 || now != PROCESS.load(Ordering::Relaxed)
}
fn post(what: u32) { let _ = unsafe { PostThreadMessageW(super::THREAD.load(Ordering::SeqCst), what, WPARAM(0), LPARAM(0)) }; }
/// A game was found.
pub fn again(game: isize, process: u32) {
    GAME.store(game, Ordering::Relaxed);
    PROCESS.store(process, Ordering::Relaxed);
    // To measure what the look costs. Without it a change Windows doesn't tell of is missed.
    if std::env::var_os("WOKE_NO_FRONT_LOOK").is_some() { return }
    seen(-1);
    ON.store(true, Ordering::Relaxed);
    LOOK.get_or_init(|| {
        let mut odd = None;
        pulse::look(NAME, move || {
            if !ON.load(Ordering::Relaxed) { return None }
            let fg = unsafe { GetForegroundWindow() }.0 as isize;
            let before = odd.take();
            beat(fg);
            if is_gone() { post(WM_GONE); return Some(EVERY) }
            // With nobody in front too the hotkeys are on, for as long as that lasts: no tries then.
            if fg == GAME.load(Ordering::Relaxed) && KEYS.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)) == Ok(1) { post(WM_KEYS) }
            if fg == SEEN.load(Ordering::Relaxed) { return Some(EVERY) }
            if before != Some(fg) { odd = Some(fg); return Some(AGAIN) }
            post(WM_FRONT);
            Some(EVERY)
        })
    });
    pulse::again(NAME);
}
pub fn stop() { ON.store(false, Ordering::Relaxed) }
/// The overlay's thread says a word each time, only while it has the mouse or the keyboard ([`takes`]).
/// At rest this is one look at three switches.
fn beat(fg: isize) {
    let takes = takes(fg);
    // Not both locks at once: what is posted may be heard right away.
    let look = lock(&BEAT).look(takes, since_start());
    unsafe {
        let _ = match look {
            Look::Rest => return,
            Look::Ask => PostMessageW(Some(hwnd(overlay_window::get())), PING, WPARAM(0), LPARAM(0)),
            Look::Hung => PostThreadMessageW(super::THREAD.load(Ordering::SeqCst), WM_HUNG, WPARAM(0), LPARAM(0)),
        };
    }
}
