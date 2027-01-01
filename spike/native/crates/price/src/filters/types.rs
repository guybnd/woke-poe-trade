//! What the price check's panel edits and the trade request is built from
//! (TypeScript's filters/interfaces.ts). The panel changes these in place.
//!
//! Number boxes are `Option<f64>`: `None` is an empty box (TypeScript's '' and
//! undefined alike; goldens write both as null).

use serde::{Deserialize, Serialize};
use std::sync::Arc;
use woke_core::data::Stat;
use woke_core::parser::item::{ItemInfluence, ParsedItem};
use woke_core::parser::meta::ItemCategory;
use woke_core::parser::modifiers::{ModifierMechanic, ModifierType, StatSource};

/// Names a row for the panel (undo, splits, focus), kept while the check is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub struct RowId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CorruptedSearch { Any, Corrupted, NotCorrupted }

#[derive(Debug, Clone)]
pub struct FilterPreset {
    /// "filters.preset_pseudo", "filters.preset_base_item", "filters.preset_exact", "filters.preset_bulk"...
    pub id: &'static str,
    pub filters: ItemFilters,
    pub stats: Vec<FilterOrGroup>,
}

/// What `createPresets` gives: the presets and which one opens.
#[derive(Debug, Clone)]
pub struct Presets {
    pub active: &'static str,
    pub presets: Vec<FilterPreset>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchFilter {
    pub name: Option<String>,
    pub name_trade: Option<String>,
    pub base_type: Option<String>,
    pub base_type_trade: Option<String>,
    pub discriminator_trade: Option<String>,
    pub category: Option<ItemCategory>,
    /// A narrower trade category than the item category's own (a Viscera's slot).
    pub category_trade: Option<String>,
    pub sub: Option<Box<SubSearch>>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SubSearch { pub search: SearchFilter, pub disabled: bool }

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RelaxedSearch {
    pub search: SearchFilter,
    pub disabled: bool,
    /// A magic item whose start follows the remembered base / category choice.
    pub magic_group: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FilterNumeric {
    pub value: f64,
    pub max: Option<f64>,
    pub disabled: bool,
    /// A suggestion, not the item's own (a 0% quality item waits at 20): dashed while off.
    pub suggested: bool,
}

/// A filter that is only on or off; `hidden` ones show no chip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Switch { pub disabled: bool, pub hidden: bool }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RarityFilter { pub value: String, pub disabled: bool }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MapBlighted { Blighted, BlightRavaged, No }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapReward { pub name: String, pub name_trade: String, pub disabled: bool }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Collapse { Api, App }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TradeOptions {
    pub offline: bool,
    pub online_in_league: bool,
    pub merchant_only: bool,
    pub listed: Option<String>,
    pub currency: Option<String>,
    pub league: String,
    pub collapse_listings: Collapse,
    pub collapse_merchant: bool,
}
impl TradeOptions {
    /// Prices go by each seller's cheapest: many of these from one seller say no more than one. Merchants' uniques
    /// count each listing, as anyone can buy those.
    pub fn counts_sellers_once(&self) -> bool { self.offline || !self.merchant_only || self.collapse_merchant }
}

/// `None` is a filter the item has no use for, so no chip and nothing sent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemFilters {
    pub search_exact: SearchFilter,
    pub search_relaxed: Option<RelaxedSearch>,
    pub rarity: Option<RarityFilter>,
    pub linked_sockets: Option<FilterNumeric>,
    pub white_sockets: Option<FilterNumeric>,
    /// Red, green, blue: each "at least this many".
    pub socket_colours: Option<[FilterNumeric; 3]>,
    /// Jewellery: on, the search asks for no quality.
    pub not_catalysed: Option<Switch>,
    pub corrupted: Option<CorruptedFilter>,
    pub fractured: Option<bool>,
    pub imbued_gem: bool,
    pub mirrored: Option<Switch>,
    pub split: Option<Switch>,
    pub foil: Option<Switch>,
    /// Whether the unique is Foulborn: a plain one asks for no Foulborn copies.
    pub foulborn: Option<bool>,
    pub vestigial: Option<bool>,
    pub influences: Vec<InfluenceFilter>,
    pub quality: Option<FilterNumeric>,
    pub gem_level: Option<FilterNumeric>,
    #[serde(default, skip_serializing_if = "GemVaal::is_none")]
    pub gem_vaal: GemVaal,
    pub map_tier: Option<FilterNumeric>,
    /// What a waystone's tier box switched off at Tier 16.
    pub top_tier_off: Option<TopTierOff>,
    pub map_blighted: Option<MapBlighted>,
    /// The map has an implicit the data doesn't know: how many it has isn't known then.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub map_unread_implicit: bool,
    pub map_completion_reward: Option<MapReward>,
    pub item_level: Option<FilterNumeric>,
    /// Searched as at most this.
    pub required_level: Option<FilterNumeric>,
    pub stack_size: Option<FilterNumeric>,
    pub unidentified: Option<Switch>,
    pub veiled: Option<VeiledFilter>,
    pub area_level: Option<FilterNumeric>,
    pub sentinel_charge: Option<FilterNumeric>,
    /// PoE 2: on, only sanctified items.
    pub sanctified: Option<Switch>,
    /// PoE 2: the Mageblood lookup, in place of the legacy rows.
    pub mageblood: Option<MagebloodFilter>,
    /// An item picker in place of the rows it stands in for.
    pub picker: Option<PickerFilter>,
    /// Mods the item doesn't have, added from the line under the mods.
    pub added_mods: Vec<AddedMod>,
    /// Empty is one And group (id 0).
    pub added_groups: Vec<AddedGroup>,
    pub template_not: Vec<TemplateNotMod>,
    pub trade: TradeOptions,
}

impl ItemFilters {
    /// No chips: only how to trade.
    pub fn new(trade: TradeOptions) -> ItemFilters {
        ItemFilters {
            search_exact: SearchFilter::default(), search_relaxed: None, rarity: None, linked_sockets: None,
            white_sockets: None, socket_colours: None, not_catalysed: None, corrupted: None, fractured: None,
            imbued_gem: false, mirrored: None, split: None, foil: None, foulborn: None, vestigial: None,
            influences: Vec::new(), quality: None, gem_level: None, gem_vaal: GemVaal::default(), map_tier: None, top_tier_off: None, map_blighted: None, map_unread_implicit: false,
            map_completion_reward: None, item_level: None, required_level: None, stack_size: None,
            unidentified: None, veiled: None, area_level: None, sentinel_charge: None, sanctified: None,
            mageblood: None, picker: None, added_mods: Vec::new(), added_groups: Vec::new(),
            template_not: Vec::new(), trade,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TopTierOff { pub clean: bool, pub many: bool }
/// What corruption did to a gem. The trade site can't be asked for it: the loaded listings without it are left out.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct GemVaal { /** Levels it gave, or took. */ pub by: Option<f64>, /** Only those corrupted twice. */ pub twice: bool }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CorruptedFilter { pub search: CorruptedSearch, /** The chip says so; the search is the same. */ pub twice: bool }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct InfluenceFilter { pub value: ItemInfluence, pub disabled: bool }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VeiledFilter { pub stat_refs: Vec<String>, pub disabled: bool }

/// picks: the trade site's legacy options. extra: at least this many extra copies.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MagebloodFilter { /** The belt's own legacies as it lists them, a duplicate each time. Not in a search kept before 2.0.8. */ #[serde(default)] pub own: Vec<u32>, pub picks: Vec<u32>, pub extra: u32, pub copies_of_picks: bool, pub disabled: bool }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PickerKind { Ring, Radius, Keystone, Forbidden, Megalo, Cluster, Pale, Grip, Lich, Cane, Prism, Auls, Split, Imbued }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PickerFilter {
    pub kind: PickerKind,
    pub picks: Vec<String>,
    pub must: Vec<String>,
    pub need: Option<u32>,
    /// A copy with three, whichever they are; none where every copy has as many.
    #[serde(default)]
    pub three: Option<bool>,
    pub num: Option<(Option<f64>, Option<f64>)>,
    pub class: Option<String>,
    /// Picks left unticked: still on show, out of the search.
    pub off: Vec<String>,
    /// What the numbers in the picks' lines must be.
    pub ranges: Vec<PickRange>,
    pub disabled: bool,
}
/// One line of a pick, and the range asked of its number as the line words it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PickRange {
    pub key: String,
    /// The line's trade id, one of the key's.
    pub id: String,
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// The trade site counts it the other way ("20% reduced" is -20).
    pub invert: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AddedModKind { Pseudo, Explicit, Implicit, Crafted, Fractured, Enchant, Rune }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AddedGroupType { And, Not, If, Count, Weight, Weight2 }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AddedGroup { pub id: u32, pub kind: AddedGroupType, pub min: Option<f64>, pub max: Option<f64> }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AddedMod {
    pub stat_ref: String,
    pub group: u32,
    pub weight: Option<f64>,
    pub kind: AddedModKind,
    pub trade_id: Vec<String>,
    /// Which choice of a stat that has several: the trade site's numbers for it, any of which will do.
    pub options: Vec<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub disabled: bool,
    /// While it is left out.
    pub before_not: Option<BeforeNot>,
    /// Its numbers are of the "reduced" wording, which the trade site counts below nothing: 24 is searched as -24.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reversed: bool,
}
/// Where an added mod was before it went into a Not, and its numbers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BeforeNot { pub group: u32, pub min: Option<f64>, pub max: Option<f64> }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemplateNotMod { pub stat_ref: String, pub trade_id: Vec<String> }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FilterOrGroup { Row(StatFilter), Group(FilterGroup) }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GroupKind { Not, One, Mercenary }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterGroup { pub kind: GroupKind, pub expanded: bool, pub meta: StatFilter, pub stats: Vec<StatFilter> }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FilterTag {
    Type(ModifierType),
    Mechanic(ModifierMechanic),
    Variant,
    Property,
    Brick,
    MercenaryPrimary,
    MercenarySecondary,
    MercenaryUtility,
    MercenarySupport,
    FilterGroup,
}
impl FilterTag {
    pub fn as_str(self) -> &'static str {
        match self {
            FilterTag::Type(t) => t.as_str(),
            FilterTag::Mechanic(m) => m.as_str(),
            FilterTag::Variant => "variant",
            FilterTag::Property => "property",
            FilterTag::Brick => "brick",
            FilterTag::MercenaryPrimary => "mercenary-primary",
            FilterTag::MercenarySecondary => "mercenary-secondary",
            FilterTag::MercenaryUtility => "mercenary-utility",
            FilterTag::MercenarySupport => "mercenary-support",
            FilterTag::FilterGroup => "filter-group",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Range { pub min: f64, pub max: f64 }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RowRoll {
    pub value: f64,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub default: Range,
    pub bounds: Option<Range>,
    /// On a catalysed row, the range an item without catalyst quality reaches.
    pub plain: Option<Range>,
    pub trade_invert: bool,
    pub dp: bool,
    /// A stat with its own count of decimals (one stat has 2); `dp` is true too.
    pub dp_places: Option<u8>,
    pub is_negated: bool,
    pub goodness: Option<f64>,
    /// 1 higher is better, -1 lower is better, 0 not comparable (after negation).
    pub better: Option<i8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fold { Item, Skill, Rune }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Origin { Desecrated, Crafted, Rune }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side { Front, Middle, Back }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MercenaryRow { pub icon: Option<String>, pub tier: Option<f64>, pub max_tier: bool }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnyOf { pub label: String, pub ids: Vec<String>, pub exact: Vec<String> }
/// family: "elder", "citadel" or "originator". pick: "not" (none of them), "off",
/// "has" (it's there) or "has:1,2" (one of these options).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapKindRow { pub family: String, pub pick: String }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatFilter {
    pub id: RowId,
    pub trade_id: Vec<String>,
    pub stat_ref: String,
    pub text: String,
    pub tag: FilterTag,
    pub disabled: bool,
    pub roll: Option<RowRoll>,
    pub option: Option<f64>,
    /// Not written down: `Kept::put` finds it on the item again, as the two below.
    #[serde(skip)]
    pub sources: Vec<StatSource>,
    /// Why the price check keeps the row out of the way.
    #[serde(skip)]
    pub hidden: Option<&'static str>,
    pub not: bool,
    /// A local mod already counted in a property total.
    pub in_total: bool,
    /// Taken out of a pseudo total by opening it.
    pub opened: bool,
    /// Added runes took what it asks for off the item: it keeps its tick, and isn't searched or shown meanwhile.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub out: bool,
    pub frac_lead: bool,
    pub map_mod: bool,
    pub map_line: bool,
    pub valdo_void: bool,
    pub map_kind: Option<MapKindRow>,
    pub map_extra: bool,
    pub room_strip: bool,
    pub any_of: Option<AnyOf>,
    pub oils: Vec<String>,
    pub mercenary: Option<MercenaryRow>,
    pub reminder_text: Option<String>,
    pub origin: Option<Origin>,
    pub fold: Option<Fold>,
    pub tip: Option<String>,
    pub item_tip: Option<String>,
    /// Points to reach it, and its side when the jewel's notables differ.
    pub cluster_spot: Option<(u32, Option<Side>)>,
    /// Its place on the jewel's ring, and how many places the ring has.
    pub cluster_ring: Option<(u32, u32)>,
    /// A mercenary's 6-Link row: the support gem families the skill can have.
    #[serde(skip)]
    pub families: Vec<Vec<Arc<Stat>>>,
}

impl StatFilter {
    /// A ticked row with nothing else set.
    pub fn new(trade_id: Vec<String>, stat_ref: impl Into<String>, text: impl Into<String>, tag: FilterTag) -> StatFilter {
        StatFilter {
            id: RowId::default(), trade_id, stat_ref: stat_ref.into(), text: text.into(), tag, disabled: false,
            roll: None, option: None, sources: Vec::new(), hidden: None, not: false,
            in_total: false, opened: false, out: false, frac_lead: false, map_mod: false, map_line: false, valdo_void: false, map_kind: None,
            map_extra: false, room_strip: false, any_of: None, oils: Vec::new(), mercenary: None,
            reminder_text: None, origin: None, fold: None, tip: None, item_tip: None,
            cluster_spot: None, cluster_ring: None, families: Vec::new(),
        }
    }
}

impl FilterOrGroup {
    /// Whether the site hears of it: a mod shown by opening its total isn't in the search until it's ticked.
    pub fn is_sent(&self) -> bool { !self.head().out && !(self.head().opened && self.head().disabled) }
    /// The row, or every row in the group.
    pub fn rows(&self) -> &[StatFilter] {
        match self { FilterOrGroup::Row(r) => std::slice::from_ref(r), FilterOrGroup::Group(g) => &g.stats }
    }
    /// The row itself, or the group's own switch row.
    pub fn head(&self) -> &StatFilter {
        match self { FilterOrGroup::Row(r) => r, FilterOrGroup::Group(g) => &g.meta }
    }
    pub fn head_mut(&mut self) -> &mut StatFilter {
        match self { FilterOrGroup::Row(r) => r, FilterOrGroup::Group(g) => &mut g.meta }
    }
}

/// An open check: the item as read and its presets as the player has them.
#[derive(Debug, Clone)]
pub struct Check { pub item: Arc<ParsedItem>, pub presets: Presets }

impl FilterGroup {
    /// The group and every row in it off.
    pub fn untick(&mut self) {
        self.meta.disabled = true;
        self.stats.iter_mut().for_each(|f| f.disabled = true);
    }
}
impl StatFilter {
    pub fn is_kind(&self, kind: ModifierType) -> bool {
        self.tag == FilterTag::Type(kind)
    }
}
