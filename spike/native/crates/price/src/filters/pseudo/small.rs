//! Rules for one kind of item each: Mirrored Tablets, heist items, flasks,
//! timeless jewels and anointments.

use super::properties::{Prop, open_roll, prop_row};
use crate::Error;
use crate::filters::resolve::{by_ref, find_by_ref, group_row, not_row, pseudo_by_ref};
use crate::filters::stat_filters::{Ctx, row_of};
use crate::filters::types::*;
use std::sync::Arc;
use woke_core::data::{Stat, StatBetter};
use woke_core::js;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::meta::ItemCategory;
use woke_core::parser::modifiers::{ModifierType, StatCalculated, StatRoll, sum_stats_by_mod_type};
use woke_core::parser::mods::ParsedModifier;
use woke_core::parser::stats::ParsedStat;

// ------------------------------------------------------------ Mirrored Tablet

const REFLECTIONS: [&str; 15] = [
    "of the Breachlord", "of Delirium", "of Tyranny", "of the Trove", "of Thralldom", "of Phaaryl",
    "of Perverted Faith", "of Kalandra", "of Experimentation", "of the Sun", "of the Monolith",
    "of the Nightmare", "of Azurite", "of Paradise", "of Angling",
];
const TICKED_REFLECTIONS: [&str; 4] = ["of Kalandra", "of the Sun", "of Paradise", "of Angling"];

pub fn reflections(rows: &mut Vec<StatFilter>) -> Result<(), Error> {
    let mut kept = Vec::with_capacity(rows.len());
    for mut row in rows.drain(..) {
        let name = row.stat_ref.strip_prefix("Reflection ").and_then(|r| r.strip_suffix(" (Difficulty #)"));
        match name.filter(|n| REFLECTIONS.contains(n)) {
            None => {
                let roll = row.roll.as_ref().ok_or(Error("a reflection without its difficulty"))?;
                if roll.value < 8.0 {
                    continue;
                }
                row.hidden = Some("low_tier_reflection");
            }
            Some(name) => {
                if TICKED_REFLECTIONS.contains(&name) {
                    row.disabled = false;
                }
                if name == "of Delirium" {
                    row.roll = None;
                }
            }
        }
        kept.push(row);
    }
    *rows = kept;
    Ok(())
}

// ------------------------------------------------------------ heist

pub fn heist(ctx: &mut Ctx) -> Result<(), Error> {
    let item = ctx.env.item;
    if item.rarity == Some(ItemRarity::Unique) {
        return Ok(());
    }
    if let Some(contract) = item.heist_contract.as_ref().filter(|_| item.category == Some(ItemCategory::HeistContract)) {
        if let (Some(job), Some(level)) = (contract.required_job, js::truthy(contract.job_level)) {
            let id = match job {
                "Lockpicking" => "item.heist_job_lockpicking",
                "Brute Force" => "item.heist_job_bruteforce",
                "Perception" => "item.heist_job_perception",
                "Demolition" => "item.heist_job_demolition",
                "Counter-Thaumaturgy" => "item.heist_job_counterthaumaturgy",
                "Trap Disarmament" => "item.heist_job_trapdisarmament",
                "Agility" => "item.heist_job_agility",
                "Deception" => "item.heist_job_deception",
                "Engineering" => "item.heist_job_engineering",
                _ => return Err(Error("a heist job the app doesn't know")),
            };
            ctx.filters.push(prop_row(ctx.env, Prop::new(id, id, open_roll(level), true), 0.0)?);
        }
        if contract.target_value == Some("Priceless") {
            ctx.push_prop(Prop::new("Heist Target: Priceless", "item.heist_target_priceless", None, true))?;
        }
    }
    if item.category == Some(ItemCategory::HeistBlueprint) {
        if !ctx.filters.iter().any(|f| f.is_kind(ModifierType::Enchant)) {
            let stat = pseudo_by_ref(ctx.env.data, "# Enchant Modifiers")?;
            let mut row = not_row(&stat, ModifierType::Pseudo, false);
            row.id = ctx.env.new_id();
            ctx.filters.push(row);
        }
        let blueprint = item.heist_blueprint.as_ref().ok_or(Error("a blueprint without its wings"))?;
        for (ref_, id, wings) in [
            ("Wings Revealed: #", "item.heist_wings_revealed", blueprint.wings_revealed),
            ("Total Wings: #", "item.heist_wings_total", blueprint.wings_total),
        ] {
            let roll = open_roll(wings.unwrap_or(f64::NAN));
            ctx.filters.push(prop_row(ctx.env, Prop::new(ref_, id, roll, true), 0.0)?);
        }
    }
    Ok(())
}

// ------------------------------------------------------------ flasks

/// A magic flask with charge recovery and no effect: the hybrid mod that lowers
/// the effect is searched as not there.
/// https://github.com/SnosMe/awakened-poe-trade/issues/758
pub fn flask_hybrid(ctx: &mut Ctx) -> Result<(), Error> {
    const EFFECT: &str = "#% increased effect";
    let recovery = ctx.filters.iter().position(|f| f.stat_ref == "#% increased Charge Recovery");
    let Some(at) = recovery else { return Ok(()) };
    if ctx.env.item.rarity != Some(ItemRarity::Magic) || ctx.filters.iter().any(|f| f.stat_ref == EFFECT) {
        return Ok(());
    }
    let stat = by_ref(ctx.env.data, EFFECT, ModifierType::Explicit, ctx.env.item.category.as_ref())?;
    let mut row = not_row(&stat, ModifierType::Explicit, true);
    row.id = ctx.env.new_id();
    ctx.filters.insert(at + 1, row);
    Ok(())
}

// ------------------------------------------------------------ timeless jewels

/// The stats a family entry stands for. One the data no longer has stands for
/// the lines that share the family but aren't named in it (Glorious Vanity's
/// Mazcotl, renamed Ahuana).
fn family_stats(ctx: &Ctx, ref_: &str, family: &[String], kind: ModifierType) -> Vec<Stat> {
    if let Some(stat) = find_by_ref(ctx.env.data, ref_, kind, ctx.env.item.category.as_ref()) {
        return vec![stat];
    }
    let fits = |s: &Stat| {
        s.trade.ids.has(kind.as_str())
            && s.mod_family.as_deref() == Some(family)
            && !family.contains(&s.ref_)
    };
    ctx.env.data.stats(ref_, &[]).filter(fits).collect()
}

/// The keystone's line as "one of" the jewel's leaders, the others unticked.
pub fn timeless_jewel(ctx: &mut Ctx) -> Result<(), Error> {
    let is_seed = |c: &StatCalculated| c.stat.better == StatBetter::NotComparable && c.stat.mod_family.is_some();
    let Some(at) = ctx.lines.iter().position(is_seed) else { return Ok(()) };
    let seed = ctx.lines.remove(at);
    let own = &seed.stat.ref_;
    let family = seed.stat.mod_family.clone().unwrap_or_default();
    let source = seed.sources.first().ok_or(Error("a timeless jewel without its line"))?;

    let mut stats = Vec::new();
    let mut seen = vec![own.clone()];
    let first = (!family.contains(own)).then_some(own);
    for ref_ in first.into_iter().chain(&family) {
        if ref_ == own {
            stats.push(row_of(ctx.env, &seed, ctx.range)?);
            continue;
        }
        for stat in family_stats(ctx, ref_, &family, seed.kind) {
            if seen.contains(&stat.ref_) {
                continue;
            }
            seen.push(stat.ref_.clone());
            let translation = stat.matchers.first().ok_or(Error("a stat without wordings"))?.clone();
            let parsed = ParsedStat { stat: Arc::new(stat), translation, roll: source.stat.roll.clone() };
            let modifier = ParsedModifier { info: source.modifier.info.clone(), stats: vec![parsed] };
            for line in sum_stats_by_mod_type(&[Arc::new(modifier)]) {
                let mut row = row_of(ctx.env, &line, ctx.range)?;
                row.tag = FilterTag::Type(ModifierType::Pseudo);
                row.disabled = true;
                stats.push(row);
            }
        }
    }
    let mut meta = group_row(GroupKind::One, false);
    meta.id = ctx.env.new_id();
    ctx.groups.push(FilterGroup { kind: GroupKind::One, expanded: true, meta, stats });
    Ok(())
}

// ------------------------------------------------------------ anointments

const OILS: [&str; 14] = [
    "Prismatic Oil", "Clear Oil", "Sepia Oil", "Amber Oil", "Verdant Oil", "Teal Oil", "Azure Oil",
    "Indigo Oil", "Violet Oil", "Crimson Oil", "Black Oil", "Opalescent Oil", "Silver Oil", "Golden Oil",
];

/// The oils of a recipe as the data writes it ("1,8,10"), lowest tier first:
/// Prismatic Oil (index 0) comes after Golden Oil. None when one isn't known.
pub fn oils_of(recipe: &str) -> Option<Vec<&'static str>> {
    let mut oils: Vec<usize> = recipe.split(',').map(|n| n.trim().parse().ok().filter(|n| *n < OILS.len())).collect::<Option<_>>()?;
    oils.sort_by_key(|n| if *n == 0 { OILS.len() } else { *n });
    Some(oils.into_iter().map(|n| OILS[n]).collect())
}

/// An anoint's oils, highest first; Prismatic Oil (index 0) last.
pub fn decode_oils(calc: &StatCalculated) -> Vec<String> {
    if calc.kind != ModifierType::Enchant {
        return Vec::new();
    }
    let roll = calc.sources.first().and_then(|s| s.stat.roll.as_ref()).map(|r| r.value);
    let recipe = match calc.stat.anointments.as_deref().unwrap_or_default() {
        [only] => Some(only),
        many => many.iter().find(|a| Some(a.roll) == roll),
    };
    let oils = recipe.map_or("", |a| a.oils.as_str());
    let mut oils: Vec<usize> = oils.split(',').filter_map(|n| n.trim().parse().ok()).collect();
    oils.sort_by(|a, b| b.cmp(a));
    oils.into_iter().filter_map(|i| OILS.get(i)).map(|&oil| oil.to_owned()).collect()
}

pub fn anointments(rows: &mut [StatFilter], item: &ParsedItem) {
    let Some(row) = rows.iter_mut().find(|f| !f.oils.is_empty()) else { return };
    if js::truthy(item.talisman_tier).is_some() {
        row.disabled = false;
    } else if !item.is_corrupted
        && !item.is_mirrored
        && !matches!(row.oils.first().map(String::as_str), Some("Golden Oil" | "Silver Oil"))
    {
        row.hidden = Some("filters.hide_anointment");
        row.disabled = true;
    }
}

/// A roll times how often a total counts it.
pub fn times(roll: StatRoll, n: f64) -> StatRoll {
    StatRoll { value: roll.value * n, min: roll.min * n, max: roll.max * n }
}
