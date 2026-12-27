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
fn a_key_that_opens_nothing_lets_the_window_rest_and_takes_no_keyboard() {
    let (mut a, t) = (Asked::default(), Instant::now());
    a.ask(true, t);
    assert!(!a.takes_keys(true, false, t + 100 * MS));
    assert_eq!(a.flushed(false, false, t + OPENS), Next::Rest);
    assert_eq!(a.flushed(true, false, t + OPENS), Next::Resting);
    // Nor much later, with some other tool.
    assert!(!a.takes_keys(true, true, t + 10 * OPENS));
}
#[test]
fn a_tool_that_opens_itself_rises_from_the_rest_without_the_keyboard() {
    let (mut a, t) = (Asked::default(), Instant::now());
    a.ask(false, t);
    assert_eq!(a.flushed(true, true, t), Next::Rise);
    assert!(!a.takes_keys(true, true, t));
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
#[test]
fn a_tool_opened_by_hand_takes_the_keyboard_however_late_unless_the_player_went_on() {
    let (mut a, t) = (Asked::default(), Instant::now());
    assert!(a.may_take());
    a.want_keys(t);
    assert!(!a.takes_keys(true, true, t + 10 * OPENS) && a.may_take());
    a.went_elsewhere();
    assert!(!a.may_take());
    a.want_keys(t + 11 * OPENS);
    assert!(a.may_take());
}
#[test]
fn a_tool_opened_from_the_game_gets_the_keyboard_once_the_overlay_has_it() {
    let (mut a, t) = (Asked::default(), Instant::now());
    a.want_keys(t);
    assert!(!a.takes_keys(false, true, t + 50 * MS) && a.takes_keys(true, true, t + 90 * MS));
}
