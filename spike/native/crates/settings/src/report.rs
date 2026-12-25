//! What a problem report says of the settings, and which names in them it must not show.
use crate::{Game, Settings};
use serde_json::Value;

pub fn tools_on(s: &Settings) -> String {
    let on: Vec<&str> = s.book().modules.iter().filter(|m| !m.id.starts_with("apt-") && s.module_on(&m.id)).map(|m| m.id.as_str()).collect();
    format!("Tools on: {}", if on.is_empty() { "none".into() } else { on.join(", ") })
}
/// PoE 2 names its game and its own league; PoE 1's lines read as they always have.
pub fn lines(s: &Settings) -> Vec<String> {
    let poe2 = s.game == Game::Poe2;
    let league = if poe2 { &s.value["woke"]["poe2"]["leagueId"] } else { &s.value["leagueId"] };
    let league = format!("League: {}", league.as_str().filter(|l| !l.is_empty()).unwrap_or("not set"));
    poe2.then(|| "Game: Path of Exile 2".to_string()).into_iter().chain([tools_on(s), league]).collect()
}
/// The account and the characters followed, in both games.
pub fn names(settings: &Value) -> Vec<String> {
    let account = settings["accountName"].as_str().unwrap_or("");
    let plain = account.rsplit_once('#').filter(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).map_or(account, |(name, _)| name);
    let followed = settings["widgets"].as_array().into_iter().flatten().filter(|w| ["woke-campaign", "woke-run-timer"].iter().any(|k| w["wmType"] == *k))
        .flat_map(|w| ["charName", "charNamePoe2"].into_iter().filter_map(|k| w[k].as_str()));
    let mut out: Vec<String> = vec![];
    for n in [plain, account].into_iter().chain(followed).map(str::trim).filter(|n| !n.is_empty()) { if !out.iter().any(|o| o == n) { out.push(n.into()) } }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Book;
    use serde_json::json;
    #[test]
    fn a_report_says_the_league_and_hides_the_names() {
        for (game, first) in [(Game::Poe1, "Tools on: "), (Game::Poe2, "Game: Path of Exile 2")] {
            let mut v = Book::of(game).default.clone();
            (v["leagueId"], v["woke"]["poe2"]["leagueId"]) = ("One".into(), "Two".into());
            let l = lines(&Settings::new(game, v));
            assert!(l[0].starts_with(first) && l.last().unwrap() == if game == Game::Poe2 { "League: Two" } else { "League: One" }, "{l:?}");
        }
        let v = json!({ "accountName": "Some#1234", "widgets": [{ "wmType": "woke-campaign", "charName": " A ", "charNamePoe2": "B" }, { "wmType": "woke-run-timer", "charName": "A" }, { "wmType": "other", "charName": "C" }] });
        assert_eq!(names(&v), ["Some", "Some#1234", "A", "B"]);
        assert!(names(&json!({})).is_empty());
    }
}
