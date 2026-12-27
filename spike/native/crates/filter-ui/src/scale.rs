//! The step ruler's scale (price-scale.ts tilesOf): every step one stretch, left
//! to right, as wide as its prices; steps the line squeezes out sit under it.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tile { pub step: u8, pub ghost: bool, pub a: f64, pub b: f64 }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Join { pub step: u8, pub handle: usize, pub value: f64, pub x: f64 }
#[derive(Debug, Clone, Default)]
pub struct Tiled { pub tiles: Vec<Tile>, pub joins: Vec<Join>, points: Vec<(f64, f64)>, hi: f64 }

fn lg(v: f64) -> f64 { v.max(1e-9).ln() }

/// Widths at least `min`, the rest shared by `nat`, summing to 100.
fn fill(nat: &[f64], min: &[f64]) -> Vec<f64> {
    let total: f64 = min.iter().sum();
    if total >= 100. { return min.iter().map(|m| m / total * 100.).collect() }
    let mut fixed = vec![false; nat.len()];
    for _ in 0..=nat.len() {
        let free: f64 = nat.iter().zip(&fixed).filter(|x| !x.1).map(|x| x.0).sum();
        let room = 100. - min.iter().zip(&fixed).filter(|x| *x.1).map(|x| x.0).sum::<f64>();
        if free <= 0. {
            let rest: Vec<usize> = (0..nat.len()).filter(|i| !fixed[*i]).collect();
            let mut w = min.to_vec();
            if rest.is_empty() {
                let k = 100. / w.iter().sum::<f64>();
                return w.iter().map(|x| x * k).collect();
            }
            let extra = (room - rest.iter().map(|i| min[*i]).sum::<f64>()) / rest.len() as f64;
            for i in rest { w[i] = min[i] + extra }
            return w;
        }
        let k = room / free;
        let under: Vec<usize> = (0..nat.len()).filter(|i| !fixed[*i] && nat[*i] * k < min[*i]).collect();
        if under.is_empty() { return (0..nat.len()).map(|i| if fixed[i] { min[i] } else { nat[i] * k }).collect() }
        for i in under { fixed[i] = true }
    }
    min.iter().map(|m| m / total * 100.).collect()
}

/// `own`: each step's own price before the line holds it. `least`: a stretch's
/// least width in %, by step and whether it's squeezed out.
pub fn tiles(starts: &[f64; 5], own: &[f64; 5], lo: f64, hi: f64, least: impl Fn(u8, bool) -> f64) -> Tiled {
    let low = own.iter().copied().filter(|v| *v > 0.).fold(starts[0], f64::min);
    let lo = lo.min(low.max(1e-6) / 2.);
    let hi = hi.max(starts[4] * 1.25);
    let span = lg(hi) - lg(lo);
    let frac = |a: f64, b: f64| ((lg(b.clamp(lo, hi)) - lg(a.clamp(lo, hi))) / span * 100.).max(0.);
    let (shown, squeezed): (Vec<u8>, Vec<u8>) = (1..=5u8).partition(|s| *s == 5 || starts[*s as usize] > starts[*s as usize - 1] + 1e-9);
    let line = starts[0];
    let mut from: Vec<f64> = vec![];
    for s in &squeezed { from.push(line.min(own[*s as usize - 1].max(from.last().copied().unwrap_or(0.)))) }
    let zone = from.iter().copied().fold(line, f64::min);
    let order: Vec<(u8, bool)> = std::iter::once((0, false)).chain(squeezed.iter().map(|s| (*s, true))).chain(shown.iter().map(|s| (*s, false))).collect();
    let nat: Vec<f64> = order.iter().enumerate().map(|(i, (s, ghost))| match (*s, *ghost) {
        (0, _) => frac(lo, zone),
        (_, true) => frac(from[i - 1], from.get(i).copied().unwrap_or(line)),
        (s, _) => {
            let next = shown.iter().position(|x| *x == s).and_then(|k| shown.get(k + 1));
            frac(starts[s as usize - 1], next.map_or(hi, |n| starts[*n as usize - 1]))
        }
    }).collect();
    let w = fill(&nat, &order.iter().map(|(s, g)| least(*s, *g)).collect::<Vec<_>>());
    let mut at = 0.;
    let last = order.len() - 1;
    let tiles: Vec<Tile> = order.iter().enumerate().map(|(i, (step, ghost))| {
        let a = at;
        at += w[i];
        Tile { step: *step, ghost: *ghost, a, b: if i == last { 100. } else { at } }
    }).collect();
    let joins: Vec<Join> = shown.iter().enumerate().map(|(i, s)| {
        let handle = if i == 0 { 0 } else { *s as usize - 1 };
        let x = if i == 0 { tiles[squeezed.len()].b } else { tiles.iter().find(|t| t.step == *s && !t.ghost).map_or(0., |t| t.a) };
        Join { step: *s, handle, value: starts[handle], x }
    }).collect();
    let mut points = vec![(lg(lo), 0.)];
    for p in joins.iter().map(|j| (lg(j.value), j.x)).chain([(lg(hi), 100.)]) {
        if p.0 > points[points.len() - 1].0 { points.push(p) }
    }
    Tiled { tiles, joins, points, hi }
}

impl Tiled {
    /// Where a price sits, 0 to 100, and the price at a spot.
    pub fn x(&self, v: f64) -> f64 {
        let l = lg(v);
        if self.points.first().is_none_or(|p| l <= p.0) { return 0. }
        self.points.windows(2).find(|w| l <= w[1].0).map_or(100., |w| w[0].1 + (l - w[0].0) / (w[1].0 - w[0].0) * (w[1].1 - w[0].1))
    }
    pub fn v(&self, x: f64) -> f64 {
        let x = x.clamp(0., 100.);
        self.points.windows(2).find(|w| x <= w[1].1 && w[1].1 > w[0].1).map_or(self.hi, |w| (w[0].0 + (x - w[0].1) / (w[1].1 - w[0].1) * (w[1].0 - w[0].0)).exp())
    }
}

/// The right end moves in steps of four times, so a drag doesn't rescale the ruler.
pub fn right_end(tink: f64, base: f64) -> f64 {
    let need = tink * 1.6;
    if need <= base { base } else { base * 4f64.powf(((need / base).ln() / 4f64.ln()).ceil()) }
}

/// Labels over a ruler: each at the middle of its stretch, nudged apart, inside
/// `width`. None when they don't fit.
pub fn spread(mids_widths: &[(f32, f32)], width: f32, gap: f32) -> Option<Vec<f32>> {
    let mut prev = -gap;
    let mut left: Vec<f32> = mids_widths.iter().map(|(mid, w)| {
        let l = (mid - w / 2.).max(prev + gap).max(0.);
        prev = l + w;
        l
    }).collect();
    let mut next = width + gap;
    for (l, (_, w)) in left.iter_mut().zip(mids_widths).rev() {
        *l = l.min(next - gap - w);
        next = *l;
    }
    left.iter().all(|l| *l >= -0.5).then(|| left.into_iter().map(|l| l.max(0.)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    const PLAIN: [f64; 5] = [0.2, 1., 3., 10., 60.];
    #[test]
    fn covers_the_bar_in_order() {
        for starts in [PLAIN, [4., 4., 4., 10., 60.], [60.; 5]] {
            let t = tiles(&starts, &PLAIN, 0.1, 150., |_, g| if g { 1. } else { 5. });
            assert_eq!(t.tiles.len(), 6);
            assert_eq!(t.tiles[0].a, 0.);
            assert_eq!(t.tiles[5].b, 100.);
            for w in t.tiles.windows(2) { assert!((w[0].b - w[1].a).abs() < 1e-9 && w[0].b > w[0].a) }
        }
    }
    #[test]
    fn there_and_back() {
        let t = tiles(&PLAIN, &PLAIN, 0.1, 150., |_, _| 5.);
        for v in [0.15, 0.2, 0.7, 3., 25., 60., 140.] { assert!((t.v(t.x(v)) / v - 1.).abs() < 1e-6, "{v}") }
        for j in &t.joins { assert!((t.x(j.value) - j.x).abs() < 1e-6) }
    }
    #[test]
    fn squeezed_steps_have_no_handle() {
        let t = tiles(&[4., 4., 4., 10., 60.], &PLAIN, 0.1, 150., |_, _| 2.);
        assert_eq!(t.joins.iter().map(|j| (j.step, j.handle)).collect::<Vec<_>>(), [(3, 0), (4, 3), (5, 4)]);
        assert_eq!(t.tiles.iter().filter(|t| t.ghost).map(|t| t.step).collect::<Vec<_>>(), [1, 2]);
    }
    #[test]
    fn right_end_in_fours() {
        assert_eq!(right_end(60., 150.), 150.);
        assert!((right_end(100., 150.) - 600.).abs() < 1e-6);
    }
    #[test]
    fn labels_apart() {
        assert_eq!(spread(&[(10., 40.), (20., 40.)], 200., 3.), Some(vec![0., 43.]));
        assert_eq!(spread(&[(10., 40.), (20., 40.)], 60., 3.), None);
    }
}
