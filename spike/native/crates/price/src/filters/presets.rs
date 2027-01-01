//! The presets a check opens with (TypeScript's create-presets.ts).

use super::item_filters::{Options, create_filters, is, is_any};
use super::magic_base::apply_magic_base;
use super::stat_filters::{Env, Mode, exact_rows, mod_rows};
use super::types::*;
use super::wanted::{Fractured, Kind, Start};
use super::tweaks::has_more_charm_slots;
use super::{pickers, poe2, pseudo::mercenary};
use crate::Error;
use crate::look::order::is_uses_box;
use crate::tables::Tables;
use std::sync::Arc;
use woke_core::data::{GameData, Namespace};
use woke_core::js;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::meta::ItemCategory::*;
use woke_core::parser::modifiers::{ModifierType, sum_stats_by_mod_type};

const PSEUDO: &str = "filters.preset_pseudo";
const EXACT: &str = "filters.preset_exact";
const BULK: &str = "filters.preset_bulk";
const BASE: &str = "filters.preset_base_item";
/// The text of an item made from its name.
pub const VIRTUAL: &str = "VIRTUAL_ITEM";
const ROMAN: [&str; 5] = ["I", "II", "III", "IV", "V"];

/// The presets of an item and which one opens. Fails where today's app throws.
pub fn create_presets(data: &GameData, tables: &Tables, item: &ParsedItem, opts: &Options) -> Result<Presets, Error> {
    let mut env = Env::new(data, tables, item, 1);
    (env.start, env.obvious, env.fractured) = (opts.start, opts.obvious, opts.fractured);
    // The number is a choice of "Best" alone.
    if opts.start == Start::Best { env.most = opts.most }
    env.map_search = opts.map_search;
    env.ticks = opts.ticks.clone();
    let mut out = game_presets(&env, opts)?;
    if data.is_poe2() {
        poe2::add_rows(&env, &mut out, opts)?;
    }
    for preset in out.presets.iter_mut().filter(|p| p.id != BASE) {
        pickers::use_picker(item, &mut preset.filters, &mut preset.stats, data.is_poe2());
    }
    if opts.start != Start::Best && item.rarity == Some(ItemRarity::Rare) && !searched_as_it_is(item) {
        let kind = |k| opts.start == Start::Obvious && opts.obvious.has(k);
        for p in out.presets.iter_mut().filter(|p| p.id == PSEUDO) {
            for s in &mut p.stats {
                // "None" is none. "Obvious" leaves out its sockets and the skill its base grants.
                let kept = opts.fractured == Fractured::Always && matches!(s, FilterOrGroup::Row(r) if r.frac_lead);
                let by = match s { FilterOrGroup::Row(r) => r.trade_id.first().map_or("", String::as_str), _ => "" };
                if (opts.start == Start::Nothing && !kept) || by == "item.rune_sockets" || by.starts_with("skill.") || (by == "item.spirit" && !kind(Kind::Spirit)) { s.head_mut().disabled = true }
            }
            if let Some(l) = p.filters.linked_sockets.as_mut().filter(|_| !kind(Kind::Links)) { l.disabled = true }
        }
    }
    if item.rarity == Some(ItemRarity::Unique) {
        for s in out.presets.iter_mut().flat_map(|p| &mut p.stats) {
            if let FilterOrGroup::Row(r) = s && every_copy_has(&env, r) { r.disabled = true }
        }
    }
    // A corrupted copy is no base to craft on.
    for p in out.presets.iter_mut().filter(|p| p.id == BASE && !item.is_corrupted && !is_any(item, |c| matches!(c, Jewel | AbyssJewel | ClusterJewel))) {
        if let Some(c) = &mut p.filters.corrupted { c.search = CorruptedSearch::NotCorrupted }
    }
    apply_magic_base(item, &mut out.presets, &opts.magic_base);
    Ok(out)
}

fn game_presets(env: &Env, opts: &Options) -> Result<Presets, Error> {
    let item = env.item;
    let range = opts.search_stat_range;
    let exact = |id, stats| -> Result<FilterPreset, Error> {
        Ok(FilterPreset { id, filters: create_filters(env.data, item, opts, true)?, stats })
    };
    let as_is = |id, mode| -> Result<FilterPreset, Error> {
        let rows = exact_rows(env, &item.stats_by_type, range, mode)?;
        exact(id, rows.into_iter().map(FilterOrGroup::Row).collect())
    };
    let only = |preset: FilterPreset| Presets { active: preset.id, presets: vec![preset] };

    // A PoE 2 0.5 Logbook has no areas: plain currency.
    let areas = item.logbook_area_mods.as_deref().unwrap_or_default();
    if item.info.ref_name == "Expedition Logbook" && !areas.is_empty() {
        let mut presets = Vec::new();
        for (id, area) in ROMAN.into_iter().zip(areas) {
            let mods: Vec<_> = area.iter().cloned().map(Arc::new).collect();
            let rows = exact_rows(env, &sum_stats_by_mod_type(&mods), range, Mode::Plain)?;
            presets.push(exact(id, rows.into_iter().map(FilterOrGroup::Row).collect())?);
        }
        return Ok(Presets { active: ROMAN[0], presets });
    }
    if item.info.ref_name == "Mercenary Warrant" {
        return Ok(only(exact(EXACT, mercenary::rows(env)?)?));
    }

    let unique = item.rarity == Some(ItemRarity::Unique);
    if searched_as_it_is(item) {
        let map = is(item, Map) && item.map_completion_reward.is_none();
        if unique || !(map || is(item, Chart)) {
            let mut base = as_is(EXACT, Mode::Plain)?;
            // A base's own numbers are there to ask for.
            if !unique {
                base.stats.splice(0..0, super::pseudo::properties::own_numbers(env, range)?.into_iter().map(FilterOrGroup::Row));
            }
            return Ok(only(base));
        }
        let bulk = as_is(BULK, Mode::Bulk)?;
        let blighted = item.info.area.as_ref().is_some_and(|a| a.blighted == Some(true));
        if item.rarity != Some(ItemRarity::Rare) || item.is_unidentified || blighted {
            if !opts.map_search || !map || item.is_unidentified || blighted {
                return Ok(only(bulk));
            }
            let mut props = as_is(PSEUDO, Mode::Props)?;
            // Known by its name only: there is nothing to sell in bulk, so that search is all of it. It starts blank.
            if item.raw_text == VIRTUAL {
                props.filters.quality = None;
                return Ok(only(props));
            }
            let numbered = item.waystone.is_some() && item.rarity == Some(ItemRarity::Magic);
            return Ok(Presets { active: if numbered { PSEUDO } else { BULK }, presets: vec![props, bulk] });
        }
        let props = as_is(PSEUDO, Mode::Props)?;
        let special = is(item, Chart) && {
            let area = item.map_area.as_ref().and_then(|a| a.area.as_ref());
            area.ok_or(Error("a chart without its area"))?.special == Some(true)
        };
        return Ok(Presets { active: if special { BULK } else { PSEUDO }, presets: vec![props, bulk] });
    }

    let stats = mod_rows(env, range)?;
    // Its base only matters for a fractured mod that is asked for.
    let asked = !item.is_fractured || opts.fractured == Fractured::Always || stats.iter().any(|s| matches!(s, FilterOrGroup::Row(r) if r.frac_lead && !r.disabled));
    let plain = (!asked).then(|| ParsedItem { is_fractured: false, ..item.clone() });
    let mut finished = FilterPreset { id: PSEUDO, filters: create_filters(env.data, plain.as_ref().unwrap_or(item), opts, false)?, stats };
    if is_overquality(item) {
        base_with_quality(&mut finished);
    }
    let likely_finished = unique
        || item.stats_by_type.iter().any(|c| c.kind == ModifierType::Crafted)
        // Over 20 can be a base for sale; under 20 drops sometimes.
        || (item.quality == Some(20.0) && js::truthy(item.memory_strands).is_none())
        || item.is_corrupted
        || item.is_mirrored;
    let jewel = is(item, Jewel);
    let worth_crafting = item.is_synthesised
        || item.is_fractured
        || !item.influences.is_empty()
        || is(item, ClusterJewel)
        || (jewel && item.rarity == Some(ItemRarity::Magic))
        || (!jewel && !is(item, AbyssJewel) && item.item_level.is_some_and(|l| l >= 82.0));
    let mut out = only(finished);
    if !likely_finished && worth_crafting {
        out.presets.push(as_is(BASE, Mode::Plain)?);
    }
    Ok(out)
}

/// A unique's line that says nothing of this copy: its base's implicit and the skill it grants. Not what corruption
/// put there, a synthesised item's own, a map's influence or more charm slots than a belt has to have.
fn every_copy_has(env: &Env, row: &StatFilter) -> bool {
    let item = env.item;
    // Two-Stone Ring, Shrine Sceptre: a record for each implicit or skill a copy can have.
    let base = item.unique_base.as_ref().unwrap_or(&item.info);
    let one = env.data.items_by_ref(Namespace::Item, &base.ref_name).is_none_or(|l| l.len() == 1);
    if row.fold == Some(Fold::Skill) { return one || !is(item, Sceptre) }
    // How many uses a tablet has left, and lines with no word on which of them corruption put there.
    if !one || is_uses_box(row) || (item.is_corrupted && item.raw_text.contains("(implicit)")) { return false }
    let own = row.sources.iter().any(|s| s.modifier.info.mechanic.is_some());
    let implicit = !row.sources.is_empty() && row.sources.iter().all(|s| s.modifier.info.kind == ModifierType::Implicit);
    implicit && !own && !item.is_synthesised && !is_any(item, |c| matches!(c, Map | Jewel | AbyssJewel | ClusterJewel)) && !has_more_charm_slots(env, row)
}

/// Not by its totals: bases, maps, flasks...
fn searched_as_it_is(item: &ParsedItem) -> bool {
    let unique = item.rarity == Some(ItemRarity::Unique);
    (item.info.craftable.is_none() && !unique)
        || item.is_unidentified
        || item.rarity == Some(ItemRarity::Normal)
        || (!unique && is_any(item, |c| matches!(c, Flask | Tincture | SanctumRelic | Idol | Charm)))
        || is_any(item, |c| {
            matches!(c, Map | MemoryLine | Invitation | HeistContract | HeistBlueprint | Chart | Sentinel)
        })
}

/// Quality above 20 is what such an item is worth.
pub fn is_overquality(item: &ParsedItem) -> bool {
    item.quality.is_some_and(|q| q > 20.0)
        && item.rarity != Some(ItemRarity::Unique)
        && item.info.craftable.is_some()
        && is_any(item, |c| c.is_weapon() || c.is_armour() || matches!(c, Flask | Tincture))
}

/// The search starts as that base with at least that quality and item level,
/// mods off. A leading fractured mod stays ticked.
fn base_with_quality(preset: &mut FilterPreset) {
    let filters = &mut preset.filters;
    if let Some(relaxed) = &mut filters.search_relaxed {
        relaxed.disabled = true;
    }
    for number in [&mut filters.quality, &mut filters.item_level].into_iter().flatten() {
        number.disabled = false;
    }
    if let Some(rarity) = filters.rarity.as_mut().filter(|r| r.value == "magic" && !r.disabled) {
        rarity.value = "nonunique".into();
    }
    for stat in &mut preset.stats {
        match stat {
            FilterOrGroup::Row(row) if !row.frac_lead => row.disabled = true,
            FilterOrGroup::Row(_) => {}
            FilterOrGroup::Group(group) => group.untick(),
        }
    }
}
