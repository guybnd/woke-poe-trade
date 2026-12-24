//! What a line of the log says. English lines only. Ported from
//! campaign/log-parse.ts and poe2/client-log.ts.
use regex::Regex;
use std::sync::LazyLock;

#[derive(Clone, PartialEq, Debug)]
pub enum Said {
    /// `seed`: the instance's own number, empty in old clients. The same one
    /// again when you come back through a portal.
    Area { id: String, level: u32, seed: String },
    Zone(String),
    Level { who: String, class: String, level: u32 },
    /// The game started again: its log's new section.
    Opening,
    Afk(bool),
    /// Yours, or a party member's.
    Death(String),
}

fn digits(s: &str) -> Option<(u32, &str)> {
    let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    Some((s[..end].parse().ok()?, &s[end..]))
}
/// `83 area "MapWorldsStrand" with seed 12`, and what comes after it.
fn area(rest: &str) -> Option<(Said, &str)> {
    let (level, rest) = digits(rest)?;
    let (id, rest) = rest.strip_prefix(" area \"")?.split_once('"').filter(|(id, _)| !id.is_empty())?;
    let (seed, rest) = rest.strip_prefix(" with seed ").map(|r| r.split_at(r.find(|c: char| !c.is_ascii_digit()).unwrap_or(r.len()))).filter(|s| !s.0.is_empty()).unwrap_or(("", rest));
    Some((Said::Area { id: id.into(), level, seed: seed.into() }, rest))
}
/// `Name (Class) is now level 12`.
fn level(t: &str) -> Option<Said> {
    let (who, rest) = t.split_once(" (")?;
    let (class, rest) = rest.split_once(") is now level ")?;
    let plain = !who.is_empty() && !who.contains(char::is_whitespace) && !class.is_empty() && !class.contains(')');
    let n = rest.trim_end();
    if !plain || !n.bytes().all(|b| b.is_ascii_digit()) { return None }
    Some(Said::Level { who: who.into(), class: class.into(), level: n.parse().ok()? })
}
fn entered(t: &str) -> Option<Said> {
    let name = t.strip_prefix("You have entered ").filter(|n| !n.is_empty())?;
    Some(Said::Zone(name.strip_suffix('.').filter(|n| !n.is_empty()).unwrap_or(name).into()))
}
/// What the game itself says: after "] : ". Players' chat never has it there.
fn system(line: &str) -> Option<&str> { line.split_once("] : ").map(|s| s.1) }

fn poe1(line: &str) -> Option<Said> {
    if let Some((said, _)) = line.split_once("Generating level ").and_then(|s| area(s.1)) { return Some(said) }
    let t = system(line)?;
    entered(t).or_else(|| level(t))
}
/// Scenes that are screens, not places.
fn is_screen(name: &str) -> bool {
    let numbered = |p: &str| name.strip_prefix(p).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    matches!(name, "(null)" | "(unknown)" | "Interlude" | "Atlas") || numbered("Act ") || numbered("Interlude ")
}
/// The part after "[INFO Client 1234] ".
fn body(line: &str) -> Option<&str> {
    let mut from = 0;
    while let Some(at) = line[from..].find(" Client ") {
        let (before, after) = (&line[..from + at], &line[from + at + 8..]);
        let tag = before.rsplit_once('[').is_some_and(|(_, t)| !t.is_empty() && t.bytes().all(|b| b.is_ascii_uppercase()));
        if tag && let Some((_, rest)) = digits(after) && let Some(rest) = rest.strip_prefix("] ") { return Some(rest.trim_end()) }
        from += at + 8;
    }
    None
}
fn poe2(line: &str) -> Option<Said> {
    let t = body(line)?;
    if t.starts_with('[') {
        let name = t.strip_prefix("[SCENE] Set Source [")?.strip_suffix(']')?.trim();
        return (!is_screen(name)).then(|| Said::Zone(name.into()))
    }
    if let Some(rest) = t.strip_prefix("Generating level ") { return area(rest).filter(|a| a.1.is_empty()).map(|a| a.0) }
    let t = t.strip_prefix(": ")?;
    level(t).or_else(|| entered(t))
}

/// In the running game's way.
pub fn read(line: &str, in_poe2: bool) -> Option<Said> {
    if let Some(s) = if in_poe2 { poe2(line) } else { poe1(line) } { return Some(s) }
    if is_opening(line) { return Some(Said::Opening) }
    let t = system(line)?;
    if let Some(m) = t.strip_prefix("AFK mode is now ") { return if m.starts_with("ON") { Some(Said::Afk(true)) } else if m.starts_with("OFF") { Some(Said::Afk(false)) } else { None } }
    let who = t.trim_end().strip_suffix(" has been slain.")?;
    Some(Said::Death(who.into())).filter(|_| !who.is_empty() && !who.contains(char::is_whitespace))
}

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
    line.match_indices("[INFO Client ").any(|(at, m)| digits(&line[at + m.len()..]).is_some_and(|d| d.1.starts_with(']')))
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
