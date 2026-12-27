//! What the reader makes of a copy (TypeScript's ParsedItem.ts). As JSON it
//! has the same shape: camelCase, and nothing for what the copy didn't say.

use super::meta::ItemCategory;
use super::mods::ParsedModifier;
use super::modifiers::{ModifierMechanic, ModifierType, StatCalculated};
use super::stats::ParsedStat;
use crate::data::BaseType;
use crate::js::{ser_num, ser_opt};
use serde::Serialize;
use std::sync::Arc;

fn is_none<T>(x: &Option<T>) -> bool {
    x.is_none()
}
fn not(x: &bool) -> bool {
    !x
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub enum ItemRarity {
    Normal,
    Magic,
    Rare,
    Unique,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, serde::Deserialize)]
pub enum ItemInfluence {
    Crusader,
    Elder,
    Hunter,
    Redeemer,
    Shaper,
    Warlord,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum VisceraSlot {
    Head,
    Torso,
    #[serde(rename = "Upper Limb")]
    UpperLimb,
    #[serde(rename = "Lower Limb")]
    LowerLimb,
}
impl VisceraSlot {
    pub fn read(text: &str) -> Option<VisceraSlot> {
        match text {
            "Head" => Some(VisceraSlot::Head),
            "Torso" => Some(VisceraSlot::Torso),
            "Upper Limb" => Some(VisceraSlot::UpperLimb),
            "Lower Limb" => Some(VisceraSlot::LowerLimb),
            _ => None,
        }
    }
}

/// Socket count per colour (abyss and delve sockets not counted).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SocketColours {
    pub r: u32,
    pub g: u32,
    pub b: u32,
    pub w: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Sockets {
    /// Only 5 or 6.
    #[serde(skip_serializing_if = "is_none")]
    pub linked: Option<u32>,
    pub white: u32,
    pub colours: SocketColours,
    /// The copy's sockets as written ("R-R-G B").
    pub layout: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StackSize {
    #[serde(serialize_with = "ser_num")]
    pub value: f64,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub max: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeistBlueprint {
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub wings_revealed: Option<f64>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub wings_total: Option<f64>,
    /// "Enchants", "Trinkets", "Gems" or "Replicas".
    #[serde(skip_serializing_if = "is_none")]
    pub target: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeistContract {
    /// The job's English name ("Lockpicking", "Brute Force", ...).
    #[serde(skip_serializing_if = "is_none")]
    pub required_job: Option<&'static str>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub job_level: Option<f64>,
    /// "Priceless".
    #[serde(skip_serializing_if = "is_none")]
    pub target_value: Option<&'static str>,
}

/// A PoE 2 waystone's numbers.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Waystone {
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub revives: Option<f64>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub pack_size: Option<f64>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub magic_monsters: Option<f64>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub rare_monsters: Option<f64>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub drop_chance: Option<f64>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub item_rarity: Option<f64>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub monster_rarity: Option<f64>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub effectiveness: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UnknownModifier {
    pub text: String,
    #[serde(rename = "type")]
    pub kind: ModifierType,
    #[serde(skip_serializing_if = "is_none")]
    pub mechanic: Option<ModifierMechanic>,
}

/// An item. Numbers are `f64` as in JavaScript; a number the copy garbles is NaN.
/// Flags are only in the JSON when set, but for the two that always are.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedItem {
    #[serde(skip_serializing_if = "is_none")]
    pub rarity: Option<ItemRarity>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub item_level: Option<f64>,
    /// The character level the item needs.
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub required_level: Option<f64>,

    #[serde(rename = "armourAR", skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub armour_ar: Option<f64>,
    #[serde(rename = "armourEV", skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub armour_ev: Option<f64>,
    #[serde(rename = "armourES", skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub armour_es: Option<f64>,
    #[serde(rename = "armourWARD", skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub armour_ward: Option<f64>,
    #[serde(rename = "armourBLOCK", skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub armour_block: Option<f64>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub base_percentile: Option<f64>,
    #[serde(rename = "weaponCRIT", skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub weapon_crit: Option<f64>,
    #[serde(rename = "weaponAS", skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub weapon_as: Option<f64>,
    #[serde(rename = "weaponPHYSICAL", skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub weapon_physical: Option<f64>,
    #[serde(rename = "weaponELEMENTAL", skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub weapon_elemental: Option<f64>,

    #[serde(skip_serializing_if = "is_none")]
    pub map_area: Option<Arc<BaseType>>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub area_level: Option<f64>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub area_item_quantity: Option<f64>,
    /// 3.30 maps: "Atlas Drops: +55%", the old Item Quantity line renamed.
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub area_atlas_drops: Option<f64>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub area_item_rarity: Option<f64>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub area_pack_size: Option<f64>,
    #[serde(skip_serializing_if = "is_none")]
    pub map_completion_reward: Option<Arc<BaseType>>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub map_tier: Option<f64>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub map_more_maps: Option<f64>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub map_more_threads: Option<f64>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub map_more_currency: Option<f64>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub map_more_div_cards: Option<f64>,
    #[serde(skip_serializing_if = "is_none")]
    pub heist_blueprint: Option<HeistBlueprint>,
    #[serde(skip_serializing_if = "is_none")]
    pub heist_contract: Option<HeistContract>,
    #[serde(skip_serializing_if = "is_none")]
    pub logbook_area_mods: Option<Vec<Vec<ParsedModifier>>>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub chart_sulphur: Option<f64>,

    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub gem_level: Option<f64>,
    #[serde(skip_serializing_if = "is_none")]
    pub vaal_gem: Option<Arc<BaseType>>,
    #[serde(skip_serializing_if = "not")]
    pub imbued_gem: bool,
    #[serde(skip_serializing_if = "is_none")]
    pub mercenary_build: Option<Arc<BaseType>>,
    #[serde(skip_serializing_if = "is_none")]
    pub mercenary_skills: Option<Vec<Vec<ParsedStat>>>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub talisman_tier: Option<f64>,
    #[serde(skip_serializing_if = "is_none")]
    pub viscera_slot: Option<VisceraSlot>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub memory_strands: Option<f64>,
    /// The experience a Facetor's Lens holds.
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub stored_experience: Option<f64>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub quality: Option<f64>,
    #[serde(skip_serializing_if = "is_none")]
    pub sockets: Option<Sockets>,
    #[serde(skip_serializing_if = "is_none")]
    pub stack_size: Option<StackSize>,
    pub is_unidentified: bool,
    /// 3.30's drop tier, from "Unidentified (Tier 2)".
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub unidentified_tier: Option<f64>,
    pub is_corrupted: bool,
    /// `is_corrupted` is true too.
    #[serde(skip_serializing_if = "not")]
    pub is_twice_corrupted: bool,
    #[serde(skip_serializing_if = "not")]
    pub is_unmodifiable: bool,
    #[serde(skip_serializing_if = "not")]
    pub is_mirrored: bool,
    #[serde(skip_serializing_if = "not")]
    pub is_split: bool,
    pub influences: Vec<ItemInfluence>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub sentinel_charge: Option<f64>,
    #[serde(skip_serializing_if = "not")]
    pub is_synthesised: bool,
    #[serde(skip_serializing_if = "not")]
    pub is_fractured: bool,
    #[serde(skip_serializing_if = "not")]
    pub is_veiled: bool,
    /// No copy: the mods come from data at the lowest roll (a unique priced by name).
    #[serde(skip_serializing_if = "not")]
    pub rolls_from_data: bool,
    /// A rolled unique priced by name whose Unidentified chip was unticked.
    #[serde(skip_serializing_if = "not")]
    pub unid_unticked: bool,
    #[serde(skip_serializing_if = "not")]
    pub is_foil: bool,
    #[serde(skip_serializing_if = "not")]
    pub is_foulborn: bool,
    #[serde(skip_serializing_if = "not")]
    pub is_fated: bool,
    #[serde(skip_serializing_if = "not")]
    pub is_vestigial: bool,

    // PoE 2
    #[serde(skip_serializing_if = "is_none")]
    pub rune_sockets: Option<u32>,
    /// Catalysed jewellery: which mods the catalyst raised ("Mana").
    #[serde(skip_serializing_if = "is_none")]
    pub catalyst_kind: Option<String>,
    #[serde(skip_serializing_if = "is_none")]
    pub rune_mods: Option<Vec<String>>,
    #[serde(skip_serializing_if = "is_none")]
    pub granted_skills: Option<Vec<String>>,
    #[serde(skip_serializing_if = "not")]
    pub is_desecrated: bool,
    #[serde(skip_serializing_if = "not")]
    pub is_sanctified: bool,
    /// A skill gem's support sockets.
    #[serde(skip_serializing_if = "is_none")]
    pub gem_sockets: Option<u32>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub trial_count: Option<f64>,
    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub spirit: Option<f64>,
    #[serde(skip_serializing_if = "is_none")]
    pub waystone: Option<Waystone>,

    #[serde(skip_serializing_if = "is_none", serialize_with = "ser_opt")]
    pub dust_equivalent: Option<f64>,
    pub stats_by_type: Vec<StatCalculated>,
    pub new_mods: Vec<Arc<ParsedModifier>>,
    pub unknown_modifiers: Vec<UnknownModifier>,
    #[serde(skip_serializing_if = "is_none")]
    pub category: Option<ItemCategory>,
    pub info: Arc<BaseType>,
    #[serde(skip_serializing_if = "is_none")]
    pub unique_base: Option<Arc<BaseType>>,
    pub raw_text: String,
    /// The copy has mods but no "{ Prefix Modifier ... }" lines, so they weren't read.
    /// Not in today's app, so not in what the two are compared by.
    #[serde(skip)]
    pub mods_lost: bool,

    // The reader's own (`ParserState`). The TypeScript object still has them too.
    /// The name line, cut down to what the data was searched by.
    pub name: String,
    #[serde(skip_serializing_if = "is_none")]
    pub base_type: Option<String>,
    /// Every record the name fits; `info` is the one that fits best.
    pub info_variants: Vec<Arc<BaseType>>,
}

/// Matches the trade site's option values.
pub const INCURSION_ROOM_OPEN: f64 = 1.0;
pub const INCURSION_ROOM_OBSTRUCTED: f64 = 2.0;

impl ParsedItem {
    /// An item with no copy behind it (`createVirtualItem`); set the rest with
    /// `ParsedItem { quality: ..., ..ParsedItem::from_info(info) }`.
    pub fn from_info(info: Arc<BaseType>) -> ParsedItem {
        ParsedItem { info, raw_text: "VIRTUAL_ITEM".into(), ..ParsedItem::default() }
    }

    /// The base line, or the name when that's the only line.
    pub(super) fn base_or_name(&self) -> &str {
        self.base_type.as_deref().unwrap_or(&self.name)
    }

    pub(super) fn is_category(&self, category: &ItemCategory) -> bool {
        self.category.as_ref() == Some(category)
    }
}
