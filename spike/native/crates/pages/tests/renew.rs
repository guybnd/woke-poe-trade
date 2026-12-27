//! When the tools' page may be loaded anew for a window that stays empty
//! (crates/app/src/renew.rs; the app itself only builds for Windows).
#[path = "../../app/src/renew.rs"]
mod renew;
use renew::{ASK_AGAIN, Do, Renew};
use std::time::{Duration, Instant};

#[test]
fn a_new_page_once_and_not_again_for_a_while() {
    let (mut r, t) = (Renew::default(), Instant::now());
    assert_eq!(r.stuck("woke-map-mods", None, t), Do::NewPage);
    // It didn't help, or another one is empty on the new page.
    for (kind, s) in [("woke-map-mods", 5), ("woke-trade", 60), ("woke-map-mods", 599)] {
        assert_eq!(r.stuck(kind, None, t + Duration::from_secs(s)), Do::No(format!("one was loaded {s} s ago")));
        assert_eq!(r.waits(), None);
    }
    assert_eq!(r.stuck("woke-map-mods", None, t + Duration::from_secs(600)), Do::NewPage);
}

#[test]
fn never_while_the_page_holds_something() {
    let (mut r, mut t) = (Renew::default(), Instant::now());
    let typed = || Some("something typed".to_string());
    for _ in 0..3 {
        assert_eq!(r.stuck("woke-map-mods", typed(), t), Do::AskAgain);
        assert_eq!(r.waits(), Some("woke-map-mods"));
        t += ASK_AGAIN;
    }
    assert_eq!(r.stuck("woke-map-mods", typed(), t), Do::No("this one holds something typed".into()));
    assert_eq!(r.waits(), None);
    // What it held is over: then it may.
    assert_eq!(r.stuck("woke-map-mods", typed(), t), Do::AskAgain);
    assert_eq!(r.stuck("woke-map-mods", None, t), Do::NewPage);
}

#[test]
fn one_that_draws_meanwhile_needs_none() {
    let (mut r, t) = (Renew::default(), Instant::now());
    assert_eq!(r.stuck("woke-map-mods", Some("a site".into()), t), Do::AskAgain);
    r.over("woke-trade");
    assert_eq!(r.waits(), Some("woke-map-mods"));
    r.over("woke-map-mods");
    assert_eq!(r.waits(), None);
}
