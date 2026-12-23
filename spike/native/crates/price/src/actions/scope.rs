//! What the panel says about a search before it runs: any rare would match, a
//! unique rolled high, more ticks than a magic item can hold.

use super::lone;
use crate::filters::stat_filters::Env;
use crate::filters::tweaks::is_top_tier_row;
use crate::filters::types::*;
use crate::look::text::unique_roll_pct;
use std::collections::HashSet;
use std::sync::Arc;
use woke_core::js;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::modifiers::{ModifierType, StatSource};
use woke_core::parser::mods::Generation;

fn on(f: &Option<FilterNumeric>) -> bool {
    f.is_some_and(|f| !f.disabled)
}
/// Whether the search asks for any socket colour.
pub fn socket_colours_on(filters: &ItemFilters) -> bool {
    filters.socket_colours.is_some_and(|c| c.iter().any(|t| !t.disabled && t.value > 0.0))
}

/// A rare with mods to tick, searched with only its name or category: any rare
/// would match.
pub fn is_blank_rare(item: &ParsedItem, filters: &ItemFilters, stats: &[FilterOrGroup]) -> bool {
    if item.rarity != Some(ItemRarity::Rare) || item.is_unidentified { return false }
    // Beasts, invitations and the like have nothing to tick: they're priced by name.
    let some = stats.iter().any(|s| matches!(s, FilterOrGroup::Group(_)) || s.head().hidden.is_none());
    if !some || stats.iter().any(|s| !s.head().disabled) || filters.added_mods.iter().any(|m| !m.disabled) { return false }
    // These narrow a search as much as a mod does.
    !(filters.map_tier.is_some()
        || filters.area_level.is_some()
        || filters.sentinel_charge.is_some()
        || on(&filters.item_level)
        || on(&filters.linked_sockets)
        || socket_colours_on(filters)
        || on(&filters.quality)
        || filters.veiled.as_ref().is_some_and(|v| !v.disabled)
        || filters.influences.iter().any(|i| !i.disabled))
}

/// Whether poe.ninja's price covers this search: its unique prices are for any
/// roll, uncorrupted and without a Foulborn mod.
pub fn ninja_fits(item: &ParsedItem, filters: &ItemFilters, stats: &[FilterOrGroup]) -> bool {
    if item.rarity != Some(ItemRarity::Unique) { return true }
    let corrupted = filters.corrupted.map(|c| c.search);
    if socket_colours_on(filters)
        || filters.added_mods.iter().any(|m| !m.disabled)
        || item.is_foulborn
        || corrupted == Some(CorruptedSearch::Corrupted)
        || (item.is_corrupted && corrupted != Some(CorruptedSearch::NotCorrupted))
        || catalyst_quality(stats).is_some_and(|f| !f.disabled)
    {
        return false;
    }
    // The top half of a range: below that, the going rate still applies.
    !lone(stats).any(|f| {
        if f.disabled || f.hidden.is_some() || f.stat_ref == "Base Percentile: #%" { return false }
        let Some((r, b)) = f.roll.as_ref().and_then(|r| Some((r, r.bounds?))) else { return false };
        let span = b.max - b.min;
        span > 0.0
            && (r.min.is_some_and(|min| (min - b.min) / span > 0.5) || r.max.is_some_and(|max| (b.max - max) / span > 0.5))
    })
}

/// A rare searched without one of its T1 or T2 mods: too low a bar to call it worthless.
pub fn skips_top_mods(env: &Env, stats: &[FilterOrGroup]) -> bool {
    env.item.rarity == Some(ItemRarity::Rare)
        && !env.item.is_veiled
        && lone(stats).any(|f| f.disabled && f.hidden.is_none() && !f.in_total && is_top_tier_row(env, f))
}

#[derive(Debug, Clone, PartialEq)]
pub struct HighRoll {
    /// How far up their ranges the lines rolled on average, 0 to 100.
    pub pct: f64,
    pub lines: Vec<RowId>,
}

/// A unique rolled well above the average one poe.ninja prices.
pub fn high_roll(stats: &[FilterOrGroup], item: &ParsedItem) -> Option<HighRoll> {
    // A split total and its mods are both listed: only the total counts.
    let key = |s: &StatSource| (s.stat.stat.ref_.to_string(), s.stat.roll.as_ref().map(|r| r.value.to_bits()), s.modifier.info.kind);
    let in_totals: HashSet<_> = lone(stats).filter(|f| f.sources.len() > 1).flat_map(|f| f.sources.iter().map(key)).collect();
    let (mut lines, mut sum) = (Vec::new(), 0.0);
    for f in lone(stats).filter(|f| f.hidden.is_none()) {
        if let [s] = &f.sources[..] && in_totals.contains(&key(s)) { continue }
        let Some(pct) = unique_roll_pct(f, item) else { continue };
        lines.push(f.id);
        sum += pct;
    }
    // One lucky line isn't a high roll.
    if lines.len() < 2 { return None }
    let pct = js::round(sum / lines.len() as f64);
    (pct >= 75.0).then_some(HighRoll { pct, lines })
}

fn ticked(stats: &[FilterOrGroup]) -> impl Iterator<Item = &StatFilter> {
    lone(stats).filter(|f| !f.disabled && !f.not && f.hidden.is_none())
}

/// More prefixes or suffixes ticked than a magic item holds. Totals of several
/// mods can't be told apart, so they don't count.
pub fn magic_clash(stats: &[FilterOrGroup]) -> Option<String> {
    let count = |side| {
        ticked(stats)
            .filter_map(super::sole_mod)
            .filter(|m| m.info.generation == Some(side))
            .map(Arc::as_ptr)
            .collect::<HashSet<_>>()
            .len()
    };
    let over: Vec<String> = [(Generation::Prefix, "prefixes"), (Generation::Suffix, "suffixes")]
        .into_iter()
        .map(|(side, word)| (count(side), word))
        .filter(|(n, _)| *n > 1)
        .map(|(n, word)| format!("{n} {word}"))
        .collect();
    (!over.is_empty()).then(|| format!(
        "Magic items have one prefix and one suffix, but {} are ticked, so few or no magic items will match.",
        over.join(" and ")
    ))
}

/// Mods ticked on a search for white items.
pub fn normal_clash(stats: &[FilterOrGroup]) -> Option<String> {
    let n = ticked(stats)
        // A fractured mod survives a scour: fractured whites exist.
        .filter(|f| !f.frac_lead && !f.sources.iter().any(|s| s.modifier.info.kind == ModifierType::Fractured))
        .filter(|f| f.sources.first().is_some_and(|s| s.modifier.info.generation.is_some()))
        .count();
    let words = if n == 1 { "mod is" } else { "mods are" };
    (n > 0).then(|| format!("White items have no prefixes or suffixes, but {n} {words} ticked, so no white item will match."))
}

pub(super) fn is_catalyst_quality(f: &StatFilter) -> bool {
    f.sources.first().is_some_and(|s| s.stat.stat.jewellery_quality.is_some())
}
pub fn catalyst_quality(stats: &[FilterOrGroup]) -> Option<&StatFilter> {
    lone(stats).find(|f| is_catalyst_quality(f))
}

/// The percent a catalyst raised this row by; for a total, only when it raised
/// every mod behind it.
pub fn raised_by(f: &StatFilter) -> Option<f64> {
    let mut out = None;
    for s in &f.sources {
        if s.stat.roll.as_ref().is_none_or(|r| r.unscalable) { continue }
        let raised = js::truthy(s.modifier.info.roll_incr)?;
        out = Some(js::max(out.unwrap_or(0.0), raised));
    }
    out
}
/// The quality the Q tag names: the filter's minimum once it's edited, else the raise.
pub fn tag_quality(f: &StatFilter, quality: &StatFilter) -> Option<f64> {
    let raised = raised_by(f)?;
    Some(quality.roll.as_ref().and_then(|r| r.min).unwrap_or(raised))
}


/// One of the mod's best two tiers, as the ticks judge it.
pub fn is_top_tier(env: &Env, f: &StatFilter) -> bool {
    is_top_tier_row(env, f)
}
