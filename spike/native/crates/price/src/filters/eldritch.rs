//! An eldritch implicit's roll range: the game's copy gives it none, so it
//! comes from the mod data (TypeScript's eldritch-roll.ts).

use crate::tables::{ShownRow, Tables};
use woke_core::js;
use woke_core::parser::item::ParsedItem;
use woke_core::parser::meta::ItemCategory::*;
use woke_core::parser::modifiers::{StatRoll, StatSource};
use woke_core::parser::mods::Eldritch;

#[derive(Debug, Clone, Copy)]
pub struct FilledRoll {
    pub roll: StatRoll,
    /// The tier is one number: the search keeps to it, the range is only the bar's.
    pub fixed_tier: bool,
    /// Better tiers have lower numbers, whatever the stat data says.
    pub counts_down: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EldritchStep {
    pub rank: f64,
    pub min: f64,
    pub max: f64,
}

/// Every tier of this implicit on this item class, Lesser first, and the item's
/// own. `None` when the row isn't one, or the data has no single answer.
pub fn eldritch_steps(tables: &Tables, item: &ParsedItem, source: &StatSource) -> Option<(Vec<EldritchStep>, EldritchStep)> {
    let info = &source.modifier.info;
    let (altar, rank) = (info.eldritch?, info.rank?);
    // An "Adds # to #" roll is an average, not a tier's range.
    if source.stat.translation.string.matches('#').count() != 1 {
        return None;
    }
    let id = source.stat.stat.trade.ids.get("implicit")?.first()?;
    let rows = tables.eldritch.get(id.rsplit_once("stat_")?.1)?;
    let altar = if altar == Eldritch::Exarch { 0 } else { 1 };
    let class = match item.category {
        Some(Helmet) => Some(1),
        Some(Gloves) => Some(2),
        Some(Boots) => Some(4),
        Some(BodyArmour) => Some(8),
        Some(Amulet) => Some(16),
        _ => None,
    };
    let mine = |r: &&ShownRow| r.0 == altar && class.is_none_or(|bit| r.4 & bit != 0);
    let mut steps = Vec::new();
    for tier in 1..=6 {
        let mut at = rows.iter().filter(mine).filter(|r| r.1 == f64::from(tier));
        let Some(row) = at.next() else { continue };
        // Two ranges for one tier: no telling which.
        if at.next().is_some() {
            return None;
        }
        steps.push(EldritchStep { rank: row.1, min: row.2, max: row.3 });
    }
    let own = *steps.iter().find(|s| s.rank == rank)?;
    Some((steps, own))
}

pub fn fill_roll(tables: &Tables, item: &ParsedItem, sources: &[StatSource], roll: StatRoll) -> FilledRoll {
    let as_is = FilledRoll { roll, fixed_tier: false, counts_down: false };
    let [source] = sources else { return as_is };
    if roll.min != roll.max {
        return as_is;
    }
    let Some((steps, own)) = eldritch_steps(tables, item, source) else { return as_is };
    let fixed_tier = own.min == own.max;
    let (low, high) = if fixed_tier {
        (
            steps.iter().map(|s| s.min).fold(f64::INFINITY, js::min),
            steps.iter().map(|s| s.max).fold(f64::NEG_INFINITY, js::max),
        )
    } else {
        (own.min, own.max)
    };
    // The data can disagree with the item (a changed mod).
    if !(own.min..=own.max).contains(&roll.value.abs()) || low == high {
        return as_is;
    }
    let counts_down = match (steps.first(), steps.last()) {
        (Some(first), Some(last)) => last.rank > first.rank && last.max < first.min,
        _ => false,
    };
    let (min, max) = if roll.value >= 0.0 { (low, high) } else { (-high, -low) };
    FilledRoll { roll: StatRoll { value: roll.value, min, max }, fixed_tier, counts_down }
}
