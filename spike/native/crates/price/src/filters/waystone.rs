//! A PoE 2 waystone's tier is part of its base's name ("Waystone (Tier 15)"),
//! so the name searched follows the tier box: tier 16 under Tier 15's name
//! finds nothing, ever (TypeScript's waystone-tier.ts).

use super::types::*;
use std::borrow::Cow;
use woke_core::parser::meta::ItemCategory;

/// The highest tier. Only corrupting gives it, so no uncorrupted one exists.
pub const TOP_TIER: f64 = 16.0;
/// Corrupting gives the top tier or more mods, never both.
const MOST_TOP_TIER_MODS: f64 = 6.0;
/// From here a waystone's mod count is searched by itself.
pub const MANY_MODS: f64 = 8.0;
const MOD_COUNT: &str = "pseudo.pseudo_number_of_affix_mods";

/// The tier in a waystone's name. Nothing for any other name, PoE 1's maps among them.
pub fn tier_of(name: &str) -> Option<f64> {
    let tier = name.strip_prefix("Waystone (Tier ")?.strip_suffix(')')?;
    tier.bytes().all(|b| b.is_ascii_digit()).then(|| tier.parse().ok())?
}

fn is_waystone(search: &SearchFilter) -> bool { search.base_type.as_deref().and_then(tier_of).is_some() }

fn asked(chip: Option<FilterNumeric>) -> Option<f64> { chip.filter(|t| !t.disabled && t.value >= 1.0).map(|t| t.value) }

/// The name searched for an item: a waystone's at the tier its box asks for ("Waystone" with it off), else its own.
pub fn name_at_tier(name: &str, chip: Option<FilterNumeric>) -> Cow<'_, str> {
    if chip.is_none() || tier_of(name).is_none() {
        return name.into();
    }
    asked(chip).map_or("Waystone".into(), |t| format!("Waystone (Tier {t})").into())
}

/// A search as the tier box has it: that tier's name, or any waystone with the box off or on several tiers.
pub fn at_tier(search: &SearchFilter, chip: Option<FilterNumeric>) -> Cow<'_, SearchFilter> {
    if chip.is_none() || !is_waystone(search) {
        return Cow::Borrowed(search);
    }
    let mut own = search.clone();
    // Several tiers are several bases: those have no name in common.
    let one = chip.filter(|t| t.max.is_none_or(|m| m <= t.value));
    let name = asked(one).and(search.base_type.as_deref()).map(|n| name_at_tier(n, chip).into_owned());
    if name.is_none() {
        own.category = Some(ItemCategory::Map);
    }
    (own.base_type, own.base_type_trade) = (name.clone(), name);
    Cow::Owned(own)
}

/// What the corrupted chip follows: whether the top tier is asked for.
pub fn asks_top_tier(filters: &ItemFilters) -> bool {
    is_waystone(&filters.search_exact) && asked(filters.map_tier) == Some(TOP_TIER)
}

/// The tier box reached the top tier, or left it. What no Tier 16 has goes off
/// there: "Not corrupted", and a count of over six mods. Below it, what went off
/// comes back, unless it was changed since.
pub fn top_tier_changed(preset: &mut FilterPreset, top: bool) {
    let count = preset.stats.iter_mut().find_map(|s| match s {
        FilterOrGroup::Row(row) if row.trade_id.first().is_some_and(|id| id == MOD_COUNT) => Some(row),
        _ => None,
    });
    let filters = &mut preset.filters;
    let corrupted = filters.corrupted.as_mut();
    if top {
        let mut off = TopTierOff::default();
        if let Some(chip) = corrupted.filter(|c| c.search == CorruptedSearch::NotCorrupted) {
            (chip.search, off.clean) = (CorruptedSearch::Any, true);
        }
        let least = |r: &StatFilter| r.roll.as_ref().and_then(|r| r.min).unwrap_or(0.0);
        if let Some(row) = count.filter(|r| !r.disabled && least(r) > MOST_TOP_TIER_MODS) {
            (row.disabled, off.many) = (true, true);
        }
        filters.top_tier_off = Some(off);
    } else if let Some(off) = filters.top_tier_off.take() {
        if let Some(chip) = corrupted.filter(|c| off.clean && c.search == CorruptedSearch::Any) {
            chip.search = CorruptedSearch::NotCorrupted;
        }
        if let Some(row) = count.filter(|_| off.many) {
            row.disabled = false;
        }
    }
}
