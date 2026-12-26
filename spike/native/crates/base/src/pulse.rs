//! One thread for all that must look now and then because Windows tells nobody: who is in front,
//! whether the game's log grew. Looks that are due at about the same time share one waking of the
//! processor, and Windows may put it a few ms later to share it with other programs' too.
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

/// Answers when it wants to look again; None: not before `again`. It runs with all others waiting,
/// so it only takes a quick look, and may not call anything in here.
type Check = Box<dyn FnMut() -> Option<Duration> + Send>;
struct Item { id: u64, name: &'static str, check: Check, due: Option<Instant>, give: Duration }
struct All { last: u64, items: Vec<Item>, runs: bool }
static ALL: Mutex<All> = Mutex::new(All { last: 0, items: vec![], runs: false });

fn all() -> MutexGuard<'static, All> { ALL.lock().unwrap_or_else(PoisonError::into_inner) }
/// How much earlier or later a look may come to share a waking: 14 ms of 220, none of 15.
fn give(wait: Duration) -> Duration { if wait < Duration::from_millis(50) { Duration::ZERO } else { (wait / 16).min(Duration::from_millis(60)) } }

/// When a look comes again. Those with room to give go by one clock, on whole multiples of their wait, so two that
/// look as often come together whenever each began. That is never later than the wait, and once sooner.
fn next(from: Instant, wait: Duration) -> Instant {
    static CLOCK: OnceLock<Instant> = OnceLock::new();
    if give(wait).is_zero() { return from + wait }
    let (clock, w) = (*CLOCK.get_or_init(|| from), wait.as_nanos());
    let past = match from.checked_duration_since(clock) {
        Some(d) => d.as_nanos() % w,
        None => (w - (clock - from).as_nanos() % w) % w,
    };
    from + (wait - Duration::from_nanos(past as u64))
}

/// Looks until it is dropped.
#[must_use]
pub struct Look(u64);
impl Drop for Look {
    fn drop(&mut self) {
        // Dropped after the lock is let go: what it holds may be anything.
        let gone = { let mut a = all(); a.items.iter().position(|i| i.id == self.0).map(|i| a.items.swap_remove(i)) };
        drop(gone);
    }
}

/// The first look is at once.
pub fn look(name: &'static str, check: impl FnMut() -> Option<Duration> + Send + 'static) -> Look {
    let mut a = all();
    a.last += 1;
    let id = a.last;
    a.items.push(Item { id, name, check: Box::new(check), due: Some(Instant::now()), give: Duration::ZERO });
    if !a.runs { a.runs = std::thread::Builder::new().name("looks".into()).stack_size(256 << 10).spawn(run).is_ok() }
    drop(a);
    bell::ring();
    Look(id)
}
/// Looks now, and goes on from there.
pub fn again(name: &str) {
    let mut a = all();
    for i in a.items.iter_mut().filter(|i| i.name == name) { (i.due, i.give) = (Some(Instant::now()), Duration::ZERO) }
    drop(a);
    bell::ring();
}

fn run() {
    let bell = bell::Bell::new();
    loop {
        let next = round(&mut all().items, Instant::now());
        bell.wait(next.map(|(due, give)| (due.saturating_duration_since(Instant::now()), give)));
    }
}
/// Runs what is due, and answers when the next is and how much later it may come.
fn round(items: &mut [Item], now: Instant) -> Option<(Instant, Duration)> {
    if items.iter().any(|i| i.due.is_some_and(|d| d <= now)) {
        for i in items.iter_mut().filter(|i| i.due.is_some_and(|d| d <= now + i.give)) {
            crate::wakes::count(i.name);
            let wait = (i.check)();
            // One that came early goes on from when it was due, or it would be due again at once.
            let from = i.due.map_or(now, |d| d.max(now));
            (i.due, i.give) = (wait.map(|w| next(from, w)), wait.map_or(Duration::ZERO, give));
        }
        crate::wakes::count("looks: awake");
    }
    items.iter().filter_map(|i| Some((i.due?, i.give))).min()
}

#[cfg(not(windows))]
mod bell {
    use super::*;
    use std::sync::Condvar;
    static RUNG: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());
    pub fn ring() { *RUNG.0.lock().unwrap_or_else(PoisonError::into_inner) = true; RUNG.1.notify_one(); }
    pub struct Bell;
    impl Bell {
        pub fn new() -> Bell { Bell }
        pub fn wait(&self, next: Option<(Duration, Duration)>) {
            let rung = RUNG.0.lock().unwrap_or_else(PoisonError::into_inner);
            let mut rung = match next {
                Some((wait, _)) => RUNG.1.wait_timeout_while(rung, wait, |r| !*r).unwrap_or_else(PoisonError::into_inner).0,
                None => RUNG.1.wait_while(rung, |r| !*r).unwrap_or_else(PoisonError::into_inner),
            };
            *rung = false;
        }
    }
}
#[cfg(windows)]
mod bell {
    use super::*;
    use std::ffi::c_void;
    type Handle = *mut c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateEventW(security: *const c_void, manual: i32, set: i32, name: *const u16) -> Handle;
        fn SetEvent(event: Handle) -> i32;
        fn CreateWaitableTimerW(security: *const c_void, manual: i32, name: *const u16) -> Handle;
        fn SetWaitableTimerEx(timer: Handle, due: *const i64, period: i32, done: *const c_void, arg: *const c_void, why: *const c_void, tolerance: u32) -> i32;
        fn WaitForMultipleObjects(count: u32, handles: *const Handle, all: i32, ms: u32) -> u32;
    }
    const FOREVER: u32 = u32::MAX;
    /// An event that stays set until the thread has seen it.
    fn event() -> Handle {
        static EVENT: OnceLock<usize> = OnceLock::new();
        *EVENT.get_or_init(|| unsafe { CreateEventW(std::ptr::null(), 0, 0, std::ptr::null()) } as usize) as Handle
    }
    pub fn ring() { unsafe { SetEvent(event()) }; }
    /// The timer, which is null where Windows gives none.
    pub struct Bell(Handle);
    impl Bell {
        pub fn new() -> Bell { Bell(unsafe { CreateWaitableTimerW(std::ptr::null(), 0, std::ptr::null()) }) }
        pub fn wait(&self, next: Option<(Duration, Duration)>) {
            // SAFETY: both handles live as long as the process, and the time is read during the call.
            unsafe {
                let Some((wait, give)) = next else { WaitForMultipleObjects(1, &event(), 0, FOREVER); return };
                // Below nought is from now on, in steps of 100 ns.
                let due = -(wait.as_nanos() as i64 / 100).max(1);
                if !self.0.is_null() && SetWaitableTimerEx(self.0, &due, 0, std::ptr::null(), std::ptr::null(), std::ptr::null(), give.as_millis() as u32) != 0 {
                    WaitForMultipleObjects(2, [event(), self.0].as_ptr(), 0, FOREVER);
                } else {
                    WaitForMultipleObjects(1, &event(), 0, wait.as_millis() as u32 + 1);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
    const MS: fn(u64) -> Duration = Duration::from_millis;
    fn item(name: &'static str, ran: &Arc<AtomicU32>, wait: Option<Duration>, now: Instant) -> Item {
        let ran = ran.clone();
        Item { id: 0, name, check: Box::new(move || { ran.fetch_add(1, SeqCst); wait }), due: Some(now), give: Duration::ZERO }
    }
    #[test]
    fn two_that_look_as_often_share_every_waking() {
        let (a, b, from) = (Arc::default(), Arc::default(), Instant::now());
        // The second began 100 ms later and looks twice as often for a while.
        let mut items = [item("a", &a, Some(MS(220)), from), item("b", &b, Some(MS(110)), from + MS(100))];
        let (mut now, mut wakes) = (from, 0);
        while now < from + MS(2200) { wakes += 1; now = round(&mut items, now).unwrap().0 }
        assert!((10..=11).contains(&a.load(SeqCst)));
        assert!((19..=22).contains(&b.load(SeqCst)));
        assert!(wakes <= 22, "{wakes} wakings");
    }
    /// As the look at who is in front and the one at the log do: each wakes the processor alone otherwise.
    #[test]
    fn two_with_the_same_wait_come_together_whenever_they_began() {
        for apart in [20, 80, 110, 150, 200] {
            // A waking comes some ms late, as Windows has it.
            for late in [0, 9] {
                let (a, b, from) = (Arc::default(), Arc::default(), Instant::now());
                let mut items = [item("a", &a, Some(MS(220)), from), item("b", &b, Some(MS(220)), from + MS(apart))];
                let (mut now, mut wakes) = (from, 0);
                while now < from + MS(22_000) {
                    wakes += 1;
                    let (due, _) = round(&mut items, now).unwrap();
                    assert!(due > now && due <= now + MS(220) + give(MS(220)));
                    now = due + MS(late);
                }
                for n in [a.load(SeqCst), b.load(SeqCst)] { assert!((99..=102).contains(&n), "{n} looks, {apart} ms apart") }
                assert!(wakes <= 103, "{wakes} wakings, {apart} ms apart");
            }
        }
    }
    #[test]
    fn a_quick_second_look_comes_as_soon_as_it_says() {
        let (a, from) = (Arc::default(), Instant::now());
        let mut items = [item("a", &a, Some(MS(15)), from)];
        assert_eq!(round(&mut items, from), Some((from + MS(15), Duration::ZERO)));
        round(&mut items, from + MS(14));
        assert_eq!(a.load(SeqCst), 1);
    }
    #[test]
    fn it_rests_until_asked_and_ends_with_its_owner() {
        let ran: Arc<AtomicU32> = Arc::default();
        let n = ran.clone();
        let look = look("a test's", move || { n.fetch_add(1, SeqCst); None });
        let until = |n| { let end = Instant::now() + MS(5000); while ran.load(SeqCst) < n { assert!(Instant::now() < end); std::thread::sleep(MS(2)) } };
        until(1);
        std::thread::sleep(MS(60));
        assert_eq!(ran.load(SeqCst), 1);
        again("a test's");
        until(2);
        drop(look);
        assert_eq!(Arc::strong_count(&ran), 1);
        again("a test's");
    }
}
