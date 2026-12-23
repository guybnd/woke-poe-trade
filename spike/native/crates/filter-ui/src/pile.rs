//! The Drops preview's pile (CurrencyPile.vue, shower.ts): which items fall,
//! and where their labels lie.
use crate::names::crafted;
use woke_loot::cats::Cat;
use woke_loot::currency::Eff;
use woke_loot::js;
use woke_loot::rows::Row;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drop { pub at: usize, pub stack: f64 }

fn rng(seed: f64) -> impl FnMut() -> f64 {
    const M: f64 = 2147483647.;
    let mut x = (seed * 16807. + 12345.) % M;
    move || { x = (x * 16807.) % M; (x - 1.) / 2147483646. }
}

/// Two dozen piles, cheap ones more often, and one for each step. `rows`:
/// places in `all`. The same seed drops the same items after a change.
pub fn drops(all: &[Row], rows: &[usize], eff: &Eff, seed: u32) -> Vec<Drop> {
    let pool: Vec<usize> = rows.iter().copied().filter(|i| !crafted(all[*i].cat)).collect();
    if pool.is_empty() { return vec![] }
    let mut r = rng(seed as f64);
    let w: Vec<f64> = pool.iter().map(|i| 1. / js::pow(all[*i].chaos.max(0.01), 0.35)).collect();
    let total: f64 = w.iter().sum();
    let mut out = vec![];
    for _ in 0..24.min(pool.len() * 2) {
        let mut x = r() * total;
        let mut j = 0;
        while x > w[j] && j < pool.len() - 1 { x -= w[j]; j += 1 }
        let it = &all[pool[j]];
        let stack = if it.full > 1. && it.chaos < 20. { js::round(js::pow(r(), 2.2) * it.full.min(40.)).max(1.) } else { 1. };
        out.push(Drop { at: pool[j], stack });
    }
    // A chase base always lies in the pile, so its look shows.
    let chase: Vec<usize> = pool.iter().copied().filter(|i| all[*i].cat == Cat::Uniqchase).collect();
    if !chase.is_empty() && !out.iter().any(|d| all[d.at].cat == Cat::Uniqchase) {
        if let Some(last) = out.last_mut() { *last = Drop { at: chase[((r() * chase.len() as f64) as usize).min(chase.len() - 1)], stack: 1. } }
    }
    let mut r = rng(seed as f64 * 7. + 3.);
    let mut order: Vec<(f64, usize)> = pool.iter().map(|i| (r(), *i)).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    for s in 1..=5usize {
        out.extend(order.iter().find_map(|(_, i)| {
            let st = eff.stacks(&all[*i]);
            let stack = st[s - 1]?;
            let step = (1..=5).rev().find(|k| st[k - 1].is_some_and(|from| stack >= from));
            (step == Some(s)).then_some(Drop { at: *i, stack })
        }));
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
const GAP: f32 = 2.;
fn hit(a: &Rect, b: &Rect) -> bool { a.x < b.x + b.w + GAP && b.x < a.x + a.w + GAP && a.y < b.y + b.h + GAP && b.y < a.y + a.h + GAP }

fn xorshift(seed: u32) -> impl FnMut() -> f32 {
    let mut a = seed.wrapping_mul(2654435761).max(1);
    move || {
        a ^= a << 13;
        a ^= a >> 17;
        a ^= a << 5;
        (a as f64 / 4294967296.) as f32
    }
}

/// The scale that makes a label this wide fit the ground; 1 when it does.
pub fn fit(w: f32, width: f32) -> f32 {
    let room = width - 6.;
    if w <= room || room <= 0. { 1. } else { ((room - 18.) / (w - 18.)).max(0.5) }
}
/// Labels scattered over the ground, none on another; the ground grows to fit.
pub fn lay(sizes: &[(f32, f32)], width: f32, height: f32, seed: u32, top: f32) -> (Vec<Rect>, f32) { lay_past(sizes, width, height, seed, top, (0., 0.)) }
/// The same with the top right corner kept free, this wide and tall.
pub fn lay_past(sizes: &[(f32, f32)], width: f32, height: f32, seed: u32, top: f32, corner: (f32, f32)) -> (Vec<Rect>, f32) {
    let mut h = height;
    while h <= height * 2. {
        if let Some(r) = scatter(sizes, width, h, seed, top, corner) { return (r, h) }
        h += 60.;
    }
    in_rows(sizes, width, height, seed, top, corner)
}
fn scatter(sizes: &[(f32, f32)], width: f32, height: f32, seed: u32, top: f32, corner: (f32, f32)) -> Option<Vec<Rect>> {
    let mut r = xorshift(seed);
    let kept = usize::from(corner.0 > 0.);
    let mut placed: Vec<Rect> = [Rect { x: width - corner.0, y: 0., w: corner.0, h: corner.1 }][..kept].to_vec();
    for (w, h) in sizes {
        let w = w.min(width);
        let (max_x, max_y) = ((width - w).max(0.), (height - h).max(top));
        let cx = (r() + r() + r()) / 3.;
        let cy = (r() + r()) / 2.;
        let start = Rect { x: (cx * max_x).round(), y: (top + cy * (max_y - top)).round(), w, h: *h };
        let free = |c: &Rect| !placed.iter().any(|p| hit(p, c));
        let side = |k: i32| (if k % 2 == 1 { 1. } else { -1. }) * ((k + 1) / 2) as f32;
        let near = (0..=10).flat_map(|dx| (0..=24).map(move |k| (dx, k))).find_map(|(dx, k)| {
            let c = Rect { x: (start.x + if dx > 0 { side(dx) * w * 0.6 } else { 0. }).clamp(0., max_x), y: start.y + side(k) * (h + 2.), w, h: *h };
            (c.y >= top && c.y <= max_y && free(&c)).then_some(c)
        });
        let spot = near.or_else(|| {
            let grid = (0..).map(|n| top + n as f32 * 4.).take_while(|y| *y <= max_y).flat_map(|y| (0..).map(|n| n as f32 * 8.).take_while(|x| *x <= max_x).map(move |x| (x, y)));
            let far = |c: &Rect| (c.x - start.x).powi(2) + ((c.y - start.y) * 2.).powi(2);
            grid.map(|(x, y)| Rect { x, y, w, h: *h }).filter(|c| free(c)).min_by(|a, b| far(a).total_cmp(&far(b)))
        })?;
        if spot.y + h > height { return None }
        placed.push(spot);
    }
    Some(placed.split_off(kept))
}
/// The sure fallback: rows, their spare width shared out at random.
fn in_rows(sizes: &[(f32, f32)], full: f32, height: f32, seed: u32, top: f32, corner: (f32, f32)) -> (Vec<Rect>, f32) {
    let mut r = xorshift(seed.wrapping_add(7919));
    let mut out = vec![];
    let (mut y, mut i) = (top, 0);
    while i < sizes.len() {
        let width = if y < corner.1 + GAP { full - corner.0 - GAP } else { full };
        let (mut x, mut tall, from) = (0f32, 0f32, i);
        while i < sizes.len() && (i == from || x + sizes[i].0.min(width) <= width) {
            x += sizes[i].0.min(width) + GAP;
            tall = tall.max(sizes[i].1);
            i += 1;
        }
        let spare = (width - (x - GAP)).max(0.);
        let shares: Vec<f32> = (from..i).map(|_| r()).collect();
        let total: f32 = shares.iter().sum::<f32>() + r();
        let mut at = 0.;
        for (k, share) in (from..i).zip(shares) {
            at += (spare * share / total.max(1e-6)).floor();
            let (w, h) = (sizes[k].0.min(width), sizes[k].1);
            out.push(Rect { x: at, y: y + (r() * (tall - h + 1.)).floor(), w, h });
            at += w + GAP;
        }
        y += tall + GAP;
    }
    (out, height.max(y))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_corner_stays_free() {
        for n in [12, 40, 90] {
            let sizes: Vec<(f32, f32)> = (0..n).map(|i| (60. + (i * 37 % 130) as f32, 18. + (i % 3) as f32 * 4.)).collect();
            let (rects, _) = lay_past(&sizes, 700., 250., 3, 40., (104., 82.));
            assert_eq!(rects.len(), n as usize);
            assert!(rects.iter().all(|r| r.x + r.w <= 596. || r.y >= 82.));
        }
    }
    #[test]
    fn no_label_on_another() {
        for (n, width) in [(10, 340.), (29, 340.), (60, 260.)] {
            let sizes: Vec<(f32, f32)> = (0..n).map(|i| (60. + (i * 37 % 130) as f32, 18. + (i % 3) as f32 * 4.)).collect();
            let (rects, h) = lay(&sizes, width, 200., 1, 36.);
            assert_eq!(rects.len(), n as usize);
            for (i, a) in rects.iter().enumerate() {
                assert!(a.x >= 0. && a.x + a.w <= width + 0.5 && a.y >= 36. && a.y + a.h <= h + 0.5, "{a:?}");
                assert!(rects[i + 1..].iter().all(|b| !(a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h)));
            }
        }
    }
}
