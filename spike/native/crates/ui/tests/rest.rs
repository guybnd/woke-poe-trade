//! The screen refresh thread's rest (vendor/gpui_platform_windows/src/rest.rs), with a thread
//! as in `begin_vsync_thread` but made-up screens and windows; and that GPUI asks for its
//! frames when the thread sleeps.
#[path = "../../../vendor/gpui_platform_windows/src/rest.rs"]
#[allow(dead_code)]
mod rest;
use gpui::{AppContext, Context, IntoElement, ParentElement, Render, RequestFrameOptions, TestAppContext, Window, div};
use rest::{Found, FrameRest, FrameWish, LINGER, Linger, Next, Pace, TICK, TICK_MOST};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const REFRESH: Duration = Duration::from_millis(4);
/// Longer than any of these tests: a frame that only comes by the slow look is a failure.
const LOOK: Duration = Duration::from_secs(30);

struct Screen { rest: Arc<FrameRest>, wish: Arc<FrameWish>, shows: Arc<AtomicBool>, covered: Arc<AtomicBool>, refreshes: Arc<AtomicUsize>, paints: Arc<Mutex<Vec<Instant>>>, thread: Option<std::thread::JoinHandle<()>> }
impl Screen {
    /// `moving`: every draw wants the next one.
    fn new(moving: Arc<AtomicBool>, tick: Duration) -> Screen {
        let rest = Arc::new(FrameRest::default());
        let wish = Arc::new(FrameWish::new(rest.clone()));
        let covered = Arc::new(AtomicBool::new(false));
        let (shows, refreshes, paints) = (Arc::new(AtomicBool::new(true)), Arc::new(AtomicUsize::new(0)), Arc::new(Mutex::new(vec![])));
        let thread = std::thread::spawn({
            let covered = covered.clone();
            let (rest, wish, shows, refreshes, paints) = (rest.clone(), wish.clone(), shows.clone(), refreshes.clone(), paints.clone());
            move || {
                let (mut linger, mut next) = (Linger::default(), Next::Refresh);
                loop {
                    if next == Next::Refresh { std::thread::sleep(REFRESH) }
                    if rest.stopped() { return }
                    refreshes.fetch_add(1, SeqCst);
                    let mut busy = rest.take_asked();
                    let wanted = wish.wanted();
                    if wish.seen(shows.load(SeqCst), next) {
                        busy |= wanted && wish.asked_to_paint();
                        if !covered.load(SeqCst) { draw(&wish, &paints, &moving) }
                    }
                    next = if !linger.over(busy) && (busy || next == Next::Refresh) { Next::Refresh } else { rest.rest(Some(tick)) };
                    if next == Next::Stop { return }
                }
            }
        });
        Screen { rest, wish, shows, covered, refreshes, paints, thread: Some(thread) }
    }
    fn paints(&self) -> usize { self.paints.lock().unwrap().len() }
    fn refreshes(&self) -> usize { self.refreshes.load(SeqCst) }
    fn settle(&self) { std::thread::sleep(REFRESH * (LINGER + 8)) }
}
impl Drop for Screen {
    fn drop(&mut self) { self.rest.stop(); self.thread.take().unwrap().join().unwrap() }
}
fn draw(wish: &FrameWish, paints: &Mutex<Vec<Instant>>, moving: &AtomicBool) {
    wish.serve();
    paints.lock().unwrap().push(Instant::now());
    if moving.load(SeqCst) { wish.want(); }
}
fn still() -> Arc<AtomicBool> { Arc::default() }

#[test]
fn at_rest_nothing_runs() {
    let s = Screen::new(still(), LOOK);
    s.settle();
    let (refreshes, paints) = (s.refreshes(), s.paints());
    std::thread::sleep(REFRESH * 50);
    assert_eq!((s.refreshes(), s.paints()), (refreshes, paints));
}

#[test]
fn what_is_wanted_at_rest_is_told_at_once_and_only_then() {
    let s = Screen::new(still(), LOOK);
    s.settle();
    assert!(s.wish.want(), "at rest the one that asks draws itself, not a refresh later");
    assert!(!s.wish.want(), "awake it waits for the screen: a fast mouse draws no more often than that");
    s.settle();
    assert!(s.paints() >= 1 && !s.wish.wanted());
    assert!(s.wish.want(), "and it rests again after");
}

#[test]
fn something_moving_gets_every_refresh_and_then_it_rests() {
    let moving = Arc::new(AtomicBool::new(true));
    let s = Screen::new(moving.clone(), LOOK);
    s.wish.want();
    let (from, paints) = (s.refreshes(), s.paints());
    std::thread::sleep(REFRESH * 40);
    let (refreshes, painted) = (s.refreshes() - from, s.paints() - paints);
    assert!(refreshes >= 5 && painted + 2 >= refreshes, "{painted} pictures in {refreshes} refreshes");
    moving.store(false, SeqCst);
    s.settle();
    let paints = s.paints();
    std::thread::sleep(REFRESH * 30);
    assert_eq!(s.paints(), paints);
}

/// Asked for again and again from another thread, at every moment of the thread's falling asleep.
#[test]
fn no_wish_is_ever_lost() {
    let s = Screen::new(still(), LOOK);
    for i in 0..400u64 {
        std::thread::sleep(Duration::from_micros(i * 97 % (REFRESH.as_micros() as u64 * (LINGER as u64 + 2))));
        if s.wish.want() && i % 2 == 0 { draw(&s.wish, &s.paints, &still()) }
        let end = Instant::now() + Duration::from_secs(5);
        while s.wish.wanted() { assert!(Instant::now() < end, "wish {i} was never served"); std::thread::yield_now() }
    }
}

#[test]
fn a_hidden_window_draws_what_is_new_but_nothing_that_moves() {
    let s = Screen::new(Arc::new(AtomicBool::new(true)), Duration::from_millis(400));
    s.shows.store(false, SeqCst);
    s.settle();
    s.wish.want();
    std::thread::sleep(Duration::from_millis(1000));
    let paints = s.paints();
    assert!((2..40).contains(&paints), "{paints} pictures of a hidden window in a second");
    s.shows.store(true, SeqCst);
    s.wish.shown();
    s.wish.want();
    std::thread::sleep(REFRESH * 60);
    assert!(s.paints() - paints >= 10, "shown it moves again");
}

/// Shown and never painted by Windows: something lies over all of it, or it has no area.
#[test]
fn a_window_that_never_paints_lets_it_rest() {
    let s = Screen::new(still(), Duration::from_millis(200));
    s.covered.store(true, SeqCst);
    s.wish.want();
    let end = Instant::now() + Duration::from_secs(20);
    while s.refreshes() < 240 { assert!(Instant::now() < end); std::thread::sleep(REFRESH) }
    s.settle();
    // Its timers go on wanting frames meanwhile: some 5 refreshes each, no new patience.
    let from = s.refreshes();
    for _ in 0..5 { s.wish.want(); std::thread::sleep(Duration::from_millis(200)) }
    let awake = s.refreshes() - from;
    assert!(awake <= 5 * (LINGER as usize + 3) + 6, "{awake} refreshes in a second for a window nobody sees");
    // What it wanted isn't lost: uncovered it's painted, by the look at the latest.
    assert!(s.wish.wanted() && s.paints() == 0);
    s.covered.store(false, SeqCst);
    std::thread::sleep(Duration::from_millis(400));
    assert!(!s.wish.wanted() && s.paints() >= 1);
}
#[test]
fn a_window_that_paints_or_is_shown_has_its_patience_back() {
    let wish = FrameWish::new(Arc::new(FrameRest::default()));
    let patience = || (0..100_000).take_while(|_| wish.asked_to_paint()).count();
    wish.want();
    assert_eq!(patience(), 240);
    wish.want();
    assert_eq!(patience(), 0);
    wish.shown();
    assert_eq!(patience(), 240);
    wish.serve();
    wish.want();
    assert_eq!(patience(), 240);
}

#[test]
fn with_no_window_on_the_screen_it_sleeps_till_one_is_there() {
    let mut pace = Pace::default();
    // Once more after the last frame: what was hidden in between is found hidden.
    assert_eq!(pace.rest(Next::Refresh, Found::Nothing, true), Some(TICK));
    assert_eq!(pace.rest(Next::Look, Found::Nothing, true), None);
    let rest = Arc::new(FrameRest::default());
    let wish = FrameWish::new(rest.clone());
    let sleeps = |rest: &Arc<FrameRest>| { let r = rest.clone(); let t = std::thread::spawn(move || r.rest(None)); std::thread::sleep(Duration::from_millis(60)); assert!(!t.is_finished()); t };
    let t = sleeps(&rest);
    wish.shown();
    assert!(wish.want(), "it draws at once, not when the thread comes round");
    assert_eq!(t.join().unwrap(), Next::Refresh);
    assert!(rest.take_asked());
    let t = sleeps(&rest);
    rest.look_now();
    assert_eq!(t.join().unwrap(), Next::Look, "a lost graphics device wakes it too");
    let t = sleeps(&rest);
    rest.stop();
    assert_eq!(t.join().unwrap(), Next::Stop);
}
#[test]
fn a_still_window_is_looked_at_ever_more_seldom_and_soon_again_after_a_frame() {
    let mut pace = Pace::default();
    let mut waits = || (0..6).map(|_| pace.rest(Next::Look, Found::Still, true).unwrap().as_secs()).collect::<Vec<_>>();
    assert_eq!(waits(), [4, 8, 16, 32, 32, 32]);
    assert_eq!(TICK_MOST.as_secs(), 32);
    assert_eq!(pace.rest(Next::Refresh, Found::Still, true), Some(TICK));
    assert_eq!(pace.rest(Next::Look, Found::Still, true), Some(TICK * 2));
    assert_eq!(pace.rest(Next::Look, Found::Waiting, true), Some(TICK), "a frame that wasn't painted is asked for as often as before");
    // Nobody tells of a lost graphics device: as before, too.
    for _ in 0..3 { assert_eq!(pace.rest(Next::Look, Found::Still, false), Some(TICK)) }
}
/// Hidden, it has drawn all it may, and wants one more: that is there by the next look, which mustn't be far.
#[test]
fn a_hidden_windows_wish_ends_a_long_sleep_within_a_tick() {
    let rest = Arc::new(FrameRest::default());
    let wish = FrameWish::new(rest.clone());
    wish.seen(false, Next::Refresh);
    for _ in 0..8 { wish.want(); wish.serve() }
    rest.take_asked();
    let r = rest.clone();
    let t = std::thread::spawn(move || { let from = Instant::now(); (r.rest(None), from.elapsed()) });
    std::thread::sleep(Duration::from_millis(60));
    assert!(!wish.want());
    let (next, took) = t.join().unwrap();
    assert_eq!(next, Next::Look);
    assert!(took >= TICK && took < TICK * 2, "{took:?}");
    assert!(wish.seen(false, next));
}

// ---- GPUI's side: whoever needs a frame asks for it ----

struct Clock(u32);
impl Render for Clock {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().child(self.0.to_string()) }
}

#[gpui::test]
fn a_timer_that_notifies_gets_its_frame(cx: &mut TestAppContext) {
    let window = cx.add_window(|_, cx: &mut Context<Clock>| {
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            if this.update(cx, |c, cx| { c.0 += 1; cx.notify() }).is_err() { break }
        }).detach();
        Clock(0)
    });
    let screen = cx.test_window(window.into());
    screen.simulate_frame_request(RequestFrameOptions::default());
    for _ in 0..3 {
        let asked = screen.frame_wake_count();
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
        assert!(screen.frame_wake_count() > asked);
        screen.simulate_frame_request(RequestFrameOptions::default());
    }
}

#[gpui::test]
fn a_change_from_another_thread_gets_its_frame(cx: &mut TestAppContext) {
    let window = cx.add_window(|_, _| Clock(0));
    let screen = cx.test_window(window.into());
    screen.simulate_frame_request(RequestFrameOptions::default());
    cx.run_until_parked();
    let asked = screen.frame_wake_count();
    window.update(cx, |_, _, cx| cx.spawn(async move |this, cx| {
        let n = cx.background_spawn(async { 7 }).await;
        let _ = this.update(cx, |c, cx| { c.0 = n; cx.notify() });
    }).detach()).unwrap();
    cx.run_until_parked();
    assert!(screen.frame_wake_count() > asked);
    assert_eq!(window.update(cx, |c, _, _| c.0).unwrap(), 7);
}
