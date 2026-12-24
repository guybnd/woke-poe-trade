//! What kind of area an id of the game's log is (campaign/log-parse.ts,
//! shared/map-areas.ts, poe2/area-rules.ts): only what the filter asks.
use std::collections::HashMap;
use std::path::Path;

/// PoE 2 reads its area table; ids it doesn't know, and PoE 1's, by their shape.
#[derive(Default)]
pub struct Areas { poe2: bool, kinds: HashMap<String, String> }

/// PoE 1's boss arenas with a map's id (shared/boss-areas.ts).
const BOSSES: [&str; 15] = [
    "mapatziri1", "mapatziri2", "mapworldsshapersrealm", "mapworldselderarena", "mapworldselderarenauber", "mapworldsprimordialboss1", "mapworldsprimordialboss2",
    "mapworldsprimordialboss3", "mapworldsprimordialboss4", "mapworldsmemoryboss1", "mapworldsmemoryboss1_uber", "mapworldsmemoryboss2", "mapworldsmemoryboss2_uber",
    "mapworldsmemoryboss3", "mapworldsmemoryboss3_uber",
];

impl Areas {
    pub fn shapes(poe2: bool) -> Areas { Areas { poe2, kinds: HashMap::new() } }
    pub fn load(public: &Path, poe2: bool) -> Areas {
        #[derive(serde::Deserialize)]
        struct Area { kind: String }
        #[derive(serde::Deserialize)]
        struct File { areas: HashMap<String, Area> }
        let file = poe2.then(|| woke_loot::ranks::json::<File>(&public.join("data/poe2/areas.json")).ok()).flatten();
        Areas { poe2, kinds: file.map(|f| f.areas.into_iter().map(|(id, a)| (id, a.kind)).collect()).unwrap_or_default() }
    }
    /// A town, a hideout or a hub: nothing drops there.
    pub fn town(&self, id: &str) -> bool {
        let l = id.to_lowercase();
        if l.contains("town") { return true }
        if self.poe2 {
            if claimable(&l) { return false }
            if l == "abyss_hub" { return true }
            return match self.kinds.get(id) { Some(k) => matches!(k.as_str(), "town" | "hideout" | "hub"), None => l.contains("hideout") };
        }
        ["hideout", "heisthub", "menagerie", "sanctumfoyer", "abyss_hub"].iter().any(|w| l.contains(w)) || l == "kalguuransettlersleague"
    }
    /// Whose level says how far you are: maps and the campaign. The lab, boss
    /// arenas, Delve, Heist and side areas run at a level of their own.
    pub fn ladder(&self, id: &str) -> bool { self.map(id) || act(id) || self.poe2 && act2(id) }

    fn map(&self, id: &str) -> bool {
        let l = id.to_lowercase();
        if !self.poe2 {
            return l.starts_with("map") && !l.contains("hideout") && !BOSSES.contains(&l.as_str()) && !l.starts_with("mapsidearea") && !l.starts_with("mapatlasencounter");
        }
        if claimable(&l) { return true }
        match self.kinds.get(id) {
            Some(k) => matches!(k.as_str(), "map" | "unique-map"),
            None => l.starts_with("map") && !l.contains("hideout") && !l.contains("uberboss") && !l.starts_with("mapleagueportal") && !l.starts_with("mapvoidreliquary"),
        }
    }
}
/// A hideout still to be won: run with a waystone.
fn claimable(l: &str) -> bool {
    l.strip_prefix("maphideout").and_then(|r| r.strip_suffix("_claimable")).is_some_and(|r| r.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
}
/// The number at the front, and what follows it.
fn number(s: &str) -> Option<(u32, &str)> { let n = s.bytes().take_while(u8::is_ascii_digit).count(); Some((s[..n].parse().ok()?, &s[n..])) }
/// PoE 1's campaign: "2_10_1" is of act 10.
fn act(id: &str) -> bool {
    (|| {
        let (_, rest) = number(id)?;
        let (act, rest) = number(rest.strip_prefix('_')?)?;
        Some((1..=11).contains(&act) && rest.starts_with('_'))
    })().unwrap_or(false)
}
/// PoE 2's: "G1_4", and "P2_1" of an interlude.
fn act2(id: &str) -> bool {
    (|| Some(number(id.strip_prefix(['G', 'P'])?)?.1.strip_prefix('_')?.starts_with(|c: char| c.is_ascii_digit())))().unwrap_or(false)
}
