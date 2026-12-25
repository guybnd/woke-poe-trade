//! The front for the overlay where Windows refused the ordinary way: once our C went to the game and the
//! player's own keys are up, only the game itself may say who comes next (measured, `examples/front.rs copy`).
//! A thread joined to both the game's thread and the overlay's counts as that for the one call, and Windows still
//! decides.
//!
//! Joined threads share one queue, so that call waits for the game to hear that it's no longer in front, where the
//! ordinary one leaves it a message. A game that hangs right then would hold whoever asks. So a thread of its own
//! asks, never the one with the hotkeys and the mouse hook: that one waits for a moment only, and then takes the
//! threads apart itself.
//!
//! What they share, by Microsoft's words, is the record of the keys, the focus and the captured mouse, till they are
//! apart. The overlay then has the game's record: right for a key really held, which its own would not have known of,
//! and put right by the keyboard itself for one let go since (`held.rs` in the toolkit), as at any other opening.
use super::*;
use std::sync::Arc;
use std::sync::atomic::Ordering::SeqCst;
use windows::Win32::System::Threading::{CreateEventW, SetEvent};

/// The overlay may be at the item that came with the same key.
const OVERLAY_ANSWERS: u32 = 200;
const GAME_ANSWERS: u32 = 50;
/// So long no key or button may have gone up or down. The game reads its keys once a picture, and the joined call isn't
/// behind them as the ordinary one is: the end of one still waiting would go to the overlay, and the key be stuck.
const QUIET: Duration = Duration::from_millis(30);
/// For all of it. Nothing is asked after this.
const ALL: Duration = Duration::from_millis(350);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Said { Given, Refused, /** One of the two didn't answer, or somebody else came to the front: nobody was asked. */ NotAsked, /** The call didn't come back in time. */ TooLong }
impl Said {
    pub fn words(self) -> &'static str {
        match self { Said::Given => "asked joined to the game and the overlay: given", Said::Refused => "asked joined to the game and the overlay too: refused", Said::NotAsked => "not asked joined to both, as one of them didn't answer, the game left the front or keys kept going up and down", Said::TooLong => "asked joined to both, and no answer in time: taken apart" }
    }
}

/// Two threads as one, until it goes.
struct Joined(u32, u32);
impl Joined {
    fn new(me: u32, to: u32) -> Option<Joined> { unsafe { AttachThreadInput(me, to, true) }.as_bool().then_some(Joined(me, to)) }
}
impl Drop for Joined { fn drop(&mut self) { apart(self.0, self.1) } }
fn apart(me: u32, to: u32) { let _ = unsafe { AttachThreadInput(me, to, false) }; }

/// An event, for as long as one of the two threads has it.
struct Done(isize);
impl Done { fn handle(&self) -> HANDLE { HANDLE(self.0 as *mut _) } }
impl Drop for Done { fn drop(&mut self) { let _ = unsafe { CloseHandle(self.handle()) }; } }
/// Said however the thread ends.
struct Tells(Arc<Done>);
impl Drop for Tells { fn drop(&mut self) { let _ = unsafe { SetEvent(self.0.handle()) }; } }

/// Asks for `overlay` in the place of `game`, which has the front. On the input thread, after an ordinary refusal and for a
/// press of the player's. `left`: so long it is still wanted.
pub fn ask(game: isize, overlay: isize, left: Duration) -> Said {
    let until = Instant::now() + left.min(ALL);
    let Ok(done) = (unsafe { CreateEventW(None, true, false, None) }) else { return Said::NotAsked };
    let done = Arc::new(Done(done.0 as isize));
    let threads = unsafe { [GetWindowThreadProcessId(hwnd(game), None), GetWindowThreadProcessId(hwnd(overlay), None)] };
    if threads.contains(&0) { return Said::NotAsked }
    // 0: not yet, 1: given, 2: refused, 3: not asked.
    let (said, over, asks) = (Arc::new(AtomicU32::new(0)), Arc::new(AtomicBool::new(false)), Arc::new(AtomicU32::new(0)));
    let theirs = (Tells(done.clone()), said.clone(), over.clone(), asks.clone());
    let thread = std::thread::Builder::new().name("asks for the front".into()).stack_size(256 << 10).spawn(move || {
        let (_tells, said, over, asks) = theirs;
        let late = || over.load(SeqCst) || Instant::now() >= until;
        let mut none = MSG::default();
        // Only a thread with a queue can be joined.
        let _ = unsafe { PeekMessageW(&mut none, None, 0, 0, PM_NOREMOVE) };
        let me = unsafe { GetCurrentThreadId() };
        said.store(3, SeqCst);
        if !overlay_window::answers(hwnd(overlay), OVERLAY_ANSWERS) || !quiet(until) || !overlay_window::answers(hwnd(game), GAME_ANSWERS) || late() { return }
        asks.store(me, SeqCst);
        // They go in the reverse order.
        let Some(_game) = Joined::new(me, threads[0]) else { return };
        let Some(_overlay) = Joined::new(me, threads[1]) else { return };
        if late() || unsafe { GetForegroundWindow() }.0 as isize != game { return }
        said.store(0, SeqCst);
        let given = unsafe { SetForegroundWindow(hwnd(overlay)) }.as_bool();
        said.store(if given { 1 } else { 2 }, SeqCst);
    });
    if thread.is_err() { return Said::NotAsked }
    if !wait(done.handle(), until) {
        over.store(true, SeqCst);
        let me = asks.load(SeqCst);
        if me != 0 { for to in threads.into_iter().rev() { apart(me, to) } }
        return if me == 0 { Said::NotAsked } else { Said::TooLong }
    }
    match said.load(SeqCst) { 1 => Said::Given, 2 => Said::Refused, 3 => Said::NotAsked, _ => Said::TooLong }
}
fn quiet(until: Instant) -> bool {
    let now = || std::array::from_fn::<bool, 255, _>(|vk| unsafe { GetAsyncKeyState(vk as i32) } < 0);
    let (mut held, mut since) = (now(), Instant::now());
    while since.elapsed() < QUIET {
        if Instant::now() >= until { return false }
        std::thread::sleep(Duration::from_millis(3));
        let next = now();
        if next != held { (held, since) = (next, Instant::now()) }
    }
    true
}
/// Windows still calls this thread meanwhile, for the mouse hook. False: not in time.
fn wait(done: HANDLE, until: Instant) -> bool {
    loop {
        let left = until.saturating_duration_since(Instant::now());
        let got = unsafe { MsgWaitForMultipleObjects(Some(&[done]), false, left.as_millis() as u32, QS_SENDMESSAGE) };
        if got == WAIT_OBJECT_0 { return true }
        if left.is_zero() || got == WAIT_FAILED { return false }
        let mut none = MSG::default();
        // It takes no message out: calls that wait are made in here.
        let _ = unsafe { PeekMessageW(&mut none, None, 0, 0, PM_NOREMOVE | PM_QS_SENDMESSAGE) };
    }
}
