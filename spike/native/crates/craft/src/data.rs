//! The data files Craft reads.
use crate::emotions::EmotionFile;
use crate::implicits::ImplicitFile;
use crate::setup::Stats;
use crate::sim::ForgeData;
use crate::special::SpecialData;
use serde::de::{Deserializer, MapAccess, Visitor};
use serde::Deserialize;
use std::collections::HashMap;
use std::marker::PhantomData;
use std::path::Path;
use woke_core::Game;

/// A JSON object in the file's order: the first class that fits is the one.
pub(crate) struct InOrder<T>(pub Vec<(String, T)>);
impl<'de, T: Deserialize<'de>> Deserialize<'de> for InOrder<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for V<T> {
            type Value = InOrder<T>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("an object") }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<InOrder<T>, A::Error> {
                let mut out = vec![];
                while let Some(entry) = map.next_entry()? { out.push(entry) }
                Ok(InOrder(out))
            }
        }
        d.deserialize_map(V(PhantomData))
    }
}

pub(crate) fn read<T: for<'de> Deserialize<'de>>(data: &Path, name: &str) -> Result<T, String> {
    let text = std::fs::read_to_string(data.join(name)).map_err(|e| format!("{name}: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("{name}: {e}"))
}

/// PoE 2's corruption enchantments (poe2/corruption.json), each with the classes it goes on.
#[derive(Deserialize)]
struct Corruption { enchants: Vec<Enchant> }
#[derive(Deserialize)]
struct Enchant { text: String, on: HashMap<String, Option<String>> }

/// PoE 2's uniques (poe2/uniques.json): the base of each, and whether it only comes from its own source.
#[derive(Deserialize)]
struct Uniques { uniques: HashMap<String, Source> }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Source { base: String, #[serde(default)] restricted: serde_json::Value, #[serde(default)] no_drop: serde_json::Value, #[serde(default)] removed: serde_json::Value }

/// What a game's Craft knows beyond its mods. A file that can't be read costs only its own part.
#[derive(Default)]
pub struct Extras {
    enchants: Vec<Enchant>,
    pub special: Option<SpecialData>,
    pub forge: Option<ForgeData>,
    pub emotions: Option<EmotionFile>,
    pub implicits: Option<ImplicitFile>,
    pub stats: Stats,
    /// Each unique an Orb of Chance can make (PoE 2), and its base.
    pub chances: Vec<(String, String)>,
    /// The files that couldn't be read.
    pub missing: Vec<String>,
}
impl Extras {
    pub fn load(data: &Path, game: Game) -> Extras {
        let mut out = Extras::default();
        fn got<T: for<'de> Deserialize<'de>>(data: &Path, name: &str, missing: &mut Vec<String>) -> Option<T> { read(data, name).map_err(|e| missing.push(e)).ok() }
        let m = &mut out.missing;
        if game == Game::Poe2 {
            out.enchants = got::<Corruption>(data, "poe2/corruption.json", m).map_or(vec![], |c| c.enchants);
            out.special = got(data, "poe2/corruption-special.json", m);
            out.forge = got(data, "poe2/forgemarks.json", m);
            out.emotions = got(data, "poe2/emotions.json", m);
            let on = |v: &serde_json::Value| !matches!(v, serde_json::Value::Null | serde_json::Value::Bool(false));
            out.chances = got::<Uniques>(data, "poe2/uniques.json", m).map_or(vec![], |u| u.uniques.into_iter().filter(|(_, s)| !on(&s.restricted) && !on(&s.no_drop) && !on(&s.removed)).map(|(name, s)| (name, s.base)).collect());
            out.chances.sort();
            out.stats = got(data, "poe2/base-drops.json", m).map_or(Stats::default(), Stats::Poe2);
        } else {
            out.implicits = got(data, "corrupted-implicits.json", m);
            if let (Some(bases), Some(extras)) = (got(data, "tips/bases.json", m), got(data, "tips/base-extras.json", m)) { out.stats = Stats::Poe1(bases, extras) }
        }
        out
    }
    /// The corruption enchantments an item class can get. `has`: which defences the piece has, where
    /// known: "increased Armour" is only for a piece with Armour alone.
    pub fn enchants(&self, class: &str, has: Option<[bool; 3]>) -> Vec<String> {
        let tag = has.and_then(|h| Some(match h { [true, false, false] => "str_armour", [false, true, false] => "dex_armour", [false, false, true] => "int_armour", [true, true, false] => "str_dex_armour", [true, false, true] => "str_int_armour", [false, true, true] => "dex_int_armour", _ => return None }));
        self.enchants.iter().filter(|e| e.on.get(class).is_some_and(|only| match (only, tag) { (Some(only), Some(tag)) if only.contains("_armour") => only.split(',').any(|t| t == tag), _ => true })).map(|e| e.text.clone()).collect()
    }
}
