//! Where the overlay's window is, whether it's shown, and whether clicks go through it.
//!
//! Windows does each of these on the window's own thread, and whoever asks waits for that
//! thread. The input thread mustn't: with the overlay hung it would hold every hotkey, also
//! the one that gives the game back. So one thread of its own asks, and is the only one that
//! waits. The rest say here how the window is to be ([`ask`]). Only the last word counts: what
//! was asked while the window hung is made good once it answers.
//!
//! While the game is played clicks go through all along, so a window that hangs then holds
//! none (see `catcher`). It gets them only right after its thread has answered (`Want::opens`).
//! One that hangs with them keeps them, as nobody can change how it takes clicks but its own
//! thread. So it's taken off the screen in a way that doesn't need it ([`out_of_the_way`]).
use super::{Rect, hwnd, log, timed};
use std::sync::atomic::{AtomicIsize, AtomicU64, Ordering::SeqCst};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute};
use windows::Win32::System::Threading::{CreateEventW, SetEvent};
use windows::Win32::UI::WindowsAndMessaging::*;

/// How solid Windows lays the window over the game. A fully solid one over the whole screen it may hand to the graphics
/// card as it is, past its own drawing. Other see-through apps have reports of PCs that show black behind such a window
/// once it has the keyboard (electron/electron#40515). A hair less, which nobody sees, and Windows draws it over the game
/// itself: measured on a laptop, not on a PC that has the fault. Only with the keyboard: in play the quick way stays.
const SOLID: u8 = 255;
const A_HAIR_LESS: u8 = 254;
/// As the window is to be.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Want { window: isize, /** Clicks go through. */ pub through: bool, /** It has the keyboard for a box on the dock. */ pub typing: bool, pub at: Option<Rect>, pub shown: bool, /** An opening's number: its thread is asked first, and the input thread told. */ pub opens: u32 }

impl Want {
    fn alpha(&self) -> u8 { if self.through && !self.typing { SOLID } else { A_HAIR_LESS } }
}

/// What is asked for, and how many times something was.
static WANT: Mutex<(Want, u64)> = Mutex::new((Want { window: 0, through: true, typing: false, at: None, shown: false, opens: 0 }, 0));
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
    ask(true, |o| *o = Want { window, through: true, typing: false, at: None, shown: false, opens: 0 });
}
/// On the input thread. `wait`: what comes next needs it done. Even then a window that hangs
/// holds nobody for longer than [`WAITS`], once.
pub fn ask(wait: bool, f: impl FnOnce(&mut Want)) {
    let (n, wait) = {
        let mut now = WANT.lock().unwrap_or_else(|e| e.into_inner());
        let was = now.0;
        f(&mut now.0);
        // Another hand on it, the toolkit's say, is put right too.
        if now.0 != was || !fits(&now.0) { now.1 += 1 }
        // While its thread is being asked nobody knows whether it answers.
        (now.1, wait && now.0.opens == 0)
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
/// The overlay opens with what it was asked for: from here on it's a window like any.
pub fn settled() { WANT.lock().unwrap_or_else(|e| e.into_inner()).0.opens = 0 }
/// Not for what is asked for now, nor for anything before it's done.
pub fn nobody_waits() { LATE.fetch_max(WANT.lock().unwrap_or_else(|e| e.into_inner()).1, SeqCst); }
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
        if want.opens != 0 {
            // For as long as it takes. It mustn't get the mouse from a word it was sent before it hung.
            unsafe { SendMessageW(hwnd(want.window), WM_NULL, None, None); }
            if WANT.lock().unwrap_or_else(|e| e.into_inner()).1 != n { continue }
        }
        let asked = from.elapsed();
        make(&want, &mut has);
        if from.elapsed() > WAITS { log(format!("the overlay's window answered after {} ms, {} of them before it was asked to change", from.elapsed().as_millis(), asked.as_millis())) }
        DONE.store(n, SeqCst);
        unsafe {
            let _ = SetEvent(HANDLE(done as *mut _));
            if want.opens != 0 { let _ = PostThreadMessageW(super::THREAD.load(SeqCst), super::WM_OPENS, WPARAM(want.opens as usize), LPARAM(0)); }
        }
    }
}
/// As Windows has it by its own record, which nobody waits for.
fn fits(want: &Want) -> bool {
    let w = hwnd(want.window);
    unsafe { want.window == 0 || IsWindowVisible(w).as_bool() == want.shown && (GetWindowLongPtrW(w, GWL_EXSTYLE) & WS_EX_TRANSPARENT.0 as isize != 0) == want.through && alpha(w) == Some(want.alpha()) && want.at.is_none_or(|r| stands(w, r)) }
}
/// None: it isn't a window that has one yet.
fn alpha(w: HWND) -> Option<u8> {
    let mut a = 0;
    unsafe { GetLayeredWindowAttributes(w, None, Some(&mut a), None) }.is_ok().then_some(a)
}
fn stands(w: HWND, at: Rect) -> bool {
    let mut r = RECT::default();
    unsafe { GetWindowRect(w, &mut r) }.is_ok() && (r.left, r.top, r.right - r.left, r.bottom - r.top) == (at.x, at.y, at.w, at.h)
}
/// `has`: the window it was last done for. Each call is timed by itself: any may wait for the window's thread, or for Windows.
fn make(want: &Want, has: &mut isize) {
    let w = hwnd(want.window);
    unsafe {
        if want.window != *has { bare(w); *has = want.window }
        timed("DwmSetWindowAttribute (cloak) for the overlay", || uncloak(w, !want.through));
        // Clickable and in its place before it's on screen.
        through(w, want.through);
        if alpha(w) != Some(want.alpha()) { let _ = timed("SetLayeredWindowAttributes for the overlay", || SetLayeredWindowAttributes(w, COLORREF(0), want.alpha(), LWA_ALPHA)); }
        if let Some(r) = want.at.filter(|r| !stands(w, *r)) { let _ = timed("SetWindowPos (NOACTIVATE NOZORDER, its place) for the overlay", || SetWindowPos(w, None, r.x, r.y, r.w, r.h, SWP_NOACTIVATE | SWP_NOZORDER)); }
        let shown = IsWindowVisible(w).as_bool();
        if want.shown && !shown { let _ = timed("SetWindowPos (TOPMOST NOMOVE NOSIZE NOACTIVATE SHOWWINDOW) for the overlay", || SetWindowPos(w, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW)); }
        else if !want.shown && shown { let _ = timed("ShowWindow (HIDE) for the overlay", || ShowWindow(w, SW_HIDE)); }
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
        if next != ex {
            timed(if on { "SetWindowLongPtr (EXSTYLE, clicks go through) for the overlay" } else { "SetWindowLongPtr (EXSTYLE, clicks are its own) for the overlay" }, || SetWindowLongPtrW(w, GWL_EXSTYLE, next));
        }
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

// ---- One that hangs ----

/// Windows of ours that aren't as they were. One lock for the lists, never held as Windows is called.
struct Away {
    /// Kept off the screen by Windows, though they count as shown.
    cloaked: Vec<isize>,
    /// They hang: a thread waits for each.
    hung: Vec<isize>,
    /// They answer again, and may show.
    back: Vec<isize>,
}
static AWAY: Mutex<Away> = Mutex::new(Away { cloaked: vec![], hung: vec![], back: vec![] });
fn away<R>(f: impl FnOnce(&mut Away) -> R) -> R { f(&mut AWAY.lock().unwrap_or_else(|e| e.into_inner())) }
/// After the rescue key and its like: a window that answers does so in far less, also in the middle of a drawing.
pub const SOON: u32 = 60;
/// After the overlay shut as it should: a window may be at something long.
pub const LATER: u32 = 1000;
/// The overlay hangs, as far as anyone found.
pub fn hangs() -> bool { let w = get(); away(|a| a.hung.contains(&w)) }
/// Clicks on it are its own, by Windows' own record.
pub fn takes_clicks() -> bool {
    let w = hwnd(get());
    unsafe { !w.is_invalid() && IsWindowVisible(w).as_bool() && GetWindowLongPtrW(w, GWL_EXSTYLE) & WS_EX_TRANSPARENT.0 as isize == 0 }
}
/// After the game got everything back: a window that hangs is taken away, picture and clicks, until it
/// answers. Cloaking is done by Windows' own drawing, without a word to the window (examples/front.rs
/// measures it). `others`: windows beside the overlay. With that one hung nobody hides them, so they go with it.
/// Each call looks anew: another may hang by now.
pub fn out_of_the_way(others: Vec<isize>, within: u32) {
    // Rare, and it may take as long as the hang.
    let _ = std::thread::Builder::new().name("hung window".into()).stack_size(256 << 10).spawn(move || {
        let overlay = get();
        // Found by the one before, and its other windows with it.
        if within == LATER && self::hangs() { return }
        let hangs = |w: isize| !answers(hwnd(w), within);
        let all = overlay != 0 && hangs(overlay);
        let mut mine = if all { vec![overlay] } else { vec![] };
        let mut gone = mine.clone();
        for w in others { if hangs(w) { mine.push(w) } else if !all { continue } gone.push(w) }
        if gone.is_empty() { return }
        // One that another thread waits for already is that one's.
        away(|a| { mine.retain(|w| !a.hung.contains(w)); a.hung.extend(&mine) });
        let from = Instant::now();
        for w in &gone { cloak(*w, true) }
        log(format!("{} of our windows taken off the screen in {:.1} ms: {} hang", gone.len(), from.elapsed().as_secs_f64() * 1000., mine.len()));
        // It answered after all, and was opened meanwhile. One that is only asked to open may hang as before.
        let want = WANT.lock().unwrap_or_else(|e| e.into_inner()).0;
        if all && !want.through && want.opens == 0 { for w in &gone { cloak(*w, false) } }
        tell();
        while !mine.is_empty() {
            let there: Vec<isize> = mine.iter().copied().filter(|w| !unsafe { IsWindow(Some(hwnd(*w))) }.as_bool() || answers(hwnd(*w), 200)).collect();
            if there.is_empty() { std::thread::sleep(Duration::from_millis(50)); continue }
            // It hears now what happened meanwhile, and shuts what was open: that has to be over first.
            let from = Instant::now();
            loop {
                std::thread::sleep(Duration::from_millis(150));
                if !there.contains(&overlay) || super::has_heard() || from.elapsed() > Duration::from_secs(2) { break }
            }
            mine.retain(|w| !there.contains(w));
            let with_it = there.contains(&overlay);
            away(|a| {
                a.hung.retain(|w| !there.contains(w));
                a.back.extend(&there);
                // Those that only went along come back with it.
                if with_it { let more: Vec<isize> = gone.iter().copied().filter(|w| !a.hung.contains(w)).collect(); a.back.extend(more) }
            });
            again();
            tell();
        }
    });
}
/// The input thread looks once more at who may have the mouse.
fn tell() { let _ = unsafe { PostThreadMessageW(super::THREAD.load(SeqCst), super::WM_THERE, WPARAM(0), LPARAM(0)) }; }
fn cloak(w: isize, on: bool) {
    let set = windows::core::BOOL(on as i32);
    if let Err(e) = unsafe { DwmSetWindowAttribute(hwnd(w), DWMWA_CLOAK, (&raw const set).cast(), size_of_val(&set) as u32) } { log(format!("a window of ours {} the screen: {e}", if on { "can't be taken off" } else { "can't come back to" })) }
    // Also one that failed: it is tried again on the way back, which does no harm.
    away(|a| { a.cloaked.retain(|x| *x != w); if on { a.cloaked.push(w) } });
}
/// What may show again does. `opens`: the overlay, whose thread has just answered, and all that isn't known to hang.
/// The overlay is hidden first, if it was cloaked: the toolkit hears of a window that comes on the screen, never of this.
fn uncloak(w: HWND, opens: bool) {
    let it = w.0 as isize;
    let list = away(|a| {
        let back = std::mem::take(&mut a.back);
        a.cloaked.iter().copied().filter(|c| back.contains(c) || opens && (*c == it || !a.hung.contains(c))).collect::<Vec<_>>()
    });
    if list.contains(&it) { unsafe { let _ = ShowWindow(w, SW_HIDE); } }
    for w in list { cloak(w, false) }
}
/// Its thread does what is wanted once more.
fn again() {
    WANT.lock().unwrap_or_else(|e| e.into_inner()).1 += 1;
    if let Some((thread, _)) = HAND.get() { thread.unpark() }
}
