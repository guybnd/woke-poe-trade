//! How far a number of the tooltip look goes: over every tier of its mod and past the best one's roll, as you may want
//! more than this one can have. Its slider, its roll bar and a drag all go by this; the wheel has no end at all.
use super::order::{is_empty_row, is_socket_box, is_uses_box};
use super::slider::End;
use crate::actions::number::limit;
use crate::actions::{Panel, number, scope};
use crate::filters::poe2::most_rune_sockets;
use crate::filters::types::StatFilter;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rung { pub tier: usize, pub min: f64, pub max: f64 }

/// Which way a number goes past what is known of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Goes { Up, /** Less is better. */ Down, /** The game has no more than this. */ To(f64) }

#[derive(Debug, Clone, PartialEq)]
pub struct Reach {
    pub lo: f64,
    pub hi: f64,
    pub step: f64,
    /// What this item's own tier, or the line, rolls.
    pub own: (f64, f64),
    /// Best first; none for a line without tiers.
    pub tiers: Vec<Rung>,
    /// The mod's best roll: from there on nothing has it yet.
    pub best: Option<f64>,
    pub goes: Goes,
    /// What a catalyst on the item makes of all these: 1.2 at 20%.
    pub raised: f64,
}

/// Map numbers have no top: this stands in for one.
const OPEN: f64 = 4503599627370495.;
fn near(v: f64) -> f64 { (v * 100.).round() / 100. }

impl Reach {
    /// `own`: what the line rolls. `value`: what this item has.
    pub fn new(own: Option<(f64, f64)>, value: f64, tiers: Vec<Rung>, typed: [Option<f64>; 2], dp: bool, goes: Goes) -> Reach {
        let own = own.filter(|o| o.0.abs() < OPEN && o.1.abs() < OPEN).unwrap_or((value, value));
        let ends = tiers.iter().flat_map(|t| [t.min, t.max]);
        let (least, most) = if tiers.len() > 1 { (ends.clone().fold(own.0, f64::min), ends.fold(own.1, f64::max)) } else { own };
        let whole = !dp && [own.0, own.1, value].iter().all(|v| v.fract() == 0.);
        let past = (most.abs() * 0.25).max(if whole { 2. } else if most > 8. { 1. } else { 0.25 });
        // One fixed number has the same room on both sides.
        let under = |v: f64, floor: f64| if v >= 0. { near(v - past).max(floor) } else { near(v - past) };
        let (mut lo, mut hi) = match goes {
            Goes::To(most) => (least.min(0.), most.max(own.1)),
            Goes::Down => (under(least, 0.), most),
            Goes::Up => (if least == most && least > 0. { under(least, if whole { 1. } else { 0. }) } else { least }, near(most + past)),
        };
        // What was typed is always on it.
        for v in typed.into_iter().flatten().chain([value]) { (lo, hi) = (lo.min(v), hi.max(v)) }
        let step = if whole || hi - lo > 8. { 1. } else if hi - lo > 2. { 0.1 } else { 0.01 };
        if whole { (lo, hi) = (lo.floor(), hi.ceil()) }
        let best = match goes { Goes::Up => Some(most), Goes::Down => Some(least), Goes::To(_) => None };
        Reach { lo, hi, step, own, tiers, best, goes, raised: 1. }
    }
    /// A number that is one of a few, from `lo` on.
    pub fn count(lo: f64, most: f64, value: f64) -> Reach { Reach { lo: lo.min(value), hi: most.max(value), step: 1., own: (value, value), tiers: vec![], best: None, goes: Goes::To(most), raised: 1. } }
    pub fn is_low(&self) -> bool { self.goes == Goes::Down }
    /// The end a plain drag along the line moves: the one that asks for a better roll.
    pub fn end_of(&self, end: End) -> End { match end { _ if !self.is_low() => end, End::Min => End::Max, End::Max => End::Min } }
    /// Where a number stands, 0 to 1.
    pub fn at(&self, v: f64) -> f64 { if self.hi > self.lo { ((v - self.lo) / (self.hi - self.lo)).clamp(0., 1.) } else { 0. } }
    /// The number at `k` along it, on its steps. The max at the very top asks for nothing.
    pub fn value(&self, k: f64, end: End) -> Option<f64> {
        let k = k.clamp(0., 1.);
        let v = if k == 1. { self.hi } else { near(((self.lo + (self.hi - self.lo) * k) / self.step).round() * self.step) }.clamp(self.lo, self.hi);
        (end == End::Min || self.is_low() || v < self.hi).then_some(v)
    }
    /// One notch of the wheel over a box, from `from` when it is empty. It goes on past all of this; only the game's own limits stop it.
    pub fn wheel(&self, value: Option<f64>, from: f64, step: f64, up: bool) -> Option<f64> {
        let least = if self.lo >= 0. && self.is_low() { 0. } else { self.lo };
        let most = match self.goes { Goes::To(m) => Some(m), _ => None };
        number::wheel(&number::WheelBox { value, step: Some(step), min: Some(least), max: most, from: Some(from) }, up)
    }
    pub fn wheel_row(&self, f: &mut StatFilter, end: End, up: bool) -> bool {
        let Some(r) = &mut f.roll else { return false };
        let is_min = end == End::Min;
        let (now, own) = if is_min { (r.min, r.default.min) } else { (r.max, r.default.max) };
        let Some(next) = self.wheel(now, own, if r.dp { 0.01 } else { 1. }, up) else { return false };
        (r.min, r.max) = pushed(r.min, r.max, end, Some(next));
        f.disabled = false;
        true
    }
    /// The tier that is asked for: the best one it reaches.
    pub fn tier_of(&self, [min, max]: [Option<f64>; 2]) -> Option<usize> {
        let fits = |t: &&Rung| if self.is_low() { max.is_some_and(|m| m <= t.max) } else { min.is_some_and(|m| m >= t.min) };
        self.tiers.iter().find(fits).map(|t| t.tier)
    }
}
/// One end set to `v`. The other goes with it when it is in the way.
pub fn pushed(min: Option<f64>, max: Option<f64>, end: End, v: Option<f64>) -> (Option<f64>, Option<f64>) {
    match (end, v) {
        (End::Min, Some(v)) => (Some(v), max.map(|m| m.max(v))),
        (End::Max, Some(v)) => (min.map(|m| m.min(v)), Some(v)),
        (End::Min, None) => (None, max),
        (End::Max, None) => (min, None),
    }
}

impl Panel<'_> {
    /// None for a row that asks for no number.
    pub fn reach(&self, f: &StatFilter) -> Option<Reach> { self.reach_as(f, false) }
    /// `before_catalyst`: of the roll without what a catalyst adds.
    pub fn reach_as(&self, f: &StatFilter, before_catalyst: bool) -> Option<Reach> {
        let r = f.roll.as_ref()?;
        // The tables have a mod before a catalyst raised it.
        let by = scope::raised_by(f).filter(|_| r.plain.is_some()).map_or(1., |q| 1. + q / 100.);
        let raised = if before_catalyst { 1. } else { by };
        let up = |v: f64| if raised == 1. { v } else { (v * raised + 1e-9).floor() };
        let tiers = self.ladder(f).map_or(vec![], |l| l.steps.iter().map(|s| Rung { tier: s.tier, min: up(s.min), max: up(s.max) }).collect::<Vec<_>>());
        // Some have a best roll but no steps, as a bench craft.
        let best = self.wheel_top(f);
        let mut own = r.plain.filter(|_| by != 1.).map(|p| (up(p.min), up(p.max))).or(r.bounds.map(|b| (b.min, b.max)));
        if let Some(o) = &mut own && tiers.len() < 2 && let Some(b) = best.filter(|b| *b > o.1) { o.1 = b }
        let goes = if is_socket_box(f) { Goes::To(f64::from(most_rune_sockets(self.item))) } else if is_uses_box(f) { Goes::To(limit::USES) } else if crate::vaal_gem::is_gem_sockets(f) { Goes::To(limit::SOCKETS) } else if is_empty_row(f) { Goes::To(3.) } else if r.better == Some(-1) { Goes::Down } else { Goes::Up };
        let value = if raised == by { r.value } else { (r.value / by).ceil() };
        Some(Reach { raised, ..Reach::new(own, value, tiers, [r.min, r.max], r.dp, goes) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_runs_over_every_tier_and_past_the_best() {
        let rungs = vec![Rung { tier: 1, min: 120., max: 140. }, Rung { tier: 2, min: 100., max: 119. }, Rung { tier: 3, min: 10., max: 99. }];
        let r = Reach::new(Some((100., 119.)), 110., rungs, [Some(100.), None], false, Goes::Up);
        assert_eq!((r.lo, r.hi, r.step, r.best), (10., 175., 1., Some(140.)));
        assert_eq!((r.value(1., End::Min), r.value(1., End::Max), r.value(0., End::Max)), (Some(175.), None, Some(10.)));
        assert_eq!((r.tier_of([Some(119.), None]), r.tier_of([Some(5.), None]), r.tier_of([None, None])), (Some(2), None, None));
        // The wheel goes on from there.
        assert_eq!((r.wheel(Some(175.), 100., 1., true), r.wheel(Some(10.), 100., 1., false), r.wheel(None, 100., 1., true)), (Some(176.), None, Some(100.)));
        // Without tiers a quarter past its best; a typed number stretches it.
        let plain = |typed| Reach::new(Some((20., 40.)), 30., vec![], [typed, None], false, Goes::Up);
        assert_eq!((plain(None).lo, plain(None).hi, plain(Some(80.)).hi, plain(Some(5.)).lo), (20., 50., 80., 5.));
        // "+3 to Level" has room on both sides.
        let fixed = Reach::new(None, 3., vec![], [None, None], false, Goes::Up);
        assert_eq!((fixed.lo, fixed.hi), (1., 5.));
        assert_eq!(Reach::new(Some((0., 9007199254740991.)), 64., vec![], [None, None], false, Goes::Up).hi, 80.);
        // Less is better: down to nothing, and a max stays a max.
        let low = Reach::new(Some((3., 5.)), 4., vec![], [None, None], false, Goes::Down);
        assert_eq!((low.lo, low.hi, low.value(1., End::Max), low.end_of(End::Min)), (1., 5., Some(5.), End::Max));
        assert_eq!((low.wheel(Some(1.), 4., 1., false), low.wheel(Some(0.), 4., 1., false)), (Some(0.), None));
        // The game's own limits stay.
        let sockets = Reach::new(None, 3., vec![], [None, None], false, Goes::To(6.));
        assert_eq!((sockets.lo, sockets.hi, sockets.wheel(Some(6.), 3., 1., true)), (0., 6., None));
    }
    #[test]
    fn an_end_takes_the_other_with_it() {
        assert_eq!(pushed(Some(5.), Some(10.), End::Min, Some(12.)), (Some(12.), Some(12.)));
        assert_eq!(pushed(Some(5.), Some(10.), End::Max, Some(3.)), (Some(3.), Some(3.)));
        assert_eq!(pushed(Some(5.), Some(10.), End::Min, Some(7.)), (Some(7.), Some(10.)));
        assert_eq!(pushed(Some(5.), Some(10.), End::Max, None), (Some(5.), None));
    }
}
