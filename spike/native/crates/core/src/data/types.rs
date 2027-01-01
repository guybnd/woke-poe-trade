//! The records of items.ndjson and stats.ndjson (TypeScript's interfaces.ts),
//! with the few fields the files have beyond it.

use crate::js;
use crate::parser::meta::ItemCategory;
use serde::de::{MapAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

fn is_none<T>(x: &Option<T>) -> bool {
    x.is_none()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Namespace {
    DivinationCard,
    CapturedBeast,
    Unique,
    #[default]
    Item,
    Gem,
    Area,
    MercenaryBuild,
}

impl Namespace {
    pub fn as_str(self) -> &'static str {
        match self {
            Namespace::DivinationCard => "DIVINATION_CARD",
            Namespace::CapturedBeast => "CAPTURED_BEAST",
            Namespace::Unique => "UNIQUE",
            Namespace::Item => "ITEM",
            Namespace::Gem => "GEM",
            Namespace::Area => "AREA",
            Namespace::MercenaryBuild => "MERCENARY_BUILD",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatMatcher {
    pub string: String,
    #[serde(default, skip_serializing_if = "is_none")]
    pub advanced: Option<String>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub negate: Option<bool>,
    #[serde(default, skip_serializing_if = "is_none", serialize_with = "js::ser_opt")]
    pub value: Option<f64>,
    /// An "Allocates #" option the trade site lists only as an anoint.
    #[serde(default, rename = "noExplicit", skip_serializing_if = "is_none")]
    pub no_explicit: Option<bool>,
    /// The kinds the trade site has of the stat but not of this option.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lacks: Vec<String>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub oils: Option<String>,
}

impl StatMatcher {
    /// Either wording of the matcher.
    pub fn is(&self, text: &str) -> bool {
        self.string == text || self.advanced.as_deref() == Some(text)
    }
    pub fn negates(&self) -> bool {
        self.negate == Some(true)
    }
}

/// `better`: which way a stat's roll is good.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatBetter {
    NegativeRoll = -1,
    NotComparable = 0,
    PositiveRoll = 1,
}
impl Serialize for StatBetter {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_i8(*self as i8)
    }
}
impl<'de> Deserialize<'de> for StatBetter {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        match i8::deserialize(d)? {
            -1 => Ok(StatBetter::NegativeRoll),
            0 => Ok(StatBetter::NotComparable),
            1 => Ok(StatBetter::PositiveRoll),
            n => Err(serde::de::Error::custom(format!("better: {n}"))),
        }
    }
}

/// `dp`: the stat rolls with decimals. `true`, and in one line a 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Decimals {
    Flag(bool),
    Places(u8),
}
impl Decimals {
    pub fn is_on(self) -> bool {
        !matches!(self, Decimals::Flag(false) | Decimals::Places(0))
    }
    /// 1, 10 or 100, by how many decimals a roll of this size shows.
    pub fn rounding(self, value: f64) -> f64 {
        let places = match self {
            Decimals::Places(n) => i32::from(n),
            Decimals::Flag(false) => 0,
            Decimals::Flag(true) if value.abs() >= 10.0 => 0,
            Decimals::Flag(true) => if value.abs() < 2.3 { 2 } else { 1 },
        };
        10f64.powi(places)
    }
    /// A roll as shown: what is past its decimals is cut off.
    pub fn round(self, value: f64) -> f64 {
        let rounding = self.rounding(value);
        // 1.15 * 100 is 114.999...: a nudge away from zero keeps the float error out.
        let scaled = value * rounding;
        (scaled + crate::js::sign(scaled) * 1e-9).trunc() / rounding
    }
}

/// `fromAreaMods`: "yes", "ubermap_exclusive", "heist_exclusive"; `true` in PoE 2.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FromAreaMods {
    Flag(bool),
    Kind(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Anointment {
    #[serde(serialize_with = "js::ser_num")]
    pub roll: f64,
    pub oils: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mercenary {
    #[serde(default, skip_serializing_if = "is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub supports: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub tier: Option<u32>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub canonical: Option<String>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub synthetic_family: Option<bool>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub max_tier: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JewelleryQuality {
    pub catalyst: String,
}

/// Trade ids by mod kind ("explicit", "fractured", ...), in the file's order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TradeIds(pub Vec<(String, Vec<String>)>);

impl TradeIds {
    pub fn get(&self, kind: &str) -> Option<&[String]> {
        self.0.iter().find(|(k, _)| k == kind).map(|(_, ids)| ids.as_slice())
    }
    pub fn has(&self, kind: &str) -> bool {
        self.get(kind).is_some()
    }
    /// Adds an id to a kind, unless it's there.
    pub fn add(&mut self, kind: &str, id: String) {
        match self.0.iter_mut().find(|(k, _)| k == kind) {
            Some((_, ids)) if ids.contains(&id) => {}
            Some((_, ids)) => ids.push(id),
            None => self.0.push((kind.to_owned(), vec![id])),
        }
    }
}
impl Serialize for TradeIds {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(Some(self.0.len()))?;
        for (kind, ids) in &self.0 {
            map.serialize_entry(kind, ids)?;
        }
        map.end()
    }
}
impl<'de> Deserialize<'de> for TradeIds {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Ids;
        impl<'de> Visitor<'de> for Ids {
            type Value = TradeIds;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("trade ids by mod kind")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<TradeIds, A::Error> {
                let mut out = Vec::with_capacity(map.size_hint().unwrap_or(4));
                while let Some(entry) = map.next_entry()? {
                    out.push(entry);
                }
                Ok(TradeIds(out))
            }
        }
        d.deserialize_map(Ids)
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct StatTrade {
    #[serde(default, skip_serializing_if = "is_none")]
    pub inverted: Option<bool>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub option: Option<bool>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub count: Option<bool>,
    pub ids: TradeIds,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stat {
    #[serde(rename = "ref")]
    pub ref_: String,
    #[serde(default, skip_serializing_if = "is_none")]
    pub dp: Option<Decimals>,
    pub matchers: Vec<StatMatcher>,
    pub better: StatBetter,
    #[serde(default, skip_serializing_if = "is_none")]
    pub mod_family: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub reminder_text: Option<String>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub from_area_mods: Option<FromAreaMods>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub anointments: Option<Vec<Anointment>>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub mercenary: Option<Mercenary>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub jewellery_quality: Option<JewelleryQuality>,
    pub trade: StatTrade,
    /// The game's own id of the stat (PoE 2).
    #[serde(default, skip_serializing_if = "is_none")]
    pub id: Option<String>,
    /// This app's values, where the line keeps older apps' ones. Folded into the
    /// fields above by `current`, so a stat from `GameData` never has it.
    #[serde(default, skip_serializing)]
    now: Option<Now>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
struct Now {
    better: Option<StatBetter>,
    matchers: Option<Vec<StatMatcher>>,
    inverted: Option<bool>,
}

impl Stat {
    pub(super) fn current(mut self) -> Stat {
        if let Some(now) = self.now.take() {
            self.better = now.better.unwrap_or(self.better);
            if let Some(matchers) = now.matchers {
                self.matchers = matchers;
            }
            if now.inverted == Some(true) {
                self.trade.inverted = now.inverted;
            }
        }
        self
    }
    pub fn matcher(&self, text: &str) -> Option<&StatMatcher> {
        self.matchers.iter().find(|m| m.is(text))
    }
    /// Its number stands for a name and the site has one id for them all, searched by the number: Headhunter's
    /// "When stealing Hasted, instead ...". Not a choice, which has an id of its own there.
    pub fn is_named_number(&self) -> bool {
        self.better == StatBetter::NotComparable && self.trade.option != Some(true) && self.ref_.contains('#')
            && !self.matchers.is_empty() && self.matchers.iter().all(|m| m.value.is_some() && !m.string.contains('#'))
    }
    /// Searches an id by that name's number; by each, where the game has it twice.
    pub fn named_ids(&self, name: &str, ids: &[String]) -> Vec<String> {
        let numbers = self.matchers.iter().filter(|m| m.string == name).filter_map(|m| m.value);
        numbers.flat_map(|n| ids.iter().map(move |id| format!("{{is_{n}}}{id}"))).collect()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "strat", rename_all = "kebab-case")]
pub enum StatGroupResolver {
    Select { test: Vec<Option<String>> },
    TrivialMerge,
    PercentMerge { kind: Vec<String> },
    FlagMerge { kind: Vec<String> },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatGroup {
    pub resolve: StatGroupResolver,
    pub stats: Vec<Stat>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum StatOrGroup {
    Stat(Box<Stat>),
    Group(StatGroup),
}

impl StatOrGroup {
    pub fn stats(&self) -> &[Stat] {
        match self {
            StatOrGroup::Stat(stat) => std::slice::from_ref(stat),
            StatOrGroup::Group(group) => &group.stats,
        }
    }
    pub fn into_stats(self) -> Vec<Stat> {
        match self {
            StatOrGroup::Stat(stat) => vec![*stat],
            StatOrGroup::Group(group) => group.stats,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DropEntry {
    pub query: Vec<String>,
    pub items: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatRef {
    #[serde(rename = "ref")]
    pub ref_: String,
}

/// What tells items of one name apart.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Disc {
    #[serde(default, rename = "propAR", skip_serializing_if = "is_none")]
    pub prop_ar: Option<bool>,
    #[serde(default, rename = "propEV", skip_serializing_if = "is_none")]
    pub prop_ev: Option<bool>,
    #[serde(default, rename = "propES", skip_serializing_if = "is_none")]
    pub prop_es: Option<bool>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub has_implicit: Option<StatRef>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub has_explicit: Option<StatRef>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub section_text: Option<String>,
    /// "W", "Y" or "R".
    #[serde(default, skip_serializing_if = "is_none")]
    pub map_tier: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Craftable {
    pub category: ItemCategory,
    #[serde(default, skip_serializing_if = "is_none")]
    pub corrupted: Option<bool>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub unique_only: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UniqueInfo {
    /// The base's `ref_name`.
    pub base: String,
    #[serde(default, skip_serializing_if = "is_none")]
    pub fixed_stats: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "is_none", serialize_with = "js::ser_opt")]
    pub disenchant_value: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AreaInfo {
    #[serde(default, skip_serializing_if = "is_none")]
    pub screenshot: Option<String>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub special: Option<bool>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub blighted: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GemInfo {
    #[serde(default, skip_serializing_if = "is_none")]
    pub vaal: Option<bool>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub transfigured: Option<bool>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub awakened: Option<bool>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub normal_variant: Option<String>,
    /// PoE 1 only.
    #[serde(default, skip_serializing_if = "is_none")]
    pub max_level: Option<u32>,
}

/// A base's defences, lowest and highest.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ArmourInfo {
    #[serde(default, skip_serializing_if = "is_none", serialize_with = "js::ser_opt_pair")]
    pub ar: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "is_none", serialize_with = "js::ser_opt_pair")]
    pub ev: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "is_none", serialize_with = "js::ser_opt_pair")]
    pub es: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "is_none", serialize_with = "js::ser_opt_pair")]
    pub ward: Option<[f64; 2]>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MercenarySkill {
    /// "primary", "secondary" or "utility".
    #[serde(rename = "type")]
    pub kind: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MercenaryBuild {
    /// The `ref_name` of the build that has the skills.
    SameAs(String),
    Skills { skills: Vec<MercenarySkill> },
}

/// What a rune or soul core gives in each kind of item (PoE 2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Augment {
    pub categories: Vec<String>,
    pub string: String,
    #[serde(serialize_with = "js::ser_slice")]
    pub values: Vec<f64>,
    pub trade_id: Option<Vec<String>>,
    pub socket_bound: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapInfo {
    pub tier: u32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BaseType {
    pub name: String,
    pub ref_name: String,
    pub namespace: Namespace,
    pub icon: String,
    /// `icon` is the base's (a unique with no art of its own in the data).
    #[serde(default, skip_serializing_if = "is_none")]
    pub art_from_base: Option<bool>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub local_art: Option<String>,
    /// The game and the trade site dropped it: found by name, left out of lists.
    #[serde(default, skip_serializing_if = "is_none")]
    pub gone: Option<bool>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub w: Option<u32>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub h: Option<u32>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub trade_tag: Option<String>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub exchangeable: Option<bool>,
    /// An exchange item the trade site no longer lists (PoE 1).
    #[serde(default, skip_serializing_if = "is_none")]
    pub trade_retired: Option<bool>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub trade_disc: Option<String>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub disc: Option<Disc>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub craftable: Option<Craftable>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub unique: Option<UniqueInfo>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub area: Option<AreaInfo>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub gem: Option<GemInfo>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub armour: Option<ArmourInfo>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub mercenary_build: Option<MercenaryBuild>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub augment: Option<Vec<Augment>>,
    #[serde(default, skip_serializing_if = "is_none")]
    pub map: Option<MapInfo>,
}
