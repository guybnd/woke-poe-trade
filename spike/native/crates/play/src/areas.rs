//! How the log's area ids read, for one game. Ported from shared/map-areas.ts,
//! boss-areas.ts, skip-areas.ts, campaign/log-parse.ts, poe2/area-rules.ts and
//! session-story/logbook-runs.ts.
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

/// PoE 2's areas by id (data/poe2/areas.json).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Table {
    areas: HashMap<String, Area>,
    #[serde(skip)]
    league: HashSet<String>,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Area { name: String, kind: String, act: Option<f64>, interlude: Option<f64> }
impl Table {
    pub fn read(json: &[u8]) -> Result<Table, serde_json::Error> {
        let mut t: Table = serde_json::from_slice(json)?;
        t.league = t.areas.iter().filter(|a| is_league_run(a.0)).map(|a| a.1.name.clone()).collect();
        Ok(t)
    }
    pub fn name(&self, id: &str) -> Option<&str> { self.areas.get(id).map(|a| a.name.as_str()) }
}

/// Areas from the map device that aren't maps you farm: the vaults of 3.30.
/// By the name the game logs, so that a player can add any.
pub const SKIPPED: [&str; 4] = ["Zealot's Vault", "Scholar's Vault", "Arkhon's Vault", "Machinist's Vault"];
fn norm(name: &str) -> String { woke_base::text::trim(name).to_lowercase().replace(['\u{2019}', '\u{2018}'], "'") }
/// As typed in Settings: one per line or with commas between.
pub fn parse_skipped(text: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for name in text.split([',', '\n']).map(woke_base::text::trim).filter(|n| !n.is_empty()) {
        if !out.iter().any(|n| norm(n) == norm(name)) { out.push(name.into()) }
    }
    out
}
/// Known from the area's own line, in any language.
pub fn known_name(id: &str) -> Option<&'static str> {
    Some(match id {
        "MapWorldsMemoryVault1" => "Machinist's Vault",
        "MapWorldsMemoryVault2" => "Zealot's Vault",
        "MapWorldsMemoryVault3" => "Arkhon's Vault",
        "MapWorldsMemoryVault4" => "Scholar's Vault",
        _ => return None,
    })
}

/// PoE 1's boss arenas: their ids, the names the game logs, and Boss runs'
/// entries for them. The Shaper's Realm is the Uber Elder's arena too, so an id
/// always beats a name.
const ARENAS: [(&[&str], &[&str], &[&str]); 22] = [
    (&["MapAtziri1"], &["The Apex of Sacrifice"], &["atziri"]),
    (&["MapAtziri2"], &["The Alluring Abyss"], &["uber-atziri"]),
    (&["MapWorldsShapersRealm"], &["The Shaper's Realm"], &["shaper", "uber-shaper"]),
    (&["MapWorldsElderArena"], &[], &["elder"]),
    (&["MapWorldsElderArenaUber"], &["Absence of Value and Meaning"], &["uber-elder", "uber-uber-elder"]),
    (&["MapWorldsPrimordialBoss1"], &["Seething Chyme"], &["infinite-hunger"]),
    (&["MapWorldsPrimordialBoss2"], &["Polaric Void"], &["black-star"]),
    (&["SettlersBossAlleyway"], &["Abandoned Port"], &["sasan"]),
    (&["SettlersBossPirateCove"], &["Sailor's Folly"], &["lazeth"]),
    (&["SettlersBossFallenStar"], &["Starfall Crater"], &["black-knight"]),
    (&["FaridunLeagueBoss"], &["The Black Barya"], &["saresh"]),
    (&["AzmeriLeagueBoss"], &["Crux of Nothingness"], &["king-in-the-mists"]),
    (&["MapWorldsPrimordialBoss3"], &["Absence of Patience and Wisdom"], &["exarch", "uber-exarch"]),
    (&["MapWorldsPrimordialBoss4"], &["Absence of Symmetry and Harmony"], &["eater", "uber-eater"]),
    (&["MavenBoss"], &["Absence of Mercy and Empathy"], &["maven", "uber-maven"]),
    (&["MavenHub"], &["The Maven's Crucible"], &["feared"]),
    (&["AtlasExilesBoss5"], &["Eye of the Storm"], &["sirus", "uber-sirus"]),
    (&["Synthesis_MapBoss"], &["Cortex"], &["venarius", "uber-cortex"]),
    (&[], &["The Feared"], &["feared"]),
    (&["MapWorldsMemoryBoss1", "MapWorldsMemoryBoss1_Uber"], &["Moment of Trauma"], &["incarnation-of-fear", "uber-incarnation-of-fear"]),
    (&["MapWorldsMemoryBoss2", "MapWorldsMemoryBoss2_Uber"], &["Moment of Loneliness"], &["incarnation-of-neglect", "uber-incarnation-of-neglect"]),
    (&["MapWorldsMemoryBoss3", "MapWorldsMemoryBoss3_Uber"], &["Moment of Reverence"], &["incarnation-of-dread", "uber-incarnation-of-dread"]),
];
/// PoE 1's bosses an area can hold, by Boss runs' ids.
pub fn arena_bosses(id: &str, name: &str) -> Option<&'static [&'static str]> {
    by_id(id).or_else(|| ARENAS.iter().find(|a| a.1.contains(&name)).map(|a| a.2))
}
fn by_id(id: &str) -> Option<&'static [&'static str]> { ARENAS.iter().find(|a| a.0.iter().any(|i| i.eq_ignore_ascii_case(id))).map(|a| a.2) }

fn begins(id: &str, with: &str) -> bool { id.get(..with.len()).is_some_and(|s| s.eq_ignore_ascii_case(with)) }
fn ends(id: &str, with: &str) -> bool { id.len().checked_sub(with.len()).and_then(|at| id.get(at..)).is_some_and(|s| s.eq_ignore_ascii_case(with)) }
fn has(id: &str, part: &str) -> bool { id.to_ascii_lowercase().contains(part) }
fn is_word(s: &str) -> bool { s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') }

/// The act of a campaign area ("1_3_7" is act 3's); 11 is the epilogue.
pub fn act(id: &str) -> Option<u32> {
    let mut parts = id.splitn(3, '_');
    let (a, b, _) = (parts.next()?, parts.next()?, parts.next()?);
    let number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !number(a) || !number(b) { return None }
    b.parse().ok().filter(|n| (1..=11).contains(n))
}

/// A hideout you can claim is run with a waystone first: a map.
fn claimable(id: &str) -> bool {
    begins(id, "MapHideout") && ends(id, "_Claimable") && id.len() >= "MapHideout_Claimable".len() && is_word(id)
}
/// PoE 2's castles and points of interest: runs, but with a level of their own
/// and no waystone.
pub fn is_league_run(id: &str) -> bool { id.starts_with("Conquerors_") }
fn side2(id: &str) -> bool {
    id.starts_with("Abyss_Depths") || id.starts_with("Abyss_Boss") || id == "Delirium_HungerBoss"
        || id.strip_prefix("ExpeditionSubArea_").is_some_and(|r| !r.starts_with("Kalguur_Act") && !(r.ends_with("Boss") && is_word(r)))
}

/// "MapAlpineRidge" -> "Alpine Ridge".
fn spaced(rest: &str, id: &str) -> String {
    let mut out = String::with_capacity(rest.len() + 4);
    let mut small = false;
    for c in rest.chars() {
        let c = if c == '_' { ' ' } else { c };
        if small && c.is_ascii_uppercase() { out.push(' ') }
        small = c.is_ascii_lowercase();
        out.push(c);
    }
    let out = woke_base::text::trim(&out);
    if out.is_empty() { id.into() } else { out.into() }
}

/// Waystone tiers 1 to 16 are area levels 65 to 80.
const TIER_1: u32 = 65;
fn tier2(level: u32) -> Option<u32> { (TIER_1..TIER_1 + 16).contains(&level).then(|| level + 1 - TIER_1) }

/// One game's reading of the areas, with the player's list of those that don't
/// count as maps.
#[derive(Clone, Debug)]
pub struct Rules { table: Option<Table>, poe2: bool, skipped: HashSet<String> }
impl Rules {
    pub fn poe1() -> Rules { Rules::new(false, None) }
    /// Without the table the ids still read by their shape.
    pub fn poe2(table: Option<Table>) -> Rules { Rules::new(true, table) }
    fn new(poe2: bool, table: Option<Table>) -> Rules {
        let mut r = Rules { table, poe2, skipped: HashSet::new() };
        r.skip(None);
        r
    }
    pub fn in_poe2(&self) -> bool { self.poe2 }
    /// The list from Sessions' settings; none: the vaults.
    pub fn skip(&mut self, list: Option<&[String]>) {
        self.skipped = match list { Some(l) => l.iter().map(|n| norm(n)).collect(), None => SKIPPED.iter().map(|n| norm(n)).collect() };
        self.skipped.remove("");
    }
    pub fn is_skipped(&self, name: &str) -> bool { !name.is_empty() && self.skipped.contains(&norm(name)) }
    fn area(&self, id: &str) -> Option<&Area> { self.table.as_ref()?.areas.get(id) }
    fn kind(&self, id: &str) -> Option<&str> { self.area(id).map(|a| a.kind.as_str()).filter(|k| !k.is_empty()) }
    /// The table's name for it (PoE 2).
    pub fn table_name(&self, id: &str) -> Option<&str> { self.area(id).map(|a| a.name.as_str()) }

    /// Run from the map device.
    pub fn is_map(&self, id: &str) -> bool {
        if !self.poe2 { return begins(id, "Map") && !has(id, "hideout") && by_id(id).is_none() && !self.is_side(id) }
        if claimable(id) { return true }
        if let Some(k) = self.kind(id) { return matches!(k, "map" | "unique-map") }
        begins(id, "Map") && !(has(id, "hideout") || has(id, "uberboss") || begins(id, "MapLeaguePortal") || begins(id, "MapVoidReliquary")) && !side2(id)
    }
    /// A map that counts as one: not on the skip list, as far as the id says.
    pub fn is_farmed(&self, id: &str) -> bool { self.is_map(id) && !known_name(id).is_some_and(|n| self.is_skipped(n)) }
    /// Reached from inside a map: time there is the map's.
    pub fn is_side(&self, id: &str) -> bool {
        if self.poe2 { return side2(id) }
        ["MapSideArea", "AbyssLeague", "EndGame_Labyrinth_Trials", "SettlersBossFallenStar", "MapAtlasEncounter"].iter().any(|p| begins(id, p))
    }
    /// Those and Chayula's tower.
    pub fn stays_in_run(&self, id: &str) -> bool { self.is_side(id) || begins(id, "ChayulaLeagueTower") }
    pub fn is_boss(&self, id: &str) -> bool {
        if !self.poe2 { return by_id(id).is_some() }
        if let Some(k) = self.kind(id) { return matches!(k, "boss" | "pinnacle") }
        has(id, "uberboss") || begins(id, "BreachDomain") || has(id, "leagueboss") || begins(id, "Abyss_Boss")
            || ["_pinnacle", "_TowerBoss", "_HungerBoss", "_Vampire_Arena"].iter().any(|e| ends(id, e))
    }
    /// A town, or a hub that works like one: a stash and no monsters.
    pub fn is_town_like(&self, id: &str) -> bool {
        if self.poe2 {
            if claimable(id) { return false }
            if id.eq_ignore_ascii_case("Abyss_Hub") { return true }
            if let Some(k) = self.kind(id) { return matches!(k, "town" | "hideout" | "hub") }
            return has(id, "hideout") || ends(id, "_town")
        }
        ends(id, "_town") || ["hideout", "heisthub", "menagerie", "sanctumfoyer", "abyss_hub"].iter().any(|h| has(id, h)) || id.eq_ignore_ascii_case("KalguuranSettlersLeague")
    }
    /// Endgame play that isn't a map: boss arenas, Delve, Heist, Sanctum,
    /// logbooks. Campaign, towns and hideouts never.
    pub fn is_endgame(&self, id: &str, level: u32) -> bool {
        if self.is_town_like(id) { return false }
        if !self.poe2 {
            if act(id).is_some() || begins(id, "Delve_Main") || begins(id, "HeistHub") || has(id, "labyrinth") { return false }
            return self.is_boss(id) || level >= 68
        }
        if let Some(a) = self.area(id) {
            match a.kind.as_str() {
                "act" | "interlude" => return false,
                // Met in an act, but run at endgame levels too.
                "trial" | "league" => {}
                _ if a.act.is_some() || a.interlude.is_some() => return false,
                "boss" | "pinnacle" => return true,
                _ => {}
            }
        }
        level >= TIER_1
    }
    /// A map's name from its id.
    pub fn map_name(&self, id: &str) -> String {
        if !self.poe2 {
            let rest = if begins(id, "Map") { &id[3..] } else { id };
            let rest = if rest.len() == id.len() { rest } else { ["Worlds", "Atlas"].iter().find(|p| begins(rest, p)).map_or(rest, |p| &rest[p.len()..]) };
            return spaced(rest, id)
        }
        if let Some(n) = self.table_name(id) { return n.into() }
        let rest = if begins(id, "Map") {
            let rest = if begins(&id[3..], "Unique") { &id[9..] } else { &id[3..] };
            rest.strip_prefix('_').unwrap_or(rest)
        } else { id };
        spaced(rest.trim_end_matches('_'), id)
    }
    /// "T16", or "Level 84". `name`: the map's, since PoE 2's league areas have
    /// a level of their own.
    pub fn tier_text(&self, level: u32, name: &str) -> String {
        let tier = if !self.poe2 { (68..=83).contains(&level).then(|| level - 67) } else if self.is_league_name(name) { None } else { tier2(level) };
        tier.map_or_else(|| format!("Level {level}"), |t| format!("T{t}"))
    }
    /// PoE 2's castles: a run with no item behind it.
    pub fn is_league_name(&self, name: &str) -> bool { self.table.as_ref().is_some_and(|t| t.league.contains(name)) }
    /// PoE 2's item for a map run.
    pub fn waystone(&self, name: &str, level: Option<u32>) -> String {
        if self.is_league_name(name) { return name.into() }
        let tier = level.map_or(1, |l| tier2(l).unwrap_or(if l > TIER_1 { 16 } else { 1 }));
        format!("Waystone (Tier {tier})")
    }

    /// An Expedition logbook's areas, and the bosses it opens: a run in
    /// Sessions, but no map.
    pub fn is_logbook(&self, id: &str) -> bool {
        if begins(id, "ExpeditionSubArea_") { return ends(id, "Boss") }
        begins(id, "Expedition") && !has(id, "hub") && !has(id, "town") && !ends(id, "LeagueBoss")
    }
    pub fn is_logbook_side(&self, id: &str) -> bool {
        begins(id, "ExpeditionSubArea_") && !begins(&id["ExpeditionSubArea_".len()..], "Kalguur_Act") && !ends(id, "Boss")
    }
    /// Of a run's key.
    pub fn is_logbook_run(&self, key: &str) -> bool { self.is_logbook(crate::runs::area_of(key)) }
}
