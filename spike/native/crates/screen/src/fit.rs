//! Where the game's passive or atlas tree sits on screen, and which of its
//! lines are lit: screen = tree * zoom + offset. Ported from
//! main/src/woke/tree-fit.ts and picture-worker.ts.
//!
//! Bright spots on a smoothed grey copy are nodes. For each zoom, every spot
//! votes for the offsets that put some node on it; the busiest are checked by
//! how bright the screen is under all the nodes, and the best nudged to the
//! pixel.
use std::borrow::Cow;
use woke_base::num::half_up as round;

/// The tree's nodes as the game draws them: place and frame size.
#[derive(Clone, Default)]
pub struct Points { pub x: Vec<f32>, pub y: Vec<f32>, pub r: Vec<f32> }
#[derive(Clone, Copy, Debug)]
pub struct Fit { pub zoom: f64, pub ox: f64, pub oy: f64, /** Against the screen's own brightness: a real tree is 5.3 and up, play screens to 3.5. */ pub score: f64, /** How many nodes sit on something bright. */ pub hits: f64 }

pub const MIN_SCORE: f64 = 4.3;
/// Sizes were measured at this height.
const REF: f64 = 1440.;

/// What differs between the trees.
#[derive(Clone)]
pub struct Kind {
    /// The game's own zooms, tried first.
    steps: Vec<f64>,
    /// How much of the screen is near black at least.
    min_dark: f64,
    /// Searched when none of them fits.
    sweep: (f64, f64),
    /// Zooms as given: a snip's height says nothing of the game's.
    fixed: bool,
    min_score: f64,
    min_hits: f64,
}
const ATLAS: [f64; 3] = [0.0810, 0.1710, 0.3515];
pub fn passive() -> Kind { Kind { steps: vec![0.1440, 0.2339, 0.3236, 0.6227, 0.7180], min_dark: 0.75, sweep: (0.1, 0.9), fixed: false, min_score: MIN_SCORE, min_hits: 0.6 } }
/// Its art fills much of the screen, so less is dark.
pub fn atlas() -> Kind { Kind { steps: ATLAS.into(), min_dark: 0.3, sweep: (0.05, 0.9), fixed: false, min_score: MIN_SCORE, min_hits: 0.6 } }
/// A snip: fewer nodes and more of the bright middle, so it scores lower, but
/// nearly every node must land on one.
pub fn atlas_snip() -> Kind { Kind { steps: [0.75, 1., 1.5].iter().flat_map(|k| ATLAS.map(|z| z * k)).collect(), min_dark: 0.3, sweep: (0.04, 0.6), fixed: true, min_score: 3.6, min_hits: 0.85 } }

/// A lit line's colour: gold on the passive tree, blue on the atlas, pale in a
/// shrunk picture of that, cream on the website's.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tone { Gold, Blue, Pale, Cream }

/// Blue first, 4 bytes a pixel.
#[derive(Clone, Copy)]
pub struct Shot<'a> { pub px: &'a [u8], pub w: i32, pub h: i32 }

struct Screen { w: f64, h: f64, dark: f64, bright: f64, map: Vec<f32>, mw: usize, mh: usize, mean: f64, spots: Vec<(f64, f64)>, hud: f64, head: (f64, f64, f64) }

/// `bare`: it may be cut from the screen, so no part is known to be the HUD.
fn screen(s: Shot, bare: bool) -> Screen {
    let (mw, mh) = (s.w as usize / 2, s.h as usize / 2);
    let k = s.h as f64 / REF;
    let hud = if bare { s.h as f64 } else { round(1210. * k) };
    let head = (round(s.w as f64 / 2. - 460. * k), round(s.w as f64 / 2. + 460. * k), if bare { 0. } else { round(240. * k) });
    let row = s.w as usize * 4;
    let mut g: Vec<f32> = Vec::with_capacity(mw * mh);
    for y in 0..mh {
        let (a, b) = (&s.px[y * 2 * row..][..row], &s.px[(y * 2 + 1) * row..][..row]);
        let grey = |p: &[u8]| p[0] as f64 * 0.114 + p[1] as f64 * 0.587 + p[2] as f64 * 0.299;
        g.extend((0..mw).map(|x| { let i = x * 8; ((0. + grey(&a[i..]) + grey(&a[i + 4..]) + grey(&b[i..]) + grey(&b[i + 4..])) / 4.) as f32 }));
    }
    let (hud2, head_y2) = ((hud as usize) >> 1, (head.2 as usize) >> 1);
    let (mut dark, mut all) = (0, 0);
    for y in (head_y2..hud2.min(mh)).step_by(2) { for x in (0..mw).step_by(2) { all += 1; dark += (g[y * mw + x] < 30.) as i32 } }
    let dark = if all > 0 { dark as f64 / all as f64 } else { 0. };
    // What's brighter than around it.
    let avg = blur(&g, mw, mh, 15);
    for (g, a) in g.iter_mut().zip(avg) { *g = (*g - a).max(0.) }
    if hud2 < mh { g[hud2 * mw..].fill(0.) }
    let (hx0, hx1) = ((head.0.max(0.) as usize) >> 1, ((head.1 as usize) >> 1).min(mw));
    for y in 0..head_y2.min(mh) { g[y * mw + hx0..y * mw + hx1].fill(0.) }
    let map = blur(&blur(&blur(&g, mw, mh, 2), mw, mh, 2), mw, mh, 2);
    let seen = &map[..hud2.min(mh) * mw];
    let mean = if seen.is_empty() { 0. } else { seen.iter().fold(0f64, |s, v| s + *v as f64) / seen.len() as f64 };
    let most = peaks(&map, mw, mh, 4);
    // A sample is plenty for this.
    let mut some: Vec<f32> = map.iter().step_by((map.len() / 20000).max(1)).copied().collect();
    some.sort_by(f32::total_cmp);
    let bright = some.get((some.len() as f64 * 0.97) as usize).or(some.last()).copied().unwrap_or(0.);
    let spots = map.iter().zip(&most).enumerate().filter(|(_, (v, m))| **v > bright && v == m).map(|(i, _)| ((i % mw * 2) as f64, (i / mw * 2) as f64)).collect();
    Screen { w: s.w as f64, h: s.h as f64, dark, bright: bright as f64, map, mw, mh, mean, spots, hud, head }
}
fn blur(src: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let n = (2 * r + 1) as f64;
    let mut mid = Vec::with_capacity(src.len());
    for row in src.chunks_exact(w.max(1)) {
        let mut s = (-(r as i32)..=r as i32).fold(0f64, |s, x| s + row[x.clamp(0, w as i32 - 1) as usize] as f64);
        for x in 0..w { mid.push((s / n) as f32); s += row[(x + r + 1).min(w - 1)] as f64 - row[x.saturating_sub(r)] as f64 }
    }
    let line = |y: usize| &mid[y * w..][..w];
    let mut sums = vec![0f64; w];
    for y in -(r as i32)..=r as i32 { for (s, v) in sums.iter_mut().zip(line(y.clamp(0, h as i32 - 1) as usize)) { *s += *v as f64 } }
    let mut out = Vec::with_capacity(src.len());
    for y in 0..h {
        for ((s, a), b) in sums.iter_mut().zip(line((y + r + 1).min(h - 1))).zip(line(y.saturating_sub(r))) { out.push((*s / n) as f32); *s += *a as f64 - *b as f64 }
    }
    out
}
/// The most within `r` each way.
fn peaks(src: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let mut mid = Vec::with_capacity(src.len());
    for row in src.chunks_exact(w.max(1)) { mid.extend((0..w).map(|x| row[x.saturating_sub(r)..(x + r + 1).min(w)].iter().copied().fold(f32::MIN, f32::max))) }
    let mut out = vec![f32::MIN; src.len()];
    for y in 0..h { for o in y.saturating_sub(r)..(y + r + 1).min(h) { for (a, b) in out[y * w..][..w].iter_mut().zip(&mid[o * w..][..w]) { *a = a.max(*b) } } }
    out
}

impl Screen {
    /// The nodes that show, as places on the screen.
    fn nodes<'a>(&'a self, p: &'a Points, z: f64, ox: f64, oy: f64) -> impl Iterator<Item = (f64, f64)> + 'a {
        p.x.iter().zip(&p.y).map(move |(x, y)| (*x as f64 * z + ox, *y as f64 * z + oy)).filter(|&(x, y)| {
            !(x < 4. || y < 4. || x >= self.w - 4. || y >= self.hud || y < self.head.2 && x > self.head.0 && x < self.head.1)
        })
    }
    fn at(&self, (x, y): (f64, f64)) -> Option<f64> { self.map.get((y as usize >> 1) * self.mw + (x as usize >> 1)).map(|v| *v as f64) }
    fn check(&self, p: &Points, z: f64, ox: f64, oy: f64) -> f64 {
        let (sum, n) = self.nodes(p, z, ox, oy).filter_map(|at| self.at(at)).fold((0., 0), |(s, n), v| (s + v, n + 1));
        if n < 6 { 0. } else { sum / n as f64 / (self.mean + 1e-3) }
    }
    fn hits(&self, p: &Points, f: &Fit) -> f64 {
        let (hit, n) = self.nodes(p, f.zoom, f.ox, f.oy).filter_map(|at| self.at(at)).fold((0, 0), |(h, n), v| (h + (v > self.bright * 0.5) as i32, n + 1));
        if n < 6 { 0. } else { hit as f64 / n as f64 }
    }
    /// Read between pixels, for steps smaller than one.
    fn smooth(&self, p: &[(f64, f64)], z: f64, ox: f64, oy: f64) -> f64 {
        let (mut sum, mut n) = (0., 0);
        for &(px, py) in p {
            let (x, y) = (px * z + ox, py * z + oy);
            if x < 4. || y < 4. || x >= self.w - 4. || y >= self.hud || y < self.head.2 && x > self.head.0 && x < self.head.1 { continue }
            let (fx, fy) = (x / 2., y / 2.);
            // Both are above 0 here, so this is their floor.
            let (ix, iy) = (fx as usize, fy as usize);
            if ix + 1 >= self.mw || iy + 1 >= self.mh { continue }
            let (ax, ay) = (fx - ix as f64, fy - iy as f64);
            let j = iy * self.mw + ix;
            let m = |i: usize| self.map[i] as f64;
            sum += (m(j) * (1. - ax) + m(j + 1) * ax) * (1. - ay) + (m(j + self.mw) * (1. - ax) + m(j + self.mw + 1) * ax) * ay;
            n += 1;
        }
        if n < 6 { 0. } else { sum / n as f64 }
    }
    /// The 8 offsets with the most votes.
    fn votes(&self, p: &Points, z: f64) -> Vec<(f64, f64)> {
        let bin = (30. * z).max(8.);
        // Some of the tree stays on screen.
        let from = -9200. * z;
        let (nx, ny) = (((2. * -from + self.w) / bin).ceil(), ((2. * -from + self.h) / bin).ceil());
        let mut count = vec![0u16; (nx * ny) as usize];
        let nodes: Vec<(f64, f64)> = p.x.iter().zip(&p.y).map(|(x, y)| (*x as f64 * z, *y as f64 * z)).collect();
        for (sx, sy) in &self.spots {
            let (px, py) = (sx - from, sy - from);
            for (x, y) in &nodes {
                let (bx, by) = ((px - x) / bin, (py - y) / bin);
                if bx < 0. || by < 0. || bx >= nx || by >= ny { continue }
                let c = &mut count[by as usize * nx as usize + bx as usize];
                *c = c.saturating_add(1);
            }
        }
        let mut top: Vec<(usize, u16)> = vec![];
        for (j, v) in count.into_iter().enumerate().filter(|c| c.1 >= 3) {
            if top.len() < 8 || v > top[top.len() - 1].1 {
                let at = top.iter().position(|t| v > t.1).unwrap_or(top.len());
                top.insert(at, (j, v));
                top.truncate(8);
            }
        }
        top.into_iter().map(|(j, _)| (from + ((j % nx as usize) as f64 + 0.5) * bin, from + ((j / nx as usize) as f64 + 0.5) * bin)).collect()
    }
    fn best(&self, p: &Points, zooms: &[f64]) -> Option<Fit> {
        let all = at_once(zooms, |z| self.votes(p, *z).into_iter().map(|(ox, oy)| Fit { zoom: *z, ox, oy, score: self.check(p, *z, ox, oy), hits: 0. }).collect::<Vec<_>>());
        all.into_iter().flatten().fold(None, better)
    }
    fn refine(&self, all: &Points, f: Fit) -> Fit {
        let pad = 120.;
        let near: Vec<(f64, f64)> = all.x.iter().zip(&all.y).map(|(x, y)| (*x as f64, *y as f64)).filter(|(x, y)| {
            let (x, y) = (x * f.zoom + f.ox, y * f.zoom + f.oy);
            x > -pad && y > -pad && x < self.w + pad && y < self.h + pad
        }).collect();
        let (cx, cy) = (self.w / 2., self.h / 2.);
        let mut at = f;
        // The votes were this coarse, so the first pass looks no further.
        for (range, step, zr) in [((30. * f.zoom).max(8.).ceil(), 2., 0.03), (4., 0.5, 0.006)] {
            let z0 = at.zoom;
            let (tx, ty) = ((cx - at.ox) / z0, (cy - at.oy) / z0);
            let ks: Vec<i32> = (0..13).collect();
            let found = at_once(&ks, |k| {
                let z = z0 * (1. - zr + (2. * zr * *k as f64) / 12.);
                let (bx, by) = (cx - tx * z, cy - ty * z);
                let steps = || (0..).map(move |i| -range + step * i as f64).take_while(move |d| *d <= range);
                let mut best = Fit { score: -1., ..at };
                for dx in steps() { for dy in steps() {
                    let score = self.smooth(&near, z, bx + dx, by + dy);
                    if score > best.score { best = Fit { zoom: z, ox: bx + dx, oy: by + dy, score, hits: 0. } }
                } }
                best
            });
            at = found.into_iter().reduce(|a, b| if b.score > a.score { b } else { a }).unwrap();
        }
        at.score = self.check(all, at.zoom, at.ox, at.oy);
        at.hits = self.hits(all, &at);
        at
    }
}
fn better(a: Option<Fit>, b: Fit) -> Option<Fit> { if a.is_none_or(|a| b.score > a.score) { Some(b) } else { a } }

/// `f` of each, in order, on several cores.
fn at_once<T: Sync, R: Send>(all: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || {
        let mut out = vec![];
        while let Some((i, t)) = { let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); all.get(i).map(|t| (i, t)) } { out.push((i, f(t))) }
        out
    };
    let hands = std::thread::available_parallelism().map_or(1, |n| n.get()).min(6).min(all.len().max(1));
    let mut out = std::thread::scope(|s| {
        let others: Vec<_> = (1..hands).map(|_| s.spawn(&work)).collect();
        let mut mine = work();
        for o in others { mine.extend(o.join().unwrap()) }
        mine
    });
    out.sort_by_key(|r| r.0);
    out.into_iter().map(|r| r.1).collect()
}

/// `hint`: the last zoom, when only the offset may have changed.
fn fit_on(s: &Screen, p: &Points, hint: Option<f64>, kind: &Kind) -> Option<Fit> {
    if s.dark < kind.min_dark { return None }
    let poor = |b: &Option<Fit>| b.is_none_or(|b| b.score < kind.min_score);
    let k = if kind.fixed { 1. } else { s.h / REF };
    let mut best = hint.and_then(|z| s.best(p, &[z]));
    if poor(&best) { best = s.best(p, &kind.steps.iter().map(|z| if kind.fixed { *z } else { z * s.h / REF }).collect::<Vec<_>>()).into_iter().fold(best, better) }
    if poor(&best) {
        // Not one of the steps we know: everywhere in between.
        let (lo, hi) = kind.sweep;
        let zooms: Vec<f64> = (0..60).map(|i| k * lo * (hi / lo).powf(i as f64 / 59.)).collect();
        best = s.best(p, &zooms).into_iter().fold(best, better);
    }
    if poor(&best) { return None }
    Some(s.refine(p, best?)).filter(|f| f.score >= kind.min_score && f.hits >= kind.min_hits)
}
pub fn fit(shot: Shot, p: &Points, hint: Option<f64>, kind: &Kind) -> Option<Fit> { fit_on(&screen(shot, false), p, hint, kind) }

/// Whether each line is lit: a line is a run of points on the tree.
pub fn lit(s: Shot, f: &Fit, lines: &[Vec<f32>], tone: Tone) -> Vec<bool> {
    lines.iter().map(|l| {
        let (lit, seen) = places(s, f, l).fold((0, 0), |(l, n), (x, y)| (l + lit_at(s, x, y, tone) as i32, n + 1));
        seen > 0 && lit as f64 / seen as f64 >= 0.6
    }).collect()
}
fn places<'a>(s: Shot<'a>, f: &'a Fit, line: &'a [f32]) -> impl Iterator<Item = (i32, i32)> + 'a {
    line.as_chunks::<2>().0.iter().map(|p| (round(p[0] as f64 * f.zoom + f.ox) as i32, round(p[1] as f64 * f.zoom + f.oy) as i32)).filter(move |&(x, y)| x >= 2 && y >= 2 && x < s.w - 2 && y < s.h - 2)
}
/// The brightest of the lit colour across a line's width. The atlas's lit core
/// is thin, in a wide glow, so it's looked for further out. Planner sites draw
/// where a point can go next in lavender, whose green isn't over its red.
fn lit_at(s: Shot, x: i32, y: i32, tone: Tone) -> bool {
    let reach = if tone == Tone::Gold { 2 } else { 4 };
    let mut best = 0;
    for d in -reach..=reach {
        for (x, y) in [(x + d, y), (x, y + d)] {
            // Past the side is the next row's pixel, past the top or foot none.
            let Some(p) = usize::try_from((y as i64 * s.w as i64 + x as i64) * 4).ok().and_then(|j| s.px.get(j..j + 3)) else { continue };
            let (b, g, r) = (p[0] as i32, p[1] as i32, p[2] as i32);
            // Twice as bright, to keep halves whole.
            let v = match tone {
                Tone::Gold | Tone::Cream if r > b + 40 => r + g,
                Tone::Pale if b > r + 35 && r > 60 && g > r + 12 => b * 2,
                Tone::Blue if b > r + 35 && r > 90 && g > r + 12 => b * 2,
                _ => 0,
            };
            best = best.max(v);
        }
    }
    best > 2 * match tone { Tone::Gold => 165, Tone::Cream => 125, Tone::Pale => 140, Tone::Blue => 180 }
}

/// The same for lines outside the build, where a wrong "lit" would say to
/// refund a point: nothing on a node or under the HUD is read, and a line needs
/// two clear points.
pub fn lit_strict(s: Shot, f: &Fit, lines: &[Vec<f32>], p: &Points, tone: Tone, bare: bool) -> Vec<bool> {
    const CELL: f64 = 64.;
    let (w, h) = (s.w as f64, s.h as f64);
    let k = h / REF;
    let (hud, head_y, orb_w, orb_y) = if bare { (f64::INFINITY, -1., -1., f64::INFINITY) } else { (1210. * k, 240. * k, 330. * k, 1080. * k) };
    let (cols, rows) = ((w / CELL).ceil() as i32 + 1, (h / CELL).ceil() as i32 + 1);
    let mut cells: Vec<Vec<(f64, f64, f64)>> = vec![vec![]; (cols * rows) as usize];
    let mut widest = 0f64;
    for i in 0..p.x.len() {
        let (x, y) = (p.x[i] as f64 * f.zoom + f.ox, p.y[i] as f64 * f.zoom + f.oy);
        if x < -CELL || y < -CELL || x > w + CELL || y > h + CELL { continue }
        // Notables' and keystones' frames reach well past their size.
        let r = p.r[i] as f64 * f.zoom * if p.r[i] >= 50. { 1.5 } else { 1.1 } + 3.;
        widest = widest.max(r);
        let cell = |v: f64, n: i32| ((v / CELL).floor() as i32).clamp(0, n - 1);
        cells[(cell(y, rows) * cols + cell(x, cols)) as usize].push((x, y, r));
    }
    let reach = (widest / CELL).ceil() as i32;
    let on_node = |x: i32, y: i32| {
        let (cx, cy) = (x / 64, y / 64);
        ((cy - reach).max(0)..=(cy + reach).min(rows - 1)).any(|gy| ((cx - reach).max(0)..=(cx + reach).min(cols - 1)).any(|gx| cells[(gy * cols + gx) as usize].iter().any(|c| (x as f64 - c.0).hypot(y as f64 - c.1) < c.2)))
    };
    lines.iter().map(|l| {
        let (lit, seen) = places(s, f, l).filter(|&(x, y)| {
            let (fx, fy) = (x as f64, y as f64);
            !(fy >= hud || fy < head_y && fx > w / 2. - 460. * k && fx < w / 2. + 460. * k || fy > orb_y && (fx < orb_w || fx > w - orb_w) || on_node(x, y))
        }).fold((0, 0), |(l, n), (x, y)| (l + lit_at(s, x, y, tone) as i32, n + 1));
        seen >= 2 && lit as f64 / seen as f64 >= 0.6
    }).collect()
}

/// What a picture of the atlas tree shows.
pub struct Picture { pub lit: Vec<bool>, pub extra: Vec<bool>, pub w: i32, pub h: i32, pub bare: bool }

/// A pasted or picked screenshot, whole or a snip, or the website's tree.
pub fn picture(shot: Shot, p: &Points, probes: &[Vec<f32>], extra: &[Vec<f32>]) -> Option<Picture> {
    // Nothing is in it, and what follows divides by its size.
    if shot.w < 2 || shot.h < 2 { return None }
    let (kind, snip) = (atlas(), atlas_snip());
    let mut tone = Tone::Blue;
    let mut px = Cow::Borrowed(shot.px);
    let (mut w, mut h) = (shot.w, shot.h);
    let larger = REF / h as f64;
    // Nodes in a small picture are a few pixels across: larger first, but not
    // past 8K by 4K.
    if h < 1100 && w as f64 * larger * REF <= 7680. * 4320. {
        let big = scaled(shot, larger);
        (px, w, h) = (Cow::Owned(big.0), big.1, big.2);
        // Its lines were shrunk with it: paler.
        tone = Tone::Pale;
    }
    let shot = Shot { px: &px, w, h };
    let mut found = fit_picture(shot, p, &kind, &snip);
    // The website draws the same tree on a grey page, with cream lines.
    let mut web = false;
    if found.is_none() {
        found = fit_picture(shot, p, &Kind { min_dark: 0., ..kind }, &Kind { min_dark: 0., ..snip });
        web = found.is_some();
    }
    let (fit, mut bare) = found?;
    bare |= web;
    let mut lines = lit_strict(shot, &fit, extra, p, if web { Tone::Cream } else { tone }, bare);
    if !web {
        // Dark around it passes for the game's; its lines tell.
        let cream = lit_strict(shot, &fit, extra, p, Tone::Cream, true);
        let count = |l: &[bool]| l.iter().filter(|l| **l).count();
        if count(&cream) >= 30 && count(&cream) > 3 * count(&lines) { (web, bare, lines) = (true, true, cream) }
    }
    let lit = if web { vec![false; probes.len()] } else { lit(shot, &fit, probes, tone) };
    Some(Picture { lit, extra: lines, w, h, bare })
}

const SIZES: [(i32, i32); 14] = [(1366, 768), (1600, 900), (1680, 1050), (1920, 1080), (1920, 1200), (2560, 1080), (2560, 1440), (2560, 1600), (2880, 1620), (3440, 1440), (3840, 1600), (3840, 2160), (5120, 1440), (5120, 2160)];
/// One the size of a screen is taken as whole, any other as a snip; then the
/// other way.
fn fit_picture(s: Shot, p: &Points, kind: &Kind, snip: &Kind) -> Option<(Fit, bool)> {
    // Snips of play screens fitted at 0.67 to 0.83, real ones 0.9 and up.
    let strict = |k: &Kind| Kind { min_hits: k.min_hits.max(0.88), ..k.clone() };
    let mut ways = [(true, strict(snip)), (false, strict(kind))];
    if SIZES.contains(&(s.w, s.h)) { ways.reverse() }
    ways.iter().find_map(|(bare, k)| Some((fit_on(&screen(s, *bare), p, None, k)?, *bare)))
}

fn scaled(s: Shot, f: f64) -> (Vec<u8>, i32, i32) {
    let (w, h) = (round(s.w as f64 * f) as i32, round(s.h as f64 * f) as i32);
    let between = |to: i32, n: i32| -> Vec<(usize, f64)> { (0..to).map(|d| { let v = ((d as f64 + 0.5) / f - 0.5).max(0.).min((n - 1) as f64); let a = (v.floor() as i32).min(n - 2); (a as usize, v - a as f64) }).collect() };
    let cols = between(w, s.w);
    let row = s.w as usize * 4;
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for (y0, ay) in between(h, s.h) {
        let (a, b) = (&s.px[y0 * row..][..row], &s.px[(y0 + 1) * row..][..row]);
        for (x0, ax) in &cols {
            for c in 0..4 {
                let i = x0 * 4 + c;
                let (top, foot) = (a[i] as f64 * (1. - ax) + a[i + 4] as f64 * ax, b[i] as f64 * (1. - ax) + b[i + 4] as f64 * ax);
                out.push((top * (1. - ay) + foot * ay) as u8);
            }
        }
    }
    (out, w, h)
}

/// Keeps the drawing over the tree while it's dragged past its edge, where the
/// game's stops and the mouse goes on. Where those are shows only after a drag,
/// so each is kept for the next (by zoom and window size). Ported from
/// main/src/woke/tree-drag.ts.
#[derive(Default)]
pub struct Drag { edges: std::collections::HashMap<(i64, i32, i32), [Option<f64>; 4]>, key: (i64, i32, i32), at: (f64, f64), from: Option<(f64, f64)>, travel: (f64, f64) }
impl Drag {
    pub fn fitted(&mut self, f: &Fit, w: i32, h: i32) {
        let key = (round(f.zoom * 100.) as i64, w, h);
        if let Some(from) = self.from.take() && key == self.key { self.learn(from, (f.ox, f.oy)) }
        (self.key, self.at, self.travel) = (key, (f.ox, f.oy), (0., 0.));
    }
    pub fn start(&mut self) { (self.from, self.travel) = (Some(self.at), (0., 0.)) }
    /// How far the drawing moves for the mouse's move.
    pub fn moved(&mut self, dx: f64, dy: f64) -> (f64, f64) {
        self.travel = (self.travel.0 + dx, self.travel.1 + dy);
        let e = self.edges.get(&self.key).copied().unwrap_or_default();
        let hold = |v: f64, lo: Option<f64>, hi: Option<f64>| if lo.is_some_and(|l| v < l) { lo.unwrap() } else if hi.is_some_and(|h| v > h) { hi.unwrap() } else { v };
        let was = self.at;
        self.at = (hold(was.0 + dx, e[0], e[1]), hold(was.1 + dy, e[2], e[3]));
        (self.at.0 - was.0, self.at.1 - was.1)
    }
    fn learn(&mut self, from: (f64, f64), at: (f64, f64)) {
        // It fell this far short of the mouse: it hit an edge.
        const STOPPED: f64 = 12.;
        let e = self.edges.entry(self.key).or_default();
        for (i, from, travel, at) in [(0, from.0, self.travel.0, at.0), (2, from.1, self.travel.1, at.1)] {
            let want = from + travel;
            if travel > 0. && want - at > STOPPED { e[i + 1] = Some(at) }
            if travel < 0. && at - want > STOPPED { e[i] = Some(at) }
            // Seen past a kept edge: that one was wrong.
            if e[i + 1].is_some_and(|m| at > m + STOPPED) { e[i + 1] = None }
            if e[i].is_some_and(|m| at < m - STOPPED) { e[i] = None }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_drag_stops_where_the_tree_did() {
        let fit = |ox| Fit { zoom: 0.234, ox, oy: 0., score: 5., hits: 1. };
        let mut d = Drag::default();
        d.fitted(&fit(0.), 2560, 1440);
        d.start();
        assert_eq!(d.moved(300., 0.), (300., 0.));
        d.fitted(&fit(100.), 2560, 1440);
        d.start();
        assert_eq!(d.moved(300., 5.), (0., 5.));
        assert_eq!(d.moved(-50., 0.), (-50., 0.));
        // Another window size has its own edges.
        d.fitted(&fit(100.), 1920, 1080);
        d.start();
        assert_eq!(d.moved(300., 0.), (300., 0.));
    }
}
