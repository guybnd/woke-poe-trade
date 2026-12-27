//! When the tools' page starts, what becomes of it with no tool open, and when
//! it ends. What still needs it with none open: crates/settings/src/page_needs.rs.
//! Pure, so it is tested without a window (crates/pages/tests/life.rs).
use std::time::Duration;

/// What becomes of the browser when no tool is open. The last three are for measuring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Keep {
    /** Started with the app, and stays: the page writes down maps, deaths and price history then, as in today's app. */ Loaded,
    /** Nothing that is switched on needs the page with no tool open. It starts for a tool, and ends [`ENDS`] after the last one shut, whether the overlay is up or not. */ Used,
    /** It ends with the last tool. */ No,
    /** It ends after a minute. */ Minute,
    /** Loaded, but asleep. */ Asleep,
}
impl Keep {
    /// `chosen`: `WOKE_BROWSER`, for one run.
    pub fn of(chosen: Option<&str>, needed: bool) -> Keep {
        match chosen { Some("off") => Keep::No, Some("minute") => Keep::Minute, Some("asleep") => Keep::Asleep, Some("loaded") => Keep::Loaded, _ if needed => Keep::Loaded, _ => Keep::Used }
    }
    /// The app is up. `open`: a tool of the page was left open.
    pub fn starts(self, open: bool) -> bool { match self { Keep::Loaded | Keep::Asleep => true, Keep::Used => open, Keep::No | Keep::Minute => false } }
    /// It starts for a site in a native window alone, without today's page. `open`: a tool of that page is.
    /// `asked`: something waits for it.
    pub fn for_sites(self, open: bool, asked: bool) -> bool { self == Keep::Used && !open && !asked }
    /// With the overlay up and no tool open, the window waits unseen for the next one.
    pub fn waits(self) -> bool { matches!(self, Keep::Loaded | Keep::Used) }
}

/// Another tool within this time opens as quickly as ever. As long as a map or
/// two: after one the player looks at the next thing. Until then the page only
/// rests, with nothing in it to do.
pub const ENDS: Duration = Duration::from_secs(300);
/// The page is worth a new one from this many MB over what it held at its start
/// (some 60 to 70 MB on Windows, if it was never measured then).
const WORTH: f64 = 25.;
const AT_START: f64 = 70.;
/// What may lie in a page whose memory was never cleared, in MB, and goes when it is.
const LITTER: f64 = 25.;

/// Its memory is cleared, and it is still that much larger than a new one.
pub fn worth_a_new_one(page: f64, at_start: Option<f64>) -> bool { page >= at_start.unwrap_or(AT_START) + WORTH }

#[derive(Debug, PartialEq)]
pub enum Resting {
    /// It clears what it can, which costs it most of a second of work.
    Clear,
    /// It would be replaced after that all the same: it is asked right away, and cleared only if it has to stay.
    Swap,
    /// It ends soon. What it holds goes with it.
    Leave,
}
/// No tool was open for a while. `visited`: one was, on this page. `page`: what it holds, in MB.
pub fn resting(keep: Keep, visited: bool, page: f64, at_start: Option<f64>, may_swap: bool) -> Resting {
    match keep {
        Keep::Used => Resting::Leave,
        Keep::Loaded if visited && may_swap && worth_a_new_one(page - LITTER, at_start) => Resting::Swap,
        _ => Resting::Clear,
    }
}

/// What this page holds that the next one couldn't know. `page`: its own answer.
pub struct Holds { pub page: Option<String>, /** A live search runs on it, or a site of a native window is read. */ pub live: bool, /** A box of its own is up. */ pub boxed: bool, /** A native window shows a site in its browser. */ pub site: bool }
impl Holds {
    pub fn why(self) -> Option<String> {
        self.page.or(self.live.then(|| "a live search".into())).or(self.boxed.then(|| "a box".into())).or(self.site.then(|| "a site in another window".into()))
    }
}

/// How long until it's asked whether it may end, `ends` after it was last used. `since`: that
/// was so long ago. Never at once: a tool may just have been shut to open the next.
pub fn ends_in(ends: Duration, since: Duration) -> Duration { ends.saturating_sub(since).max(ends.min(Duration::from_secs(5))) }

/// Asked and told no, or not answered: again after this long.
const ASK_AGAIN: Duration = Duration::from_secs(120);
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Then { /** It was used since: the rest of its time first. */ Wait(Duration), /** It is asked now, and again after this long if it is still there. */ Ask(Duration) }
/// That wait is over. A little early counts: a clock's step.
pub fn then(ends: Duration, since: Duration) -> Then {
    if since + Duration::from_millis(50) >= ends { Then::Ask(ASK_AGAIN.min(ends)) } else { Then::Wait(ends - since) }
}
