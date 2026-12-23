//! What a click or drag on the roll bar does.
use crate::filters::round::percent_roll;
use crate::filters::types::{Range, RowRoll};
use woke_core::data::Decimals;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End { Min, Max }

fn at(v: f64, b: Range) -> f64 {
    let span = if b.max == b.min { 1. } else { b.max - b.min };
    ((v - b.min) / span).clamp(0., 1.)
}

/// Where the two handles sit, 0 to 1; an end not set waits at its end of the bar.
pub fn handles(r: &RowRoll, b: Range) -> (f64, f64) {
    (r.min.map_or(0., |v| at(v, b)), r.max.map_or(1., |v| at(v, b)))
}
pub fn tick(r: &RowRoll, b: Range) -> f64 {
    at(r.value, b)
}

/// The end a left click at `k` moves: the nearer handle with both set, else the min.
pub fn click_end(k: f64, r: &RowRoll, b: Range) -> End {
    if r.min.is_none() || r.max.is_none() { return End::Min }
    let (lo, hi) = handles(r, b);
    let max = if lo == hi { k > hi } else { (k - hi).abs() < (k - lo).abs() };
    if max { End::Max } else { End::Min }
}

/// The roll at `k` along the bar, rounded so the edited end keeps it in.
pub fn value_at(k: f64, b: Range, end: End, dp: bool) -> f64 {
    let v = (b.max - b.min) * k + b.min;
    let round = if end == End::Min { f64::floor } else { f64::ceil };
    let rounded = percent_roll(v, 0., round, Decimals::Flag(dp));
    rounded.max(b.min).min(b.max)
}

/// Sets one end; the other is emptied when the new value crosses it.
pub fn edit(r: &mut RowRoll, end: End, v: f64) {
    match end {
        End::Min => { r.min = Some(v); r.max = r.max.filter(|m| *m >= v) }
        End::Max => { r.max = Some(v); r.min = r.min.filter(|m| *m <= v) }
    }
}

/// The parts of the bar only catalysed items reach, as (from, to) from 0 to 1.
pub fn catalyst_bands(b: Range, plain: Option<Range>) -> Vec<(f64, f64)> {
    let Some(p) = plain.filter(|_| b.max > b.min) else { return vec![] };
    let mut out = vec![];
    if p.min > b.min { out.push((0., at(p.min, b))) }
    if p.max < b.max { out.push((at(p.max, b), 1.)) }
    out
}

/// The searched range leaves out every item without catalyst quality: at which end.
pub fn only_catalysed(r: &RowRoll) -> Option<End> {
    let (p, b) = (r.plain?, r.bounds?);
    if r.min.is_some_and(|m| m > p.max && p.max < b.max && m <= b.max) { return Some(End::Min) }
    if r.max.is_some_and(|m| m < p.min && p.min > b.min && m >= b.min) { return Some(End::Max) }
    None
}
