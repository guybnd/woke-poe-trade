//! Where the overlay's window is, whether it's shown, and whether clicks go through it.
//!
//! Windows does each of these on the window's own thread, and whoever asks waits for that
//! thread. The input thread mustn't: with the overlay hung it would hold every hotkey, also
//! the one that gives the game back. So one thread of its own asks, and is the only one that
//! waits. The rest say here how the window is to be ([`ask`]). Only the last word counts: what
//! was asked while the window hung is made good once it answers.
//!
//! While the game is played clicks go through all along, so a window that hangs then holds
//! none (see `catcher`). Opened, it has them, and one that hangs keeps them until it answers.
use super::{Rect, hwnd, log};
use std::sync::atomic::{AtomicIsize, AtomicU64, Ordering::SeqCst};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::{CreateEventW, SetEvent};
use windows::Win32::UI::WindowsAndMessaging::*;

/// As the window is to be.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Want { window: isize, /** Clicks go through. */ pub through: bool, pub at: Option<Rect>, pub shown: bool }

/// What is asked for, and how many times something was.
static WANT: Mutex<(Want, u64)> = Mutex::new((Want { window: 0, through: true, at: None, shown: false }, 0));
/// So many of them are done.
static DONE: AtomicU64 = AtomicU64::new(0);
/// Somebody waited in vain for this one. Until it's done nobody waits again.
static LATE: AtomicU64 = AtomicU64::new(0);
static WINDOW: AtomicIsize = AtomicIsize::new(0);
/// The thread that asks, and what it says when it has.
static HAND: OnceLock<(std::thread::Thread, isize)> = OnceLock::new();
/// A window that answers is done in a few ms, also in the middle of drawing a big tool. A key
/// held up for longer is felt.
const WAITS: Duration = Duration::from_millis(250);

pub fn get() -> isize { WINDOW.load(SeqCst) }
/// The overlay's window is made.
pub fn is(window: isize) {
    WINDOW.store(window, SeqCst);
    ask(true, |o| *o = Want { window, through: true, at: None, shown: false });
}
/// On the input thread. `wait`: what comes next needs it done. Even then a window that hangs
/// holds nobody for longer than [`WAITS`], once.
pub fn ask(wait: bool, f: impl FnOnce(&mut Want)) {
    let n = {
        let mut now = WANT.lock().unwrap_or_else(|e| e.into_inner());
        let was = now.0;
        f(&mut now.0);
        // Another hand on it, the toolkit's say, is put right too.
        if now.0 != was || !fits(&now.0) { now.1 += 1 }
        now.1
    };
    if get() == 0 || DONE.load(SeqCst) >= n { return }
    let (thread, done) = HAND.get_or_init(|| {
        let done = unsafe { CreateEventW(None, false, false, None) }.map_or(0, |e| e.0 as isize);
        let t = std::thread::Builder::new().name("overlay window".into()).stack_size(256 << 10).spawn(move || work(done)).unwrap();
        (t.thread().clone(), done)
    });
    thread.unpark();
    if wait && DONE.load(SeqCst) >= LATE.load(SeqCst) { wait_for(n, HANDLE(*done as *mut _)) }
}
/// Windows still calls this thread meanwhile: the mouse hook runs on it, and each move of the
/// mouse waits for that.
fn wait_for(n: u64, done: HANDLE) {
    let until = Instant::now() + WAITS;
    while DONE.load(SeqCst) < n {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            LATE.fetch_max(n, SeqCst);
            return log(format!("the overlay's window didn't answer within {} ms: the keys go on without it", WAITS.as_millis()))
        }
        unsafe {
            MsgWaitForMultipleObjects(Some(&[done]), false, left.as_millis() as u32 + 1, QS_SENDMESSAGE);
            let mut none = MSG::default();
            // It takes no message out: calls that wait are made in here.
            let _ = PeekMessageW(&mut none, None, 0, 0, PM_NOREMOVE | PM_QS_SENDMESSAGE);
        }
    }
}
fn work(done: isize) {
    let mut has = 0;
    loop {
        let (want, n) = *WANT.lock().unwrap_or_else(|e| e.into_inner());
        if DONE.load(SeqCst) >= n { std::thread::park(); continue }
        let from = Instant::now();
        make(&want, &mut has);
        if from.elapsed() > WAITS { log(format!("the overlay's window answered after {} ms", from.elapsed().as_millis())) }
        DONE.store(n, SeqCst);
        unsafe { let _ = SetEvent(HANDLE(done as *mut _)); }
    }
}
/// As Windows has it by its own record, which nobody waits for.
fn fits(want: &Want) -> bool {
    let w = hwnd(want.window);
    unsafe { want.window == 0 || IsWindowVisible(w).as_bool() == want.shown && (GetWindowLongPtrW(w, GWL_EXSTYLE) & WS_EX_TRANSPARENT.0 as isize != 0) == want.through && want.at.is_none_or(|r| stands(w, r)) }
}
fn stands(w: HWND, at: Rect) -> bool {
    let mut r = RECT::default();
    unsafe { GetWindowRect(w, &mut r) }.is_ok() && (r.left, r.top, r.right - r.left, r.bottom - r.top) == (at.x, at.y, at.w, at.h)
}
/// `has`: the window it was last done for.
fn make(want: &Want, has: &mut isize) {
    let w = hwnd(want.window);
    unsafe {
        if want.window != *has { bare(w); *has = want.window }
        // Clickable and in its place before it's on screen.
        through(w, want.through);
        if let Some(r) = want.at.filter(|r| !stands(w, *r)) { let _ = SetWindowPos(w, None, r.x, r.y, r.w, r.h, SWP_NOACTIVATE | SWP_NOZORDER); }
        let shown = IsWindowVisible(w).as_bool();
        if want.shown && !shown { let _ = SetWindowPos(w, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW); }
        else if !want.shown && shown { let _ = ShowWindow(w, SW_HIDE); }
    }
}
unsafe fn through(w: HWND, on: bool) {
    unsafe {
        let ex = GetWindowLongPtrW(w, GWL_EXSTYLE);
        // Only while the game is played. There a click would take the front from it
        // before the window is even asked (WM_MOUSEACTIVATE); the open overlay takes
        // it back from a tool's browser window with a click.
        let (t, l) = ((WS_EX_TRANSPARENT | WS_EX_NOACTIVATE).0 as isize, WS_EX_LAYERED.0 as isize);
        let next = if on { ex | l | t } else { (ex | l) & !t };
        if next != ex { SetWindowLongPtrW(w, GWL_EXSTYLE, next); let _ = SetLayeredWindowAttributes(w, COLORREF(0), 255, LWA_ALPHA); }
    }
}
/// The window comes with a caption's frame: a white line along the game's top
/// edge, and 8 px lost at the other three.
unsafe fn bare(w: HWND) {
    unsafe {
        let style = GetWindowLongPtrW(w, GWL_STYLE);
        let frame = (WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX).0 as isize;
        SetWindowLongPtrW(w, GWL_STYLE, (style & !frame) | WS_POPUP.0 as isize);
        let _ = SetWindowPos(w, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED);
    }
}
/// Its thread takes a message within so many ms.
pub fn answers(w: HWND, ms: u32) -> bool { unsafe { SendMessageTimeoutW(w, WM_NULL, WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG, ms, None) }.0 != 0 }
