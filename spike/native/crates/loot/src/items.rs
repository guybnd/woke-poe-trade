//! The few facts the generator needs of every item in the game's data
//! (items.ndjson). Read once, the file's text dropped after.

use crate::tables::get;
use crate::tables_gen as t;
use crate::{Str, tuning::Game};
use serde::Deserialize;
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ns {
    Item,
    Unique,
    Gem,
    Card,
    Beast,
    Area,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Defence {
    Ar,
    Ev,
    Es,
    ArEv,
    ArEs,
    EvEs,
    Ward,
    All,
}

#[derive(Debug, Clone)]
pub struct Item {
    pub ns: Ns,
    pub name: Str,
    pub category: Option<Str>,
    /// The filter's class name for gear, None for anything else.
    pub class: Option<Str>,
    pub defence: Option<Defence>,
    pub w: u8,
    pub h: u8,
    /// Of a unique: its base.
    pub base: Option<Str>,
    pub gem: Option<Gem>,
    /// No longer in the game: found by name, left out of lists.
    pub gone: bool,
    /// Sold on the Currency Exchange.
    pub exchanged: bool,
    /// PoE 2: a Lineage support.
    pub lineage: bool,
}
#[derive(Debug, Clone, Default)]
pub struct Gem {
    pub transfigured: bool,
    pub normal: Option<Str>,
}

pub struct Items {
    list: Vec<Item>,
    /// Name to its first place in the list.
    at: HashMap<Str, u32>,
    /// The later places of a name the list holds more than once.
    more: HashMap<Str, Vec<u32>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Raw<'a> {
    #[serde(borrow)]
    ref_name: Cow<'a, str>,
    #[serde(borrow)]
    namespace: Cow<'a, str>,
    #[serde(borrow)]
    craftable: Option<RawCraft<'a>>,
    #[serde(borrow, default)]
    tags: Vec<Cow<'a, str>>,
    armour: Option<RawArmour>,
    w: Option<u8>,
    h: Option<u8>,
    #[serde(borrow)]
    unique: Option<RawUnique<'a>>,
    #[serde(borrow)]
    gem: Option<RawGem<'a>>,
    #[serde(default)]
    gone: bool,
    exchangeable: Option<bool>,
    #[serde(borrow)]
    icon: Option<Cow<'a, str>>,
}
#[derive(Deserialize)]
struct RawCraft<'a> {
    #[serde(borrow)]
    category: Option<Cow<'a, str>>,
}
#[derive(Deserialize)]
struct RawArmour {
    ar: Option<serde::de::IgnoredAny>,
    ev: Option<serde::de::IgnoredAny>,
    es: Option<serde::de::IgnoredAny>,
    ward: Option<serde::de::IgnoredAny>,
}
#[derive(Deserialize)]
struct RawUnique<'a> {
    #[serde(borrow)]
    base: Option<Cow<'a, str>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawGem<'a> {
    #[serde(default)]
    transfigured: bool,
    #[serde(borrow)]
    normal_variant: Option<Cow<'a, str>>,
}

fn class2(category: &str, name: &str, tags: &[Cow<str>]) -> Option<Str> {
    match category {
        "Shield" => tags.iter().find_map(|x| get(t::SHIELD_CLASS, x).cloned()),
        "Flask" if name.ends_with("Mana Flask") => Some(crate::l!("Mana Flasks")),
        "Flask" if name.ends_with("Life Flask") => Some(crate::l!("Life Flasks")),
        "Flask" => None,
        _ => get(t::GEAR_CLASS2, category).cloned(),
    }
}

impl Items {
    /// `public`: the app's public folder (renderer/public).
    pub fn load(public: &Path, game: Game) -> std::io::Result<Items> {
        let path = public.join(if game == Game::Poe2 { "data/poe2/en/items.ndjson" } else { "data/en/items.ndjson" });
        let text = std::fs::read_to_string(path)?;
        let lineage = if game == Game::Poe2 { Some(crate::lists::Lineage::load(public)?) } else { None };
        let mut list = Vec::with_capacity(8192);
        let mut at: HashMap<Str, u32> = HashMap::with_capacity(8192);
        let mut more: HashMap<Str, Vec<u32>> = HashMap::new();
        let mut words: HashMap<String, Str> = HashMap::new();
        for line in text.lines().filter(|l| !l.is_empty()) {
            let r: Raw = serde_json::from_str(line).map_err(std::io::Error::other)?;
            let name = Str::from(&*r.ref_name);
            let category = r.craftable.and_then(|c| c.category).map(|c| words.entry(c.to_string()).or_insert_with(|| Str::from(&*c)).clone());
            let class = category.as_deref().and_then(|c| match game {
                Game::Poe2 => class2(c, &name, &r.tags),
                Game::Poe1 => get(t::ARMOUR_CLASS, c).cloned().or_else(|| get(t::CATEGORY_CLASSES, c).and_then(|l| l.first().cloned())),
            });
            let defence = r.armour.and_then(|a| {
                if a.ward.is_some() {
                    return Some(Defence::Ward);
                }
                match (a.ar.is_some(), a.ev.is_some(), a.es.is_some()) {
                    (true, true, true) => Some(Defence::All),
                    (true, true, false) => Some(Defence::ArEv),
                    (true, false, true) => Some(Defence::ArEs),
                    (false, true, true) => Some(Defence::EvEs),
                    (true, false, false) => Some(Defence::Ar),
                    (false, true, false) => Some(Defence::Ev),
                    (false, false, true) => Some(Defence::Es),
                    (false, false, false) => None,
                }
            });
            let lineage = r.namespace == "GEM" && category.as_deref() == Some("Support Skill Gem") && lineage.as_ref().is_some_and(|l| l.has(&name, r.icon.as_ref()));
            let place = list.len() as u32;
            if *at.entry(name.clone()).or_insert(place) != place {
                more.entry(name.clone()).or_default().push(place);
            }
            list.push(Item {
                ns: match &*r.namespace {
                    "ITEM" => Ns::Item,
                    "UNIQUE" => Ns::Unique,
                    "GEM" => Ns::Gem,
                    "DIVINATION_CARD" => Ns::Card,
                    "CAPTURED_BEAST" => Ns::Beast,
                    "AREA" => Ns::Area,
                    _ => Ns::Other,
                },
                name,
                category,
                class,
                defence,
                w: r.w.unwrap_or(1),
                h: r.h.unwrap_or(1),
                base: r.unique.and_then(|u| u.base).map(|b| words.entry(b.to_string()).or_insert_with(|| Str::from(&*b)).clone()),
                gem: r.gem.map(|g| Gem { transfigured: g.transfigured, normal: g.normal_variant.map(|n| words.entry(n.to_string()).or_insert_with(|| Str::from(&*n)).clone()) }),
                gone: r.gone,
                exchanged: r.exchangeable == Some(true),
                lineage,
            });
        }
        list.shrink_to_fit();
        at.shrink_to_fit();
        Ok(Items { list, at, more })
    }

    /// The first record of a name in a namespace (`ITEM_BY_REF(ns, name)[0]`).
    pub fn get(&self, ns: Ns, name: &str) -> Option<&Item> {
        let first = *self.at.get(name)? as usize;
        let it = &self.list[first];
        if it.ns == ns {
            return Some(it);
        }
        self.more.get(name)?.iter().map(|i| &self.list[*i as usize]).find(|i| i.ns == ns)
    }
    /// The name as the items hold it, so tables share its text.
    pub fn name(&self, name: &str) -> Str {
        self.at.get_key_value(name).map_or_else(|| Str::from(name), |k| k.0.clone())
    }
    /// Every item still in the game, in the data's order.
    pub fn iter(&self) -> impl Iterator<Item = &Item> {
        self.list.iter().filter(|i| !i.gone)
    }
}
