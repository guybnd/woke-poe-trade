//! Any, Near and Top: a range from each mod's tier, for one row or all of them
//! (TypeScript's roll-presets.ts).

use crate::filters::types::*;
use woke_core::js;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RollPreset {
    /// Any roll of the tier (today's "low").
    Any,
    /// A tenth of the tier's range on each side of this roll ("current").
    Near,
    /// The best quarter of the tier ("high").
    Top,
}
const PRESETS: [RollPreset; 3] = [RollPreset::Any, RollPreset::Near, RollPreset::Top];

const NEAR_WINDOW: f64 = 0.1;
/// So many of those can be asked for.
const WIDEST: u32 = 10;
const TOP_SHARE: f64 = 0.25;
/// Map and heist numbers run up to a placeholder, which must never reach the trade site.
const OPEN_BOUND: f64 = 9_007_199_254_740_991.0 / 2.0;

pub fn is_open_bound(n: f64) -> bool {
    n.abs() >= OPEN_BOUND
}
fn closed(n: f64) -> Option<f64> {
    (!is_open_bound(n)).then_some(n)
}

/// To the box's step, without the float noise (0.6 + 0.04 is 0.64000000001).
pub(super) fn round(value: f64, dp: bool, method: fn(f64) -> f64) -> f64 {
    let k = if dp { 100.0 } else { 1.0 };
    method(js::round(value * k * 1e6) / 1e6) / k
}

/// The roll's range and whether higher is better; `None` for one with neither.
fn known(roll: &RowRoll) -> Option<(Range, bool)> {
    let better = roll.better.filter(|b| *b != 0)?;
    Some((roll.bounds?, better == 1))
}

fn range_of(roll: &RowRoll, preset: RollPreset) -> Option<(Option<f64>, Option<f64>)> {
    let (b, higher) = known(roll)?;
    let one = |v| if higher { (v, None) } else { (None, v) };
    if preset == RollPreset::Any { return Some(one(closed(if higher { b.min } else { b.max }))) }
    // No tier to take a window of: this roll or better.
    if is_open_bound(b.min) || is_open_bound(b.max) { return Some(one(Some(roll.value))) }
    if preset == RollPreset::Top {
        let span = (b.max - b.min) * TOP_SHARE;
        return Some(one(Some(if higher {
            js::min(b.max, round(b.max - span, roll.dp, f64::ceil))
        } else {
            js::max(b.min, round(b.min + span, roll.dp, f64::floor))
        })));
    }
    let delta = js::max((b.max - b.min) * NEAR_WINDOW, if roll.dp { 0.01 } else { 1.0 });
    Some((
        Some(js::max(b.min, round(roll.value - delta, roll.dp, f64::floor))),
        Some(js::min(b.max, round(roll.value + delta, roll.dp, f64::ceil))),
    ))
}
/// Near, `times` as wide on both sides. From twice on it goes past the roll's own tier, but never to nothing or the other sign.
fn near_by(roll: &RowRoll, times: u32) -> Option<(Option<f64>, Option<f64>)> {
    if times <= 1 { return range_of(roll, RollPreset::Near) }
    let (b, higher) = known(roll)?;
    let (v, step, times) = (roll.value, if roll.dp { 0.01 } else { 1.0 }, f64::from(times));
    let open = is_open_bound(b.min) || is_open_bound(b.max);
    // With no tier it's by the roll itself, on the side it's asked for on.
    let delta = if open { js::max(v.abs() * NEAR_WINDOW, step) * (times - 1.) } else { js::max((b.max - b.min) * NEAR_WINDOW, step) * times };
    let low = round(v - delta, roll.dp, f64::floor);
    let high = round(v + delta, roll.dp, f64::ceil);
    let low = if v > 0. { js::max(low, js::min(b.min, step)) } else { low };
    let high = if v < 0. { js::min(high, js::max(b.max, -step)) } else { high };
    Some(match (open, higher) { (false, _) => (Some(low), Some(high)), (true, true) => (Some(low), None), (true, false) => (None, Some(high)) })
}
fn is_near(roll: &RowRoll, times: u32) -> bool { near_by(roll, times) == Some((roll.min, roll.max)) }
fn matches(roll: &RowRoll, preset: RollPreset) -> bool {
    range_of(roll, preset) == Some((roll.min, roll.max)) || preset == RollPreset::Near && (2..=WIDEST).any(|n| is_near(roll, n))
}

/// Whether this one mod can take a preset.
pub fn can_pick(f: &StatFilter) -> bool {
    f.roll.as_ref().and_then(known).is_some_and(|(b, _)| !is_open_bound(b.min) && !is_open_bound(b.max))
}

/// One row's preset; also ticks it.
pub fn apply_one(f: &mut StatFilter, preset: RollPreset) {
    if let Some(r) = &mut f.roll && let Some(range) = range_of(r, preset) { (r.min, r.max) = range }
    f.disabled = false;
}

/// The preset this row's boxes match, if any.
pub fn picked(f: &StatFilter) -> Option<RollPreset> {
    let roll = f.roll.as_ref().filter(|_| !f.disabled && can_pick(f))?;
    PRESETS.into_iter().find(|p| matches(roll, *p))
}

fn takes_preset(f: &StatFilter) -> bool {
    !f.disabled && f.roll.as_ref().and_then(known).is_some()
}
/// The ticked rows a preset changes: not an excluded group's.
fn rollable(stats: &[FilterOrGroup]) -> impl Iterator<Item = &StatFilter> {
    stats.iter().flat_map(|s| match s {
        FilterOrGroup::Row(r) => std::slice::from_ref(r),
        FilterOrGroup::Group(g) if g.kind == GroupKind::Not => &[],
        FilterOrGroup::Group(g) => &g.stats[..],
    }).filter(|f| takes_preset(f))
}

pub fn can_use_presets(stats: &[FilterOrGroup]) -> bool {
    rollable(stats).next().is_some()
}
/// Top means nothing on numbers with no range to take a quarter of, like a map's.
pub fn can_use_top(stats: &[FilterOrGroup]) -> bool {
    rollable(stats).any(can_pick)
}

/// Every ticked row's range.
pub fn apply_all(stats: &mut [FilterOrGroup], preset: RollPreset) {
    for f in rollable_mut(stats) { apply_one(f, preset) }
}
/// How wide Near is on every ticked row, if they are all as wide.
fn near_now(stats: &[FilterOrGroup]) -> Option<u32> {
    can_use_presets(stats).then(|| (1..=WIDEST).find(|n| rollable(stats).filter_map(|f| f.roll.as_ref()).all(|r| is_near(r, *n))))?
}
/// Near on every ticked row, one wider or narrower than it is. False: it was as far as it goes.
pub fn widen_all(stats: &mut [FilterOrGroup], wider: bool) -> bool {
    let now = near_now(stats);
    let next = match now { None => 1, Some(n) if wider => (n + 1).min(WIDEST), Some(n) => (n - 1).max(1) };
    if now == Some(next) { return false }
    for f in rollable_mut(stats) { if let Some(r) = &mut f.roll && let Some(range) = near_by(r, next) { (r.min, r.max) = range } }
    true
}
fn rollable_mut(stats: &mut [FilterOrGroup]) -> impl Iterator<Item = &mut StatFilter> {
    stats.iter_mut().flat_map(|s| match s {
        FilterOrGroup::Row(r) => std::slice::from_mut(r),
        FilterOrGroup::Group(g) if g.kind == GroupKind::Not => &mut [],
        FilterOrGroup::Group(g) => &mut g.stats[..],
    }).filter(|f| takes_preset(f))
}

/// The preset every ticked row's boxes match: editing one clears the highlight.
pub fn active(stats: &[FilterOrGroup]) -> Option<RollPreset> {
    can_use_presets(stats).then(|| {
        PRESETS.into_iter().find(|p| if *p == RollPreset::Near { near_now(stats).is_some() } else { rollable(stats).filter_map(|f| f.roll.as_ref()).all(|r| matches(r, *p)) })
    })?
}
