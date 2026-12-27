//! The game's own interface art: loading, and the ways CSS draws it that gpui
//! has no word for (border-image, tiled backgrounds).
use crate::theme::PANEL_SOLID;
use gpui::{App, Bounds, Corners, IntoElement, Pixels, RenderImage, SharedString, Styled as _, Window, bounds, point, px, size};
use image::Frame;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex, OnceLock, Weak};
use woke_base::sync::Anyway;

static ROOT: OnceLock<PathBuf> = OnceLock::new();
static LOADED: LazyLock<Mutex<HashMap<String, Option<Arc<RenderImage>>>>> = LazyLock::new(Default::default);

/// One for the whole process: the first stays.
pub fn set_root(dir: PathBuf) {
    // Two tests with two folders: which art they're drawn with would hang on who came first.
    debug_assert!(ROOT.get().is_none_or(|r| *r == dir), "the art comes from {:?}, not from {dir:?}", ROOT.get());
    let _ = ROOT.set(dir);
}

/// Decodes on first use and keeps it; `None` for a missing or broken file.
pub fn image(path: &str) -> Option<Arc<RenderImage>> {
    if let Some(known) = LOADED.lock().anyway().get(path) {
        return known.clone();
    }
    // Asked for before there is a folder: not missing, only early, so nothing is remembered.
    let root = ROOT.get()?;
    let loaded = std::fs::read(root.join("images").join(path)).ok().and_then(|b| decode(&b));
    LOADED.lock().anyway().insert(path.into(), loaded.clone());
    loaded
}

/// What every window of a tool is drawn with.
const WINDOW: [&str; 25] = [
    "stone", "frame-thin", "titlebar-left", "titlebar-middle", "titlebar-right", "crest-centre", "crest-left", "crest-right", "crest-fill-l", "crest-fill-r", "close", "info",
    "button", "button-hover", "button-pressed", "category", "checkbox-on", "checkbox-off", "scroll-track", "scroll-thumb-top", "scroll-thumb-mid", "scroll-thumb-bot", "slot", "close-hover", "slider-thumb",
];
/// Reads those, about 0.6 MB, so that the first window has them when it opens. Not on a window's thread.
pub fn read_ahead(set: Set) { for name in WINDOW { set.get(name); } }

fn decode(bytes: &[u8]) -> Option<Arc<RenderImage>> {
    let mut pixels = image::load_from_memory(bytes).ok()?.into_rgba8();
    // A 1px wide strip would blend with its neighbours in the texture when stretched.
    if pixels.width() == 1 {
        let strip = pixels;
        pixels = image::RgbaImage::from_fn(8, strip.height(), |_, y| *strip.get_pixel(0, y));
    }
    // gpui draws BGRA.
    for p in pixels.chunks_exact_mut(4) {
        p.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![Frame::new(pixels)])))
}

type Fetch = Box<dyn Fn(&str) -> Option<Vec<u8>> + Send + Sync>;
static FETCH: OnceLock<Fetch> = OnceLock::new();
/// How item pictures are had: from a folder, else the game's site. Called off the drawing thread.
pub fn set_fetch(fetch: impl Fn(&str) -> Option<Vec<u8>> + Send + Sync + 'static) {
    let _ = FETCH.set(Box::new(fetch));
}

/// A file of the game's site, as `web` has it: not on a window's thread.
pub fn fetched(url: &str) -> Option<Vec<u8>> { FETCH.get()?(url) }

struct Web;
impl gpui::Asset for Web {
    type Source = SharedString;
    type Output = Option<Arc<RenderImage>>;
    fn load(url: SharedString, _: &mut App) -> impl Future<Output = Self::Output> + Send + 'static {
        async move {
            let made = decode(&FETCH.get()?(&url)?)?;
            HAD.lock().anyway().push((url, Arc::downgrade(&made)));
            Some(made)
        }
    }
}
/// The item pictures in memory, to let go of.
static HAD: Mutex<Vec<(SharedString, Weak<RenderImage>)>> = Mutex::new(vec![]);
/// Nothing is open: item pictures go. One that is drawn again is read again, from the disk's cache.
pub fn let_go(cx: &mut App) {
    let had = std::mem::take(&mut *HAD.lock().anyway());
    for (url, picture) in had {
        let picture = picture.upgrade();
        cx.remove_asset::<Web>(&url);
        if let Some(p) = picture { cx.drop_image(p, None) }
    }
}
/// An item's picture by its address; `None` until it's in, then the view is drawn again.
pub fn web(url: &str, window: &mut Window, cx: &mut App) -> Option<Arc<RenderImage>> {
    window.use_asset::<Web>(&SharedString::from(url.to_owned()), cx).flatten()
}

/// The picture was asked for and can't be had.
pub fn web_failed(url: &str, window: &mut Window, cx: &mut App) -> bool {
    matches!(window.use_asset::<Web>(&SharedString::from(url.to_owned()), cx), Some(None))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Set {
    Poe1,
    Poe2,
}
impl Set {
    pub fn get(self, name: &str) -> Option<Arc<RenderImage>> {
        image(&format!("{}/{name}.png", if self == Set::Poe1 { "poe-ui" } else { "poe2-ui" }))
    }
    /// How wide the window frame is drawn.
    pub fn frame_width(self) -> f32 {
        if self == Set::Poe1 { 30. } else { 24. }
    }
}

pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
    bounds(point(px(x), px(y)), size(px(w), px(h)))
}

pub fn natural(img: &RenderImage) -> (f32, f32) {
    let s = img.size(0);
    (s.width.0 as f32, s.height.0 as f32)
}

/// The picture over and over from the top down, as wide as `to`.
pub fn column(window: &mut Window, img: &Arc<RenderImage>, to: Bounds<Pixels>) {
    let (iw, ih) = natural(img);
    let step = ih * f32::from(to.size.width) / iw;
    let (mut y, high) = (0., f32::from(to.size.height));
    while y < high && step > 0. {
        let h = step.min(high - y);
        part(window, img, (0., 0., iw, ih * h / step), bounds(to.origin + point(px(0.), px(y)), size(to.size.width, px(h))));
        y += step;
    }
}
/// A scroll bar's thumb: its two ends, and the middle between them.
pub fn thumb(window: &mut Window, [top, mid, foot]: [&Arc<RenderImage>; 3], to: Bounds<Pixels>) {
    let end = |img: &RenderImage| { let (w, h) = natural(img); (to.size.width * (h / w)).min(to.size.height / 2.) };
    let (a, b) = (end(top), end(foot));
    let at = |y: Pixels, h: Pixels| bounds(point(to.left(), y), size(to.size.width, h));
    whole(window, top, at(to.top(), a));
    let between = at(to.top() + a, to.size.height - a - b);
    // A few lines high in PoE 1's art, and all of them alike.
    if natural(mid).1 > 4. { column(window, mid, between) } else { whole(window, mid, between) }
    whole(window, foot, at(to.bottom() - b, b));
}

/// Draws the part `(x, y, w, h)` of the image, in its own pixels, stretched over `to`.
pub fn part(window: &mut Window, img: &Arc<RenderImage>, (x, y, w, h): (f32, f32, f32, f32), to: Bounds<Pixels>) {
    if w <= 0. || h <= 0. || to.size.width <= px(0.) || to.size.height <= px(0.) {
        return;
    }
    let (iw, ih) = natural(img);
    let (sx, sy) = (to.size.width / px(w), to.size.height / px(h));
    let whole = bounds(point(to.origin.x - px(x * sx), to.origin.y - px(y * sy)), size(px(iw * sx), px(ih * sy)));
    let _ = window.paint_image(to, whole, Corners::default(), img.clone(), 0, false);
}

pub fn whole(window: &mut Window, img: &Arc<RenderImage>, to: Bounds<Pixels>) {
    let _ = window.paint_image(to, to, Corners::default(), img.clone(), 0, false);
}

/// Repeats the image over `area`, each copy `tile` big, the first at `from` (relative to the area).
pub fn tile(window: &mut Window, img: &Arc<RenderImage>, area: Bounds<Pixels>, tile: (f32, f32), from: (f32, f32)) {
    let (w, h) = (f32::from(area.size.width), f32::from(area.size.height));
    let (iw, ih) = natural(img);
    // Two copies meet on one real pixel's edge: rounded each by itself, a hair apart, they left a line of the ground between them.
    let on = |at: Pixels, w: &Window| w.pixel_snap(at);
    let start = |from: f32, step: f32| if from > 0. { from - (from / step).ceil() * step } else { from };
    let mut y = start(from.1, tile.1);
    while y < h {
        let mut x = start(from.0, tile.0);
        while x < w {
            // Cut to the area by hand: a content mask would also cut what is drawn after.
            let (l, t, r, b) = (x.max(0.), y.max(0.), (x + tile.0).min(w), (y + tile.1).min(h));
            if r > l && b > t {
                let (kx, ky) = (iw / tile.0, ih / tile.1);
                let to = Bounds::from_corners(point(on(area.origin.x + px(l), window), on(area.origin.y + px(t), window)), point(on(area.origin.x + px(r), window), on(area.origin.y + px(b), window)));
                part(window, img, ((l - x) * kx, (t - y) * ky, (r - l) * kx, (b - t) * ky), to);
            }
            x += tile.0;
        }
        y += tile.1;
    }
}

/// CSS `border-image: <img> slice / width round`: corners once, edges repeated a whole number of times.
pub fn frame(window: &mut Window, img: &Arc<RenderImage>, area: Bounds<Pixels>, slice: f32, width: f32) {
    let (iw, ih) = natural(img);
    let (w, h) = (f32::from(area.size.width), f32::from(area.size.height));
    let (mw, mh) = (iw - 2. * slice, ih - 2. * slice);
    let at = |x: f32, y: f32, w: f32, h: f32| bounds(area.origin + point(px(x), px(y)), size(px(w), px(h)));
    for (sx, x) in [(0., 0.), (iw - slice, w - width)] {
        for (sy, y) in [(0., 0.), (ih - slice, h - width)] {
            part(window, img, (sx, sy, slice, slice), at(x, y, width, width));
        }
    }
    let scale = width / slice;
    let along = |len: f32, natural: f32| {
        let n = (len / (natural * scale)).round().max(1.);
        (n as usize, len / n)
    };
    let (n, step) = along(w - 2. * width, mw);
    for i in 0..n {
        let x = width + i as f32 * step;
        part(window, img, (slice, 0., mw, slice), at(x, 0., step, width));
        part(window, img, (slice, ih - slice, mw, slice), at(x, h - width, step, width));
    }
    let (n, step) = along(h - 2. * width, mh);
    for i in 0..n {
        let y = width + i as f32 * step;
        part(window, img, (0., slice, slice, mh), at(0., y, width, step));
        part(window, img, (iw - slice, slice, slice, mh), at(w - width, y, width, step));
    }
}

/// The ground of a window: the game's floor on black, in place of a `bg`. "Panel opacity" lets the
/// game through all of it, so the black under the floor gives way.
pub fn floor(set: Set) -> impl IntoElement { floor_on(set, PANEL_SOLID, 1.) }
/// The same on `ground`, one of the grounds that let the game through, `z` times as big.
pub fn floor_on(set: Set, ground: gpui::Rgba, z: f32) -> impl IntoElement {
    gpui::canvas(|_, _, _| (), move |b, _, w, _| {
        let worn = w.painted(ground.into());
        let fade = worn.a / ground.a;
        let Some(stone) = set.get("stone") else { return w.paint_quad(gpui::fill(b, ground)) };
        let (wide, tall) = natural(&stone);
        w.plain(|w| w.paint_quad(gpui::fill(b, gpui::Hsla { a: under(fade, ground.a), ..worn })));
        w.faded(fade, |w| tile(w, &stone, b, (wide * z, tall * z), (-37. * z, -23. * z)));
    }).absolute().top_0().left_0().size_full()
}
/// How strong the ground is under a floor that is itself drawn `fade` as strong, so that together they
/// are `fade` of what they are on a ground of `full`.
fn under(fade: f32, full: f32) -> f32 {
    // The floor's picture lets 8% through by itself.
    const FLOOR: f32 = 235. / 255.;
    if fade >= 1. { full } else { 1. - (1. - fade * (1. - (1. - full) * (1. - FLOOR))) / (1. - FLOOR * fade) }
}

/// A pop-up's ground: the game's floor in its thin double bronze frame, `edge` wide.
pub fn sheet(window: &mut Window, set: Set, b: Bounds<Pixels>, edge: f32, z: f32) {
    window.paint_quad(gpui::fill(b, gpui::Rgba { r: 9. / 255., g: 8. / 255., b: 7. / 255., a: 0.97 }));
    if let Some(stone) = set.get("stone") {
        let (w, h) = natural(&stone);
        tile(window, &stone, b, (w * z, h * z), (edge - 11. * z, edge - 7. * z));
    }
    thin_frame(window, set, b, edge);
}
/// The thin double bronze frame of the game's pop-ups.
pub fn thin_frame(window: &mut Window, set: Set, b: Bounds<Pixels>, edge: f32) {
    let Some(img) = set.get("frame-thin") else { return };
    let ((iw, ih), (w, h), s) = (natural(&img), (f32::from(b.size.width), f32::from(b.size.height)), 11.);
    let (xs, ys) = ([(0., s, 0., edge), (s, iw - 2. * s, edge, w - 2. * edge), (iw - s, s, w - edge, edge)], [(0., s, 0., edge), (s, ih - 2. * s, edge, h - 2. * edge), (ih - s, s, h - edge, edge)]);
    for (i, (sx, sw, x, w)) in xs.into_iter().enumerate() {
        for (j, (sy, sh, y, h)) in ys.into_iter().enumerate() {
            if (i, j) != (1, 1) { part(window, &img, (sx, sy, sw, sh), bounds(b.origin + point(px(x), px(y)), size(px(w), px(h)))) }
        }
    }
}

/// CSS `border-image: <img> 0 slice fill / 0 end stretch`: two ends and a stretched middle.
pub fn plate(window: &mut Window, img: &Arc<RenderImage>, area: Bounds<Pixels>, slice: f32, end: f32) {
    let (iw, ih) = natural(img);
    let (w, h) = (f32::from(area.size.width), f32::from(area.size.height));
    let at = |x: f32, w: f32| bounds(area.origin + point(px(x), px(0.)), size(px(w), px(h)));
    part(window, img, (slice, 0., iw - 2. * slice, ih), at(end, w - 2. * end));
    part(window, img, (0., 0., slice, ih), at(0., end));
    part(window, img, (iw - slice, 0., slice, ih), at(w - end, end));
}

/// The carved title bar across `area` (40px high).
pub fn title_bar(window: &mut Window, set: Set, area: Bounds<Pixels>) {
    let (Some(left), Some(middle), Some(right)) = (set.get("titlebar-left"), set.get("titlebar-middle"), set.get("titlebar-right")) else { return };
    let (w, h) = (f32::from(area.size.width), f32::from(area.size.height));
    let scaled = |img: &RenderImage| { let (iw, ih) = natural(img); iw * h / ih };
    let mw = scaled(&middle);
    tile(window, &middle, area, (mw, h), ((w - mw) / 2., 0.));
    let (lw, rw) = (scaled(&left), scaled(&right));
    whole(window, &left, bounds(area.origin, size(px(lw), px(h))));
    whole(window, &right, bounds(area.origin + point(px(w - rw), px(0.)), size(px(rw), px(h))));
}

/// The banner behind a window's title: `title` is the box round its capitals.
pub fn crest(window: &mut Window, set: Set, title: Bounds<Pixels>) {
    // Each end's width, the ornament's least width, and how far up from the
    // title's middle the 60px banner starts.
    let (cap, min, up) = if set == Set::Poe1 { (33., 52., 38.25) } else { (85., 73., 45.) };
    let mid = title.center();
    let inner = (f32::from(title.size.width) + 12.).max(min);
    let (x, y) = (f32::from(mid.x) - inner / 2. - cap, f32::from(mid.y) - up);
    let w = inner + 2. * cap;
    for (name, fx) in [("crest-fill-l", x + cap - 1.), ("crest-fill-r", x + w / 2.)] {
        if let Some(img) = set.get(name) {
            part(window, &img, (3., 0., 2., 120.), rect(fx, y, inner / 2. + 1., 60.));
        }
    }
    if let Some(img) = set.get("crest-centre") {
        let cw = natural(&img).0 / 2.;
        whole(window, &img, rect(f32::from(mid.x) - cw / 2., y, cw, 60.));
    }
    if let Some(img) = set.get("crest-left") {
        whole(window, &img, rect(x, y, cap, 60.));
    }
    if let Some(img) = set.get("crest-right") {
        whole(window, &img, rect(x + w - cap, y, cap, 60.));
    }
}

/// The game's Options header behind the title of Settings, `mid` its lettering's middle: PoE 1's wings and
/// dome, PoE 2's hooded figure.
pub fn options_crest(window: &mut Window, set: Set, mid: gpui::Point<Pixels>) {
    let (high, up) = if set == Set::Poe1 { (96., 0.73) } else { (98., 0.779) };
    let Some(img) = set.get("options-crest") else { return };
    let (iw, ih) = natural(&img);
    let wide = high * iw / ih;
    whole(window, &img, rect(f32::from(mid.x) - wide / 2., f32::from(mid.y) - up * high, wide, high));
}
/// The game's bronze bar between two parts of a window: `down` its 12 pixels stand on end, else it lies, 8 high.
pub fn rule(window: &mut Window, set: Set, area: Bounds<Pixels>, down: bool) {
    let Some(img) = set.get(if down { "rule-v" } else { "rule-h" }) else { return };
    let (iw, ih) = natural(&img);
    let step = if down { (12., ih) } else { (iw * 8. / ih, 8.) };
    tile(window, &img, area, step, (0., 0.));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_floor_and_the_black_under_it_are_as_strong_as_picked() {
        for full in [1., 0.96] {
            let covers = |fade: f32| 1. - (1. - under(fade, full)) * (1. - 235. / 255. * fade);
            for fade in [0.3, 0.4, 0.7, 0.95, 1.] {
                assert!((covers(fade) - fade * covers(1.)).abs() < 1e-5, "{fade} of {full}: {}", covers(fade));
            }
            assert_eq!(under(1., full), full);
        }
    }
}
