//! The bosses, what they take and what they can drop. No drop rate is
//! published: a `chance` is what players counted, an estimate is a guess.
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use woke_net::js::encode_uri_component;
use woke_net::prices::variable::is_variable;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier { Uber, Pinnacle, Nightmare }

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Entry { pub name: String, pub qty: f64 }

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Drop {
    pub name: String,
    /// Of one kill, 0 to 1. None: nobody has counted.
    pub chance: Option<f64>,
    pub qty: Option<f64>,
    /// The row to price it by, as "1" for a level 1 gem.
    pub variant: Option<String>,
    /// Falls unidentified, and what it rolls sets its price.
    #[serde(skip)]
    pub variable: bool,
    /// `qty` belongs to the estimate: copies past one a kill.
    pub estimate_qty: bool,
}
impl Drop {
    pub fn new(name: &str) -> Drop { Drop { name: name.into(), ..Drop::default() } }
}

/// Where the counted chances, or the list, come from.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Source { pub label: String, pub url: String, /** How many kills were counted. */ pub kills: Option<f64>, pub note: Option<String> }
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct EstimateSource { pub label: String, pub url: Option<String> }

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Boss {
    pub id: String,
    pub name: String,
    pub tier: Tier,
    pub entry: Vec<Entry>,
    /// Not known yet: no profit until the entry counts as free.
    #[serde(default)]
    pub entry_unknown: bool,
    /// Its arena isn't known: the app can't tell when you fight it.
    #[serde(default)]
    pub arena_unknown: bool,
    /// Getting there and the fight.
    pub run_seconds: f64,
    pub drops: Vec<Drop>,
    pub source: Option<Source>,
    /// In percent, by drop.
    #[serde(default)]
    pub estimates: HashMap<String, f64>,
    pub estimate_source: Option<EstimateSource>,
}

/// PoE 1's pinnacle bosses. The Nightmare maps are in `nightmare`: they follow a setting.
pub fn poe1() -> &'static [Arc<Boss>] {
    static B: OnceLock<Vec<Arc<Boss>>> = OnceLock::new();
    B.get_or_init(|| {
        let mut all: Vec<Boss> = serde_json::from_str(include_str!("../data/poe1.json")).expect("PoE 1's bosses");
        for d in all.iter_mut().flat_map(|b| &mut b.drops) { d.variable = is_variable(&d.name, false) }
        all.into_iter().map(Arc::new).collect()
    })
}
/// The bosses an arena can hold: the log's level tells which of the two it is.
/// Uber fights are level 85, the normal ones 83 or 84.
pub fn at_level(bosses: Vec<Arc<Boss>>, level: Option<u32>) -> Vec<Arc<Boss>> {
    let Some(level) = level else { return bosses };
    let tier = if level >= 85 { Tier::Uber } else { Tier::Pinnacle };
    if bosses.iter().any(|b| b.tier == tier) { bosses.into_iter().filter(|b| b.tier == tier).collect() } else { bosses }
}

// ---- PoE 2 ----

/// A boss of PoE 2 as data/poe2.json has it. Its uniques come from the game data.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Spec {
    id: String,
    name: String,
    /// Its arenas, by the ids the log has.
    areas: Vec<String>,
    entry: Option<Vec<Entry>>,
    run_seconds: f64,
    /// Drops besides its uniques.
    #[serde(default)]
    extra: Vec<String>,
    /// The arena is an area of the campaign or a league too, below this level.
    min_level: Option<u32>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Poe2 { estimate: String, wiki: String, bosses: Vec<Spec> }
fn specs() -> &'static Poe2 {
    static B: OnceLock<Poe2> = OnceLock::new();
    B.get_or_init(|| serde_json::from_str(include_str!("../data/poe2.json")).expect("PoE 2's bosses"))
}

/// What the game data says of a unique (data/poe2/uniques.json), as far as it matters here.
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Unique { removed: bool, no_drop: bool, from: Vec<String> }

/// `uniques`: data/poe2/uniques.json. One unique a kill, any of its list alike, is the estimate.
pub fn poe2(uniques: &[u8]) -> Result<Vec<Arc<Boss>>, serde_json::Error> {
    #[derive(Deserialize)]
    struct File { uniques: HashMap<String, Unique> }
    let file: File = serde_json::from_slice(uniques)?;
    let all = specs();
    Ok(all.bosses.iter().map(|s| {
        let mut names: Vec<&str> = file.uniques.iter().filter(|(_, u)| !u.removed && !u.no_drop && u.from.contains(&s.name)).map(|(n, _)| n.as_str()).collect();
        names.sort_unstable();
        let url = format!("{}{}", all.wiki, encode_uri_component(&s.name.replace(' ', "_")));
        Arc::new(Boss {
            id: s.id.clone(), name: s.name.clone(), tier: Tier::Pinnacle,
            entry: s.entry.clone().unwrap_or_default(), entry_unknown: s.entry.is_none(), arena_unknown: s.areas.is_empty(),
            run_seconds: s.run_seconds,
            drops: names.iter().copied().chain(s.extra.iter().map(String::as_str)).map(Drop::new).collect(),
            source: Some(Source { label: "poe2wiki drop list, no rates yet".into(), url: url.clone(), kills: None, note: None }),
            estimates: names.iter().map(|n| (n.to_string(), 100. / names.len() as f64)).collect(),
            estimate_source: (!names.is_empty()).then(|| EstimateSource { label: all.estimate.clone(), url: Some(url) }),
        })
    }).collect())
}
/// The bosses that can be in this area at this level, by id.
pub fn poe2_here(area: &str, level: Option<u32>) -> Vec<&'static str> {
    specs().bosses.iter().filter(|s| s.areas.iter().any(|a| a == area) && s.min_level.is_none_or(|m| level.unwrap_or(0) >= m)).map(|s| s.id.as_str()).collect()
}
