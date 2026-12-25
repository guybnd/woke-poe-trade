//! The files the side list reads beside the game data: a unique's mods, what a
//! card gives, where uniques drop, the vaults and the Blood Altar's recipes.
//! Read once per game, off the first check's path.

use super::beasts::Bestiary;
use super::recipe::RecipeBook;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use woke_core::GameData;

/// Where the campaign gives each gem, packed with the app (gem-sources.json).
pub static GEM_SOURCES: &str = include_str!("../../../../../../renderer/src/web/woke/pob-builds/gem-sources.json");

/// A unique's versions: name, implicits, explicits, and a Foulborn copy's own mods.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct UniqueRow {
    pub n: Option<String>,
    pub l: Option<f64>,
    pub i: Vec<String>,
    pub e: Vec<String>,
    pub m: Vec<String>,
}
#[derive(Clone, Debug, Default, Deserialize)]
pub struct UniqueTip {
    #[serde(default)]
    pub b: String,
    /// Its flavour text, with the game's tags.
    pub f: Option<String>,
    /// What the game hides, read for what it takes off the base.
    #[serde(default)]
    pub h: Vec<String>,
    #[serde(default)]
    pub v: Vec<UniqueRow>,
}
#[derive(Clone, Debug, Default, Deserialize)]
pub struct CardTip {
    pub d: Option<String>,
    pub n: Option<f64>,
}
/// d: never drops; r: only from somewhere in particular; t: where; s: that in a word or two; u: it does drop, but where isn't known.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Drop {
    pub d: Option<u8>,
    pub r: Option<u8>,
    pub t: Option<String>,
    pub s: Option<String>,
    pub u: Option<u8>,
}
#[derive(Clone, Debug, Default, Deserialize)]
pub struct VaultItem {
    pub name: String,
    pub variant: Option<String>,
}
#[derive(Clone, Debug, Default, Deserialize)]
pub struct VaultReward {
    pub text: String,
    #[serde(default)]
    pub items: Vec<VaultItem>,
}
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Vault {
    pub id: String,
    pub name: String,
    pub rewards: Vec<VaultReward>,
}
/// One of PoE 2's uniques (data/poe2/uniques.json).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Poe2Unique {
    pub base: Option<String>,
    pub level: Option<f64>,
    pub implicit: Vec<String>,
    pub explicit: Vec<String>,
    pub flavour: Vec<String>,
    pub variants: Vec<Poe2Unique>,
    /// Never a random drop, and where it comes from.
    pub restricted: bool,
    pub removed: bool,
    #[serde(rename = "noDrop")]
    pub no_drop: bool,
    pub drop: Option<String>,
}

/// The skills PoE 2's items grant (data/poe2/granted-skills.json), which the wiki's lists of their mods leave out.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct GrantedSkills {
    /// Each version's lines, as `Poe2Unique` and its `variants` go; one list where all grant the same.
    uniques: HashMap<String, Vec<Vec<String>>>,
    bases: HashMap<String, Vec<String>>,
    /// By skill: the passive that grants it, and its ascendancy.
    passives: HashMap<String, Vec<String>>,
}
/// How such a line starts.
pub const GRANTS: &str = "Grants Skill: ";
impl GrantedSkills {
    pub const FILE: &str = "poe2/granted-skills.json";
    pub fn of_base(&self, name: &str) -> &[String] {
        self.bases.get(name).map_or(&[], |l| l)
    }
    /// What grants a skill, in words: a passive, else the bases or uniques that have it. None when nothing here does.
    pub fn giver(&self, skill: &str) -> Option<String> {
        if let Some(p) = self.passives.get(skill) {
            let of = p.get(1).map(|a| format!(" ({a})")).unwrap_or_default();
            return Some(format!("Granted by the passive {}{of}", p.first()?));
        }
        let is = |l: &String| l.strip_prefix(GRANTS).is_some_and(|l| l == skill || l.strip_prefix("Level ").and_then(|l| l.split_once(' ')).is_some_and(|l| l.1 == skill));
        let mut on: Vec<&str> = self.bases.iter().filter(|b| b.1.iter().any(is)).map(|b| b.0.as_str()).collect();
        if on.is_empty() {
            on = self.uniques.iter().filter(|u| u.1.iter().flatten().any(is)).map(|u| u.0.as_str()).collect();
        }
        on.sort_unstable();
        Some(match on[..] {
            [] => return None,
            [a] => format!("Granted by {a}"),
            [a, b] => format!("Granted by {a} and {b}"),
            [a, b, c] => format!("Granted by {a}, {b} and {c}"),
            [a, b, ..] => format!("Granted by {a}, {b} and {} more items", on.len() - 2),
        })
    }
    /// Puts a unique's before the lines of its base.
    pub fn give(&self, name: &str, u: &mut Poe2Unique) {
        let Some(each) = self.uniques.get(name) else { return };
        for (i, v) in std::iter::once(&mut u.implicit).chain(u.variants.iter_mut().map(|v| &mut v.implicit)).enumerate() {
            v.splice(0..0, each.get(i).or(each.first()).into_iter().flatten().cloned());
        }
    }
    /// The same for every base's lines by its name.
    pub fn give_bases(&self, all: &mut HashMap<String, Vec<String>>) {
        for (name, lines) in &self.bases {
            all.entry(name.clone()).or_default().splice(0..0, lines.iter().cloned());
        }
    }
}

#[derive(Default)]
pub struct Tips {
    pub uniques: HashMap<String, UniqueTip>,
    pub vestigial: BTreeMap<String, Vec<Vec<String>>>,
    pub items: BTreeMap<String, CardTip>,
    /// None: the file didn't read, so a boss-only unique can't be told from a random drop.
    pub drops: Option<HashMap<String, Drop>>,
    pub tiers: HashMap<String, u8>,
    pub vaults: Vec<Vault>,
    pub bestiary: Bestiary,
    pub poe2: HashMap<String, Poe2Unique>,
    pub recipes: RecipeBook,
    /// Every file was read.
    pub whole: bool,
}

impl Tips {
    /// `public`: the folder with `data` in it. A file that doesn't read leaves its part empty.
    pub fn load(public: &Path, data: &GameData) -> Tips {
        fn read<T: DeserializeOwned>(public: &Path, whole: &mut bool, file: &str) -> Option<T> {
            let read = std::fs::read_to_string(public.join("data").join(file)).ok().and_then(|t| serde_json::from_str(&t).ok());
            *whole &= read.is_some();
            read
        }
        let recipes = RecipeBook::of(data);
        let whole = &mut true;
        if data.is_poe2() {
            #[derive(Default, Deserialize)]
            struct File {
                uniques: HashMap<String, Poe2Unique>,
            }
            let mut poe2 = read::<File>(public, whole, "poe2/uniques.json").unwrap_or_default().uniques;
            let skills = read::<GrantedSkills>(public, whole, GrantedSkills::FILE).unwrap_or_default();
            for (name, u) in &mut poe2 {
                skills.give(name, u);
            }
            return Tips { recipes, poe2, whole: *whole, ..Tips::default() };
        }
        #[derive(Default, Deserialize)]
        struct Vaults {
            vaults: Vec<Vault>,
        }
        let mut uniques: HashMap<String, UniqueTip> = read(public, whole, "tips/unique-extras.json").unwrap_or_default();
        uniques.extend(read::<HashMap<String, UniqueTip>>(public, whole, "tips/uniques.json").unwrap_or_default());
        Tips {
            uniques,
            vestigial: read(public, whole, "tips/vestigial.json").unwrap_or_default(),
            items: read(public, whole, "tips/items.json").unwrap_or_default(),
            drops: read(public, whole, "tips/drops.json"),
            tiers: read(public, whole, "tips/unique-drop-tiers.json").unwrap_or_default(),
            vaults: read::<Vaults>(public, whole, "league/vaults.json").unwrap_or_default().vaults,
            bestiary: read(public, whole, "bestiary-data.json").unwrap_or_default(),
            poe2: HashMap::new(),
            recipes,
            whole: *whole,
        }
    }

    pub fn drop_of(&self, name: &str) -> Option<&Drop> {
        let drops = self.drops.as_ref()?;
        drops.get(name).or_else(|| drops.get(name.strip_prefix("Foulborn ")?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_skill_names_what_grants_it() {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public/data").join(GrantedSkills::FILE);
        let all: GrantedSkills = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        assert_eq!(all.giver("Time Snap").as_deref(), Some("Granted by the passive Unbound Encore (Chronomancer)"));
        assert_eq!(all.giver("Enduring Legacy").as_deref(), Some("Granted by The Fallen Formation"));
        assert!(all.giver("Raise Shield").is_some_and(|w| w.starts_with("Granted by Aged Tower Shield, ") && w.ends_with(" more items")));
        assert_eq!(all.giver("Skyfall"), None);
    }
}
