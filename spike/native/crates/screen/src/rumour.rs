//! The Uncharted Waters list and a charted island's tooltip (PoE 2), found by
//! their look. Ported from main/src/woke/rumour-vision.ts.
use crate::image::{Image, Line, Rect, least, most, round};
use crate::tooltip::LINE_H;
use std::sync::LazyLock;

/// Reads lines, several at once.
pub type Read<'a> = &'a dyn Fn(&[Line]) -> Vec<String>;
fn one(read: Read, l: Line) -> String { read(&[l]).pop().unwrap_or_default() }

/// The button's letters: near white, no colour.
fn letter(p: [u8; 3]) -> bool { let v = most(p) as i32; v >= 199 && 10 * (v - least(p) as i32) <= v }
fn parchment(p: [u8; 3]) -> bool { let v = most(p) as i32; (108..=219).contains(&v) && 5 * (v - least(p) as i32) <= v }
fn ink(p: [u8; 3]) -> bool { most(p) <= 91 }
fn blue(p: [u8; 3]) -> bool {
    let [b, g, r] = p;
    let v = most(p) as i32;
    v >= 128 && 4 * (v - least(p) as i32) >= v && b as i32 == v && r < b && b as i32 - g as i32 > 25
}
fn bright(p: [u8; 3]) -> bool { most(p) >= 105 && !blue(p) }

/// The panel: its button, the parchment under it, and each rumour's ink.
pub struct Panel { pub header: Rect, pub body: Rect, pub lines: Vec<Rect> }

/// Bands of rows with one long line of letters across them.
fn headers(img: &Image, h: f64) -> Vec<Rect> {
    let (min_w, max_w, gap) = (h * 0.08, h * 0.4, round(h * 0.03).max(2));
    struct Band { y0: i32, y1: i32, x0: i32, x1: i32 }
    let mut out = vec![];
    let mut band: Option<Band> = None;
    let close = |b: Option<Band>, out: &mut Vec<Rect>| {
        if let Some(b) = b { let t = (b.y1 - b.y0 + 1) as f64; if t >= h * 0.008 && t <= h * 0.05 { out.push(Rect { x: b.x0, y: b.y0, w: b.x1 - b.x0 + 1, h: b.y1 - b.y0 + 1 }) } }
    };
    for y in 0..img.h {
        let (mut best, mut start, mut last) = ((0, -1), -1, -1);
        for (x, p) in img.row(y).iter().enumerate() {
            if !letter([p[0], p[1], p[2]]) { continue }
            let x = x as i32;
            if start < 0 || x - last > gap + 1 { start = x }
            last = x;
            if last - start > best.1 - best.0 { best = (start, last) }
        }
        let w = (best.1 - best.0 + 1) as f64;
        let ok = w >= min_w && w <= max_w;
        match &mut band {
            Some(b) if ok && y - b.y1 <= 2 && best.0 < b.x1 && best.1 > b.x0 => (b.y1, b.x0, b.x1) = (y, b.x0.min(best.0), b.x1.max(best.1)),
            b if ok => { close(b.take(), &mut out); *b = Some(Band { y0: y, y1: y, x0: best.0, x1: best.1 }) }
            Some(b) if y - b.y1 > 2 => close(band.take(), &mut out),
            _ => {}
        }
    }
    close(band, &mut out);
    out
}

fn under(img: &Image, header: Rect, h: f64) -> Option<Panel> {
    let (cx, half) = (header.middle(), header.w as f64 * 1.3);
    let (x0, x1) = (round(cx - half).max(0), round(cx + half).min(img.w));
    // Past the button, down to the dark foot. The sea around it is as dark as
    // ink, so only parchment counts.
    let top = (img.h - 1).min(header.bottom() + round(header.h as f64 * 0.8));
    let (mut bottom, mut misses) = (top, 0);
    for y in top..img.h {
        let n = img.row(y)[x0 as usize..x1 as usize].iter().filter(|p| parchment([p[0], p[1], p[2]])).count();
        if n as f64 / (x1 - x0) as f64 >= 0.45 { bottom = y; misses = 0 } else { misses += 1; if misses > round(h * 0.012).max(3) { break } }
    }
    if ((bottom - top) as f64) < h * 0.04 { return None }
    let side = |x: &i32| (top..=bottom).filter(|y| parchment(img.at(*x, *y))).count() as f64 / (bottom - top + 1) as f64 >= 0.5;
    let left = (x0..x1).find(side)?;
    let right = (x0..x1).rev().find(side)?;
    if right - left < header.w { return None }
    let body = Rect { x: left, y: top, w: right - left + 1, h: bottom - top + 1 };
    // The frame's edges are dark too.
    let inset = round(body.w as f64 * 0.06);
    let (ix0, ix1) = (body.x + inset, body.right() - inset);
    let min = round((ix1 - ix0) as f64 * 0.008).max(3);
    let gap = round(h * 0.004).max(1);
    let lines: Vec<Rect> = bands((body.y, body.bottom()), (ix0, ix1), min, gap, |x, y| ink(img.at(x, y))).into_iter().filter(|(a, b)| (b - a + 1) as f64 >= h * 0.012).filter_map(|(a, b)| {
        let has = |x: &i32| (a..=b).any(|y| ink(img.at(*x, y)));
        let (l, r) = ((ix0..ix1).find(has)?, (ix0..ix1).rev().find(has)?);
        (r > l).then_some(Rect { x: l, y: a, w: r - l + 1, h: b - a + 1 })
    }).collect();
    (!lines.is_empty() && lines.len() <= 5).then_some(Panel { header, body, lines })
}

/// Everything that looks like the list. Its button is read to be sure.
pub fn panel(img: &Image, ref_h: i32) -> Option<Panel> { headers(img, ref_h as f64).into_iter().find_map(|r| under(img, r, ref_h as f64)) }

/// The rumours, or None when the button doesn't say Island Rumours.
pub fn rumours(img: &Image, p: &Panel, read: Read) -> Option<Vec<String>> {
    let said: String = one(read, line(img, p.header, true)).to_lowercase().chars().filter(char::is_ascii_lowercase).collect();
    if !said.starts_with("isla") && !said.contains("rumour") && !said.contains("rumor") { return None }
    Some(read(&p.lines.iter().map(|r| line(img, *r, false)).collect::<Vec<_>>()))
}

/// Part of a picture as a line to read: dark on white, stretched to full
/// contrast, at the height that's read best. `light`: the text is.
pub fn line(img: &Image, r: Rect, light: bool) -> Line {
    let pad = round(r.h as f64 / 4.).max(2);
    let (ox, oy) = ((r.x - pad).max(0), (r.y - 2).max(0));
    let (w, h) = (img.w.min(r.right() + pad) - ox, img.h.min(r.bottom() + 2) - oy);
    let scale = (LINE_H / r.h.max(1) as f64).clamp(1., 4.);
    let (to_w, to_h) = (round(w as f64 * scale).max(1), round(h as f64 * scale).max(1));
    let val: Vec<f64> = (oy..oy + h).flat_map(|y| img.row(y)[ox as usize..(ox + w) as usize].iter().map(|p| { let v = most([p[0], p[1], p[2]]); (if light { 255 - v } else { v }) as f64 })).collect();
    let (lo, hi) = val.iter().fold((255f64, 0f64), |(l, h), v| (l.min(*v), h.max(*v)));
    let span = (hi - lo).max(1.);
    let between = |to: i32, n: i32| -> Vec<(usize, usize, f64)> {
        (0..to).map(|d| {
            let s = ((d as f64 + 0.5) / scale - 0.5).min((n - 1) as f64);
            let a = (s.floor() as i32).max(0);
            (a as usize, (a + 1).min(n - 1) as usize, (s - a as f64).max(0.))
        }).collect()
    };
    let (cols, w) = (between(to_w, w), w as usize);
    let data = between(to_h, h).into_iter().flat_map(|(y0, y1, fy)| {
        let (a, b) = (&val[y0 * w..][..w], &val[y1 * w..][..w]);
        cols.iter().map(move |&(x0, x1, fx)| {
            let v = (a[x0] * (1. - fx) + a[x1] * fx) * (1. - fy) + (b[x0] * (1. - fx) + b[x1] * fx) * fy;
            round((v - lo) / span * 255.).clamp(0, 255) as u8
        })
    }).collect();
    Line { w: to_w, h: to_h, data }
}

/// Rows where enough of [x0, x1) is `test`, small gaps joined.
fn bands((y0, y1): (i32, i32), (x0, x1): (i32, i32), min: i32, gap: i32, test: impl Fn(i32, i32) -> bool) -> Vec<(i32, i32)> {
    let mut out: Vec<(i32, i32)> = vec![];
    for y in y0..y1 {
        if ((x0..x1).filter(|x| test(*x, y)).take(min as usize).count() as i32) < min { continue }
        match out.last_mut() { Some(l) if y - l.1 <= gap + 1 => l.1 = y, _ => out.push((y, y)) }
    }
    out
}
/// The widest stretch of columns with `test` in them.
fn widest((x0, x1): (i32, i32), (y0, y1): (i32, i32), gap: i32, test: impl Fn(i32, i32) -> bool) -> Option<Rect> {
    let mut runs: Vec<(i32, i32)> = vec![];
    for x in (x0..x1).filter(|x| (y0..=y1).any(|y| test(*x, y))) {
        match runs.last_mut() { Some(r) if x - r.1 <= gap => r.1 = x, _ => runs.push((x, x)) }
    }
    runs.into_iter().rev().max_by_key(|r| r.1 - r.0).map(|(a, b)| Rect { x: a, y: y0, w: b - a + 1, h: y1 - y0 + 1 })
}

/// A charted island's tooltip: its map's name, "Biome: …", and its widest mod, if it has any.
#[derive(Clone, Copy)]
pub struct Tip { pub title: Rect, biome: Option<Rect>, pub mods: Option<Rect> }

pub fn island(img: &Image, (cx, cy): (i32, i32), ref_h: i32) -> Option<Tip> {
    let h = ref_h as f64;
    let (x0, x1) = (round(cx as f64 - h * 0.75).max(0), round(cx as f64 + h * 0.75).min(img.w));
    let (y0, y1) = (round(cy as f64 - h * 0.8).max(0), round(cy as f64 + h * 0.8).min(img.h));
    if x1 - x0 < 10 || y1 - y0 < 10 { return None }
    let is_blue = |x, y| blue(img.at(x, y));
    let is_bright = |x, y| bright(img.at(x, y));
    let tall = |b: &(i32, i32)| b.1 - b.0 + 1 >= round(h * 0.008).max(3);
    let lines: Vec<(i32, i32)> = bands((y0, y1), (x0, x1), round(h * 0.015).max(4), round(h * 0.004), is_blue).into_iter().filter(tall).collect();
    // The first blue line of each block, nearest the cursor first.
    let mut tops: Vec<(i32, i32)> = lines.iter().enumerate().filter(|(i, b)| *i == 0 || (b.0 - lines[i - 1].1) as f64 > h * 0.03).map(|(_, b)| *b).collect();
    tops.sort_by_key(|b| (b.0 - cy).abs());
    let wide = round(h * 0.03);
    tops.into_iter().find_map(|(top, bottom)| {
        // Glowing islands level with the mods don't count to their width.
        let mods = widest((x0, x1), (top, bottom), wide, is_blue).filter(|m| m.w as f64 >= h * 0.08)?;
        let (cx, half) = (mods.middle(), mods.w as f64 / 2. + h * 0.05);
        let w = (round(cx - half).max(0), round(cx + half).min(img.w));
        let above: Vec<(i32, i32)> = bands((round(top as f64 - h * 0.16).max(0), top), w, 2, round(h * 0.003), is_bright).into_iter().filter(tall).collect();
        let [.., title, biome] = above[..] else { return None };
        if (top - biome.1) as f64 > h * 0.06 || (biome.0 - title.1) as f64 > h * 0.07 { return None }
        let biome = widest(w, biome, wide, is_bright)?;
        let title = widest(w, title, wide, is_bright)?;
        // Both sit over the middle of the mods.
        let off = |r: &Rect| (r.middle() - cx).abs() > h * 0.05;
        (!off(&title) && !off(&biome)).then_some(Tip { title, biome: Some(biome), mods: Some(mods) })
    })
}
/// A map's title, in the game's light and dark gold.
fn gold(p: [u8; 3]) -> bool {
    let [b, g, r] = p.map(|v| v as i32);
    r >= 110 && r > g && g > b && 100 * (r - b) >= 22 * r && 100 * (r - b) <= 50 * r && (55..=90).contains(&(100 * (g - b) / (r - b)))
}
/// The line about a place, in the game's orange: "Surrounded by the rising crimson lakes, …"
fn orange(p: [u8; 3]) -> bool {
    let [b, g, r] = p.map(|v| v as i32);
    r >= 110 && (42..=66).contains(&(100 * g / r)) && 100 * b <= 32 * r
}
/// The tooltip of a map with no mods, as a boss's island is: a gold line with "Biome: …" under its middle, or the
/// line about the place, as at The Sanguar Sanctuary. Nearest the cursor.
pub fn plain(img: &Image, (cx, cy): (i32, i32), ref_h: i32) -> Option<Tip> {
    let h = ref_h as f64;
    // Its middle is over the island, or pushed in from the window's edge.
    let (x0, x1) = (round(cx as f64 - h * 0.45).max(0), round(cx as f64 + h * 0.45).min(img.w));
    let (y0, y1) = (round(cy as f64 - h * 0.8).max(0), round(cy as f64 + h * 0.8).min(img.h));
    if x1 - x0 < 10 || y1 - y0 < 10 { return None }
    let (gap, wide) = (round(h * 0.02), round(h * 0.03));
    // Long runs of gold, and those of the rows after that touch them.
    let (mut open, mut lines): (Vec<Rect>, Vec<Rect>) = (vec![], vec![]);
    let runs = |y: i32| {
        let (mut all, mut run): (Vec<(i32, i32)>, Option<(i32, i32)>) = (vec![], None);
        let mut add = |r: Option<(i32, i32)>| all.extend(r.filter(|(a, b)| (b - a) as f64 >= h * 0.04));
        for (x, p) in img.row(y)[x0 as usize..x1 as usize].iter().enumerate() {
            if !gold([p[0], p[1], p[2]]) { continue }
            let x = x0 + x as i32;
            match &mut run { Some(r) if x - r.1 <= gap => r.1 = x, _ => add(run.replace((x, x))) }
        }
        add(run);
        all
    };
    // A title is many rows tall: a few of them tell where to look at all.
    let near = (y0..y1).step_by(round(h * 0.004).max(1) as usize).filter(|y| !runs(*y).is_empty()).collect::<Vec<_>>();
    let tall = round(h * 0.03);
    for y in y0..y1 {
        let at = near.partition_point(|n| *n < y - tall);
        if near.get(at).is_none_or(|n| *n > y + tall) { continue }
        for (a, b) in runs(y) {
            match open.iter_mut().find(|o| a < o.right() && b >= o.x) {
                Some(o) => { let left = o.x.min(a); *o = Rect { x: left, y: o.y, w: o.right().max(b + 1) - left, h: y - o.y + 1 } }
                None => open.push(Rect { x: a, y, w: b - a + 1, h: 1 }),
            }
        }
        // Two rows without it end a line.
        open.retain(|o| { let on = y - o.bottom() < 2; if !on { lines.push(*o) } on });
    }
    lines.extend(open);
    lines.retain(|l| l.h as f64 >= h * 0.008 && l.h as f64 <= h * 0.03 && l.w as f64 <= h * 0.45);
    // Its ground is dark, unlike a panel's.
    lines.retain(|l| { let dark = (l.y..l.bottom()).flat_map(|y| &img.row(y)[l.x as usize..l.right() as usize]).filter(|p| most([p[0], p[1], p[2]]) < 90).count(); dark as i32 * 5 >= l.w * l.h * 2 });
    // The tops of its capitals and the tails of its letters are runs too short to count.
    let more = round(h * 0.008);
    // Gold that goes on past them is no line of text.
    lines.retain_mut(|l| {
        let has = |y: i32| y >= 0 && y < img.h && img.row(y)[l.x as usize..l.right() as usize].iter().filter(|p| gold([p[0], p[1], p[2]])).take(2).count() == 2;
        let (up, down) = ((1..=more).take_while(|n| has(l.y - n)).count() as i32, (0..more).take_while(|n| has(l.bottom() + n)).count() as i32);
        (l.y, l.h) = (l.y - up, l.h + up + down);
        up < more && down < more
    });
    lines.sort_by_key(|l| (l.y - cy).abs());
    lines.into_iter().find_map(|title| {
        let (middle, half) = (title.middle(), h * 0.14);
        let w = (round(middle - half).max(0), round(middle + half).min(img.w));
        let below = (title.bottom() + 1, round(title.bottom() as f64 + h * 0.05).min(img.h));
        let white = |x, y| { let p = img.at(x, y); bright(p) && 5 * (most(p) as i32 - least(p) as i32) <= most(p) as i32 };
        let tall = |b: &(i32, i32)| b.1 - b.0 + 1 >= round(h * 0.008).max(3) && (b.1 - b.0) as f64 <= h * 0.03;
        let centred = |r: &Rect, least: f64| r.w as f64 >= h * least && (r.middle() - middle).abs() <= h * 0.03;
        let biome = bands(below, w, 2, round(h * 0.003), white).into_iter().find(|b| b.1 - b.0 + 1 >= round(h * 0.008).max(3)).filter(tall).and_then(|b| widest(w, b, wide, white)).filter(|r| centred(r, 0.03));
        if biome.is_some() { return Some(Tip { title, biome, mods: None }) }
        // Icons and a Waystone can stand between the two.
        let w = (round(middle - h * 0.3).max(0), round(middle + h * 0.3).min(img.w));
        let lit = |x, y| orange(img.at(x, y));
        let below = (title.bottom() + 1, round(title.bottom() as f64 + h * 0.16).min(img.h));
        bands(below, w, round(h * 0.01).max(4), round(h * 0.002), lit).into_iter().filter(tall).any(|b| widest(w, b, wide, lit).is_some_and(|r| centred(&r, 0.08))).then_some(Tip { title, biome: None, mods: None })
    })
}
/// The places a boss is fought, as the Atlas has them: with no "Biome" under it only such a name is one.
static ARENAS: LazyLock<Vec<(String, String)>> = LazyLock::new(|| {
    let file: serde_json::Value = serde_json::from_str(include_str!("../../net/data/poe2-bosses.json")).expect("the app's own file");
    file["bosses"].as_array().into_iter().flatten().flat_map(|f| [&f["maps"], &f["also"]]).filter_map(|m| m.as_array()).flatten().filter_map(|m| m.as_str()).map(|m| (letters(m), m.into())).collect()
});
fn letters(s: &str) -> String { s.to_lowercase().chars().filter(char::is_ascii_lowercase).collect() }
/// Which of them it is, two letters off at most. Who is fought there is the marks' to say.
fn arena(said: &str) -> Option<&'static str> {
    let said = letters(said);
    ARENAS.iter().filter_map(|(a, name)| {
        let (a, b) = (a.as_bytes(), said.as_bytes());
        if a.len().abs_diff(b.len()) > 2 { return None }
        let mut row: Vec<usize> = (0..=b.len()).collect();
        for (i, x) in a.iter().enumerate() {
            let mut corner = std::mem::replace(&mut row[0], i + 1);
            for (j, y) in b.iter().enumerate() {
                let next = (corner + usize::from(x != y)).min(row[j] + 1).min(row[j + 1] + 1);
                corner = std::mem::replace(&mut row[j + 1], next);
            }
        }
        Some((row[b.len()], &**name)).filter(|r| r.0 <= 2)
    }).min_by_key(|r| r.0).map(|r| r.1)
}
/// The map's name, once "Biome" is read under it, or it's a boss's.
pub fn island_name(img: &Image, t: &Tip, read: Read) -> Option<String> {
    let Some(biome) = t.biome else { return arena(&one(read, line(img, t.title, true))).map(String::from) };
    let biome: String = one(read, line(img, biome, true)).to_lowercase().chars().filter(char::is_ascii_lowercase).collect();
    if !["biom", "blom"].iter().any(|b| biome.starts_with(b)) { return None }
    Some(one(read, line(img, t.title, true)).trim().to_string()).filter(|t| !t.is_empty())
}

/// The text by the cursor (a socketed rune's), nearest first, then in order.
pub fn text_near(img: &Image, (cx, cy): (i32, i32), ref_h: i32, read: Read) -> Vec<String> {
    let h = ref_h as f64;
    let half = round(img.w as f64 / 4.);
    let (x0, x1) = ((cx - half).max(0), (cx + half).min(img.w));
    let (y0, y1) = (round(cy as f64 - h * 0.4).max(0), round(cy as f64 + h * 0.05).min(img.h));
    if x1 - x0 < 10 || y1 - y0 < 10 { return vec![] }
    let lit = |x: i32, y: i32| most(img.at(x, y)) >= 140;
    let lines: Vec<Line> = bands((y0, y1), (x0, x1), round(h * 0.004).max(3), 1, lit).into_iter().rev().filter_map(|(a, b)| {
        let tall = b - a + 1;
        if tall < round(h * 0.009).max(4) || tall > round(h * 0.05) { return None }
        let has = |x: &i32| (a..=b).any(|y| lit(*x, y));
        let (l, r) = ((x0..x1).find(has)?, (x0..x1).rev().find(has)?);
        (r - l >= tall).then(|| line(img, Rect { x: l, y: a, w: r - l + 1, h: tall }, true))
    }).collect();
    let mut out: Vec<String> = vec![];
    // Few of them are more than the tooltip's own.
    for some in lines.chunks(7) {
        if out.len() >= 14 { break }
        out.extend(read(some).into_iter().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()));
    }
    out.truncate(14);
    out.reverse();
    out
}
