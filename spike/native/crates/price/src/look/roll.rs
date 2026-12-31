//! The range of a line as the looks with a box at each end have it: from its lowest roll on the left to its best on the
//! right, and what is past those by steps: better tiers and quality, or the tiers below.
use super::reach::{Goes, Reach};
use super::slider::End;

/// How far the mouse goes past the end for each better tier or step of quality, and for all the tiers below together.
const STEP: f64 = 44.;
const BELOW: f64 = 90.;

/// One step past an end, from the number nearest to it.
#[derive(Debug, Clone, PartialEq)]
struct Past { from: f64, to: f64, wide: f64, /** "T1" or "Q20"; none: by the tier it is in. */ label: Option<String> }

/// What there is past the best tier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum More { /** A catalyst, by so many percent. */ Quality(f64), /** PoE 2: corrupted values, each times 1.22 at most. */ Vaal }
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind { Tier, /** What a mod without tiers rolls. */ Own, Quality, Vaal }
/// One stretch of the bar that shows every tier.
#[derive(Debug, Clone, PartialEq)]
pub struct Seg { pub from: f64, pub to: f64, pub label: String, pub kind: Kind, /** This item's own. */ pub mine: bool, /** Where it stands, 0 to 1. */ pub x: (f64, f64) }
/// This item's own is so much wider than the others.
const MINE: f64 = 1.6;

#[derive(Debug, Clone, PartialEq)]
pub struct Roll {
    /// Every tier and what is past them, from the lowest number up; none where the range is this item's own.
    pub segs: Vec<Seg>,
    pub lo: f64,
    pub hi: f64,
    /// What an empty box says: the least and the most there is.
    pub ends: [f64; 2],
    /// The tier that was asked for: the empty box of the two says its other end.
    pub asked: Option<(f64, f64)>,
    /// Every tier is always on it, and an empty box stands where what it says is.
    pub scale: bool,
    /// It rolls between those: not one number that never changes, or a sum.
    pub rolls: bool,
    step: f64,
    /// Less is better.
    low: bool,
    under: Vec<Past>,
    over: Vec<Past>,
    tiers: Vec<super::reach::Rung>,
}

fn near(v: f64) -> f64 { (v * 100.).round() / 100. }
/// How far past the end that is.
fn past(steps: &[Past], v: f64, w: f64) -> f64 {
    let mut x = 0.;
    for p in steps { let k = ((v - p.from) / (p.to - p.from)).clamp(0., 1.); x += k * p.wide; if k < 1. { break } }
    x / w.max(1.)
}

impl Roll {
    /// `quality`: how much there can be on it, in steps: a ring's 30 and 60.
    pub fn of(r: &Reach, quality: &[f64]) -> Roll {
        let (low, spread) = (r.is_low(), r.own.1 > r.own.0);
        let step = if r.step >= 1. && [r.own.0, r.own.1].iter().any(|v| v.fract() != 0.) { 0.5 } else { r.step };
        let (lo, hi) = if spread { r.own } else { (r.lo, r.hi) };
        let ends = if spread { [lo, hi] } else if let Goes::To(most) = r.goes { [r.lo, most.max(r.lo)] } else { [lo, hi] };
        let (mut under, mut over) = (vec![], vec![]);
        if spread {
            // Best first, so from the item's own one out to the best.
            let better = r.tiers.iter().filter(|t| if low { t.min < lo } else { t.max > hi }).rev();
            let worst = r.tiers.iter().fold(if low { hi } else { lo }, |w, t| if low { w.max(t.max) } else { w.min(t.min) });
            if low {
                for t in better { let from = under.last().map_or(lo, |p: &Past| p.to); if t.min < from { under.push(Past { from, to: t.min, wide: STEP, label: Some(format!("T{}", t.tier)) }) } }
                if worst > hi { over.push(Past { from: hi, to: worst, wide: BELOW, label: None }) }
            } else {
                for t in better { let from = over.last().map_or(hi, |p: &Past| p.to); if t.max > from { over.push(Past { from, to: t.max, wide: STEP, label: Some(format!("T{}", t.tier)) }) } }
                if worst < lo { under.push(Past { from: lo, to: worst, wide: BELOW, label: None }) }
                if let Goes::To(most) = r.goes { if most > hi { over.push(Past { from: hi, to: most, wide: STEP, label: None }) } } else {
                    let best = over.last().map_or(hi, |p| p.to);
                    for q in quality {
                        let from = over.last().map_or(hi, |p| p.to);
                        let plain = best / r.raised;
                        let more = plain + plain.abs() * q / 100.;
                        let to = near((more / step + 1e-9).floor() * step).max(near(from + step));
                        over.push(Past { from, to, wide: STEP, label: Some(format!("Q{q}")) });
                    }
                }
            }
        }
        Roll { segs: vec![], lo, hi, ends, asked: None, scale: false, rolls: spread, step, low, under, over, tiers: r.tiers.clone() }
    }
    /// The range over every tier, each as wide as the next, and then what is past the best one. None: there is just one
    /// stretch, so the bar stays as it is.
    pub fn tiered(r: &Reach, more: &[More]) -> Option<Roll> {
        let base = Roll::of(r, &[]);
        let (low, step) = (base.low, base.step);
        let mut segs: Vec<Seg> = if r.tiers.len() > 1 {
            let mid = (r.own.0 + r.own.1) / 2.;
            let mine = r.tiers.iter().position(|t| (t.min, t.max) == r.own).or_else(|| r.tiers.iter().position(|t| (t.min..=t.max).contains(&mid)))
                // A mod you added rolls all of them: none is its own.
                .filter(|_| r.tiers.iter().any(|t| (t.min, t.max) == r.own || t.min < r.own.0 || t.max > r.own.1));
            r.tiers.iter().enumerate().map(|(i, t)| Seg { from: t.min, to: t.max, label: format!("T{}", t.tier), kind: Kind::Tier, mine: mine == Some(i), x: (0., 0.) }).collect()
        } else { vec![Seg { from: r.own.0, to: r.own.1, label: "Roll".into(), kind: Kind::Own, mine: true, x: (0., 0.) }] };
        segs.sort_by(|a, b| a.from.total_cmp(&b.from).then(a.to.total_cmp(&b.to)));
        let best = segs.last()?.to;
        if !low && best > 0. {
            for m in more {
                let last = segs.last()?.to;
                let (to, label, kind) = match m {
                    More::Quality(q) => ((best / r.raised * (1. + q / 100.) / step + 1e-9).floor() * step, format!("Q{q}"), Kind::Quality),
                    More::Vaal => ((best * 1.22 / step).round() * step, "Vaal".to_owned(), Kind::Vaal),
                };
                let (from, to) = (near(last + step), near(to));
                if to >= from { segs.push(Seg { from, to, label, kind, mine: false, x: (0., 0.) }) }
            }
        }
        if segs.len() < 2 { return None }
        let wide = |s: &Seg| if s.mine { MINE } else { 1. };
        let whole: f64 = segs.iter().map(wide).sum();
        let mut x = 0.;
        for s in &mut segs { let to = x + wide(s) / whole; s.x = (x, to); x = to }
        let (lo, hi) = (segs[0].from, segs.iter().map(|s| s.to).fold(f64::MIN, f64::max));
        Some(Roll { segs, lo, hi, ends: [lo, hi], rolls: true, under: vec![], over: vec![], ..base })
    }
    /// The bar that goes from the worst tier to the best one. Past that come its steps, as on any other. None: a mod
    /// with no other tiers.
    pub fn scale(r: &Reach, more: &[More]) -> Option<Roll> {
        if r.tiers.len() < 2 { return None }
        let mut all = Roll::tiered(r, more)?;
        let past = all.segs.iter().position(|s| s.kind != Kind::Tier).map_or(vec![], |i| all.segs.split_off(i));
        let whole = all.segs.last()?.x.1;
        for s in &mut all.segs { s.x = (s.x.0 / whole, s.x.1 / whole) }
        all.hi = all.segs.iter().map(|s| s.to).fold(f64::MIN, f64::max);
        let mut from = all.hi;
        for s in past { all.over.push(Past { from, to: s.to, wide: STEP, label: Some(s.label) }); from = s.to }
        // With no tier of its own it is all of them, and what only a hybrid or an influence rolls comes past the best.
        let own = all.segs.iter().any(|s| s.mine);
        if !own && r.own.1 > from { all.over.push(Past { from, to: r.own.1, wide: STEP, label: Some("Special".into()) }) }
        (all.ends, all.scale) = (if own { [r.own.0, r.own.1] } else { [all.lo, all.hi] }, true);
        Some(all)
    }
    /// Where a box stands: at its number, or where it asks for nothing at the range's end, on a scale at what it says.
    pub fn stands(&self, v: Option<f64>, other: Option<f64>, w: f64, end: End) -> f64 {
        match v { Some(v) => self.at(v, w, end), None if self.scale => self.at(self.says(end, other), w, end), None if end == End::Min => 0., None => 1. }
    }
    /// Less is better.
    pub fn is_low(&self) -> bool { self.low }
    /// What an empty box says, by what the other one asks for: past this item's own range, the end of the tier or the
    /// quality that is in.
    pub fn says(&self, end: End, other: Option<f64>) -> f64 {
        let own = self.ends[usize::from(end == End::Max)];
        if let Some((from, to)) = self.asked.filter(|t| other.is_some_and(|v| v >= t.0 && v <= t.1)) { return if end == End::Max { to } else { from } }
        let Some(v) = other.filter(|v| if end == End::Max { *v > own } else { *v < own }) else { return own };
        let (steps, up) = if end == End::Max { (&self.over, true) } else { (&self.under, false) };
        // All the tiers past the worse end are one step: the one it is in.
        let tier = self.tiers.iter().filter(|t| (t.min..=t.max).contains(&v)).map(|t| if up { t.max } else { t.min }).next();
        let step = steps.iter().map(|p| p.to).find(|to| if up { *to >= v } else { *to <= v });
        tier.or(step).unwrap_or(v)
    }
    /// Where a number stands on a range `w` px wide: 0 the lowest roll, 1 the best, and past those by steps.
    pub fn at(&self, v: f64, w: f64, end: End) -> f64 {
        if !self.segs.is_empty() {
            let min = end == End::Min;
            if v > self.hi && !self.over.is_empty() { return 1. + past(&self.over, v, w) }
            // Where two tiers meet, a least belongs to the better one and a most to the other.
            let Some(s) = (if min { self.segs.iter().rev().find(|s| s.from <= v) } else { self.segs.iter().find(|s| v <= s.to) }) else { return if min { 0. } else { 1. } };
            let k = if s.to > s.from { ((v - s.from) / (s.to - s.from)).clamp(0., 1.) } else if min && v <= s.to { 0. } else { 1. };
            return s.x.0 + (s.x.1 - s.x.0) * k;
        }
        if v < self.lo { -past(&self.under, v, w) } else if v > self.hi { 1. + past(&self.over, v, w) } else if self.hi > self.lo { (v - self.lo) / (self.hi - self.lo) } else { 0. }
    }
    /// The number there, on its steps.
    pub fn number(&self, k: f64, w: f64, end: End) -> f64 {
        let on = |v: f64| near((v / self.step).round() * self.step);
        if let Some(last) = self.segs.last().filter(|_| k <= 1. || self.over.is_empty()) {
            let s = self.segs.iter().find(|s| if end == End::Min { k < s.x.1 } else { k <= s.x.1 }).unwrap_or(last);
            return on(s.from + (s.to - s.from) * ((k - s.x.0) / (s.x.1 - s.x.0)).clamp(0., 1.)).clamp(s.from, s.to);
        }
        let out = |steps: &[Past], mut x: f64, end: f64| {
            let mut last = end;
            for p in steps { if x <= p.wide { let v = on(p.from + (p.to - p.from) * x / p.wide); return if p.to > p.from { v.clamp(p.from, p.to) } else { v.clamp(p.to, p.from) } } x -= p.wide; last = p.to }
            last
        };
        if k <= 0. { out(&self.under, -k * w, self.lo) } else if k >= 1. { out(&self.over, (k - 1.) * w, self.hi) } else { on(self.lo + (self.hi - self.lo) * k).clamp(self.lo, self.hi) }
    }
    /// A handle taken at `first` and moved by so many px. None: it asked for nothing and still does.
    pub fn moved(&self, first: Option<f64>, by: f64, w: f64, end: End) -> Option<f64> { self.moved_with(first, None, by, w, end) }
    /// `other`: what the other end asks for, by which an empty one stands on a scale.
    pub fn moved_with(&self, first: Option<f64>, other: Option<f64>, by: f64, w: f64, end: End) -> Option<f64> {
        let w = w.max(1.);
        let was = self.stands(first, other, w, end);
        let mut k = was + by / w;
        // The end that asks for a good roll goes on past the best one; the other one stops at the range's end. Neither lets go
        // of its number there. One that asks for nothing isn't pulled further out.
        let caps = end == if self.low { End::Min } else { End::Max };
        let beyond = if end == End::Min { was < 0. } else { was > 1. };
        if first.is_none() && !self.scale && if end == End::Min { k <= 0. } else { k >= 1. } { return None }
        if caps && !beyond { k = if end == End::Min { k.max(0.) } else { k.min(1.) } }
        Some(self.number(k, w, end))
    }
    /// More than any tier of the mod rolls: that takes corruption or quality.
    pub fn beyond(&self, v: f64) -> bool { self.label(v).is_some_and(|(words, better)| better && !words.starts_with('T')) }
    /// What a number past the range takes, "T1" or "Q30", and whether that is a better roll than this item can have.
    /// On a scale the tiers are all there to see, so only what is past them says so.
    pub fn label(&self, v: f64) -> Option<(String, bool)> {
        if self.scale && v >= self.lo && v <= self.hi { return None }
        if let Some(own) = self.segs.iter().find(|s| s.mine).filter(|_| v <= self.hi || self.over.is_empty()) {
            if v >= own.from && v <= own.to { return None }
            let s = self.segs.iter().find(|s| v <= s.to).or(self.segs.last())?;
            return (!s.mine).then(|| (s.label.clone(), (v < own.from) == self.low));
        }
        let (steps, better) = if v < self.lo { (&self.under, self.low) } else if v > self.hi { (&self.over, !self.low) } else { return None };
        let inside = |p: &&Past| if p.to > p.from { v <= p.to } else { v >= p.to };
        let p = steps.iter().find(inside).or(steps.last())?;
        let tier = || self.tiers.iter().find(|t| if self.low { v <= t.max } else { v >= t.min }).or(self.tiers.last()).map(|t| format!("T{}", t.tier));
        Some((p.label.clone().or_else(tier)?, better))
    }
}

#[cfg(test)]
mod tests {
    use super::super::reach::Rung;
    use super::*;

    #[test]
    fn past_the_best_roll_come_better_tiers_and_then_quality() {
        let rungs = vec![Rung { tier: 1, min: 120., max: 140. }, Rung { tier: 2, min: 100., max: 119. }, Rung { tier: 3, min: 10., max: 99. }];
        let r = Roll::of(&Reach::new(Some((100., 119.)), 110., rungs, [Some(100.), None], false, Goes::Up), &[30., 60.]);
        let min = |first, by| r.moved(first, by, 200., End::Min);
        assert_eq!((r.ends, min(None, 200.), min(None, 244.), min(None, 288.), min(None, 900.)), ([100., 119.], Some(119.), Some(140.), Some(182.), Some(224.)));
        assert_eq!([119., 130., 150., 200., 50.].map(|v| r.label(v)), [None, Some(("T1".into(), true)), Some(("Q30".into(), true)), Some(("Q60".into(), true)), Some(("T3".into(), false))]);
        assert_eq!([110., 130., 150.].map(|v| r.beyond(v)), [false, false, true]);
        // An empty most is the top of what the least asks for.
        assert_eq!([Some(110.), Some(125.), Some(150.), Some(200.), Some(500.)].map(|v| r.says(End::Max, v)), [119., 140., 182., 224., 500.]);
        assert_eq!([None, Some(105.), Some(50.)].map(|v| r.says(End::Min, v)), [100., 100., 10.]);
        // The other way: the tiers below, and there it stops. One that asks for nothing isn't pulled there.
        assert_eq!((min(Some(100.), -90.), min(Some(100.), -120.), min(None, -50.)), (Some(10.), Some(10.), None));
        // A most only caps: it stops at the range's end, with its number.
        let max = |first, by| r.moved(first, by, 200., End::Max);
        assert_eq!((max(None, -200.), max(Some(110.), 500.), max(None, 50.)), (Some(100.), Some(119.), None));
        for v in [10., 40., 100., 107., 119., 133., 150., 224.] { assert_eq!(r.number(r.at(v, 200., End::Min), 200., End::Min), v) }
    }
    #[test]
    fn a_range_can_run_below_nothing_and_less_can_be_better() {
        let r = Roll::of(&Reach::new(Some((-25., 50.)), -12., vec![], [None, None], false, Goes::Up), &[20.]);
        assert_eq!((r.number(0., 150., End::Min), r.number(0.5, 150., End::Min), r.moved(Some(50.), 44., 150., End::Min), r.moved(Some(-25.), -40., 150., End::Min)), (-25., 13., Some(60.), Some(-25.)));
        let low = Roll::of(&Reach::new(Some((3., 5.)), 4., vec![], [None, None], false, Goes::Down), &[20.]);
        assert_eq!((low.moved(None, -100., 100., End::Max), low.moved(Some(4.), 90., 100., End::Max), low.moved(Some(4.), -90., 100., End::Min)), (Some(3.), Some(5.), Some(3.)));
        // One that never changes has no range of its own: an empty box says where the bar ends.
        assert_eq!(Roll::of(&Reach::new(None, 3., vec![], [None, None], false, Goes::Up), &[]).ends, [1., 5.]);
    }
    #[test]
    fn on_the_scale_the_boxes_stand_round_a_tier() {
        let rungs = vec![Rung { tier: 1, min: 120., max: 140. }, Rung { tier: 2, min: 100., max: 119. }, Rung { tier: 3, min: 10., max: 99. }];
        let reach = Reach::new(Some((100., 119.)), 110., rungs, [Some(100.), None], false, Goes::Up);
        let mut r = Roll::scale(&reach, &[More::Vaal]).unwrap();
        let own = r.segs[1].x;
        assert_eq!((r.segs.len(), r.segs[2].x.1, r.ends), (3, 1., [100., 119.]));
        assert_eq!((r.stands(None, None, 400., End::Min), r.stands(None, Some(110.), 400., End::Max)), own);
        // A tier was pressed: the empty most stands at its end, and goes back once the least has left it.
        r.asked = Some((10., 99.));
        assert_eq!((r.says(End::Max, Some(10.)), r.stands(None, Some(10.), 400., End::Max), r.says(End::Max, Some(105.))), (99., r.segs[0].x.1, 119.));
        // The least goes on past the best tier; the most stops there, and is taken from where it stands.
        assert_eq!((r.moved(Some(120.), 900., 400., End::Min), r.moved(None, 900., 400., End::Max), r.moved(None, 0., 400., End::Max)), (Some(171.), Some(140.), Some(119.)));
        for v in [10., 60., 100., 120., 140., 150., 171.] { assert_eq!(r.number(r.at(v, 400., End::Min), 400., End::Min), v) }
        // A better tier than its own is still on the bar: nothing out of reach.
        assert_eq!([50., 110., 130., 140.].map(|v| r.label(v)), [None, None, None, None]);
        assert_eq!([110., 140., 141., 171.].map(|v| r.beyond(v)), [false, false, true, true]);
        assert_eq!((r.label(150.), Roll::scale(&Reach::new(Some((1., 9.)), 2., vec![], [None, None], false, Goes::Up), &[More::Vaal])), (Some(("Vaal".into(), true)), None));
    }
    #[test]
    fn every_tier_has_its_stretch_and_past_them_what_corruption_and_catalysts_do() {
        let rungs = || vec![Rung { tier: 1, min: 120., max: 140. }, Rung { tier: 2, min: 100., max: 119. }, Rung { tier: 3, min: 10., max: 99. }];
        let reach = Reach::new(Some((100., 119.)), 110., rungs(), [Some(100.), None], false, Goes::Up);
        let r = Roll::tiered(&reach, &[More::Vaal, More::Quality(30.), More::Quality(60.)]).unwrap();
        let said: Vec<_> = r.segs.iter().map(|s| (&*s.label, s.from, s.to, s.mine)).collect();
        assert_eq!(said, [("T3", 10., 99., false), ("T2", 100., 119., true), ("T1", 120., 140., false), ("Vaal", 141., 171., false), ("Q30", 172., 182., false), ("Q60", 183., 224., false)]);
        assert_eq!((r.ends, r.label(110.), r.label(130.), r.label(150.), r.label(50.)), ([10., 224.], None, Some(("T1".into(), true)), Some(("Vaal".into(), true)), Some(("T3".into(), false))));
        // Each number stands in its own tier, at either end of a drag.
        for (end, all) in [(End::Min, [10., 60., 100., 110., 120., 130., 141., 160., 224.]), (End::Max, [10., 60., 99., 110., 119., 130., 140., 171., 224.])] { for v in all { assert_eq!(r.number(r.at(v, 400., end), 400., end), v, "{end:?}") } }
        assert_eq!((r.moved(Some(100.), 900., 400., End::Min), r.moved(Some(100.), -900., 400., End::Min), r.moved(Some(119.), 900., 400., End::Max)), (Some(224.), Some(10.), Some(224.)));
        // With a catalyst on it already, that much is in its tiers.
        let raised = Reach { raised: 1.2, ..Reach::new(Some((24., 36.)), 30., vec![], [None, None], false, Goes::Up) };
        let said = Roll::tiered(&raised, &[More::Quality(30.), More::Quality(60.)]).unwrap();
        assert_eq!(said.segs.iter().map(|s| (&*s.label, s.from, s.to)).collect::<Vec<_>>(), [("Roll", 24., 36.), ("Q30", 37., 39.), ("Q60", 40., 48.)]);
        // A unique's mod with nothing past it, and one too small for 22% to count.
        let small = Reach::new(Some((1., 2.)), 2., vec![], [None, None], false, Goes::Up);
        assert_eq!((Roll::tiered(&reach, &[]).unwrap().segs.len(), Roll::tiered(&small, &[]), Roll::tiered(&small, &[More::Vaal])), (3, None, None));
    }
}
