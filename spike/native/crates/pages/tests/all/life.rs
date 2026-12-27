//! When the tools' page starts, rests and ends (crates/app/src/life.rs; the
//! app itself only builds for Windows).
#[path = "../../../app/src/life.rs"]
#[allow(dead_code)]
mod life;
use life::{Holds, Keep};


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
fn it_stays_while_it_holds_something() {
    let holds = |page: Option<&str>, live, boxed, site| Holds { page: page.map(Into::into), live, boxed, site }.why();
    assert_eq!(holds(None, false, false, false), None);
    assert_eq!(holds(Some("something typed"), true, true, true).as_deref(), Some("something typed"));
    for (live, boxed, site) in [(true, false, false), (false, true, false), (false, false, true)] { assert!(holds(None, live, boxed, site).is_some()) }
}
