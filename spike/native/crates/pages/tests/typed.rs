//! Typing on the open overlay (the app itself only builds for Windows).
#[path = "../../app/src/typed.rs"]
mod typed;
use std::time::{Duration, Instant};
use typed::{Typed, Up};

const MS: Duration = Duration::from_millis(1);

#[test]
fn letters_before_search_is_up_are_one_search() {
    let (mut t, at) = (Typed::default(), Instant::now());
    assert_eq!(t.key("H", Up::Free, at), Some("H"));
    assert_eq!(t.key("e", Up::Free, at + 90 * MS), Some("He"));
    // It's up, but the page hasn't the keyboard yet.
    t.see(Up::Search);
    assert_eq!(t.key("ä", Up::Search, at + 180 * MS), Some("Heä"));
    // Shut again: the next one starts anew.
    t.see(Up::Free);
    assert_eq!(t.key("7", Up::Free, at + 400 * MS), Some("7"));
    // So does one long after, with search never seen.
    assert_eq!(t.key("x", Up::Free, at + 9000 * MS), Some("x"));
}
#[test]
fn other_keys_and_other_windows_do_nothing() {
    let (mut t, at) = (Typed::default(), Instant::now());
    for c in ["", " ", "/", "\u{8}"] { assert_eq!(t.key(c, Up::Free, at), None, "{c:?}") }
    assert_eq!(t.key("a", Up::Other, at), None);
    assert_eq!(t.key("a", Up::Search, at), None);
    assert_eq!(t.key("a", Up::Free, at), Some("a"));
}
