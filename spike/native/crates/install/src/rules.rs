//! When a waiting version may go in by itself. Ported from
//! main/src/woke/update-install.ts; the words in the log are today's.
use std::time::Duration;

/// The game must stay closed this long: a crash, a relaunch or a patch brings it back within seconds.
pub const GAME_CLOSED: Duration = Duration::from_secs(180);
/// Ready this soon after the start, and the overlay not used yet: the player just opened the app.
pub const LAUNCH: Duration = Duration::from_secs(180);
/// "Restart to update while playing": nothing used for this long.
pub const IDLE: Duration = Duration::from_secs(180);
/// How often a waiting version looks again.
pub const RECHECK: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict { Install, AutoOff, GameRuns, GameUnknown, GameJustClosed, InUse }
impl Verdict {
    pub fn words(self) -> &'static str {
        match self {
            Verdict::Install => "Path of Exile is closed, installing now",
            Verdict::AutoOff => "automatic updates are off, installs on quit",
            Verdict::GameRuns => "Path of Exile is running, waiting for it to close",
            Verdict::GameUnknown => "couldn't tell if Path of Exile is running, waiting",
            Verdict::GameJustClosed => "Path of Exile closed less than 3 minutes ago, waiting",
            Verdict::InUse => "an overlay window is in use, waiting",
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Closed { pub auto: bool, /** None: Windows couldn't say. */ pub game: Option<bool>, /** Since the game was last seen. */ pub since: Duration, pub in_use: bool }
/// With the game closed.
pub fn when_closed(i: Closed) -> Verdict {
    if !i.auto { return Verdict::AutoOff }
    match i.game {
        Some(true) => Verdict::GameRuns,
        // Restarting over the game is the one thing this must never do.
        None => Verdict::GameUnknown,
        Some(false) if i.since < GAME_CLOSED => Verdict::GameJustClosed,
        Some(false) if i.in_use => Verdict::InUse,
        Some(false) => Verdict::Install,
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Playing { /** None: Windows couldn't say. */ pub game: Option<bool>, pub auto: bool, pub while_playing: bool, pub in_use: bool, /** Since the app started. */ pub up: Duration, /** Since a key, the dock or a window was used; None: not yet. */ pub unused: Option<Duration> }
/// Without the wait of `when_closed`: just after the start, or left alone for a while.
/// Over a running game only for a player who turned that on. Today's app also
/// does it just after the start; this one waits for the game to close.
pub fn also_playing(i: Playing) -> Option<&'static str> {
    if !i.auto || i.in_use { return None }
    if i.unused.is_none() && i.up < LAUNCH && (i.while_playing || i.game == Some(false)) { return Some("the app just opened, overlay not used yet") }
    (i.while_playing && i.unused.unwrap_or(i.up) >= IDLE).then_some("overlay unused for a while (restart while playing is on)")
}

/// PathOfExile.exe, PathOfExile_x64Steam.exe, PathOfExile2Steam.exe and so on.
pub fn is_game(exe: &str) -> bool { let low = exe.to_ascii_lowercase(); low.starts_with("pathofexile") && low.ends_with(".exe") }

#[cfg(test)]
mod tests {
    use super::*;
    const S: fn(u64) -> Duration = Duration::from_secs;
    #[test]
    fn never_over_the_game() {
        let base = Closed { auto: true, game: Some(false), since: S(180), in_use: false };
        assert_eq!(when_closed(base), Verdict::Install);
        assert_eq!(when_closed(Closed { game: Some(true), ..base }), Verdict::GameRuns);
        assert_eq!(when_closed(Closed { game: None, ..base }), Verdict::GameUnknown);
        assert_eq!(when_closed(Closed { since: S(179), ..base }), Verdict::GameJustClosed);
        assert_eq!(when_closed(Closed { in_use: true, ..base }), Verdict::InUse);
        assert_eq!(when_closed(Closed { auto: false, ..base }), Verdict::AutoOff);
    }
    #[test]
    fn while_playing_only_when_asked() {
        let base = Playing { game: Some(false), auto: true, while_playing: false, in_use: false, up: S(10), unused: None };
        assert!(also_playing(base).is_some());
        for game in [Some(true), None] {
            assert!(also_playing(Playing { game, ..base }).is_none());
            assert!(also_playing(Playing { game, while_playing: true, ..base }).is_some());
        }
        assert!(also_playing(Playing { unused: Some(S(1)), ..base }).is_none());
        assert!(also_playing(Playing { up: S(200), ..base }).is_none());
        assert!(also_playing(Playing { in_use: true, ..base }).is_none());
        let on = Playing { game: Some(true), while_playing: true, up: S(900), unused: Some(S(181)), ..base };
        assert!(also_playing(on).is_some() && also_playing(Playing { unused: Some(S(60)), ..on }).is_none() && also_playing(Playing { auto: false, ..on }).is_none());
    }
    #[test]
    fn both_games() {
        for yes in ["PathOfExile.exe", "PathOfExile_x64Steam.exe", "PathOfExileSteam.exe", "PathOfExile2Steam.exe", "pathofexile2.exe"] { assert!(is_game(yes)) }
        for no in ["Path of Building.exe", "PathOfExile.txt", "explorer.exe"] { assert!(!is_game(no)) }
    }
}
