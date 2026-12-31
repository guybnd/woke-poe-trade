//! Reading a game tooltip: found by its blue mod text, then cut into one
//! enlarged picture per line, each read on its own. Ported from
//! main/src/woke/map-scan-vision.ts.
use crate::image::{HSV, Image, Line, Rect, resize, round, shrink};

const BLUE: u8 = 1;
const GREY: u8 = 2;
const RED: u8 = 4;

/// Which kinds of text each pixel could be, and how bright it is.
struct Masks { w: i32, h: i32, kind: Vec<u8>, value: Vec<u8> }

const fn full(h: i32, s: i32, v: i32) -> [u8; 3] { [((h * 255 * 2 + 360) / 720) as u8, ((s * 255 * 2 + 100) / 200) as u8, ((v * 255 * 2 + 100) / 200) as u8] }
fn within(p: [u8; 3], a: [u8; 3], b: [u8; 3]) -> bool { (0..3).all(|i| p[i] >= a[i] && p[i] <= b[i]) }

impl Masks {
    /// `pale`: the light blue of some implicit lines counts as mod text too.
    fn of(img: &Image, x0: i32, x1: i32, pale: bool, red: bool) -> Masks {
        let n = ((x1 - x0) * img.h) as usize;
        let (mut kind, mut value) = (Vec::with_capacity(n), Vec::with_capacity(n));
        // No text is darker than this.
        const DARKEST: u8 = full(0, 0, 42)[2];
        for y in 0..img.h {
            for p in &img.row(y)[x0 as usize..x1 as usize] {
                let p = [p[0], p[1], p[2]];
                let v = crate::image::most(p);
                value.push(v);
                if v < DARKEST { kind.push(0); continue }
                let c = HSV.of(p);
                let mut k = 0;
                // Magic blue (#8888FF), with room for soft edges; light blue (#B8DAF1).
                if within(c, full(222, 25, 55), full(258, 72, 100)) || pale && within(c, full(195, 14, 60), full(220, 40, 100)) { k |= BLUE }
                if within(c, full(0, 0, 42), full(360, 14, 100)) { k |= GREY }
                // "Corrupted" (#D20000).
                if red && within(c, full(0, 70, 45), full(10, 100, 100)) { k |= RED }
                kind.push(k);
            }
        }
        Masks { w: x1 - x0, h: img.h, kind, value }
    }
    #[inline(always)]
    fn is(&self, x: i32, y: i32, any: u8) -> bool { self.kind[(y * self.w + x) as usize] & any != 0 }
    fn row(&self, y: i32) -> &[u8] { &self.kind[(y * self.w) as usize..][..self.w as usize] }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Span { x0: i32, x1: i32, y0: i32, y1: i32 }
impl Span {
    fn w(&self) -> i32 { self.x1 - self.x0 + 1 }
    fn h(&self) -> i32 { self.y1 - self.y0 + 1 }
    fn middle(&self) -> f64 { (self.x0 + self.x1) as f64 / 2. }
}
fn around(lines: &[Span]) -> Span {
    Span { x0: lines.iter().map(|l| l.x0).min().unwrap(), x1: lines.iter().map(|l| l.x1).max().unwrap(), y0: lines[0].y0, y1: lines[lines.len() - 1].y1 }
}

/// Connected groups of a kind of pixel, letters and words of a line joined.
fn blobs(m: &Masks, any: u8, line_h: i32) -> Vec<(Span, i32)> {
    let join = round(line_h as f64 * 0.5).max(2);
    let mut parent: Vec<usize> = vec![];
    fn find(p: &mut [usize], mut i: usize) -> usize { while p[i] != i { p[i] = p[p[i]]; i = p[i] } i }
    let mut all: Vec<(Span, i32)> = vec![];
    let (mut prev, mut runs): (Vec<(i32, i32, usize)>, Vec<(i32, i32, usize)>) = (vec![], vec![]);
    for y in 0..m.h {
        runs.clear();
        let row = m.row(y);
        let mut x = 0;
        while let Some(n) = row[x..].iter().position(|k| k & any != 0) {
            x += n;
            let (x0, mut x1, mut ink, mut gap) = (x as i32, x as i32, 0, 0);
            while x < row.len() && gap <= join {
                if row[x] & any != 0 { x1 = x as i32; ink += 1; gap = 0 } else { gap += 1 }
                x += 1;
            }
            let mut id = None;
            for p in prev.iter().filter(|p| p.1 >= x0 && p.0 <= x1) {
                let a = find(&mut parent, p.2);
                match id { None => id = Some(a), Some(r) => { let b = find(&mut parent, r); if a != b { parent[b] = a } } }
            }
            let id = id.unwrap_or_else(|| { parent.push(parent.len()); all.push((Span { x0, x1, y0: y, y1: y }, 0)); parent.len() - 1 });
            let (s, n) = &mut all[id];
            (s.x0, s.x1, s.y1) = (s.x0.min(x0), s.x1.max(x1), y);
            *n += ink;
            runs.push((x0, x1, id));
        }
        std::mem::swap(&mut prev, &mut runs);
    }
    let mut at: Vec<Option<usize>> = vec![None; all.len()];
    let mut out: Vec<(Span, i32)> = vec![];
    for i in 0..all.len() {
        let root = find(&mut parent, i);
        let (b, n) = all[i];
        match at[root] {
            None => { at[root] = Some(out.len()); out.push((b, n)) }
            Some(k) => {
                let (s, sum) = &mut out[k];
                *s = Span { x0: s.x0.min(b.x0), x1: s.x1.max(b.x1), y0: s.y0.min(b.y0), y1: s.y1.max(b.y1) };
                *sum += n;
            }
        }
    }
    out
}

/// Blue lines above each other with one middle: a tooltip's mods. Blue
/// elsewhere on screen doesn't line up like that.
fn stacks(m: &Masks, line_h: i32) -> Vec<Vec<Span>> {
    let l = line_h as f64;
    let mut lines: Vec<Span> = blobs(m, BLUE, line_h).into_iter().filter(|(b, n)| {
        let (w, h) = (b.w() as f64, b.h() as f64);
        h >= l * 0.3 && h <= l * 1.4 && w >= l * 1.5 && *n as f64 >= w * h * 0.06
    }).map(|b| b.0).collect();
    lines.sort_by_key(|b| b.y0);
    // A gap leaves room for a separator, or a line hidden by a health bar.
    let off = (l * 0.6).max(3.);
    let mut out: Vec<Vec<Span>> = vec![];
    for b in lines {
        let mine = out.iter_mut().find(|s| {
            let last = s[s.len() - 1];
            let gap = b.y0 - last.y1;
            gap >= 0 && gap as f64 <= l * 2.5 && (last.middle() - b.middle()).abs() <= off
        });
        match mine { Some(s) => s.push(b), None => out.push(vec![b]) }
    }
    out
}

struct Layout {
    /// In reading order: property lines, then mods.
    lines: Vec<Span>,
    mods: Span,
    all: Span,
}

/// The tooltip around a stack of mods: the centred lines above them, and a red
/// one just below.
fn layout(stack: &[Span], m: &Masks, line_h: i32, red: bool) -> Option<Layout> {
    let l = line_h as f64;
    let mods = around(stack);
    let cx = (mods.x0 + mods.x1) as f64 / 2.;
    let half = ((mods.x1 - mods.x0) as f64 / 2.).max(l * 9.) + l;
    let (wx0, wx1) = (((cx - half).floor() as i32).max(0), ((cx + half).ceil() as i32).min(m.w - 1));
    let (top, bottom) = (round(mods.y0 as f64 - l * 14.).max(0), (m.h - 1).min(mods.y1 + 1));
    let mut bands: Vec<(i32, i32)> = vec![];
    let mut start = None;
    for y in top..=bottom + 1 {
        let on = y <= bottom && m.row(y)[wx0 as usize..=wx1 as usize].iter().filter(|k| **k & (BLUE | GREY) != 0).take(2).count() >= 2;
        match start {
            None if on => start = Some(y),
            Some(from) if !on => {
                let h = y - from;
                // Lines with no empty row between them are split evenly.
                let parts = round(h as f64 / (l * 1.05)).max(1);
                bands.extend((0..parts).map(|p| (from + h * p / parts, from + h * (p + 1) / parts - 1)));
                start = None;
            }
            _ => {}
        }
    }
    // Up from the mods, to the first big gap.
    let (mut lines, mut above) = (vec![], mods.y1 + 1);
    for &(y0, y1) in bands.iter().rev() {
        let h = (y1 - y0 + 1) as f64;
        if y1 < mods.y0 && (above - y1) as f64 > l * 3. { break }
        if h < l * 0.3 || h > l * 1.4 { continue }
        let Some((x0, x1)) = centred(m, BLUE | GREY, (y0, y1), cx, (wx0, wx1), line_h) else { continue };
        lines.push(Span { x0, x1, y0, y1 });
        above = y0;
    }
    // A lone line is as likely something else.
    if lines.len() < 2 { return None }
    lines.reverse();
    if red { lines.extend(red_below(m, &mods, cx, (wx0, wx1), line_h)) }
    let all = around(&lines);
    let all = Span { x0: all.x0.min(mods.x0), x1: all.x1.max(mods.x1), y0: all.y0.min(mods.y0), y1: all.y1.max(mods.y1) };
    Some(Layout { lines, mods, all })
}

fn red_below(m: &Masks, mods: &Span, cx: f64, (wx0, wx1): (i32, i32), line_h: i32) -> Option<Span> {
    let l = line_h as f64;
    let end = (m.h - 1).min(mods.y1 + round(l * 6.));
    let mut start = None;
    for y in mods.y1 + 1..=end + 1 {
        let on = y <= end && m.row(y)[wx0 as usize..=wx1 as usize].iter().filter(|k| **k & RED != 0).take(2).count() >= 2;
        match start {
            None if on => start = Some(y),
            Some(y0) if !on => {
                let h = (y - y0) as f64;
                if h >= l * 0.3 && h <= l * 1.4 && let Some((x0, x1)) = centred(m, RED, (y0, y - 1), cx, (wx0, wx1), line_h) { return Some(Span { x0, x1, y0, y1: y - 1 }) }
                start = None;
            }
            _ => {}
        }
    }
    None
}

/// How wide a line is, grown from the tooltip's middle across word gaps. None
/// when it isn't centred there, or is too short to be one.
fn centred(m: &Masks, any: u8, (y0, y1): (i32, i32), cx: f64, (wx0, wx1): (i32, i32), line_h: i32) -> Option<(i32, i32)> {
    let mut ink = vec![0u8; (wx1 - wx0 + 1) as usize];
    for y in y0..=y1 { for (i, k) in ink.iter_mut().zip(&m.row(y)[wx0 as usize..=wx1 as usize]) { *i |= k & any } }
    let most = round(line_h as f64 * 0.9);
    let c = round(cx) - wx0;
    let (mut x0, mut x1) = (-1, -1);
    let (mut x, mut gap) = (c, 0);
    while x >= 0 && gap <= most {
        if ink.get(x as usize).is_some_and(|i| *i != 0) { x0 = x; gap = 0; if x1 < 0 { x1 = x } } else { gap += 1 }
        x -= 1;
    }
    (x, gap) = (c, 0);
    while x < ink.len() as i32 && gap <= most {
        if ink[x as usize] != 0 { x1 = x1.max(x); gap = 0; if x0 < 0 { x0 = x } } else { gap += 1 }
        x += 1;
    }
    let l = line_h as f64;
    if x0 < 0 || ((x1 - x0) as f64) < l * 1.5 || ((x0 + x1) as f64 / 2. - c as f64).abs() > (l * 0.8).max(4.) { return None }
    Some((x0 + wx0, x1 + wx0))
}

/// Text is read best at about this height; the game draws it at 10 to 15.
pub const LINE_H: f64 = 34.;
const MAX_LINES: usize = 24;

fn cut(m: &Masks, any: u8, s: &Span, line_h: i32) -> Line {
    let pad = round(line_h as f64 / 4.).max(2);
    let (ox, oy) = ((s.x0 - pad).max(0), (s.y0 - 2).max(0));
    let (w, h) = (m.w.min(s.x1 + pad + 1) - ox, m.h.min(s.y1 + 3) - oy);
    let src: Vec<u8> = (oy..oy + h).flat_map(|y| (ox..ox + w).map(move |x| if m.is(x, y, any) { 255 - m.value[(y * m.w + x) as usize] } else { 255 })).collect();
    let scale = (LINE_H / s.h().max(1) as f64).clamp(1., 4.);
    let to = (round(w as f64 * scale), round(h as f64 * scale));
    Line { w: to.0, h: to.1, data: resize(&src, (w, h), to) }
}

/// A frame to look at, and what was made of the last ones.
pub struct Look<'a> {
    pub cursor: (i32, i32),
    /// Read what's found without waiting for a second frame to match.
    pub instant: bool,
    /// The picture's place in the game window, and the window's height.
    pub origin: (i32, i32),
    pub ref_h: i32,
    /// The whole picture, not only near the cursor.
    pub whole: bool,
    pub stable: Option<&'a str>,
    pub last_read: Option<&'a str>,
}
impl Look<'_> {
    /// Held still for a frame, and not read yet.
    pub fn reads(&self, sig: &str) -> bool { (self.instant || self.stable == Some(sig)) && self.last_read != Some(sig) }
}
/// A hovered tooltip: what tells it from another, and its lines when it's time
/// to read them.
pub struct Found { pub sig: String, pub at: Rect, pub lines: Option<Vec<(Line, Rect)>> }

fn line_h(ref_h: i32) -> i32 { round(ref_h as f64 * 0.0185) }

/// `essence`: a red "Corrupted" under the lines is read too.
pub fn hovered(img: &Image, look: &Look, essence: bool) -> Option<Found> {
    // Tooltips open left or right of what's hovered.
    let half = round(look.ref_h as f64 * 0.6);
    let x0 = if look.whole { 0 } else { (look.cursor.0 - half).min(img.w - 1).max(0) };
    let x1 = if look.whole { img.w } else { (look.cursor.0 + half).min(img.w).max(x0 + 1) };
    let m = Masks::of(img, x0, x1, true, essence);
    let scale = look.ref_h as f64 / 1080.;
    if m.kind.iter().filter(|k| **k & BLUE != 0).count() < round(scale * scale * 400.) as usize { return None }
    let line_h = line_h(look.ref_h);
    let l = line_h as f64;
    let (cx, cy) = (look.cursor.0 - x0, look.cursor.1);
    let mut best: Option<(f64, Vec<Span>)> = None;
    for s in stacks(&m, line_h) {
        let b = around(&s);
        let (dx, dy) = ((b.x0 - cx).max(cx - b.x1).max(0) as f64, (b.y0 - cy).max(cy - b.y1).max(0) as f64);
        // Beside or above what's hovered, not far from it.
        if dx > l * 25. || dy > l * 30. { continue }
        let score = s.len() as f64 - dx.hypot(dy) / (l * 4.);
        if best.as_ref().is_none_or(|(b, _)| score > *b) { best = Some((score, s)) }
    }
    let tip = layout(&best?.1, &m, line_h, essence)?;
    // A coarse picture of the mods: a reroll changes it, a moving cursor doesn't.
    let b = tip.mods;
    let small = shrink(|x, y| if m.is(b.x0 + x, b.y0 + y, BLUE) { 255 } else { 0 }, (b.w(), b.h()), (48, 24));
    let hash = small.iter().fold(0x811c9dc5u32, |h, v| (h ^ if *v > 40 { b'1' } else { b'0' } as u32).wrapping_mul(0x01000193));
    let sig = format!("{},{}:{}", round((look.origin.0 + x0 + b.x0) as f64 / 8.), round((look.origin.1 + b.y0) as f64 / 8.), base36(hash));
    let place = |s: &Span| Rect { x: x0 + s.x0, y: s.y0, w: s.w(), h: s.h() };
    let any = if essence { BLUE | GREY | RED } else { BLUE | GREY };
    let lines = look.reads(&sig).then(|| tip.lines.iter().take(MAX_LINES).map(|s| (cut(&m, any, s, line_h), place(s))).collect());
    Some(Found { at: place(&tip.all), sig, lines })
}
fn base36(mut n: u32) -> String {
    let mut out = vec![];
    loop {
        out.push(b"0123456789abcdefghijklmnopqrstuvwxyz"[(n % 36) as usize]);
        n /= 36;
        if n == 0 { out.reverse(); return String::from_utf8(out).unwrap() }
    }
}

/// Every tooltip on the picture, top to bottom: its lines, their places, and its middle.
pub struct Tip { pub lines: Vec<Line>, pub places: Vec<Rect>, pub at: (f64, f64) }
pub fn all(img: &Image) -> Vec<Tip> {
    let line_h = line_h(img.h);
    let m = Masks::of(img, 0, img.w, true, true);
    let mut found = stacks(&m, line_h);
    found.sort_by_key(|s| std::cmp::Reverse(s.len()));
    let mut tips: Vec<Layout> = vec![];
    for s in found {
        if tips.len() >= 12 { break }
        let Some(t) = layout(&s, &m, line_h, true) else { continue };
        let over = |o: &Layout| t.all.x0 <= o.all.x1 && t.all.x1 >= o.all.x0 && t.all.y0 <= o.all.y1 && t.all.y1 >= o.all.y0;
        if !tips.iter().any(over) { tips.push(t) }
    }
    tips.sort_by_key(|t| t.all.y0);
    tips.iter().map(|t| {
        let lines = || t.lines.iter().take(MAX_LINES);
        Tip {
            lines: lines().map(|l| cut(&m, BLUE | GREY | RED, l, line_h)).collect(),
            places: lines().map(|l| Rect { x: l.x0, y: l.y0, w: l.w(), h: l.h() }).collect(),
            at: (t.all.middle(), (t.all.y0 + t.all.y1) as f64 / 2.),
        }
    }).collect()
}

/// The numbered options of a passive that lets you pick one (PoE 2), top to bottom: each one's text and
/// place. They start below each other, equally far apart; a blue icon may stand before a text. None: there are none.
pub fn options(img: &Image) -> Option<Vec<(Line, Rect)>> {
    let line_h = line_h(img.h);
    let l = line_h as f64;
    let m = Masks::of(img, 0, img.w, false, false);
    let mut parts: Vec<Span> = blobs(&m, BLUE, line_h).into_iter().filter(|(b, _)| { let h = b.h() as f64; h >= l * 0.4 && h <= l * 1.4 && b.w() as f64 >= l * 0.6 }).map(|b| b.0).collect();
    parts.sort_by_key(|b| b.x0);
    // An icon parts a text's pieces.
    let mut lines: Vec<Span> = vec![];
    for b in parts {
        let level = |a: &Span| ((a.y0 + a.y1 - b.y0 - b.y1) as f64 / 2.).abs() <= l * 0.35;
        match lines.iter_mut().find(|a| level(a) && b.x0 as f64 - a.x1 as f64 <= l * 2.5) {
            Some(a) => *a = Span { x0: a.x0, x1: a.x1.max(b.x1), y0: a.y0.min(b.y0), y1: a.y1.max(b.y1) },
            None => lines.push(b),
        }
    }
    lines.retain(|b| b.w() as f64 >= l * 3. && b.h() as f64 <= l * 1.6);
    lines.sort_by_key(|b| b.y0);
    let mut runs: Vec<Vec<Span>> = vec![];
    for b in lines {
        let next = |a: &Span| (a.x0 - b.x0).abs() as f64 <= l * 1.6 && { let d = (b.y0 + b.y1 - a.y0 - a.y1) as f64 / 2.; d >= l * 1.6 && d <= l * 2.3 };
        match runs.iter_mut().find(|r| next(&r[r.len() - 1])) { Some(r) => r.push(b), None => runs.push(vec![b]) }
    }
    let best = runs.into_iter().rev().filter(|r| r.len() >= 3).max_by_key(|r| r.len())?;
    Some(best.iter().take(MAX_LINES).map(|s| (cut(&m, BLUE, s, line_h), Rect { x: s.x0, y: s.y0, w: s.w(), h: s.h() })).collect())
}

/// The game's own list of an area's mods: blue lines right-aligned against the
/// window's edge. `img` is that corner. None when it isn't open.
pub fn area_mods(img: &Image, ref_h: i32) -> Option<Vec<Line>> {
    let line_h = line_h(ref_h);
    let l = line_h as f64;
    let m = Masks::of(img, 0, img.w, false, false);
    let mut lines: Vec<Span> = vec![];
    for (b, n) in blobs(&m, BLUE, line_h) {
        let (w, h) = (b.w() as f64, b.h() as f64);
        if h < l * 0.3 || h > l * 2.6 || w < l * 1.5 || (n as f64) < w * h * 0.06 || (b.x1 as f64) < m.w as f64 - l * 0.6 { continue }
        if h <= l * 1.4 { lines.push(b); continue }
        // Two, joined by a letter that hangs down.
        let mid = round((b.y0 + b.y1) as f64 / 2.);
        lines.extend([Span { y1: mid - 1, ..b }, Span { y0: mid, ..b }]);
    }
    lines.sort_by_key(|b| b.y0);
    // A gap leaves room for a few lines under a tooltip.
    let off = (l * 0.6).max(3.);
    let mut runs: Vec<Vec<Span>> = vec![];
    for b in lines {
        match runs.last_mut().filter(|r| { let last = r[r.len() - 1]; (b.y0 - last.y1) as f64 <= l * 6. && ((b.x1 - last.x1).abs() as f64) <= off }) { Some(r) => r.push(b), None => runs.push(vec![b]) }
    }
    // The longest, and the first of those.
    let best = runs.into_iter().rev().filter(|r| r.len() >= 2).max_by_key(|r| r.len())?;
    Some(best.iter().take(MAX_LINES).map(|s| cut(&m, BLUE | GREY, s, line_h)).collect())
}
