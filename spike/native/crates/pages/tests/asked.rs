//! The tools window as the page opens tools by itself (crates/app/src/tools.rs
//! asks this; the app itself only builds for Windows).
#[path = "../../app/src/asked.rs"]
mod asked;
use asked::{Asked, Next, OPENS};
use std::time::{Duration, Instant};

const MS: Duration = Duration::from_millis(1);

#[test]
fn a_key_with_no_tool_open_shows_its_tool_and_gives_it_the_keyboard() {
    let (mut a, t) = (Asked::default(), Instant::now());
    a.ask(true, t);
    // The page answers for before the key first: nothing is open yet.
    assert_eq!(a.flushed(false, false, t + 5 * MS), Next::Wait);
    // The game is still in front.
    assert!(!a.takes_keys(false, true, t + 20 * MS));
    assert_eq!(a.flushed(false, true, t + 25 * MS), Next::Stay);
    // The overlay is up: once, so a later look doesn't take it from the dock.
    assert!(a.takes_keys(true, true, t + 200 * MS));
    assert!(!a.takes_keys(true, true, t + 210 * MS));
    // Closed at once: it rests without waiting.
    assert_eq!(a.flushed(false, false, t + 300 * MS), Next::Rest);
}
#[test]
fn a_click_in_our_own_window_keeps_the_keyboard_there() {
    let (mut a, t) = (Asked::default(), Instant::now());
    // Search asked for, the page is slow, and the player goes to All tools.
    a.ask(true, t);
    a.went_elsewhere();
    assert_eq!(a.flushed(false, false, t + 100 * MS), Next::Wait);
    assert!(!a.takes_keys(true, true, t + 200 * MS) && !a.may_take());
    // Nor for a tool that opens itself meanwhile, or the page asked again.
    a.ask(false, t + 300 * MS);
    assert!(!a.takes_keys(true, true, t + 400 * MS) && !a.may_take());
    // Then a price is clicked there: asked anew.
    a.ask(true, t + 500 * MS);
    assert!(a.may_take() && a.takes_keys(true, true, t + 600 * MS));
}
