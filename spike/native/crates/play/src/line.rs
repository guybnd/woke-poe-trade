//! What a line of the log says beside what every tool wants of it ([`Said`],
//! read once in crates/feature). English lines only. Ported from
//! campaign/log-parse.ts and session-story/my-char.ts.
use regex::Regex;
use std::sync::LazyLock;

pub use woke_feature::zone::{Said, read};

pub fn is_opening(line: &str) -> bool { line.contains("***** LOG FILE OPENING *****") }

/// The game started, or you logged in (back from character select too).
pub fn is_game_start(line: &str) -> bool {
    static LOGIN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\] Connected to \S+\.login\.pathofexile2?\.com(?-u:\b)").unwrap());
    is_opening(line) || line.contains("] Connected to ") && LOGIN.is_match(line)
}

/// The name on a spoken line ("... [INFO Client 1] Merveil: ..."). Players' chat
/// has #, $, &, % or @ there.
pub fn speaker(line: &str) -> Option<&str> {
    static SPEAKER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\] ([^:#$&%@\]][^:\]]*): ").unwrap());
    SPEAKER.captures(line).map(|c| c.get(1).unwrap().as_str())
}
/// Written by the client itself, as all that is spoken is.
pub fn is_info(line: &str) -> bool {
    line.match_indices("[INFO Client ").any(|(at, m)| { let rest = line[at + m.len()..].trim_start_matches(|c: char| c.is_ascii_digit()); rest.len() < line.len() - at - m.len() && rest.starts_with(']') })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lines() {
        let l = |s: &str| format!("2026/12/24 10:00:00 1 abc [INFO Client 1] {s}");
        for two in [false, true] {
            assert_eq!(read(&l(": Zed (Slayer) is now level 90"), two), Some(Said::Level { who: "Zed".into(), class: "Slayer".into(), level: 90 }));
            assert_eq!(read(&l(": Zed has been slain."), two), Some(Said::Death("Zed".into())));
            assert_eq!(read(&l(": AFK mode is now ON. Autoreply \"x\""), two), Some(Said::Afk(true)));
            assert_eq!(read(&l("#Zed: has been slain."), two), None);
            assert_eq!(read(&l("Generating level 83 area \"MapA\" with seed 7"), two), Some(Said::Area { id: "MapA".into(), level: 83, seed: "7".into() }));
        }
        assert_eq!(read(&l("[SCENE] Set Source [Sel Khari Sanctuary ]"), true), Some(Said::Zone("Sel Khari Sanctuary".into())));
        assert_eq!(read(&l("[SCENE] Set Source [Act 3]"), true), None);
        assert_eq!((speaker(&l("Einhar, Beastmaster: Ha!")), speaker(&l("#Zed: hi")), is_info(&l("x"))), (Some("Einhar, Beastmaster"), None, true));
        assert!(is_game_start(&l("Connected to ams.login.pathofexile2.com in 3ms.")) && !is_game_start(&l("Connected to x.pathofexile.com")));
    }
}
