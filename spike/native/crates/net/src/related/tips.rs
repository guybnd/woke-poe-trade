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
}

impl Tips {
    /// `public`: the folder with `data` in it. A file that doesn't read leaves its part empty.
    pub fn load(public: &Path, data: &GameData) -> Tips {
        fn read<T: DeserializeOwned>(public: &Path, file: &str) -> Option<T> {
            serde_json::from_str(&std::fs::read_to_string(public.join("data").join(file)).ok()?).ok()
        }
        let recipes = RecipeBook::of(data);
        if data.is_poe2() {
            #[derive(Default, Deserialize)]
            struct File {
                uniques: HashMap<String, Poe2Unique>,
            }
            return Tips { recipes, poe2: read::<File>(public, "poe2/uniques.json").unwrap_or_default().uniques, ..Tips::default() };
        }
        #[derive(Default, Deserialize)]
        struct Vaults {
            vaults: Vec<Vault>,
        }
        let mut uniques: HashMap<String, UniqueTip> = read(public, "tips/unique-extras.json").unwrap_or_default();
        uniques.extend(read::<HashMap<String, UniqueTip>>(public, "tips/uniques.json").unwrap_or_default());
        Tips {
            uniques,
            vestigial: read(public, "tips/vestigial.json").unwrap_or_default(),
            items: read(public, "tips/items.json").unwrap_or_default(),
            drops: read(public, "tips/drops.json"),
            tiers: read(public, "tips/unique-drop-tiers.json").unwrap_or_default(),
            vaults: read::<Vaults>(public, "league/vaults.json").unwrap_or_default().vaults,
            bestiary: read(public, "bestiary-data.json").unwrap_or_default(),
            poe2: HashMap::new(),
            recipes,
        }
    }

    pub fn drop_of(&self, name: &str) -> Option<&Drop> {
        let drops = self.drops.as_ref()?;
        drops.get(name).or_else(|| drops.get(name.strip_prefix("Foulborn ")?))
    }
}
