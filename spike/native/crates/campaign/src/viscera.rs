//! 3.30 Covens of Umbra: the Viscera the boss of a campaign zone drops, for the
//! guide's card. Goes with the league, as today's wickerman/ does.
use serde::Deserialize;
use std::path::Path;

#[derive(Clone, PartialEq, Debug, Deserialize)]
pub struct Tier { pub label: String, /** Its lines, with their ranges. */ pub text: String }
#[derive(Clone, PartialEq, Debug, Deserialize)]
pub struct From { pub n: i64, pub boss: String, #[serde(default)] pub zone: Option<String>, /** The game hasn't confirmed it. */ #[serde(default)] pub unsure: bool }
#[derive(Clone, PartialEq, Debug, Deserialize)]
pub struct Viscera { pub name: String, pub slot: String, pub tiers: Vec<Tier>, #[serde(default)] pub act: Option<From> }

/// Those a boss of the campaign drops; none where the file isn't there.
pub fn read(data: &Path) -> Vec<Viscera> {
    #[derive(Deserialize)]
    struct Table { viscera: Vec<Viscera> }
    let table = std::fs::read(data.join("data/league/viscera.json")).ok().and_then(|t| serde_json::from_slice::<Table>(&t).ok());
    table.map(|t| t.viscera.into_iter().filter(|v| v.act.is_some()).collect()).unwrap_or_default()
}
/// The act as well: zones of acts 6 to 10 have the names of the first ones.
pub fn here(all: &[Viscera], zone: &str, act: Option<i64>) -> Vec<Viscera> {
    let zone = woke_base::text::trim(zone).to_lowercase();
    all.iter().filter(|v| v.act.as_ref().is_some_and(|a| Some(a.n) == act && !zone.is_empty() && a.zone.as_ref().is_some_and(|z| z.to_lowercase() == zone))).cloned().collect()
}
