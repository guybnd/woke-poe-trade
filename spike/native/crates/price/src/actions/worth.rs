//! How much of a rare's price each mod explains, a rough guess from the
//! known-valuable mods and their rolls, and the "By value" ranges made from it
//! (TypeScript's mod-worth.ts). PoE 2's ranges go by the wanted mods of its gear.

use super::rolls::{is_open_bound, round};
use super::{lone, lone_mut};
use crate::filters::types::*;
use crate::filters::wanted;
use crate::tables::WantedMods;
use woke_core::js;

#[derive(Debug, Clone, PartialEq)]
pub struct ModWorth {
    pub stat_ref: String,
    /// Of the item's price, 0 to 1.
    pub share: f64,
    pub chaos: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorthBand { Carry, Adds }

impl ModWorth {
    pub fn band(&self) -> WorthBand {
        if self.share >= 0.25 { WorthBand::Carry } else { WorthBand::Adds }
    }
}

/// The mods worth the most, best first: words of a stat's reference text.
pub const DEFAULT_SEED: [&str; 23] = [
    "+# to Level of all",
    "to Level of Socketed",
    "increased Movement Speed",
    // A rare's life usually reaches the search as its total.
    "total maximum Life",
    "to maximum Life",
    "total maximum Energy Shield",
    "to maximum Energy Shield",
    "increased maximum Energy Shield",
    "to all Elemental Resistances",
    "Resistance",
    "increased Spell Damage",
    "Critical Strike Multiplier",
    "increased Critical Strike Chance",
    "increased Attack Speed",
    "increased Cast Speed",
    "increased Physical Damage",
    "Adds # to # Physical Damage",
    "to Strength",
    "to Dexterity",
    "to Intelligence",
    "to all Attributes",
    "Suppress Spell Damage",
    "to Accuracy Rating",
];

/// How high the stat is in the seed, 1 for the last; `None` when it isn't there.
fn seed_rank(stat_ref: &str, seed: &[&str]) -> Option<f64> {
    let text = stat_ref.to_lowercase();
    let at = seed.iter().position(|s| !s.trim().is_empty() && text.contains(&s.trim().to_lowercase()))?;
    Some((seed.len() - at) as f64)
}

/// A local mod in a total is worth what the total is: it isn't counted again.
fn counts(f: &&StatFilter) -> bool {
    f.hidden.is_none() && !f.not && (!f.in_total || f.opened)
}

/// `fair` is the item's price in chaos.
pub fn estimate(stats: &[FilterOrGroup], seed: &[&str], fair: Option<f64>) -> Vec<ModWorth> {
    // A mod opened from its total is in that total's share.
    let list: Vec<&StatFilter> = lone(stats).filter(|f| counts(f) && !f.opened).collect();
    let scores: Vec<f64> = list.iter().map(|f| {
        let roll = f.roll.as_ref().and_then(|r| r.goodness).unwrap_or(0.5);
        let known = seed_rank(&f.stat_ref, seed).map_or(0.15, |rank| 1.0 + rank / seed.len() as f64);
        known * (0.5 + roll)
    }).collect();
    let total = js::truthy(Some(scores.iter().fold(0.0, |a, b| a + b))).unwrap_or(1.0);
    let mut out: Vec<ModWorth> = Vec::new();
    for (f, score) in list.iter().zip(scores) {
        let share = score / total;
        let worth = ModWorth { stat_ref: f.stat_ref.clone(), share, chaos: fair.map(|fair| share * fair) };
        // Two rows can share a stat: the last one's share stands.
        match out.iter_mut().find(|w| w.stat_ref == f.stat_ref) { Some(w) => *w = worth, None => out.push(worth) }
    }
    out
}

/// How far a mod that carries the price drops its min, of the way down its tier.
const CARRY_SLACK: f64 = 0.3;

/// The range "By value" gives a row, as (min, max).
fn range_for(r: &RowRoll, band: WorthBand) -> (Option<f64>, Option<f64>) {
    let (Some(b), Some(better)) = (r.bounds, r.better.filter(|b| *b != 0)) else { return (r.min, r.max) };
    let open = is_open_bound(b.min) || is_open_bound(b.max);
    let closed = |n: f64| (!is_open_bound(n)).then_some(n);
    match (band, better == 1) {
        // No tier to take slack from: this roll or better.
        (WorthBand::Carry, true) if open => (Some(r.value), None),
        (WorthBand::Carry, false) if open => (None, Some(r.value)),
        (WorthBand::Carry, true) => {
            (Some(js::max(b.min, round(r.value - (r.value - b.min) * CARRY_SLACK, r.dp, f64::floor))), None)
        }
        (WorthBand::Carry, false) => {
            (None, Some(js::min(b.max, round(r.value + (b.max - r.value) * CARRY_SLACK, r.dp, f64::ceil))))
        }
        (_, true) => (closed(b.min), None),
        (_, false) => (None, closed(b.max)),
    }
}

/// "By value": the mods that carry the price keep close to their roll, the rest
/// search any roll of their tier.
pub fn apply(stats: &mut [FilterOrGroup], worth: &[ModWorth]) {
    // Two rows can share a stat: the last ticked one's change goes to both.
    let changes: Vec<(String, (Option<f64>, Option<f64>))> = lone(stats).filter(counts).filter(|f| !f.disabled)
        .filter_map(|f| {
            let w = worth.iter().find(|w| w.stat_ref == f.stat_ref)?;
            Some((f.stat_ref.clone(), f.roll.as_ref().map_or((None, None), |r| range_for(r, w.band()))))
        }).collect();
    for f in lone_mut(stats).filter(|f| counts(&&**f)) {
        if let (Some((_, range)), Some(r)) = (changes.iter().rfind(|c| c.0 == f.stat_ref), &mut f.roll) { (r.min, r.max) = *range }
    }
}

/// "By value" in PoE 2: the mods this kind of gear is bought for keep close to their roll, the rest
/// search any roll of their tier. They are the ones a new check ticks first, as PoE 2 has no list of
/// which mod is worth more than another.
pub fn apply_wanted(stats: &mut [FilterOrGroup], list: &WantedMods) {
    // A weapon's DPS names no mods of its own: they stand beside it as rows of their own.
    let in_dps = lone(stats).any(|f| f.in_total && !f.opened && wanted::is_wanted(f, list));
    for f in lone_mut(stats).filter(|f| counts(&&**f) && !f.disabled) {
        let carries = wanted::is_wanted(f, list) || wanted::sells_belt(f) || (in_dps && f.tag == FilterTag::Property && f.stat_ref.contains("DPS"));
        let band = if carries { WorthBand::Carry } else { WorthBand::Adds };
        if let Some(r) = &mut f.roll { (r.min, r.max) = range_for(r, band) }
    }
}
