//! The wording tables' patterns that need more than a prefix or suffix, matched
//! by hand. A test runs each against its source in the table.

use crate::js::is_space;

/// The digits a text ends in, and what's before them.
fn trailing_digits(text: &str) -> Option<(&str, &str)> {
    let at = text.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    (at < text.len()).then(|| text.split_at(at))
}

/// ` \(Tier (\d+)\)$`: the whole match and the tier.
pub fn map_tier(text: &str) -> Option<(&str, &str)> {
    let (before, tier) = trailing_digits(text.strip_suffix(')')?)?;
    let before = before.strip_suffix(" (Tier ")?;
    Some((&text[before.len()..], tier))
}

/// `^Currently has \d+ Charges$`
pub fn flask_charges(text: &str) -> bool {
    text.strip_prefix("Currently has ")
        .and_then(|t| t.strip_suffix(" Charges"))
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// `^Requires (?<job>.+) \(Level (?<level>\d+)(?:\s*\(unmet\))?\)$`
pub fn heist_job(text: &str) -> Option<(&str, &str)> {
    let text = text.strip_prefix("Requires ")?.strip_suffix(')')?;
    let text = text.strip_suffix("(unmet)").map_or(text, |t| t.trim_end_matches(is_space));
    let (before, level) = trailing_digits(text)?;
    Some((before.strip_suffix(" (Level ").filter(|job| !job.is_empty())?, level))
}

/// `^Heist Target: .+ \((.+)\)$`
pub fn heist_target(text: &str) -> Option<&str> {
    let text = text.strip_prefix("Heist Target: ")?.strip_suffix(')')?;
    text.rmatch_indices(" (").map(|(at, _)| (at, &text[at + 2..])).find(|(at, t)| *at > 0 && !t.is_empty()).map(|m| m.1)
}

/// `^(.+?)% Increased$`. PoE 2's `(.*)` differs only for "% Increased" alone,
/// which reads as 0 there; `empty` says whether that counts.
pub fn increased(text: &str, empty: bool) -> Option<&str> {
    text.strip_suffix("% Increased").filter(|n| empty || !n.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Game, GameData};
    use regex::Regex;

    const SAMPLES: &[&str] = &[
        "Strand Map (Tier 16)",
        " (Tier 1)",
        "(Tier 1)",
        "Map (Tier )",
        "Map (Tier 5) x",
        "A (Tier 3) (Tier 4)",
        "Currently has 0 Charges",
        "Currently has  Charges",
        "Currently has 60 Charges.",
        "Requires Lockpicking (Level 5)",
        "Requires Brute Force (Level 3 (unmet))",
        "Requires Brute Force (Level 3(unmet))",
        "Requires  (Level 3)",
        "Requires A (Level 2) (Level 3)",
        "Requires A (Level )",
        "Heist Target: Crest (Priceless)",
        "Heist Target: A (B) (C)",
        "Heist Target: A (B (C)",
        "Heist Target: A ()",
        "Heist Target: A (B) ()",
        "Heist Target:  (B)",
        "Heist Target: (B)",
        "20% Increased",
        "% Increased",
        "20% increased",
        "",
    ];

    #[test]
    fn hand_written_matchers_agree_with_the_table() {
        for game in [Game::Poe1, Game::Poe2] {
            let data = GameData::from_text(game, String::new(), String::new()).unwrap();
            let s = data.strings;
            let re = |p: crate::data::client_strings::Pattern| Regex::new(p.source().unwrap()).unwrap();
            let (tier, flask, job) = (re(s.map_tier), re(s.flask_charges), re(s.heist_contract_job));
            let (target, incr) = (re(s.heist_contract_target), re(s.modifier_increased));
            for text in SAMPLES {
                let caps = |re: &Regex, a: usize, b: usize| {
                    re.captures(text).map(|c| (c.get(a).unwrap().as_str().to_owned(), c.get(b).unwrap().as_str().to_owned()))
                };
                let own = |x: Option<(&str, &str)>| x.map(|(a, b)| (a.to_owned(), b.to_owned()));
                assert_eq!(own(map_tier(text)), caps(&tier, 0, 1), "{text}");
                assert_eq!(flask_charges(text), flask.is_match(text), "{text}");
                assert_eq!(own(heist_job(text)), caps(&job, 1, 2), "{text}");
                assert_eq!(heist_target(text).map(str::to_owned), caps(&target, 1, 1).map(|c| c.0), "{text}");
                assert_eq!(
                    increased(text, data.is_poe2()).map(str::to_owned),
                    caps(&incr, 1, 1).map(|c| c.0),
                    "{text}"
                );
            }
        }
    }
}
