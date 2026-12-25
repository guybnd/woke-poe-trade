//! When the tools' page starts, rests and ends (crates/app/src/life.rs; the
//! app itself only builds for Windows).
#[path = "../../app/src/life.rs"]
#[allow(dead_code)]
mod life;
use life::{ENDS, Holds, Keep, Resting, Then, ends_in, resting, then, worth_a_new_one};
use std::time::Duration;

const S: Duration = Duration::from_secs(1);

#[test]
fn it_starts_with_the_app_only_for_what_needs_it() {
    assert_eq!((Keep::of(None, true), Keep::of(None, false)), (Keep::Loaded, Keep::Used));
    assert!(Keep::Loaded.starts(false) && !Keep::Used.starts(false));
    // Left open the last time: it shows with the overlay, as it did.
    assert!(Keep::Used.starts(true));
    // Both wait for the next tool while the overlay is up.
    assert!(Keep::Loaded.waits() && Keep::Used.waits() && !Keep::No.waits() && !Keep::Asleep.waits());
    // For one run, whatever needs it.
    for needed in [true, false] { assert_eq!(["off", "minute", "asleep", "loaded"].map(|c| Keep::of(Some(c), needed)), [Keep::No, Keep::Minute, Keep::Asleep, Keep::Loaded]) }
    assert_eq!(Keep::of(Some("anything"), false), Keep::Used);
}
#[test]
fn a_site_alone_needs_nothing_of_todays_page() {
    assert!(Keep::Used.for_sites(false, false));
    // A tool of today's page is open, or something waits for it.
    assert!(!Keep::Used.for_sites(true, false) && !Keep::Used.for_sites(false, true));
    // Something needs today's page with nothing open: it is there from the start.
    assert!(!Keep::Loaded.for_sites(false, false) && !Keep::Asleep.for_sites(false, false));
    // Those end with the last tool, or soon after: a measurement of today's page.
    assert!(!Keep::No.for_sites(false, false) && !Keep::Minute.for_sites(false, false));
}
#[test]
fn nothing_is_cleared_in_a_page_about_to_go() {
    let start = Some(60.);
    // Not much more than a new one, or a new one isn't wanted.
    assert_eq!(resting(Keep::Loaded, true, 109., start, true), Resting::Clear);
    assert_eq!(resting(Keep::Loaded, true, 200., start, false), Resting::Clear);
    // After the start, before any tool.
    assert_eq!(resting(Keep::Loaded, false, 200., start, true), Resting::Clear);
    assert_eq!(resting(Keep::Loaded, true, 110., start, true), Resting::Swap);
    // Never weighed at its start.
    assert_eq!((resting(Keep::Loaded, true, 119., None, true), resting(Keep::Loaded, true, 120., None, true)), (Resting::Clear, Resting::Swap));
    for page in [60., 500.] { assert_eq!(resting(Keep::Used, true, page, start, true), Resting::Leave) }
    assert!(!worth_a_new_one(84., start) && worth_a_new_one(85., start) && !worth_a_new_one(94., None) && worth_a_new_one(95., None));
}
#[test]
fn it_stays_while_it_holds_something() {
    let holds = |page: Option<&str>, live, boxed, site| Holds { page: page.map(Into::into), live, boxed, site }.why();
    assert_eq!(holds(None, false, false, false), None);
    assert_eq!(holds(Some("something typed"), true, true, true).as_deref(), Some("something typed"));
    for (live, boxed, site) in [(true, false, false), (false, true, false), (false, false, true)] { assert!(holds(None, live, boxed, site).is_some()) }
}
#[test]
fn it_ends_some_time_after_the_last_tool() {
    assert_eq!(ends_in(ENDS, S * 0), ENDS);
    assert_eq!(ends_in(ENDS, S * 100), ENDS - S * 100);
    // The overlay stood open for an hour since.
    assert_eq!(ends_in(ENDS, S * 3600), S * 5);
    // For a test, that can't wait as long.
    assert_eq!((ends_in(S * 2, S * 0), ends_in(S * 2, S * 9)), (S * 2, S * 2));
}
/// Its time counts from the last use, however often the wait began or a site was moved meanwhile.
#[test]
fn a_use_in_between_starts_its_time_again() {
    assert_eq!(then(ENDS, S * 0), Then::Wait(ENDS));
    assert_eq!(then(ENDS, S * 299), Then::Wait(S));
    // Overlay open or shut in between: nobody used the page, so nothing is added.
    assert_eq!((then(ENDS, ENDS), then(ENDS, S * 3600)), (Then::Ask(S * 120), Then::Ask(S * 120)));
    assert_eq!(then(ENDS, ENDS - Duration::from_millis(20)), Then::Ask(S * 120));
    // In a test, what holds it is asked for again as soon.
    assert_eq!(then(S * 20, S * 20), Then::Ask(S * 20));
}
