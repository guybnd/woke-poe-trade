//! Which unique an unidentified item looks like, by its art. The copied text
//! names only the base, but the game draws the unique's own art in the slot, so
//! the square around the mouse at the price check key is compared with each
//! candidate's icon. It only puts the likeliest first: every candidate always
//! comes back. Ported from main/src/woke/unid-art-match.ts.
use crate::Game;
use crate::image::{Image, Rect, round};

struct Plane { w: usize, h: usize, rgb: Vec<[f32; 3]>, a: Vec<f32> }
/// A cell of a one-slot item is compared at 16 pixels, of a bigger one at 10.
fn cell_px((w, h): (i32, i32)) -> i32 { if (w, h) == (1, 1) { 16 } else { 10 } }
/// A cell, as a part of the game window's height.
pub const CELL: f64 = 0.0488;
/// Normal cells, a little off either way, and quad tab cells.
pub const SCALES: [f64; 7] = [1., 0.95, 0.9, 0.85, 1.05, 0.5, 0.45];
/// Room for the mouse to be anywhere on the item: this much of a cell more.
const MARGIN: f64 = 0.25;
pub const BIGGEST: (i32, i32) = (2, 4);
/// Sure when it beats every other art by this: with every unique jewel's icon
/// there was no wrong guess at 0.04.
const SURE_BY: f64 = 0.05;
/// Below this it's no candidate's art. Text in a chat link fits some up to
/// 0.82; art in a slot scores 0.93 in the middle.
const MIN_SCORE: f64 = 0.82;

/// Averaged to a new size. `icon`: colours weighed by how solid they are.
fn sized(src: &Image, to_w: usize, to_h: usize, icon: bool) -> Plane {
    let (fx, fy) = (src.w as f64 / to_w as f64, src.h as f64 / to_h as f64);
    let part = |i: usize, f: f64, n: i32| -> Vec<(usize, f64)> {
        let (a, b) = (i as f64 * f, i as f64 * f + f);
        (a.floor() as usize..(b.ceil() as usize).min(n as usize)).map(|k| (k, b.min(k as f64 + 1.) - a.max(k as f64))).collect()
    };
    let cols: Vec<Vec<(usize, f64)>> = (0..to_w).map(|x| part(x, fx, src.w)).collect();
    let mut out = Plane { w: to_w, h: to_h, rgb: Vec::with_capacity(to_w * to_h), a: Vec::with_capacity(to_w * to_h) };
    for y in 0..to_h {
        let rows = part(y, fy, src.h);
        for col in &cols {
            let (mut sum, mut solid, mut all) = ([0f64; 3], 0f64, 0f64);
            for &(yy, wy) in &rows {
                let row = src.row(yy as i32);
                for &(xx, wx) in col {
                    let (p, w) = (row[xx], wx * wy);
                    let al = if icon { p[3] as f64 / 255. } else { 1. };
                    for k in 0..3 { sum[k] += p[2 - k] as f64 * w * al }
                    solid += al * w;
                    all += w;
                }
            }
            out.a.push((solid / all) as f32);
            let k = if icon { if solid > 0. { 1. / solid } else { 0. } } else { 0. };
            out.rgb.push(if icon { sum.map(|s| (s * k) as f32) } else { sum.map(|s| (s / all) as f32) });
        }
    }
    out
}

/// An icon ready to compare: its solid pixels, around their own average.
pub struct Icon { w: i32, h: i32, at: Vec<(i32, i32)>, rgb: Vec<[f32; 3]>, norm: f64 }
impl Icon {
    /// None when it's nearly all see-through.
    pub fn of(img: &Image, cells: (i32, i32)) -> Option<Icon> {
        let px = cell_px(cells);
        let (w, h) = (px * cells.0, px * cells.1);
        let p = sized(img, w as usize, h as usize, true);
        let on: Vec<usize> = (0..p.a.len()).filter(|i| p.a[*i] as f64 > 0.6).collect();
        if (on.len() as i32) < 10 * cells.0 * cells.1 { return None }
        let mean = on.iter().fold(0f64, |m, i| m + (p.rgb[*i][0] as f64 + p.rgb[*i][1] as f64 + p.rgb[*i][2] as f64)) / (3 * on.len()) as f64;
        let rgb: Vec<[f32; 3]> = on.iter().map(|i| p.rgb[*i].map(|c| (c as f64 - mean) as f32)).collect();
        let norm = rgb.iter().fold(0f64, |n, c| n + (c[0] as f64).powi(2) + (c[1] as f64).powi(2) + (c[2] as f64).powi(2)).sqrt();
        (norm > 0.).then(|| Icon { w, h, at: on.iter().map(|i| (*i as i32 % w, *i as i32 / w)).collect(), rgb, norm })
    }
}

/// The square around the mouse, and where the mouse is on it.
pub struct Square { pub img: Image, pub mouse: (i32, i32), pub cell: f64 }
/// It at each size it's compared at.
pub struct Shots(Vec<(Plane, f64, f64)>);

impl Square {
    /// As much of the game's window as an item under the mouse can reach. `mouse`: in screen pixels.
    pub fn around(game: &dyn Game, mouse: (i32, i32)) -> Option<Square> {
        let b = game.bounds()?;
        let (x, y) = (mouse.0 - b.x, mouse.1 - b.y);
        if x < 0 || y < 0 || x >= b.w || y >= b.h { return None }
        let cell = b.h as f64 * CELL;
        let half = |n: i32| round(cell * (n as f64 + MARGIN));
        let (x0, y0) = ((x - half(BIGGEST.0)).max(0), (y - half(BIGGEST.1)).max(0));
        let img = game.shot(Rect { x: x0, y: y0, w: b.w.min(x + half(BIGGEST.0)) - x0, h: b.h.min(y + half(BIGGEST.1)) - y0 }).ok()?;
        Some(Square { img, mouse: (x - x0, y - y0), cell })
    }
    /// The part an item of that many cells can be in.
    pub fn ready(&self, cells: (i32, i32)) -> Shots {
        let half = |n: i32| round(self.cell * (n as f64 + MARGIN));
        let (hx, hy) = (half(cells.0), half(cells.1));
        let (x0, y0) = ((self.mouse.0 - hx).max(0), (self.mouse.1 - hy).max(0));
        let part = self.img.crop(crate::image::Rect { x: x0, y: y0, w: self.img.w.min(self.mouse.0 + hx) - x0, h: self.img.h.min(self.mouse.1 + hy) - y0 });
        let px = cell_px(cells);
        Shots(SCALES.iter().filter_map(|scale| {
            let f = px as f64 / (self.cell * scale);
            let (w, h) = (round(part.w as f64 * f), round(part.h as f64 * f));
            (w >= px && h >= px).then(|| (sized(&part, w as usize, h as usize, false), (self.mouse.0 - x0) as f64 * f, (self.mouse.1 - y0) as f64 * f))
        }).collect())
    }
}

/// How alike, from -1 to 1. A brighter or darker screen scores the same.
fn alike(p: &Plane, t: &Icon, at: &[usize], ox: usize, oy: usize) -> f64 {
    let base = oy * p.w + ox;
    let (mut s, mut s2, mut dot) = (0f64, 0f64, 0f64);
    for (j, c) in at.iter().zip(&t.rgb) {
        let [r, g, b] = p.rgb[base + j].map(f64::from);
        s += r + g + b;
        s2 += r * r + g * g + b * b;
        dot += r * c[0] as f64 + g * c[1] as f64 + b * c[2] as f64;
    }
    let n = (3 * at.len()) as f64;
    let mean = s / n;
    let v = s2 - n * mean * mean;
    if v > 1e-6 { dot / (v.sqrt() * t.norm) } else { -1. }
}

/// The best of any place with the mouse on it: art beside it never counts.
fn best_in((p, mx, my): &(Plane, f64, f64), t: &Icon) -> f64 {
    let (x0, y0) = (((mx - t.w as f64).ceil() as i32).max(0), ((my - t.h as f64).ceil() as i32).max(0));
    let (x1, y1) = ((p.w as i32 - t.w).min(mx.floor() as i32), (p.h as i32 - t.h).min(my.floor() as i32));
    if x1 < x0 || y1 < y0 { return -1. }
    let at: Vec<usize> = t.at.iter().map(|(x, y)| *y as usize * p.w + *x as usize).collect();
    let score = |x: i32, y: i32| alike(p, t, &at, x as usize, y as usize);
    // Every other place, then around the best three.
    let mut top: Vec<(f64, i32, i32)> = vec![];
    for y in (y0..=y1).step_by(2) {
        for x in (x0..=x1).step_by(2) {
            let s = score(x, y);
            if top.len() < 3 || s > top[top.len() - 1].0 {
                let place = top.iter().position(|o| s > o.0).unwrap_or(top.len());
                top.insert(place, (s, x, y));
                top.truncate(3);
            }
        }
    }
    let mut best = top[0].0;
    for &(_, cx, cy) in &top {
        for y in (cy - 1).max(y0)..=(cy + 1).min(y1) {
            for x in (cx - 1).max(x0)..=(cx + 1).min(x1) {
                if (x - cx) % 2 != 0 || (y - cy) % 2 != 0 { best = best.max(score(x, y)) }
            }
        }
    }
    best
}

pub struct Guess { /** By candidate, as they were given. */ pub ranked: Vec<(usize, f64)>, pub sure: bool }

/// Every candidate, likeliest first, and whether the first clearly beats all
/// other art. `art`: candidates with one picture can't be told apart.
pub fn guess(shots: &Shots, icons: &[Option<&Icon>], art: &[&str]) -> Guess {
    let jobs: Vec<(usize, &(Plane, f64, f64), &Icon)> = icons.iter().enumerate().filter_map(|(i, t)| Some((i, (*t)?))).flat_map(|(i, t)| shots.0.iter().map(move |s| (i, s, t))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || {
        let mut best = vec![-1f64; icons.len()];
        while let Some((i, s, t)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) { best[*i] = best[*i].max(best_in(s, t)) }
        best
    };
    let hands = std::thread::available_parallelism().map_or(1, |n| n.get()).min(6).min(jobs.len().max(1));
    let scores = std::thread::scope(|s| {
        let others: Vec<_> = (1..hands).map(|_| s.spawn(&work)).collect();
        let mut best = work();
        for o in others { for (a, b) in best.iter_mut().zip(o.join().unwrap()) { *a = a.max(b) } }
        best
    });
    let mut ranked: Vec<(usize, f64)> = scores.into_iter().enumerate().collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    let first = ranked[0];
    let rival = ranked.iter().find(|r| art[r.0] != art[first.0]);
    let sure = first.1 >= MIN_SCORE && rival.is_none_or(|r| first.1 - r.1 >= SURE_BY);
    Guess { ranked: ranked.into_iter().map(|(i, s)| (i, round(s * 1000.) as f64 / 1000.)).collect(), sure }
}
