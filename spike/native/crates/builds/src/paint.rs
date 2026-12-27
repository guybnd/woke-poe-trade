//! Draws a passive tree into a picture with the game's own art, on no window's thread:
//! thousands of small pictures. The window moves and stretches the last one until the
//! next is ready (tree-draw.ts for PoE 1, poe2/tree-paint.ts for PoE 2).
use crate::jewels::in_ring;
use crate::map::Map;
use crate::passives::*;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tiny_skia::{Color, FillRule, FilterQuality, LineCap, Paint, PathBuilder, Pattern, Pixmap, PixmapPaint, SpreadMode, Stroke, StrokeDash, Transform};

/// PoE 1's art is cut at this share of the tree's size.
const CUT: f64 = 0.3835;
/// Smaller than this many points on the screen, art is a dot.
const SPECK: f64 = 3.;
/// Of the weapon set you don't hold.
const FADED: f32 = 0.3;
/// The picture in the middle of PoE 2's tree: inside its gold ring.
const MIDDLE: f64 = HOLE - 10.;

type Ink = u32;
const KEEP: Ink = 0xd4a64a; pub const ADD: Ink = 0x6cc77a; const REMOVE: Ink = 0xe0675a;
const KEEP_2: Ink = 0xd9b25f; const ADD_2: Ink = 0x5ec26a; const REMOVE_2: Ink = 0xe05a4a;
/// PoE 2: PoB's own colours of the weapon sets.
pub const SETS: [Ink; 3] = [0xe0303f, 0x3fe07a, 0x40a0ff];
pub const GROUND: Ink = 0x0a0806;
const UNIQUE: Ink = 0xaf6025;
fn ink(c: Ink, a: f32) -> Color { Color::from_rgba8((c >> 16) as u8, (c >> 8) as u8, c as u8, (a * 255.).round() as u8) }

type Rect = [f64; 4];
#[derive(Deserialize)]
struct Placed2 { url: String, #[serde(default)] coords: HashMap<String, Rect> }
#[derive(Deserialize)]
struct Sheets2 { icons: Placed2, frames: Placed2, background: Placed2 }
/// PoE 2's: what each frame and icon covers, in tree units.
#[derive(Deserialize)]
struct File2 { sheets: Sheets2, frames: HashMap<String, (f64, f64)>, icons: HashMap<String, f64>, #[serde(default)] middle: HashMap<String, String> }

/// The game's pictures for one game's tree. What couldn't be read is left out: dots stand for it.
pub struct Art {
    sheets: Vec<Option<Pixmap>>,
    /// PoE 1: which of them holds each kind's.
    at: HashMap<String, usize>,
    two: Option<File2>,
    root: PathBuf,
    middle: Option<(String, Pixmap)>,
    /// Behind it all, side by side.
    pub ground: Option<Arc<gpui::RenderImage>>,
    /// Pictures at the size they were last drawn at.
    cuts: Mutex<HashMap<(usize, [u32; 2], [u32; 2], bool), Arc<Pixmap>>>,
    zoom: f64,
}
/// Read the first time a tree or a passive's own picture is drawn, for all that draw them.
#[derive(Default)]
pub struct Kept(Mutex<Option<(Arc<Passives>, Art)>>);
impl Kept {
    /// `fetch`: a picture of the game's site.
    pub fn with<R>(&self, p: &Arc<Passives>, fetch: impl Fn(&str) -> Option<Vec<u8>> + Sync, f: impl FnOnce(&mut Art) -> R) -> R {
        let mut all = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if all.as_ref().is_some_and(|a| !Arc::ptr_eq(&a.0, p)) { *all = None }
        f(&mut all.get_or_insert_with(|| (p.clone(), Art::load(p, fetch))).1)
    }
    /// How big a passive is for the mouse; none while it's being read or drawn with.
    pub fn reach(&self, m: &Map, n: &Node) -> Option<f64> { self.0.try_lock().ok()?.as_ref().map(|a| a.1.reach(m, n)) }
    pub fn free(&self) { *self.0.lock().unwrap_or_else(|e| e.into_inner()) = None }
}
const ICONS: usize = 0; const ICONS_OFF: usize = 1; const FRAMES: usize = 2; const MIDST: usize = 3;

fn pixmap(i: image::RgbaImage) -> Option<Pixmap> {
    let (w, h) = i.dimensions();
    let mut raw = i.into_raw();
    for p in raw.chunks_exact_mut(4) { let a = u32::from(p[3]); if a < 255 { for c in &mut p[..3] { *c = ((u32::from(*c) * a + 127) / 255) as u8 } } }
    Pixmap::from_vec(raw, tiny_skia::IntSize::from_wh(w, h)?)
}
fn read(path: &Path) -> Option<image::RgbaImage> { Some(image::load_from_memory(&std::fs::read(path).ok()?).ok()?.into_rgba8()) }
/// The app's own copy of a sheet of PoE 1's, in its data folder, only for the very same version: another's art sits elsewhere.
pub fn spare_of(url: &str) -> Option<String> {
    let ours: Vec<&str> = serde_json::from_str(include_str!("../../../../../renderer/src/web/woke/pob-builds/spare-sheets.json")).ok()?;
    let name = url.rsplit('/').next()?;
    ours.contains(&name).then(|| format!("spare-tree/assets/{}", name.split('?').next().unwrap_or(name)))
}
impl Art {
    /// `fetch`: a picture of the game's site.
    pub fn load(p: &Passives, fetch: impl Fn(&str) -> Option<Vec<u8>> + Sync) -> Art {
        let root = p.root.as_path();
        let mut a = Art { sheets: vec![], at: HashMap::new(), two: None, root: root.into(), middle: None, ground: None, cuts: Mutex::default(), zoom: 0. };
        if p.poe2 {
            let Some(two) = std::fs::read(root.join("images/poe2-tree/art.json")).ok().and_then(|b| serde_json::from_slice::<File2>(&b).ok()) else { return a };
            let [icons, frames, ground] = <[_; 3]>::try_from(each(&[&two.sheets.icons, &two.sheets.frames, &two.sheets.background], |s| read(&root.join(&s.url)))).expect("three");
            // One that isn't taken is grey and dim.
            let off = icons.clone().map(|mut i| {
                for p in i.chunks_exact_mut(4) {
                    let [r, g, b] = [p[0], p[1], p[2]].map(f32::from);
                    let grey = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                    for c in &mut p[..3] { *c = ((f32::from(*c) * 0.3 + grey * 0.7) * 0.55) as u8 }
                }
                i
            });
            a.sheets = [icons, off, frames].map(|i| i.and_then(pixmap)).into();
            a.ground = ground.map(behind);
            a.two = Some(two);
            return a
        }
        let mut urls: Vec<&Sheet> = vec![];
        let mut behind_all = None;
        for (kind, s) in &p.art.sprites {
            if kind == "background" { behind_all = Some(s); continue }
            let i = urls.iter().position(|u| u.url == s.url).unwrap_or_else(|| { urls.push(s); urls.len() - 1 });
            a.at.insert(kind.clone(), i);
        }
        let last = urls.len();
        urls.extend(behind_all);
        let mut all = each(&urls, |u| Self::sheet(root, u, &fetch));
        a.ground = all.drain(last..).next().flatten().map(behind);
        a.sheets = all.into_iter().map(|i| i.and_then(pixmap)).collect();
        a
    }
    fn sheet(root: &Path, s: &Sheet, fetch: &(dyn Fn(&str) -> Option<Vec<u8>> + Sync)) -> Option<image::RgbaImage> {
        s.spare.clone().or_else(|| spare_of(&s.url)).and_then(|p| read(&root.join(p))).or_else(|| Some(image::load_from_memory(&fetch(&s.url)?).ok()?.into_rgba8()))
    }
    /// How big a passive is for the mouse: its art's size, or its dot's.
    pub fn reach(&self, m: &Map, n: &Node) -> f64 {
        let k = if n.placed { m.scale } else { 1. };
        let base = n.radius(m.p.poe2) * k;
        if base > 0. && let Some(two) = &self.two { base.max(two.radius(n, true, k)) } else { base }
    }
    fn cut(&self, sheet: usize, r: Rect, size: [u32; 2], flip: bool) -> Option<Arc<Pixmap>> {
        let from = if sheet == MIDST && self.two.is_some() { &self.middle.as_ref()?.1 } else { self.sheets.get(sheet)?.as_ref()? };
        let key = (sheet, [r[0] as u32, r[1] as u32], size, flip);
        let kept = || self.cuts.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(c) = kept().get(&key) { return Some(c.clone()) }
        let c = Arc::new(shrunk(from, r, size, flip)?);
        kept().insert(key, c.clone());
        Some(c)
    }
    fn find_middle(&mut self, m: &Map) {
        let Some(url) = self.two.as_ref().and_then(|t| t.middle.get(&m.asc.clone().unwrap_or_else(|| format!("class:{}", m.class)))).cloned() else { self.middle = None; return };
        if self.middle.as_ref().is_none_or(|x| x.0 != url) {
            self.cuts.get_mut().unwrap_or_else(|e| e.into_inner()).retain(|k, _| k.0 != MIDST);
            self.middle = read(&self.root.join(&url)).and_then(pixmap).map(|p| (url, p));
        }
    }
}
/// A part of a sheet, no bigger than it is there: each point is the middle of those it stands for.
fn shrunk(from: &Pixmap, r: Rect, [w, h]: [u32; 2], flip: bool) -> Option<Pixmap> {
    let mut out = Pixmap::new(w, h)?;
    let (src, wide, tall) = (from.data(), from.width() as usize, from.height() as usize);
    // How much of each source point goes into each of ours, along one side.
    let spans = |start: f64, len: f64, n: u32, most: usize| -> Vec<Vec<(usize, f32)>> { (0..n).map(|i| {
        let (a, b) = (start + len * f64::from(i) / f64::from(n), start + len * f64::from(i + 1) / f64::from(n));
        (a.floor() as usize..(b.ceil() as usize).min(most)).map(|s| (s, ((b.min(s as f64 + 1.) - a.max(s as f64)) / (b - a)) as f32)).filter(|s| s.1 > 0.).collect()
    }).collect() };
    let (across, down) = (spans(r[0], r[2], w, wide), spans(r[1], r[3], h, tall));
    let mut row = vec![[0f32; 4]; w as usize];
    for (y, rows) in down.iter().enumerate() {
        row.fill([0.; 4]);
        for (sy, fy) in rows { for (x, cols) in across.iter().enumerate() { for (sx, fx) in cols {
            let (i, f) = ((sy * wide + sx) * 4, fx * fy);
            for c in 0..4 { row[x][c] += f32::from(src[i + c]) * f }
        } } }
        let to = if flip { h as usize - 1 - y } else { y } * w as usize * 4;
        for (x, p) in row.iter().enumerate() { let a = p[3].round().min(255.); for c in 0..4 { out.data_mut()[to + x * 4 + c] = p[c].round().min(a) as u8 } }
    }
    Some(out)
}
impl File2 {
    fn size(n: &Node) -> Option<&'static str> {
        match raw(n) { _ if n.icon.is_empty() => None, Kind::Mastery | Kind::Jewel | Kind::AscStart => None, Kind::Key => Some("keystone"), Kind::Notable | Kind::Start => Some("notable"), _ => Some("small") }
    }
    fn frame(n: &Node, on: bool) -> Option<String> {
        let name = match raw(n) {
            Kind::AscStart => return Some("ascStart".into()),
            Kind::Jewel => "jewel", Kind::Small if n.asc.is_some() => "ascSmall", _ if n.asc.is_some() => "ascLarge",
            Kind::Small => if n.raw.as_ref().is_some_and(|r| r.plus) { "plus" } else { "small" },
            Kind::Notable | Kind::Start => "notable", Kind::Key => "keystone", _ => return None,
        };
        Some(format!("{name}{}", if on { "On" } else { "Off" }))
    }
    /// A class start is the game's small round socket, a little bigger than an ascendancy's.
    fn start(&self) -> f64 { self.frames.get("ascStart").map_or(40., |f| f.0 * 0.8) }
    /// What its art covers, in tree units; 0: it has none.
    fn radius(&self, n: &Node, on: bool, k: f64) -> f64 {
        if raw(n) == Kind::Start { return self.start() * k }
        Self::frame(n, on).and_then(|f| self.frames.get(&f)).map(|f| f.0 / 2. * k).or_else(|| Some(self.icons.get(Self::size(n)?)? / 2. * k)).unwrap_or(0.)
    }
}
/// The game's own kind: an ascendancy's says more there.
fn raw(n: &Node) -> Kind { n.raw.as_ref().map_or(n.kind, |r| r.kind) }

/// The picture, its first point at the view's top left.
struct Canvas<'a> { out: Pixmap, v: View, /** Points of the screen for each of the window's. */ px: f64, art: &'a Art }
impl Canvas<'_> {
    fn at(&self, x: f64, y: f64) -> (f64, f64) { (x * self.v.zoom + self.v.ox, y * self.v.zoom + self.v.oy) }
    fn seen(&self, x: f64, y: f64, room: f64) -> bool {
        let ((x, y), w, h) = (self.at(x, y), f64::from(self.out.width()), f64::from(self.out.height()));
        x > -room && x < w + room && y > -room && y < h + room
    }
    /// A part of a sheet round a point of the tree, so wide and high in tree units. `lift`: how much of its height is above it.
    fn art(&mut self, sheet: usize, r: Rect, x: f64, y: f64, w: f64, h: f64, (lift, flip, faded): (f64, bool, f32)) -> bool {
        let ((cx, cy), w, h) = (self.at(x, y), w * self.v.zoom, h * self.v.zoom);
        let (x0, y0) = (cx - w / 2., cy - h * lift);
        if x0 > f64::from(self.out.width()) || y0 > f64::from(self.out.height()) || x0 + w < 0. || y0 + h < 0. { return true }
        // Never bigger than it is on the sheet: the rest is stretched as it's put down.
        let small = w <= r[2] && h <= r[3];
        let size = if small { [w.round().max(1.) as u32, h.round().max(1.) as u32] } else { [r[2] as u32, r[3] as u32] };
        let Some(cut) = self.art.cut(sheet, r, size, flip) else { return false };
        let paint = PixmapPaint { opacity: faded, quality: if small { FilterQuality::Nearest } else { FilterQuality::Bilinear }, ..PixmapPaint::default() };
        let (at, to) = if small { (((x0 + 0.5).floor() as i32, (y0 + 0.5).floor() as i32), Transform::identity()) } else { ((0, 0), Transform::from_row((w / r[2]) as f32, 0., 0., (h / r[3]) as f32, x0 as f32, y0 as f32)) };
        self.out.draw_pixmap(at.0, at.1, (*cut).as_ref(), &paint, to, None);
        true
    }
    fn stroke(&mut self, p: PathBuilder, c: Color, width: f64, dash: Option<f64>) {
        let Some(p) = p.finish() else { return };
        let mut paint = Paint { anti_alias: true, ..Paint::default() };
        paint.set_color(c);
        let s = Stroke { width: width as f32, line_cap: if self.art.two.is_some() { LineCap::Round } else { LineCap::Butt }, dash: dash.and_then(|px| StrokeDash::new(vec![6. * px as f32, 5. * px as f32], 0.)), ..Stroke::default() };
        self.out.stroke_path(&p, &paint, &s, Transform::identity(), None);
    }
    fn fill(&mut self, p: PathBuilder, c: Color) {
        let Some(p) = p.finish() else { return };
        let mut paint = Paint { anti_alias: true, ..Paint::default() };
        paint.set_color(c);
        self.out.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
    }
    /// `r` and `width` in the picture's points.
    fn ring(&mut self, x: f64, y: f64, r: f64, c: Color, width: f64) { let (x, y) = self.at(x, y); let mut p = PathBuilder::new(); p.push_circle(x as f32, y as f32, r as f32); self.stroke(p, c, width, None) }
    fn dot(&mut self, x: f64, y: f64, r: f64, c: Color) { let (x, y) = self.at(x, y); let mut p = PathBuilder::new(); p.push_circle(x as f32, y as f32, r as f32); self.fill(p, c) }
}
/// Along a circle from where the path is, clockwise from the right: a curve for each quarter turn.
fn arc(p: &mut PathBuilder, (cx, cy): (f64, f64), r: f64, from: f64, turn: f64) {
    let n = (turn.abs() / std::f64::consts::FRAC_PI_2).ceil().max(1.);
    let step = turn / n;
    let k = 4. / 3. * (step / 4.).tan() * r;
    for i in 0..n as usize {
        let (a, b) = (from + step * i as f64, from + step * (i + 1) as f64);
        let ((sa, ca), (sb, cb)) = (a.sin_cos(), b.sin_cos());
        p.cubic_to((cx + r * ca - k * sa) as f32, (cy + r * sa + k * ca) as f32, (cx + r * cb + k * sb) as f32, (cy + r * sb - k * cb) as f32, (cx + r * cb) as f32, (cy + r * sb) as f32);
    }
}
fn short(mut turn: f64) -> f64 { use std::f64::consts::{PI, TAU}; while turn > PI { turn -= TAU } while turn < -PI { turn += TAU } turn }

/// What the view shows, as big as asked for.
pub fn paint(m: &Map, art: &mut Art, v: View, (w, h): (u32, u32), px: f64, held: Option<u8>) -> Option<image::RgbaImage> {
    if art.zoom != v.zoom { art.zoom = v.zoom; art.cuts.get_mut().unwrap_or_else(|e| e.into_inner()).clear() }
    if m.p.poe2 { art.find_middle(m) }
    let threads = std::thread::available_parallelism().map_or(1, usize::from).min(8) as u32;
    bands(m, art, v, (w, h), px, held, threads.min(h / 64).max(1))
}
/// Painted in so many bands at once.
fn bands(m: &Map, art: &Art, v: View, (w, h): (u32, u32), px: f64, held: Option<u8>, n: u32) -> Option<image::RgbaImage> {
    let mut raw = vec![0; w as usize * h as usize * 4];
    let tall = h.div_ceil(n).max(1);
    let done = std::thread::scope(|s| {
        let all: Vec<_> = raw.chunks_mut((w * tall) as usize * 4).enumerate().map(|(i, to)| s.spawn(move || {
            let v = View { oy: v.oy - f64::from(i as u32 * tall), ..v };
            let mut c = Canvas { out: Pixmap::new(w, to.len() as u32 / 4 / w)?, v, px, art };
            if m.p.poe2 { two(m, &mut c, held) } else { one(m, &mut c); jewels(m, &mut c) }
            to.copy_from_slice(c.out.data());
            straighten(to);
            Some(())
        })).collect();
        all.into_iter().all(|t| matches!(t.join(), Ok(Some(()))))
    });
    done.then(|| image::RgbaImage::from_raw(w, h, raw))?
}
/// One for each, side by side.
fn each<T: Sync, R: Send>(all: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let f = &f;
    std::thread::scope(|s| all.iter().map(|x| s.spawn(move || f(x))).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect())
}
fn behind(mut i: image::RgbaImage) -> Arc<gpui::RenderImage> {
    for p in i.chunks_exact_mut(4) { p.swap(0, 2) }
    Arc::new(gpui::RenderImage::new(vec![image::Frame::new(i)]))
}

/// Each passive's own picture for a list, lit, as big as it is on its sheet.
pub fn icons(p: &Passives, art: &Art, nodes: &[Arc<Node>]) -> Vec<(u64, image::RgbaImage)> {
    const LIT: [&str; 3] = ["notableActive", "keystoneActive", "normalActive"];
    nodes.iter().filter_map(|n| {
        let (sheet, r) = match &art.two {
            Some(t) => (ICONS, *t.sheets.icons.coords.get(&format!("{}:{}", File2::size(n)?, n.icon))?),
            None => {
                let first = match n.kind { Kind::Key => LIT[1], Kind::Small => LIT[2], _ => LIT[0] };
                [first].iter().chain(&LIT).find_map(|k| Some((*art.at.get(*k)?, *p.art.sprites.get(*k)?.coords.get(&n.icon)?)))?
            }
        };
        let [_, _, w, h] = r.map(|v| v as u32);
        let cut = shrunk(art.sheets.get(sheet)?.as_ref()?, r, [w, h], false)?;
        Some((n.id, straight(cut)?))
    }).collect()
}
/// Pictures off one sheet, by their names there, as big as they are on it. PoE 1's.
pub fn cuts(p: &Passives, art: &Art, sheet: &str, names: &[String]) -> Vec<(String, image::RgbaImage)> {
    let Some((at, coords)) = art.at.get(sheet).zip(p.art.sprites.get(sheet)).map(|(i, s)| (*i, &s.coords)) else { return vec![] };
    names.iter().filter_map(|n| { let r = *coords.get(n)?; Some((n.clone(), straight(shrunk(art.sheets.get(at)?.as_ref()?, r, [r[2] as u32, r[3] as u32], false)?)?)) }).collect()
}
/// Straight colours, blue first, as a window's picture wants them.
fn straight(p: Pixmap) -> Option<image::RgbaImage> {
    let (w, h) = (p.width(), p.height());
    let mut raw = p.take();
    straighten(&mut raw);
    image::RgbaImage::from_raw(w, h, raw)
}
fn straighten(raw: &mut [u8]) {
    for p in raw.chunks_exact_mut(4) {
        let a = u32::from(p[3]);
        if a > 0 && a < 255 { for c in &mut p[..3] { *c = ((u32::from(*c) * 255 + a / 2) / a).min(255) as u8 } }
        p.swap(0, 2);
    }
}

fn one(m: &Map, c: &mut Canvas) {
    let sprites = &m.p.art.sprites;
    let sheet = |c: &Canvas, kind: &str| Some((*c.art.at.get(kind)?, sprites.get(kind)?));
    let draw = |c: &mut Canvas, kind: &str, key: &str, x: f64, y: f64| -> bool {
        let Some((i, s)) = sheet(c, kind) else { return false };
        let Some(r) = s.coords.get(key) else { return false };
        c.art(i, *r, x, y, r[2] / CUT, r[3] / CUT, (0.5, false, 1.))
    };
    let room = 500. * c.v.zoom;
    if let Some((i, s)) = sheet(c, "groupBackground") {
        for (x, y, key, half) in &m.groups {
            let Some(r) = s.coords.get(key).filter(|_| c.seen(*x, *y, room)) else { continue };
            let (w, h) = (r[2] / CUT, r[3] / CUT);
            if *half != 0 { c.art(i, *r, *x, *y, w, h, (1., false, 1.)); c.art(i, *r, *x, *y, w, h, (0., true, 1.)); } else { c.art(i, *r, *x, *y, w, h, (0.5, false, 1.)); }
        }
    }
    let off = Color::from_rgba8(212, 166, 74, 97);
    for b in &m.bubbles { c.dot(b.x, b.y, b.r * c.v.zoom, ink(GROUND, 1.)); c.ring(b.x, b.y, b.r * c.v.zoom, off, 2. * c.px) }
    // The dim lines first. Two on one ring of a group are joined along it, as in the game.
    let mut paths = [(State::Not, off, 1.5), (State::Remove, ink(REMOVE, 1.), 3.5), (State::Keep, ink(KEEP, 1.), 3.5), (State::Add, ink(m.adds, 1.), 4.)].map(|l| (l, PathBuilder::new()));
    let drawn = |n: &Node| n.radius(false) > 0. && n.kind != Kind::Mastery;
    for n in m.nodes.values().filter(|n| drawn(n)) {
        for b in n.out.iter().filter_map(|id| m.nodes.get(id)).filter(|b| drawn(b)) {
            // A class start links to its ascendancies' starts, and paired gateways to each other: no line there.
            if (n.kind == Kind::AscStart) != (b.kind == Kind::AscStart) && (n.kind == Kind::Start || b.kind == Kind::Start) || n.kind == Kind::Wormhole && b.kind == Kind::Wormhole { continue }
            if !c.seen(n.x, n.y, room * 2.) && !c.seen(b.x, b.y, room * 2.) { continue }
            let lit = m.state(n.id).link(m.state(b.id));
            let p = &mut paths.iter_mut().find(|p| p.0.0 == lit).expect("every state").1;
            let (x, y) = c.at(n.x, n.y);
            p.move_to(x as f32, y as f32);
            match m.groups.get(n.group).filter(|_| n.group == b.group && n.radius == b.radius && n.radius > 0.) {
                Some(g) => arc(p, c.at(g.0, g.1), n.radius * c.v.zoom, n.angle - std::f64::consts::FRAC_PI_2, short(b.angle - n.angle)),
                None => { let (x, y) = c.at(b.x, b.y); p.line_to(x as f32, y as f32) }
            }
        }
    }
    let px = c.px;
    for ((_, ink, width), p) in paths { c.stroke(p, ink, width * px, None) }
    let of = |s: State| match s { State::Add => Some(ink(m.adds, 1.)), State::Remove => Some(ink(REMOVE, 1.)), State::Keep => Some(ink(KEEP, 1.)), State::Not => None };
    // A mastery has no lit art here, so a ring says which you have.
    for n in m.nodes.values().filter(|n| n.kind == Kind::Mastery) {
        if !c.seen(n.x, n.y, room) { continue }
        draw(c, "masteryInactive", &n.icon, n.x, n.y);
        if let Some(i) = of(m.state(n.id)) { c.ring(n.x, n.y, n.radius(false) * c.v.zoom + px, i, 2. * px) }
    }
    for n in m.nodes.values().filter(|n| drawn(n)) {
        if !c.seen(n.x, n.y, room) { continue }
        let (s, r) = (m.state(n.id), n.radius(false));
        let on = matches!(s, State::Keep | State::Add);
        let mut both = |a: [&str; 2], f: [&str; 2]| draw(c, a[usize::from(on)], &n.icon, n.x, n.y) && draw(c, "frame", f[usize::from(on)], n.x, n.y);
        let done = match n.kind {
            Kind::Jewel => draw(c, "frame", if on { "JewelFrameAllocated" } else { "JewelFrameUnallocated" }, n.x, n.y),
            Kind::Key => both(["keystoneInactive", "keystoneActive"], ["KeystoneFrameUnallocated", "KeystoneFrameAllocated"]),
            Kind::Notable => both(["notableInactive", "notableActive"], ["NotableFrameUnallocated", "NotableFrameAllocated"]),
            Kind::Wormhole => both(["wormholeInactive", "wormholeActive"], ["WormholeFrameUnallocated", "WormholeFrameAllocated"]),
            Kind::Small => both(["normalInactive", "normalActive"], ["PSSkillFrame", "PSSkillFrameActive"]),
            _ => false,
        };
        if !done { c.dot(n.x, n.y, (2. * px).max(r * 0.55 * c.v.zoom), of(s).unwrap_or(off)) }
        // New and lost ones stand out from what you have.
        if matches!(s, State::Add | State::Remove) { c.ring(n.x, n.y, r * c.v.zoom + 2. * px, of(s).expect("lit"), 2. * px) }
    }
}
/// Each jewel in its socket, its ring, and the passives it changes.
fn jewels(m: &Map, c: &mut Canvas) {
    let px = c.px;
    for j in &m.jewels {
        let Some(n) = m.nodes.get(&j.node) else { continue };
        let (x, y) = c.at(n.x, n.y);
        if let Some(r) = j.radius { let mut p = PathBuilder::new(); p.push_circle(x as f32, y as f32, (r * c.v.zoom) as f32); c.stroke(p, ink(KEEP, 0.7), 1.5 * px, Some(px)) }
        if j.changes { for n in in_ring(&m.nodes, j).filter(|n| m.to.contains(&n.id)) { let r = match n.radius(false) { r if r > 0. => r, _ => 40. }; c.ring(n.x, n.y, r * c.v.zoom + 2. * px, ink(UNIQUE, 1.), 2. * px) } }
        // A gem in its rarity's colour.
        let r = (5. * px).max(54. * 0.55 * c.v.zoom);
        let mut p = PathBuilder::new();
        p.move_to(x as f32, (y - r) as f32); p.line_to((x + r) as f32, y as f32); p.line_to(x as f32, (y + r) as f32); p.line_to((x - r) as f32, y as f32); p.close();
        c.fill(p, ink(match j.item.rarity.as_str() { "UNIQUE" => UNIQUE, "RELIC" => 0x82ad6a, "RARE" => 0xe8e070, "MAGIC" => 0x8888ff, _ => 0xe6dcc3 }, 1.));
    }
}

fn two(m: &Map, c: &mut Canvas, held: Option<u8>) {
    let (zoom, px) = (c.v.zoom, c.px);
    // The medallion the class starts sit on, and your ascendancy's or class's picture inside its ring.
    let centre = c.art.two.as_ref().and_then(|t| Some((*t.sheets.frames.coords.get("centre")?, *t.frames.get("centre")?)));
    if let Some((r, (w, h))) = centre { c.art(FRAMES, r, 0., 0., w, h, (0.5, false, 1.)); }
    let has = c.art.middle.is_some();
    if has || m.asc.is_some() {
        let ((x, y), r) = (c.at(0., 0.), MIDDLE * zoom);
        let circle = || { let mut p = PathBuilder::new(); p.push_circle(x as f32, y as f32, r as f32); p };
        let size = c.art.middle.as_ref().map(|x| (f64::from(x.1.width()), f64::from(x.1.height())));
        if let Some((w, h)) = size.filter(|_| has && c.seen(0., 0., r)) {
            let to = (2. * r).round().clamp(1., w.min(h)) as u32;
            let scale = (2. * r / f64::from(to)) as f32;
            if let (Some(cut), Some(p)) = (c.art.cut(MIDST, [0., 0., w, h], [to, to], false), circle().finish()) {
                let shader = Pattern::new((*cut).as_ref(), SpreadMode::Pad, FilterQuality::Bilinear, 1., Transform::from_row(scale, 0., 0., scale, (x - r) as f32, (y - r) as f32));
                c.out.fill_path(&p, &Paint { shader, anti_alias: true, ..Paint::default() }, FillRule::Winding, Transform::identity(), None);
            }
        }
        // Darker under the ascendancy's passives, so they can be read.
        if m.asc.is_some() { c.fill(circle(), Color::from_rgba8(10, 9, 8, if has { 140 } else { 209 })) }
    }
    let of = |id: u64| match m.state(id) { State::Not => None, State::Add => Some(ADD_2), State::Remove => Some(REMOVE_2), State::Keep => Some(KEEP_2) };
    let room = (300. * zoom).max(12. * px);
    let mut paths: Vec<((Option<Ink>, bool), PathBuilder)> = vec![((None, false), PathBuilder::new())];
    for (a, b, middle) in &m.p.links {
        let (Some(na), Some(nb)) = (m.nodes.get(a), m.nodes.get(b)) else { continue };
        let not = |n: &Node| n.kind == Kind::Mastery || n.option || n.asc.is_some() && !n.placed || n.raw.as_ref().is_some_and(|r| r.hide_links);
        if not(na) || not(nb) || na.asc.is_some() != nb.asc.is_some() || !c.seen(na.x, na.y, room) && !c.seen(nb.x, nb.y, room) { continue }
        let lit = of(*a).zip(of(*b)).map(|(a, b)| if a == REMOVE_2 || b == REMOVE_2 { REMOVE_2 } else if a == ADD_2 || b == ADD_2 { ADD_2 } else { 0xc8a050 });
        let key = (lit, lit.is_some() && (m.idle(*a, held) || m.idle(*b, held)));
        let i = paths.iter().position(|p| p.0 == key).unwrap_or_else(|| { paths.push((key, PathBuilder::new())); paths.len() - 1 });
        let (from, to) = (c.at(na.x, na.y), c.at(nb.x, nb.y));
        let p = &mut paths[i].1;
        p.move_to(from.0 as f32, from.1 as f32);
        match middle.filter(|_| na.asc.is_none()) {
            Some((x, y)) => { let s = (na.y - y).atan2(na.x - x); arc(p, c.at(x, y), (na.x - x).hypot(na.y - y) * zoom, s, short((nb.y - y).atan2(nb.x - x) - s)) }
            None => p.line_to(to.0 as f32, to.1 as f32),
        }
    }
    for ((lit, faded), p) in paths {
        // Never thinner than so many points of the screen, so the build reads at any zoom.
        match lit { Some(i) => c.stroke(p, ink(i, if faded { FADED } else { 1. }), (14. * zoom).max(3. * px), None), None => c.stroke(p, Color::from_rgba8(120, 110, 95, 89), (6. * zoom).max(1.2 * px), None) }
    }
    let mut dots: Vec<((Option<Ink>, bool), PathBuilder)> = vec![];
    let mut rings: Vec<(f64, f64, f64, Color, f64)> = vec![];
    for n in m.nodes.values() {
        let base = n.radius(true);
        if base == 0. || !c.seen(n.x, n.y, room) { continue }
        let (lit, k) = (of(n.id), if n.placed { m.scale } else { 1. });
        let on = matches!(lit, Some(KEEP_2 | ADD_2));
        let (set, faded) = (m.set(n.id), m.idle(n.id, held));
        let r = c.art.two.as_ref().map_or(0., |t| t.radius(n, on, k));
        let art = if r * zoom >= SPECK * px { icon(m, n, c, on, k, if faded { FADED } else { 1. }) } else { 0. } * zoom;
        // The build's dots are never less than a few points, so it stands out from afar.
        let r = if art > 0. { art } else { (base * k * zoom).max(if lit.is_some() { 3.5 } else { 1.5 } * px) };
        if art == 0. {
            let i = dots.iter().position(|d| d.0 == (lit, faded)).unwrap_or_else(|| { dots.push(((lit, faded), PathBuilder::new())); dots.len() - 1 });
            let (x, y, r, p) = { let (x, y) = c.at(n.x, n.y); (x as f32, y as f32, r as f32, &mut dots[i].1) };
            if n.kind == Kind::Key { p.move_to(x, y - r); p.line_to(x + r, y); p.line_to(x, y + r); p.line_to(x - r, y); p.close() } else { p.push_circle(x, y, r) }
        }
        if art > 0. && m.comparing && let Some(i @ (ADD_2 | REMOVE_2)) = lit { rings.push((n.x, n.y, r, ink(i, 1.), (r * 0.12).max(2. * px))) }
        if let Some(s) = set { rings.push((n.x, n.y, r, ink(SETS[usize::from(s) - 1], if faded { FADED } else { 1. }), (r * 0.35).max(2. * px))) }
    }
    for ((lit, faded), p) in dots { c.fill(p, match lit { Some(i) => ink(i, if faded { FADED } else { 1. }), None => Color::from_rgba8(90, 84, 74, 230) }) }
    for (x, y, r, i, width) in rings { c.ring(x, y, r, i, width) }
}
/// Its icon in its frame; what they cover in tree units, 0 with none to draw.
fn icon(m: &Map, n: &Node, c: &mut Canvas, on: bool, k: f64, faded: f32) -> f64 {
    let Some(t) = &c.art.two else { return 0. };
    if raw(n) == Kind::Start {
        let (r, Some(at)) = (t.start() * k, t.sheets.frames.coords.get("ascStart").copied()) else { return 0. };
        return if c.art(FRAMES, at, n.x, n.y, 2. * r, 2. * r, (0.5, false, if on { faded } else { faded * 0.45 })) { r } else { 0. }
    }
    let frame = File2::frame(n, on).and_then(|f| Some((*t.sheets.frames.coords.get(&f)?, *t.frames.get(&f)?)));
    // What a class reads there may have no picture of its own.
    let own = m.p.nodes.get(&n.id).map_or("", |n| &n.icon);
    let picture = File2::size(n).and_then(|s| Some(([n.icon.as_str(), own].iter().find_map(|i| t.sheets.icons.coords.get(&format!("{s}:{i}")).copied())?, *t.icons.get(s)? * k)));
    if let Some((at, u)) = picture { c.art(if on { ICONS } else { ICONS_OFF }, at, n.x, n.y, u, u, (0.5, false, faded)); }
    if let Some((at, (w, h))) = frame { c.art(FRAMES, at, n.x, n.y, w * k, h * k, (0.5, false, faded)); }
    frame.map_or(picture.map_or(0., |p| p.1 / 2.), |f| f.1.0 / 2. * k)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_bands_as_in_one() {
        let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
        for poe2 in [false, true] {
            let mut p = Passives::load(&public, poe2).unwrap();
            p.root = public.clone();
            let p = Arc::new(p);
            let file = public.join(format!("../../spike/native/goldens/loot/build-poe{}.json.gz", if poe2 { 2 } else { 1 }));
            let all: serde_json::Value = serde_json::from_reader(flate2::read::GzDecoder::new(std::fs::File::open(file).unwrap())).unwrap();
            let trees = all["xmls"].as_array().unwrap().iter().take(30).flat_map(|x| woke_pob::parse::details(x.as_str().unwrap()).trees);
            let m = trees.map(|t| Map::new(&p, &t, None, "")).max_by_key(|m| m.to.len()).unwrap();
            let mut art = Art::load(&p, |_| None);
            for zoom in [0.04, 0.11, 0.3] {
                let v = View { zoom, ox: 300., oy: 410. };
                let one = { art.zoom = zoom; art.cuts = Mutex::default(); if poe2 { art.find_middle(&m) } bands(&m, &art, v, (700, 803), 1.5, None, 1).unwrap() };
                let all = bands(&m, &art, v, (700, 803), 1.5, None, 7).unwrap();
                assert_eq!(one.dimensions(), (700, 803));
                assert!(one.pixels().filter(|p| p[3] > 0).count() > 10_000, "nothing drawn");
                // As they look on the ground.
                let seen = |p: &image::Rgba<u8>| [0, 1, 2].map(|i| u32::from(p[i]) * u32::from(p[3]) / 255);
                let far = one.pixels().zip(all.pixels()).filter(|(a, b)| seen(a).iter().zip(seen(b)).any(|(a, b)| a.abs_diff(b) > 24)).count();
                assert!(far < 60, "{far} points differ, poe2 {poe2}, zoom {zoom}");
            }
        }
    }
}
