//! The league list, which league to start on or offer, and league names.
//! `Leagues` holds the state; the caller saves `Saved` in its settings.

use super::poe2;
use crate::js::{date_parse, date_utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const PERMANENT_HC: [&str; 2] = ["Hardcore", "專家模式"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct League {
    pub id: String,
    /// When it opened (ms); from this launch's read only, not last launch's list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_at: Option<f64>,
}

/// PoE 1's answer, as the price check lists it.
pub fn poe1_listed(answer: &Value) -> Vec<League> {
    let truthy = |v: Option<&Value>| !matches!(v, None | Some(Value::Null) | Some(Value::Bool(false)));
    answer
        .as_array()
        .into_iter()
        .flatten()
        .filter(|l| {
            let id = l.get("id").and_then(Value::as_str).unwrap_or("");
            let rules: Vec<&str> = l.get("rules").and_then(Value::as_array).into_iter().flatten().filter_map(|r| r.get("id")?.as_str()).collect();
            !id.is_empty() && !PERMANENT_HC.contains(&id) && !rules.contains(&"NoParties") && !(rules.contains(&"HardMode") && !truthy(l.get("event")))
        })
        .filter_map(|l| {
            let start_at = l.get("startAt").and_then(Value::as_str).and_then(date_parse);
            Some(League { id: l.get("id")?.as_str()?.to_string(), start_at })
        })
        .collect()
}

pub fn poe2_listed(answer: &Value) -> Vec<League> {
    poe2::leagues(answer)
        .into_iter()
        .map(|id| {
            // "HC Conquerors" opens with Conquerors.
            let first = id.strip_prefix("HC ").unwrap_or(&id) == poe2::FIRST_LEAGUE;
            League { start_at: first.then(poe2::first_league_at), id }
        })
        .collect()
}

/// A private league, or a Ruthless one: poe.ninja has no prices for either.
pub fn is_private(id: &str) -> bool {
    let numbered = id.strip_suffix(')').and_then(|s| s.rsplit_once("(PL")).is_some_and(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    id.contains("Ruthless") || numbered
}

const PERMANENT: [&str; 5] = ["Standard", "Hardcore", "Early Access Standard", "標準模式", "專家模式"];

fn is_hardcore(id: &str) -> bool {
    PERMANENT_HC.contains(&id) || id.starts_with("Hardcore ") || id.starts_with("HC ")
}

/// Where a saved league that's gone moves to: the second listed (the challenge
/// league), or the only one; a hardcore one only for a hardcore player.
pub fn fallback(ids: &[String], saved: Option<&str>) -> Option<String> {
    let pick = ids.get(1).or(ids.first())?;
    let find = |f: &dyn Fn(&str) -> bool| ids.iter().find(|id| f(id));
    let chosen = if saved.is_some_and(is_hardcore) {
        let names = match pick.as_str() {
            "Standard" => vec!["Hardcore".to_string()],
            "標準模式" => vec!["專家模式".to_string()],
            _ => vec![format!("Hardcore {pick}"), format!("HC {pick}")],
        };
        if is_hardcore(pick) { pick } else { find(&|id| names.iter().any(|n| n == id)).unwrap_or(pick) }
    } else if !is_hardcore(pick) {
        pick
    } else {
        find(&|id| id == "Standard" || id == "標準模式").or_else(|| find(&|id| !is_hardcore(id))).unwrap_or(pick)
    };
    Some(chosen.clone())
}

/// A new league of the picked one's kind that wasn't listed on an earlier launch.
pub fn new_offer(list: &[String], known: Option<&[String]>, selected: Option<&str>) -> Option<String> {
    let (known, selected) = (known?, selected.filter(|s| !s.is_empty())?);
    list.iter().find(|id| !known.contains(id) && !PERMANENT.contains(&id.as_str()) && is_hardcore(id) == is_hardcore(selected) && *id != selected).cloned()
}

/// What's listed now plus what was before, 40 at most.
pub fn remember(list: &[String], known: &[String]) -> Vec<String> {
    let mut out = list.to_vec();
    for id in known {
        if !out.contains(id) {
            out.push(id.clone());
        }
    }
    out.truncate(40);
    out
}

/// The wait before the list is read again: half an hour, or 5 minutes while a
/// league known to open isn't listed yet. `spread` (0 to 1) adds up to 2 minutes.
pub fn check_delay(opens_at: Option<f64>, now: f64, spread: f64) -> f64 {
    const CHECK: f64 = 30.0 * 60_000.0;
    let wait = match opens_at {
        Some(at) if now < at => CHECK.min(at - now),
        Some(at) if now - at < 3.0 * 3_600_000.0 => 5.0 * 60_000.0,
        _ => CHECK,
    };
    wait + crate::js::round(spread * 120_000.0)
}

/// The wait before a failed launch read is tried again.
pub fn retry_delay(failures: u32) -> f64 {
    [60_000.0, 120_000.0, 300_000.0][failures.clamp(1, 3) as usize - 1]
}

/// What the caller keeps in its settings, one per game.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    pub league_id: Option<String>,
    pub list: Vec<String>,
    /// Leagues seen on earlier launches; None before the first.
    pub known: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default)]
pub struct Leagues {
    pub poe2: bool,
    pub list: Vec<League>,
    pub saved: Saved,
    /// A league that opened since the last launch, offered in the price check.
    pub offer: Option<String>,
    pub error: Option<String>,
    failures: u32,
}

impl Leagues {
    /// Starts from last launch's list, so a failed read still has a league.
    pub fn new(poe2: bool, saved: Saved) -> Self {
        let list = saved.list.iter().map(|id| League { id: id.clone(), start_at: None }).collect();
        Leagues { poe2, list, saved, ..Default::default() }
    }

    pub fn selected(&self) -> Option<&str> {
        self.saved.league_id.as_deref().filter(|s| !s.is_empty())
    }

    /// The league poe.ninja's prices are for: the picked one, unless it is
    /// private, Ruthless or no longer listed.
    pub fn popular(&self) -> Option<&str> {
        self.selected().filter(|id| !is_private(id) && self.list.iter().any(|l| l.id == *id))
    }

    pub fn started_at(&self) -> Option<f64> {
        self.list.iter().find(|l| Some(l.id.as_str()) == self.selected())?.start_at
    }

    /// Takes the launch read's answer. Ok: the wait until `checked`'s read;
    /// a failed one: until the next try.
    pub fn loaded(&mut self, answer: Result<Vec<League>, String>, now: f64, spread: f64) -> f64 {
        match answer {
            Err(e) => {
                self.error = Some(e);
                self.failures += 1;
                retry_delay(self.failures)
            }
            Ok(list) => {
                self.error = None;
                self.failures = 0;
                self.list = list;
                let ids: Vec<String> = self.list.iter().map(|l| l.id.clone()).collect();
                let picked = self.selected().map(String::from);
                if self.poe2 && picked.is_none() && ids.iter().any(|id| id == poe2::FIRST_LEAGUE) {
                    self.saved.league_id = Some(poe2::FIRST_LEAGUE.into());
                } else if !picked.as_ref().is_some_and(|p| ids.contains(p) || is_private(p)) {
                    self.saved.league_id = fallback(&ids, picked.as_deref());
                }
                self.remember_list();
                self.next_check(now, spread)
            }
        }
    }

    /// A later read: lists and offers a new league, never moves the pick. A
    /// failed one just waits for the next.
    pub fn checked(&mut self, answer: Result<Vec<League>, String>, now: f64, spread: f64) -> f64 {
        if let Ok(list) = answer {
            self.list = list;
            self.remember_list();
        }
        self.next_check(now, spread)
    }

    fn next_check(&self, now: f64, spread: f64) -> f64 {
        let waiting = self.poe2 && !self.list.iter().any(|l| l.id == poe2::FIRST_LEAGUE);
        check_delay(waiting.then(poe2::first_league_at), now, spread)
    }

    fn remember_list(&mut self) {
        let ids: Vec<String> = self.list.iter().map(|l| l.id.clone()).collect();
        self.offer = new_offer(&ids, self.saved.known.as_deref(), self.selected());
        // A league offered stays unknown until it's picked or turned down.
        let seen: Vec<String> = ids.iter().filter(|id| Some(*id) != self.offer.as_ref()).cloned().collect();
        self.saved.known = Some(remember(&seen, self.saved.known.as_deref().unwrap_or(&[])));
        self.saved.list = ids;
    }

    pub fn settle_offer(&mut self, pick: bool) {
        let Some(id) = self.offer.take() else { return };
        if pick {
            self.saved.league_id = Some(id.clone());
        }
        self.saved.known = Some(remember(&[id], self.saved.known.as_deref().unwrap_or(&[])));
    }
}

/// A league's name for a tight spot: its first word, the mode kept in front.
pub fn short_name(id: &str) -> String {
    let mut words = id.split_whitespace().peekable();
    let mut left = words.clone().count();
    let mut out: Vec<&str> = vec![];
    let mode = |w: &str| match w {
        "HC" | "Hardcore" => Some("HC"),
        "SSF" => Some("SSF"),
        "R" | "Ruthless" => Some("R"),
        _ => None,
    };
    while left > 1
        && let Some(m) = words.peek().and_then(|w| mode(w))
    {
        out.push(m);
        words.next();
        left -= 1;
    }
    let mut first = words.next().unwrap_or("");
    if ["The", "A", "An", "My", "Our"].contains(&first)
        && let Some(next) = words.peek().filter(|w| !w.starts_with('('))
    {
        first = next;
    }
    out.push(first);
    out.join(" ")
}

pub const DAY_MS: f64 = 86_400_000.0;

/// The league's day number at `at`: its first 24 hours are day 1.
pub fn league_day(start: f64, at: f64) -> f64 {
    ((at - start) / DAY_MS).floor() + 1.0
}

/// Past leagues and when each opened, oldest first. Add each new one.
pub fn past_leagues(poe2: bool) -> Vec<(&'static str, f64)> {
    if poe2 {
        vec![("Runes of Aldur", date_utc(2026, 5, 29, 20)), ("Forbidden Rites", date_utc(2026, 9, 4, 20)), (poe2::FIRST_LEAGUE, poe2::first_league_at())]
    } else {
        vec![
            ("Keepers", date_utc(2025, 10, 31, 19)),
            ("Mirage", date_utc(2026, 3, 6, 19)),
            ("Allflame", date_utc(2026, 7, 24, 18)),
            ("Covens", date_utc(2026, 11, 13, 19)),
        ]
    }
}

/// When a PoE 2 league opened; an "HC " one opens with its softcore one.
pub fn poe2_league_start(league: &str) -> Option<f64> {
    (league.strip_prefix("HC ").unwrap_or(league) == poe2::FIRST_LEAGUE).then(poe2::first_league_at)
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LastLeague {
    /// poe.ninja's name for it ("Allflame", "Hardcore Allflame").
    pub league: String,
    pub start: f64,
    /// When the league you play opened.
    pub this_start: f64,
}

/// The league before `league`, in the same mode, or None (permanent, private,
/// event and SSF leagues). `started_at`: GGG's start date for `league`.
pub fn last_league(league: &str, started_at: Option<f64>, poe2: bool) -> Option<LastLeague> {
    let table = past_leagues(poe2);
    let none = matches!(league, "" | "Standard" | "Hardcore" | "Solo Self-Found" | "Hardcore SSF") || league.contains("SSF") || is_private(league);
    if none {
        return None;
    }
    let hc = league.strip_prefix("Hardcore ").or(league.strip_prefix("HC "));
    let prefix = match hc {
        Some(_) if poe2 => "HC ",
        Some(_) => "Hardcore ",
        None => "",
    };
    let base = hc.unwrap_or(league);
    let named = |(name, start): (&str, f64), this_start| Some(LastLeague { league: format!("{prefix}{name}"), start, this_start });
    match table.iter().position(|(name, _)| *name == base) {
        Some(0) => None,
        Some(i) => named(table[i - 1], started_at.unwrap_or(table[i].1)),
        None => {
            // Newer than the table: its newest is the last league, unless this
            // opened too soon after it to be the next challenge league.
            let newest = *table.last()?;
            let at = started_at.filter(|at| *at > newest.1 + 84.0 * DAY_MS)?;
            named(newest, at)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }
    fn listed(list: &[&str]) -> Result<Vec<League>, String> {
        Ok(list.iter().map(|id| League { id: id.to_string(), start_at: None }).collect())
    }

    // league-name.test.ts
    #[test]
    fn short_names() {
        for (id, want) in [
            ("Conquerors of Wraeclast", "Conquerors"),
            ("The Forbidden Sanctum", "Forbidden"),
            ("Masters of Chaos (PL12345)", "Masters"),
            ("A New Dawn (PL123)", "New"),
            ("My Guild (PL2)", "Guild"),
            ("Hardcore", "Hardcore"),
            ("Ruthless", "Ruthless"),
            ("HC Conquerors of Wraeclast", "HC Conquerors"),
            ("SSF Standard", "SSF Standard"),
            ("HC SSF Settlers of Kalguur", "HC SSF Settlers"),
            ("Ruthless Settlers of Kalguur", "R Settlers"),
        ] {
            assert_eq!(short_name(id), want);
        }
    }

    // league-launch.test.ts
    #[test]
    fn offers_a_new_league_once() {
        assert_eq!(new_offer(&ids(&["Standard", "Allflame"]), None, Some("Allflame")), None);
        let known = ids(&["Standard", "Hardcore Allflame"]);
        assert_eq!(new_offer(&ids(&["Standard", "Veilborn", "Hardcore Veilborn"]), Some(&known), Some("Hardcore Allflame")).as_deref(), Some("Hardcore Veilborn"));

        let mut l = Leagues::new(false, Saved { league_id: Some("Allflame".into()), list: ids(&["Standard", "Allflame"]), known: Some(ids(&["Standard", "Allflame"])) });
        assert_eq!(l.loaded(Err("down".into()), 0.0, 0.0), 60_000.0);
        assert_eq!((l.selected(), l.error.as_deref()), (Some("Allflame"), Some("down")));
        l.loaded(listed(&["Standard", "Veilborn", "Hardcore Veilborn", "Allflame"]), 0.0, 0.0);
        assert_eq!((l.offer.as_deref(), l.selected()), (Some("Veilborn"), Some("Allflame")));
        assert!(!l.saved.known.clone().unwrap().contains(&"Veilborn".to_string()));
        l.settle_offer(true);
        assert_eq!((l.offer.as_deref(), l.selected()), (None, Some("Veilborn")));
        assert_eq!([1, 2, 3, 9].map(retry_delay), [60_000.0, 120_000.0, 300_000.0, 300_000.0]);
        assert_eq!(remember(&[], &(0..60).map(|i| format!("L{i}")).collect::<Vec<_>>()).len(), 40);
    }

    // poe2-first-league.test.ts
    #[test]
    fn poe2_starts_on_the_challenge_league() {
        let list = ["Standard", poe2::FIRST_LEAGUE, "HC Conquerors of Wraeclast"];
        for (saved, listed_now, want) in [
            (None, &list[..], poe2::FIRST_LEAGUE),
            (Some("Runes of Aldur"), &list[..], poe2::FIRST_LEAGUE),
            (Some("HC Conquerors of Wraeclast"), &list[..], "HC Conquerors of Wraeclast"),
            (Some("HC Runes of Aldur"), &list[..], "HC Conquerors of Wraeclast"),
            (Some("Runes of Aldur"), &["Standard", "HC Conquerors of Wraeclast"][..], "Standard"),
            (Some("Mine (PL12)"), &list[..], "Mine (PL12)"),
        ] {
            let mut l = Leagues::new(true, Saved { league_id: saved.map(String::from), ..Default::default() });
            l.loaded(listed(listed_now), 0.0, 0.0);
            assert_eq!(l.selected(), Some(want), "{saved:?}");
        }
    }

    #[test]
    fn poe1_answer() {
        let answer = json!([
            { "id": "Standard", "rules": [], "startAt": "2013-01-23T21:00:00Z" },
            { "id": "Hardcore", "rules": [{ "id": "Hardcore" }] },
            { "id": "SSF Covens", "rules": [{ "id": "NoParties" }] },
            { "id": "Ruthless Covens", "rules": [{ "id": "HardMode" }] },
            { "id": "Ruthless Event", "event": true, "rules": [{ "id": "HardMode" }] },
            { "id": "Covens", "rules": [], "startAt": null }
        ]);
        let got: Vec<_> = poe1_listed(&answer).into_iter().map(|l| l.id).collect();
        assert_eq!(got, ["Standard", "Ruthless Event", "Covens"]);
    }

    #[test]
    fn last_leagues() {
        let l = last_league("Hardcore Covens", None, false).unwrap();
        assert_eq!((l.league.as_str(), l.start), ("Hardcore Allflame", date_utc(2026, 7, 24, 18)));
        assert_eq!(last_league("HC Conquerors of Wraeclast", None, true).unwrap().league, "HC Forbidden Rites");
        assert_eq!(last_league("Keepers", None, false), None);
        assert_eq!(last_league("Standard", None, false), None);
        assert_eq!(last_league("Next", Some(date_utc(2026, 12, 1, 0)), false), None);
        assert_eq!(last_league("Next", Some(date_utc(2027, 3, 1, 0)), false).unwrap().league, "Covens");
    }
}
