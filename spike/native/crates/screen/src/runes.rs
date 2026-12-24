//! The Runeshape Combinations panel (PoE 2), from pixels alone: each row's
//! reward text, its rune boxes, which are gilded, and for each gilded one a
//! hash of its glyph and its colour. Ported from
//! main/src/woke/runeshape-vision.ts, itself a port of RuneTracker's
//! RuneIconFingerprinter: same numbers, so hashes match its rune-seed.json.
use crate::image::{Image, Rect, least, most, round as round_up};

const MIN_CELL: i32 = 24;
/// How much of the width the boxes can take.
const STRIP: f64 = 0.80;
/// Rows of gold or not this far apart still count as one frame.
const GOLD_GAP: i32 = 2;

/// C#'s Math.Round: a half goes to the even one.
fn round(v: f64) -> i32 { v.round_ties_even() as i32 }
fn median(v: impl Iterator<Item = i32>) -> i32 { let mut v: Vec<i32> = v.collect(); v.sort_unstable(); v[v.len() / 2] }

#[derive(Clone, Copy, Debug)]
pub struct Cell { pub rect: Rect, glyph: Rect, ring: f64, gilded: bool, unsure: bool }
#[derive(Clone, Debug)]
pub struct Key { pub cell: usize, pub rect: Rect, pub hash: u64, /** By 30 degrees; -1 for plain brown ink. */ pub hue: i32 }
pub struct Row { pub text: Rect, pub cells: Vec<Cell>, pub keys: Vec<Key> }

/// Where the panel is: it scales with the window's height, from its left edge.
pub fn region(w: i32, h: i32) -> Rect {
    let of = |n: i32| round_up(h as f64 * n as f64 / 1080.);
    let (x, y, pw, ph) = match h {
        900 => (43, 128, 414, 447),
        1440 => (69, 205, 663, 715),
        2160 => (104, 308, 994, 1072),
        _ => (of(52), of(154), of(497), of(536)),
    };
    let (x, y) = (x.min(w - 1).max(0), y.min(h - 1).max(0));
    Rect { x, y, w: pw.min(w - x).max(1), h: ph.min(h - y).max(1) }
}

fn hsv([b, g, r]: [u8; 3]) -> (f64, f64, f64) {
    let (r, g, b) = (r as f64 / 255., g as f64 / 255., b as f64 / 255.);
    let (max, min) = (r.max(g.max(b)), r.min(g.min(b)));
    let d = max - min;
    let hue = if d < 1e-9 { 0. } else if max == r { 60. * (((g - b) / d) % 6.) } else if max == g { 60. * ((b - r) / d + 2.) } else { 60. * ((r - g) / d + 4.) };
    (if hue < 0. { hue + 360. } else { hue }, if max < 1e-9 { 0. } else { d / max }, max)
}

/// What each pixel is, with running counts by column and row: the search for
/// the boxes asks about the same lines thousands of times.
struct Px<'a> { img: &'a Image, w: i32, h: i32, gold: Vec<bool>, dark: Vec<bool>, ink: Vec<bool>, ink_col: Vec<i32>, gold_col: Vec<i32>, gold_row: Vec<i32> }
impl Px<'_> {
    fn of(img: &Image) -> Px<'_> {
        let (w, h) = (img.w, img.h);
        let n = (w * h) as usize;
        let (mut gold, mut dark, mut ink) = (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n));
        for p in img.data.as_chunks::<4>().0 {
            let (hue, s, v) = hsv([p[0], p[1], p[2]]);
            ink.push(s > 0.28 || v < 0.35);
            gold.push((35. ..=58.).contains(&hue) && s > 0.35 && v > 0.35);
            dark.push(v < 0.25);
        }
        // Column x's counts sit together, from x * (h + 1).
        let by_col = |on: &[bool]| {
            let mut out = vec![0; (w * (h + 1)) as usize];
            for y in 0..h { for x in 0..w { let at = (x * (h + 1) + y) as usize; out[at + 1] = out[at] + on[(y * w + x) as usize] as i32 } }
            out
        };
        let mut gold_row = Vec::with_capacity(((w + 1) * h) as usize);
        for row in gold.chunks_exact(w as usize) { let mut n = 0; gold_row.push(0); gold_row.extend(row.iter().map(|g| { n += *g as i32; n })) }
        Px { img, w, h, ink_col: by_col(&ink), gold_col: by_col(&gold), gold_row, gold, dark, ink }
    }
    fn has(&self, on: &[bool], x: i32, y: i32) -> bool { x >= 0 && x < self.w && y >= 0 && y < self.h && on[(y * self.w + x) as usize] }
    fn column(&self, of: &[i32], x: i32, y0: i32, y1: i32) -> i32 {
        let (a, b) = (y0.max(0), y1.min(self.h - 1));
        if b < a || x < 0 || x >= self.w { return 0 }
        let base = x * (self.h + 1);
        of[(base + b + 1) as usize] - of[(base + a) as usize]
    }
    fn gold_in_row(&self, x0: i32, x1: i32, y: i32) -> i32 {
        let (a, b) = (x0.max(0), x1.min(self.w - 1));
        if b < a || y < 0 || y >= self.h { return 0 }
        let base = y * (self.w + 1);
        self.gold_row[(base + b + 1) as usize] - self.gold_row[(base + a) as usize]
    }
    fn strip(&self) -> i32 { ((self.w as f64 * STRIP) as i32).min(self.w).max(1) }

    /// How much of `outer` is gold, `inner` left out.
    fn gold_between(&self, outer: Rect, inner: Rect) -> f64 {
        let (mut all, mut gold) = (0, 0);
        for y in outer.y.max(0)..outer.bottom().min(self.h) {
            let mut count = |a: i32, b: i32| { let (a, b) = (a.max(0), b.min(self.w)); if b > a { all += b - a; gold += self.gold_in_row(a, b - 1, y) } };
            if y >= inner.y && y < inner.bottom() && inner.w > 0 { count(outer.x, inner.x); count(inner.right(), outer.right()) } else { count(outer.x, outer.right()) }
        }
        if all == 0 { 0. } else { gold as f64 / all as f64 }
    }

    fn cell(&self, left: i32, right: i32, top: i32, bottom: i32) -> Cell {
        // Out to its own gold frame, which sits a little outside a plain box.
        let h = bottom - top + 1;
        let reach = ((h as f64 * 0.2).ceil() as i32).max(1);
        let need = (h as f64 * 0.4).ceil() as i32;
        let col = |x: i32| self.column(&self.gold_col, x, top, bottom) >= need;
        let (x0, x1) = (while_gold(left, -1, reach, &col), while_gold(right, 1, reach, &col));
        let need = ((x1 - x0 + 1) as f64 * 0.4).ceil() as i32;
        let row = |y: i32| self.gold_in_row(x0, x1, y) >= need;
        let (y0, y1) = (while_gold(top, -1, reach, &row), while_gold(bottom, 1, reach, &row));
        let rect = Rect { x: x0, y: y0, w: x1 - x0 + 1, h: y1 - y0 + 1 };
        let side = rect.w.min(rect.h);
        let ring = ((side as f64 * 0.12) as i32).max(1);
        let ring = self.gold_between(rect, grown(rect, -ring));
        // Gold around it too: the game tints a hovered row.
        let gap = round(side as f64 * 0.09).max(2);
        let near = self.gold_between(grown(rect, gap + round(side as f64 * 0.13).max(2)), grown(rect, gap));
        let gilded = ring >= 0.15 && ring - near >= 0.15;
        Cell { rect, glyph: rect, ring, gilded, unsure: !gilded && ring >= 0.09 }
    }

    /// A band's boxes: from upright lines inked nearly all the way, paired left
    /// to right, up to the gap where the text starts.
    fn segment(&self, top: i32, bottom: i32) -> Vec<Cell> {
        let h = bottom - top + 1;
        if h < MIN_CELL || top < 0 || bottom >= self.h { return vec![] }
        let need = (h as f64 * 0.85).ceil() as i32;
        let mut runs: Vec<(i32, i32)> = vec![];
        for x in (0..self.strip()).filter(|x| self.column(&self.ink_col, *x, top, bottom) >= need) {
            match runs.last_mut() { Some(r) if x - r.1 <= 2 => r.1 = x, _ => runs.push((x, x)) }
        }
        let (min, max) = ((h as f64 * 0.85).ceil() as i32, (h as f64 * 1.35).floor() as i32);
        let (mut cells, mut k): (Vec<Cell>, usize) = (vec![], 0);
        while k < runs.len() {
            let left = runs[k].0;
            // One too near is a stroke of the glyph.
            let found = (k + 1..runs.len()).find(|j| runs[*j].1 - left + 1 >= min).filter(|j| runs[*j].1 - left < max);
            let Some(j) = found else { k += 1; continue };
            if let Some(last) = cells.last() && (left - (last.rect.right() - 1)) as f64 > h as f64 * 1.5 { break }
            let cell = self.cell(left, runs[j].1, top, bottom);
            cells.push(cell);
            // A gold frame's soft edge can show as a thin line just past it.
            k = j + 1;
            while k < runs.len() && runs[k].0 < cell.rect.right() + GOLD_GAP { k += 1 }
        }
        let mut cells = self.even(cells, top, bottom);
        place_glyphs(&mut cells, top, h);
        cells
    }

    /// A row's boxes are the same and evenly spaced: ones that don't fit are
    /// measured again in their place, and missing ones filled in.
    fn even(&self, cells: Vec<Cell>, top: i32, bottom: i32) -> Vec<Cell> {
        if cells.len() < 3 { return cells }
        let left = |c: &Cell| c.rect.x;
        let gaps: Vec<i32> = cells.windows(2).map(|c| left(&c[1]) - left(&c[0])).filter(|g| *g > 0).collect();
        if gaps.is_empty() { return cells }
        let pitch = median(gaps.into_iter());
        if pitch < MIN_CELL { return cells }
        let slots: Vec<i32> = cells.iter().map(|c| round((left(c) - left(&cells[0])) as f64 / pitch as f64)).collect();
        let origin = median(cells.iter().zip(&slots).map(|(c, s)| left(c) - s * pitch));
        // A gilded one is wider by its frame.
        let plain: Vec<i32> = cells.iter().filter(|c| !c.gilded).map(|c| c.rect.w).collect();
        let width = if plain.is_empty() { median(cells.iter().map(|c| c.rect.w)) } else { median(plain.into_iter()) };
        if width < MIN_CELL { return cells }
        let k = (width as f64 / 45.).max(1.);
        let mut out = vec![];
        for slot in slots[0]..=slots[slots.len() - 1] {
            let x = origin + slot * pitch;
            let mut here = cells.iter().zip(&slots).filter(|(_, s)| **s == slot).map(|(c, _)| c);
            if let (Some(c), None) = (here.next(), here.next()) {
                let off = ((c.rect.x + c.rect.w / 2) - (x + width / 2)).abs() as f64;
                let extra = (c.rect.w - width) as f64;
                if off <= 5. * k && extra >= -4. * k && extra <= 10. * k { out.push(*c); continue }
            }
            if x < 0 || x + width > self.w { continue }
            out.push(self.cell(x, x + width - 1, top, bottom));
        }
        if out.len() >= cells.len() { out } else { cells }
    }

    /// Where a row's boxes are, near its text.
    fn cells(&self, from: i32, to: i32, row: (i32, i32)) -> Vec<Cell> {
        let (y, h) = row;
        if h <= 0 { return vec![] }
        let tall = round(h as f64 * 1.9);
        let top = from.max(0).max(y - round(h as f64 * 3.));
        let bottom = self.h.min(to).min(y + round(h as f64 * 2.));
        if bottom - top < MIN_CELL { return vec![] }
        let middle = y + h / 2;
        let mut best = (0., None);
        for scale in [1., 0.92, 1.08, 0.85, 1.15] {
            let tall = round(tall as f64 * scale);
            if tall < MIN_CELL { continue }
            for t in top..=bottom - tall {
                let b = t + tall - 1;
                // A neighbour's boxes look as good: this row's own win.
                let Some(score) = self.score(t, b) else { continue };
                let score = score - (((t + b) / 2 - middle).abs() * 400) as f64;
                if score > best.0 { best = (score, Some((t, b))) }
            }
        }
        match best.1 { Some((t, b)) => { let (t, b) = self.square(t, b); self.segment(t, b) } None => self.by_ink(top, bottom, tall).map(|(t, b)| self.segment(t, b)).unwrap_or_default() }
    }
    /// How many boxes a band has, then the dark line at their foot, then how
    /// far gilded stands from plain, then how square they are.
    fn score(&self, top: i32, bottom: i32) -> Option<f64> {
        let cells = self.segment(top, bottom);
        if cells.len() < 2 { return None }
        let mut widths: Vec<i32> = cells.iter().filter(|c| !c.gilded).map(|c| c.rect.w).collect();
        if widths.is_empty() { widths = cells.iter().map(|c| c.rect.w).collect() }
        let spread = widths.iter().max().unwrap() - widths.iter().min().unwrap();
        let skew: i32 = widths.iter().map(|w| (w - (bottom - top + 1)).abs()).sum();
        let mut rings: Vec<f64> = cells.iter().map(|c| c.ring).collect();
        rings.sort_by(|a, b| b.total_cmp(a));
        let apart = rings.windows(2).map(|r| r[0] - r[1]).fold(0., f64::max);
        Some(cells.len() as f64 * 100_000. + (self.foot(&cells, bottom) * 40_000.).trunc() + (apart * 20_000.).trunc() - spread as f64 * 200. - skew as f64 * 20.)
    }
    /// Dark under the boxes and not between them.
    fn foot(&self, cells: &[Cell], y: i32) -> f64 {
        let dark = |a: i32, b: i32| { let (a, b) = (a.max(0), b.min(self.w)); ((b - a).max(0), (a..b).filter(|x| self.has(&self.dark, *x, y)).count() as i32) };
        let add = |p: (i32, i32), q: (i32, i32)| (p.0 + q.0, p.1 + q.1);
        let inside = cells.iter().map(|c| { let m = round(c.rect.w as f64 * (1. - 0.7) / 2.); dark(c.rect.x + m, c.rect.right() - m) }).fold((0, 0), add);
        let gaps = cells.windows(2).map(|c| dark(c[0].rect.right(), c[1].rect.x)).fold((0, 0), add);
        if inside.0 == 0 { return 0. }
        let gap = if gaps.0 == 0 { 0. } else { gaps.1 as f64 / gaps.0 as f64 };
        inside.1 as f64 / inside.0 as f64 * (1. - gap)
    }
    /// Boxes are square: the band as tall as its plain ones are wide.
    fn square(&self, top: i32, bottom: i32) -> (i32, i32) {
        let mut widths: Vec<i32> = self.segment(top, bottom).iter().filter(|c| !c.gilded).map(|c| c.rect.w).collect();
        if widths.len() < 2 { return (top, bottom) }
        widths.sort_unstable();
        let (w, h) = (widths[(widths.len() - 1) / 2], bottom - top + 1);
        if w < MIN_CELL || (w - h).abs() > round(h as f64 * 0.25) { return (top, bottom) }
        ((bottom - w + 1).max(0), bottom)
    }
    /// A rough band, where no placement gives boxes.
    fn by_ink(&self, from: i32, to: i32, tall: i32) -> Option<(i32, i32)> {
        if to - from < MIN_CELL || tall <= 0 { return None }
        let min = (MIN_CELL / 2).max((tall as f64 * 0.6) as i32);
        let max = (tall as f64 * 1.35).ceil() as i32;
        let mut found: Vec<(i32, i32, i32)> = vec![];
        for x in 0..self.strip() {
            let mut start = None;
            for y in from..=to {
                if y < to && self.has(&self.ink, x, y) { start.get_or_insert(y); continue }
                if let Some(s) = start.take() && (min..=max).contains(&(y - s)) { found.push((x, s, y - 1)) }
            }
        }
        if found.len() < 4 { return None }
        let (top, bottom) = (median(found.iter().map(|f| f.1)), median(found.iter().map(|f| f.2)));
        let h = bottom - top + 1;
        if h < MIN_CELL { return None }
        found.retain(|f| (f.2.min(bottom) - f.1.max(top) + 1) as f64 >= 0.8 * h as f64);
        if found.len() < 4 { return None }
        let (top, mut bottom) = (median(found.iter().map(|f| f.1)), median(found.iter().map(|f| f.2)));
        // Shadow under wide rows is as dark as ink: up to the line at their foot.
        let mut cols: Vec<i32> = found.iter().map(|f| f.0).collect();
        cols.dedup();
        let need = (cols.len() as f64 * 0.5).ceil() as usize;
        if let Some(y) = (top + min - 1..=bottom).rev().find(|y| cols.iter().filter(|x| self.has(&self.dark, **x, *y)).count() >= need) { bottom = y }
        (bottom - top + 1 >= MIN_CELL).then_some((top, bottom))
    }

    fn keys(&self, cells: &[Cell]) -> Vec<Key> {
        cells.iter().enumerate().filter(|(_, c)| c.rect.w >= MIN_CELL && c.rect.h >= MIN_CELL && c.gilded && !c.unsure).map(|(i, c)| {
            let at = self.plate(c.rect).unwrap_or_else(|| inset(c.glyph, 0.2));
            Key { cell: i, rect: c.rect, hash: hash(&self.sprite(at, 32)), hue: hue(&self.sprite(at, 64)) }
        }).collect()
    }
    /// The dark plate inside a gold frame, from the outside in: a yellow glyph
    /// would stop a search from the middle.
    fn plate(&self, c: Rect) -> Option<Rect> {
        let part = |n: i32, k: f64, least: i32| round(n as f64 * k).max(least);
        let (bw, bh) = (part(c.w, 0.5, 1), part(c.h, 0.5, 1));
        let (bx, by) = (c.x + (c.w - bw) / 2, c.y + (c.h - bh) / 2);
        let (need_v, need_h) = (part(bh, 0.5, 1), part(bw, 0.5, 1));
        let col = |x: i32| self.column(&self.gold_col, x, by, by + bh - 1) >= need_v;
        let row = |y: i32| self.gold_in_row(bx, bx + bw - 1, y) >= need_h;
        let (rx, ry, ox, oy) = (part(c.w, 0.35, 2), part(c.h, 0.35, 2), part(c.w, 0.12, 1), part(c.h, 0.12, 1));
        let left = edge(c.x, 1, rx, ox, &col)?;
        let right = edge(c.right() - 1, -1, rx, ox, &col)?;
        let w = right - left + 1;
        let fits = |n: i32, of: i32| (0.35..=0.98).contains(&(n as f64 / of as f64));
        if w < 2 || !fits(w, c.w) { return None }
        // It's square, so an edge that's cut off comes from its width.
        let (y, h) = match (edge(c.y, 1, ry, oy, &row), edge(c.bottom() - 1, -1, ry, oy, &row)) {
            (None, None) => return None,
            (Some(t), Some(b)) if { let (h, skew) = (b - t + 1, w as f64 / (b - t + 1) as f64); fits(h, c.h) && skew <= 1.3 && skew >= 1. / 1.3 } => (t, b - t + 1),
            (_, Some(b)) => (b - w + 1, w),
            (Some(t), None) => (t, w),
        };
        let side = w.min(h);
        let r = inset(Rect { x: left + w / 2 - side / 2, y: y + h / 2 - side / 2, w: side, h: side }, 0.06);
        (r.w >= 2 && r.h >= 2).then_some(r)
    }
    /// That part averaged down to `to` by `to` pixels.
    fn sprite(&self, c: Rect, to: i32) -> Vec<[u8; 3]> {
        let (x, y) = (c.x.max(0), c.y.max(0));
        let w = (self.w - x).min(c.w);
        (0..to * to).map(|i| {
            let (dx, dy) = (i % to, i / to);
            let part = |from: i32, d: i32, n: i32| { let a = from + d * n / to; (a, (from + (d + 1) * n / to).max(a + 1)) };
            let ((x0, x1), (y0, y1)) = (part(x, dx, w), part(y, dy, c.h));
            let (mut sum, mut n) = ([0i32; 3], 0);
            for y in y0.max(0)..y1.min(self.h) { for x in x0.max(0)..x1.min(self.w) { let p = self.img.at(x, y); for k in 0..3 { sum[k] += p[k] as i32 } n += 1 } }
            if n == 0 { [0; 3] } else { sum.map(|s| (s / n) as u8) }
        }).collect()
    }
}

fn grown(r: Rect, by: i32) -> Rect { Rect { x: r.x - by, y: r.y - by, w: r.w + 2 * by, h: r.h + 2 * by } }
fn inset(r: Rect, part: f64) -> Rect {
    let (dx, dy) = (round(r.w as f64 * part), round(r.h as f64 * part));
    Rect { x: r.x + dx, y: r.y + dy, w: (r.w - 2 * dx).max(1), h: (r.h - 2 * dy).max(1) }
}
fn while_gold(start: i32, step: i32, reach: i32, gold: &dyn Fn(i32) -> bool) -> i32 {
    let (mut last, mut misses) = (start, 0);
    for i in 1..=reach {
        if gold(start + step * i) { last = start + step * i; misses = 0 } else { misses += 1; if misses >= GOLD_GAP { break } }
    }
    last
}
/// The first line past the frame on one side: found inwards, or just outside.
fn edge(start: i32, step: i32, reach: i32, out: i32, gold: &dyn Fn(i32) -> bool) -> Option<i32> {
    let seek = |start: i32, step: i32, reach: i32| (0..=reach).map(|i| start + step * i).find(|p| gold(*p));
    let mut at = seek(start, step, reach).or_else(|| seek(start - step, -step, out))?;
    let (mut last, mut misses) = (at, 0);
    for _ in 0..reach + out {
        at += step;
        if gold(at) { last = at; misses = 0 } else { misses += 1; if misses >= GOLD_GAP { return Some(last + step) } }
    }
    // Gold all the way is no frame.
    None
}
/// A gilded box's glyph sits in its place in the row: one step from the nearest
/// plain one, or centred in its own frame.
fn place_glyphs(cells: &mut [Cell], top: i32, h: i32) {
    let plain: Vec<(usize, i32)> = cells.iter().enumerate().filter(|(_, c)| !c.gilded && !c.unsure).map(|(i, c)| (i, c.rect.right())).collect();
    let steps: Vec<i32> = plain.windows(2).filter(|p| p[1].1 > p[0].1).map(|p| (p[1].1 - p[0].1) / (p[1].0 - p[0].0) as i32).collect();
    let pitch = if steps.is_empty() { 0 } else { median(steps.into_iter()) };
    for (i, c) in cells.iter_mut().enumerate().filter(|(_, c)| c.gilded || c.unsure) {
        let near = if pitch > 0 { plain.iter().rfind(|p| p.0 < i).or_else(|| plain.iter().find(|p| p.0 > i)) } else { None };
        let right = near.map_or(c.rect.x + (c.rect.w + h) / 2, |p| p.1 + pitch * (i as i32 - p.0 as i32));
        c.glyph = Rect { x: right - h, y: top, w: h, h };
    }
}

fn grey([b, g, r]: [u8; 3]) -> i32 { (77 * r as i32 + 150 * g as i32 + 29 * b as i32) >> 8 }
/// 8 by 8: whether each pixel is darker than the one right of it.
fn hash(sprite: &[[u8; 3]]) -> u64 {
    let small: Vec<i32> = (0..72).map(|i| {
        let (dx, dy) = (i % 9, i / 9);
        let (x0, x1) = (dx * 32 / 9, ((dx + 1) * 32 / 9).max(dx * 32 / 9 + 1));
        let sum: i32 = (dy * 4..dy * 4 + 4).flat_map(|y| (x0..x1).map(move |x| (x, y))).map(|(x, y)| grey(sprite[y * 32 + x])).sum();
        sum / ((x1 - x0) * 4) as i32
    }).collect();
    (0..64).filter(|b| small[b / 8 * 9 + b % 8] < small[b / 8 * 9 + b % 8 + 1]).fold(0, |h, b| h | 1 << b)
}
/// The commonest colour among its bright pixels. Brown ink doesn't count, or
/// every rune would be gold.
fn hue(sprite: &[[u8; 3]]) -> i32 {
    let mut counts = [0; 12];
    for y in 3..61 {
        for x in 3..61 {
            let (h, s, v) = hsv(sprite[y * 64 + x]);
            if s >= 0.35 && v >= 0.45 { counts[(h / 30.) as usize % 12] += 1 }
        }
    }
    let most = *counts.iter().max().unwrap();
    if most >= 41 { counts.iter().position(|c| *c == most).unwrap() as i32 } else { -1 }
}

/// The panel with only its text left, and the rows that is on.
struct Text { rows: Vec<(i32, i32)>, on: Vec<bool>, x0: i32, x1: i32 }

fn text(img: &Image) -> Text {
    let (w, h) = (img.w, img.h);
    let n = (w * h) as usize;
    // Near black, and 6 pixels around it; the rest is white. Larger panels
    // show more of the runes' art, so less counts as black there.
    let limit = if w >= 600 { 13 } else { 15 };
    let px = img.data.as_chunks::<4>().0;
    let near = |on: &dyn Fn(i32) -> bool, len: i32, set: &mut dyn FnMut(i32)| {
        let mut done = 0;
        for i in (0..len).filter(|i| on(*i)) { for k in (i - 6).max(done)..=(i + 6).min(len - 1) { set(k) } done = (i + 7).min(len) }
    };
    let (mut wide, mut keep) = (vec![false; n], vec![false; n]);
    for y in 0..h { near(&|x| most([px[(y * w + x) as usize][0], px[(y * w + x) as usize][1], px[(y * w + x) as usize][2]]) <= limit, w, &mut |x| wide[(y * w + x) as usize] = true) }
    for x in 0..w { near(&|y| wide[(y * w + x) as usize], h, &mut |y| keep[(y * w + x) as usize] = true) }
    let rgb: Vec<[u8; 3]> = px.iter().zip(&keep).map(|(p, k)| if *k && !(p[2] > 200 && p[1] > 200 && p[0] < 100) { [p[0], p[1], p[2]] } else { [255; 3] }).collect();
    let gray: Vec<i32> = rgb.iter().map(|p| grey(*p)).collect();

    // Darker than what's around it, and of the text's colour.
    let radius = (w.min(h) / 40).clamp(4, 10);
    let iw = (w + 1) as usize;
    let mut sums = vec![0i32; iw * (h + 1) as usize];
    for y in 0..h as usize { let mut row = 0; for x in 0..w as usize { row += gray[y * w as usize + x]; sums[(y + 1) * iw + x + 1] = sums[y * iw + x + 1] + row } }
    let mut on = vec![false; n];
    for y in 0..h {
        let (y0, y1) = ((y - radius).max(0) as usize, ((y + radius).min(h - 1) + 1) as usize);
        for x in 0..w {
            let p = (y * w + x) as usize;
            if !keep[p] { continue }
            let (x0, x1) = ((x - radius).max(0) as usize, ((x + radius).min(w - 1) + 1) as usize);
            let sum = sums[y1 * iw + x1] - sums[y1 * iw + x0] - sums[y0 * iw + x1] + sums[y0 * iw + x0];
            on[p] = gray[p] + 7 < sum / ((x1 - x0) * (y1 - y0)) as i32 && text_colour(rgb[p]);
        }
    }
    // A lone one is noise.
    let was = on.clone();
    for y in 1..h - 1 { for x in 1..w - 1 {
        let p = (y * w + x) as usize;
        if was[p] && (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (p as i32 + dy * w + dx) as usize)).filter(|q| was[*q]).count() == 1 { on[p] = false }
    } }
    if on.iter().filter(|o| **o).count() as f64 / n as f64 > 0.97 { on = gray.iter().map(|g| *g < 128).collect() }

    // To what's on it, where that saves a fifth.
    let at: Vec<(i32, i32)> = on.iter().enumerate().filter(|(_, o)| **o).map(|(i, _)| (i as i32 % w, i as i32 / w)).collect();
    let mut r = Rect { x: 0, y: 0, w, h };
    if let (Some(x0), Some(x1)) = (at.iter().map(|p| p.0).min(), at.iter().map(|p| p.0).max()) {
        let (x0, x1, y0, y1) = ((x0 - 4).max(0), (x1 + 4).min(w - 1), (at[0].1 - 4).max(0), (at[at.len() - 1].1 + 4).min(h - 1));
        if (((x1 - x0 + 1) * (y1 - y0 + 1)) as f64) < (w * h) as f64 * 0.8 {
            // Text never starts in the left third.
            let x = x0.max((w as f64 * 0.3) as i32);
            r = Rect { x, y: y0, w: (x1 + 1 - x).max(1), h: y1 - y0 + 1 };
        }
    }
    let least_ink = ((r.w as f64 * 0.03) as i32).max(2) as usize;
    let mut bands: Vec<(i32, i32)> = vec![];
    let mut start = None;
    for y in 0..=r.h {
        let full = y < r.h && { let from = ((r.y + y) * w + r.x) as usize; on[from..(from + r.w as usize).min(n)].iter().filter(|o| **o).count() >= least_ink };
        if full { start.get_or_insert(y); continue }
        if let Some(s) = start.take() && y - s >= 4 { match bands.last_mut() { Some(b) if s - b.1 <= 10 => b.1 = y - 1, _ => bands.push((s, y - 1)) } }
    }
    // Room for letters that reach up or hang down.
    let rows = bands.into_iter().map(|(s, e)| { let (a, b) = ((s - 4).max(0), (e + 4).min(r.h - 1)); (r.y + a, b - a + 1) }).collect();
    Text { rows, on, x0: r.x, x1: r.right() }
}
fn text_colour(p: [u8; 3]) -> bool {
    let [b, g, r] = p.map(i32::from);
    if (299 * r + 587 * g + 114 * b) / 1000 > 145 { return false }
    let (dr, dg, db) = (r - 50, g - 42, b - 34);
    dr * dr + dg * dg + db * db <= 47 * 47 || most(p) - least(p) <= 29
}

pub fn rows(img: &Image) -> Vec<Row> {
    let text = text(img);
    if text.rows.is_empty() { return vec![] }
    let px = Px::of(img);
    let one = |i: usize| {
        let row = text.rows[i];
        let from = if i == 0 { 0 } else { text.rows[i - 1].0 + text.rows[i - 1].1 };
        let to = text.rows.get(i + 1).map_or(img.h, |r| r.0);
        let cells = px.cells(from, to, row);
        Row { text: text_box(&text, img.w, row, &cells), keys: px.keys(&cells), cells }
    };
    // Each row is searched on its own.
    std::thread::scope(|s| {
        let hands = std::thread::available_parallelism().map_or(1, |n| n.get()).min(4).min(text.rows.len());
        let one = &one;
        let count = text.rows.len();
        let others: Vec<_> = (1..hands).map(|h| s.spawn(move || (h..count).step_by(hands).map(|i| (i, one(i))).collect::<Vec<_>>())).collect();
        let mut all: Vec<(usize, Row)> = (0..count).step_by(hands).map(|i| (i, one(i))).collect();
        for o in others { all.extend(o.join().unwrap_or_default()) }
        all.sort_by_key(|r| r.0);
        all.into_iter().map(|r| r.1).collect()
    })
}
/// How far a row's text reaches: right of its boxes, or the line under them.
fn text_box(t: &Text, w: i32, (y, h): (i32, i32), cells: &[Cell]) -> Rect {
    let mut from = t.x0;
    if let Some(c) = cells.last() && c.rect.y < y + h && c.rect.bottom() > y { from = from.max(c.rect.right()) }
    let has = |x: &i32| (y..y + h).any(|y| t.on[(y * w + *x) as usize]);
    let (Some(a), Some(b)) = ((from..t.x1).find(has), (from..t.x1).rev().find(has)) else { return Rect { x: from, y, w: (t.x1 - from).max(1), h } };
    let (a, b) = ((a - 4).max(from), (b + 4).min(t.x1 - 1));
    Rect { x: a, y, w: b - a + 1, h }
}
