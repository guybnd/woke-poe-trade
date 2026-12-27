//! Not in the published crate: things that come into place, or fade away, without being drawn anew.
//!
//! A part is painted once, where it belongs and as it will be. What moves is only the picture: before
//! each frame is shown its shapes are shifted and made fainter in the finished scene, as the published crate
//! does with a turning icon (`Scene::advance_animations`). So nothing is laid out, no view is rendered and no
//! text is shaped for it, a click finds everything in its place from the first frame on, and when it's over the window
//! rests. A frame that is drawn meanwhile, since something else changed, goes on where the movement was.
//!
//! - [`Window::with_moving`]: a part that comes into place, or grows out of a point ([`Moving::grow`]).
//! - [`Window::with_moving_within`]: the same, not seen left or right of a box on its way.
//! - [`Window::with_kept`] and [`Window::paint_kept`]: a part that isn't there any more, as it was last painted.
use crate::{App, Bounds, Pixels, Point, ScaledPixels, Window, point, px, size};
use gpui_scheduler::Instant;
use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

/// No more frames than this for a movement: 60 a second on a screen of 60, half of them on one of 144.
pub(crate) const EVERY: Duration = Duration::from_millis(12);
/// The first frame isn't the start itself, with nothing to be seen, but this far on.
const AHEAD: Duration = Duration::from_millis(8);

/// `WOKE_SLOW_MOVES=30` has all of them take 30 times as long, for the pictures of a test.
fn slower() -> f32 {
    static SLOWER: std::sync::LazyLock<f32> = std::sync::LazyLock::new(|| std::env::var("WOKE_SLOW_MOVES").ok().and_then(|v| v.parse().ok()).filter(|v| *v >= 1. && *v <= 100.).unwrap_or(1.));
    *SLOWER
}
/// How much of a movement's own time went by since it began.
pub(crate) fn gone(began: Instant, now: Instant) -> Duration {
    now.saturating_duration_since(began).div_f32(slower())
}

#[derive(Clone, Copy)]
enum Ease {
    By(fn(f32) -> f32),
    /// Chromium's for what scrolls: CSS's `ease-in-out`, but as fast at first as this.
    On(f32),
}
impl Ease {
    fn at(&self, x: f32) -> f32 {
        match self {
            Ease::By(f) => f(x),
            // Not past its end, whatever it was on.
            Ease::On(slope) => bezier(0.42, 0.42 * slope, 0.58, 1., x).clamp(0., 1.),
        }
    }
    /// How fast it is there.
    fn slope(&self, x: f32) -> f32 {
        let Ease::On(slope) = self else { return 1. };
        let t = bezier_part(0.42, 0.58, x);
        let turn = |a: f32, b: f32| 3. * a * (1. - t) * (1. - t) + 6. * (b - a) * t * (1. - t) + 3. * (1. - b) * t * t;
        turn(0.42 * slope, 1.) / turn(0.42, 0.58).max(1e-4)
    }
}

/// A movement that runs once. Its clock starts with the first frame that is shown.
#[derive(Clone)]
pub struct Moving(Rc<Of>);
struct Of {
    /// From how far off it comes, and in what time.
    slide: Option<(Point<Pixels>, Duration, Ease)>,
    /// How wide it is at first, against what it is in the end, from its left side on. Boxes and their shadows only.
    wide: f32,
    /// The point it grows out of, all of it, and how big it is at first against what it is in the end.
    grow: Option<(Point<Pixels>, f32)>,
    /// How much of it is seen, at first and at last.
    fade: Option<(f32, f32, Duration, fn(f32) -> f32)>,
    began: Cell<Option<Instant>>,
}
impl Default for Moving {
    fn default() -> Self {
        Moving::new()
    }
}
impl Moving {
    /// One that does nothing yet.
    pub fn new() -> Moving {
        Moving(Rc::new(Of { slide: None, wide: 1., grow: None, fade: None, began: Cell::new(None) }))
    }
    fn with(self, f: impl FnOnce(&mut Of)) -> Moving {
        let mut of = Of { slide: self.0.slide, wide: self.0.wide, grow: self.0.grow, fade: self.0.fade, began: Cell::new(None) };
        f(&mut of);
        Moving(Rc::new(of))
    }
    /// It comes from `from` its place.
    pub fn slide(self, from: Point<Pixels>, takes: Duration, ease: fn(f32) -> f32) -> Moving {
        self.with(|of| of.slide = Some((from, takes, Ease::By(ease))))
    }
    /// All of it grows out of this point of the window, from so small (1 is its own size): boxes, words and pictures.
    pub fn grow(self, out_of: Point<Pixels>, small: f32, takes: Duration, ease: fn(f32) -> f32) -> Moving {
        self.with(|of| {
            of.slide = Some((Point::default(), takes, Ease::By(ease)));
            of.grow = Some((out_of, small));
        })
    }
    /// The same for what scrolls, already as fast as this: the whole way in the whole time is 1.
    pub(crate) fn slide_on(self, from: Point<Pixels>, takes: Duration, slope: f32) -> Moving {
        self.with(|of| of.slide = Some((from, takes, Ease::On(slope))))
    }
    pub(crate) fn from(&self) -> Point<Pixels> {
        self.0.slide.map_or(Point::default(), |s| s.0)
    }
    /// It doesn't wait for its first frame.
    pub(crate) fn begin_at(&self, now: Instant) {
        self.0.began.set(Some(now));
    }
    pub(crate) fn off_at(&self, now: Instant) -> f32 {
        self.at(now).0
    }
    /// How fast it slides, against the whole way in the whole time.
    pub(crate) fn slope(&self, now: Instant) -> f32 {
        let (Some(began), Some((_, takes, ease))) = (self.0.began.get(), self.0.slide) else { return 0. };
        ease.slope((gone(began, now).as_secs_f32() / takes.as_secs_f32()).min(1.))
    }
    /// It comes from `from` to `to`, two places on one plane, and grows or shrinks sideways to it. For plain boxes.
    pub fn glide(self, from: Bounds<Pixels>, to: Bounds<Pixels>, takes: Duration, ease: fn(f32) -> f32) -> Moving {
        self.with(|of| {
            of.slide = Some((from.origin - to.origin, takes, Ease::By(ease)));
            of.wide = if to.size.width > px(0.) { from.size.width / to.size.width } else { 1. };
        })
    }
    /// How far off it is of the whole way: 1 before it's shown, 0 at its end.
    pub fn off(&self, cx: &App) -> f32 {
        if self.0.began.get().is_none() { 1. } else { self.at(cx.background_executor().now()).0 }
    }
    /// From so much of it to so much, 0 to 1.
    pub fn fade(self, from: f32, to: f32, takes: Duration, ease: fn(f32) -> f32) -> Moving {
        self.with(|of| of.fade = Some((from, to, takes, ease)))
    }
    /// How long it goes on.
    pub fn lasts(&self) -> Duration {
        self.takes().mul_f32(slower())
    }
    fn takes(&self) -> Duration {
        self.0.slide.map_or(Duration::ZERO, |s| s.1).max(self.0.fade.map_or(Duration::ZERO, |f| f.2))
    }
    pub(crate) fn is_over(&self, now: Instant) -> bool {
        self.0.began.get().is_some_and(|began| gone(began, now) >= self.takes())
    }
    /// It came to its end.
    pub fn done(&self, cx: &App) -> bool {
        self.is_over(cx.background_executor().now())
    }
    /// How far off it is of the whole way, how much of it is seen, and whether it goes on.
    fn at(&self, now: Instant) -> (f32, f32, bool) {
        let began = self.0.began.get().unwrap_or_else(|| {
            let began = now.checked_sub(AHEAD).unwrap_or(now);
            self.0.began.set(Some(began));
            began
        });
        let gone = gone(began, now);
        let part = |takes: Duration, ease: Ease| {
            if gone >= takes { 1. } else { ease.at(gone.as_secs_f32() / takes.as_secs_f32()) }
        };
        let off = self.0.slide.map_or(0., |(_, takes, ease)| 1. - part(takes, ease));
        let seen = self.0.fade.map_or(1., |(from, to, takes, ease)| from + (to - from) * part(takes, Ease::By(ease)));
        (off, seen, gone < self.takes())
    }
}

/// No movement.
pub(crate) const STILL: u16 = u16::MAX;
/// One of a scene.
pub(crate) struct Group {
    of: Moving,
    /// From how far off, in the screen's pixels.
    from: Point<f32>,
    /// The point it grows out of, in the screen's pixels, and from how small.
    grow: Option<(Point<f32>, f32)>,
    /// It isn't seen outside of this.
    within: Option<Bounds<ScaledPixels>>,
    /// Not when it's there either.
    always: bool,
    /// Where it's wider or narrower from.
    left: f32,
    /// So much of `within` isn't open yet, at its foot.
    shut: f32,
    /// So much lower than in the end are its boxes.
    low: f32,
    /// The movement it's in.
    outer: u16,
}
impl Group {
    pub fn outer_of(&self) -> u16 {
        self.outer
    }
    pub fn new(of: Moving, outer: u16) -> Group {
        Group { of, from: point(0., 0.), grow: None, within: None, always: false, left: 0., shut: 0., low: 0., outer }
    }
    pub fn from(self, down: f32) -> Group {
        Group { from: point(0., down), ..self }
    }
    pub fn within(self, within: Bounds<ScaledPixels>, shut: f32) -> Group {
        Group { within: Some(within), shut, ..self }
    }
    pub fn always_within(self, within: Bounds<ScaledPixels>) -> Group {
        Group { within: Some(within), always: true, ..self }
    }
    /// From as far off as its movement says.
    pub fn slides(self, scale: f32) -> Group {
        let from = self.of.0.slide.map_or(point(0., 0.), |(from, ..)| point(f32::from(from.x) * scale, f32::from(from.y) * scale));
        let grow = self.of.0.grow.map(|(o, small)| (point(f32::from(o.x) * scale, f32::from(o.y) * scale), small));
        Group { from, grow, ..self }
    }
    pub fn low(self, low: f32) -> Group {
        Group { low, ..self }
    }
    /// Both are the one movement.
    pub fn is_of(&self, other: &Group) -> bool {
        Rc::ptr_eq(&self.of.0, &other.of.0)
    }
    /// The same in another scene.
    pub fn again(&self, outer: u16) -> Group {
        Group { of: self.of.clone(), from: self.from, grow: self.grow, within: self.within, always: self.always, left: self.left, shut: self.shut, low: self.low, outer }
    }
}
/// The movements of a scene.
#[derive(Default)]
pub(crate) struct Groups {
    pub all: Vec<Group>,
    open: Vec<u16>,
    /// At least one goes on.
    pub going: bool,
    /// When they were last put where they are.
    pub shown: Option<Instant>,
}
impl Groups {
    pub fn clear(&mut self) {
        self.all.clear();
        self.open.clear();
        self.going = false;
        self.shown = None;
    }
    pub fn now(&self) -> u16 {
        self.open.last().copied().unwrap_or(STILL)
    }
    pub fn depth(&self) -> usize {
        self.open.len()
    }
    pub fn back_to(&mut self, depth: usize) {
        self.open.truncate(depth)
    }
    /// That movement or one it's in is this one.
    pub fn is_in(&self, mut at: u16, way: &Moving) -> bool {
        while let Some(g) = self.all.get(at as usize) {
            if Rc::ptr_eq(&g.of.0, &way.0) {
                return true;
            }
            at = g.outer;
        }
        false
    }
    /// Its number. Past the most there can be, the one that is open.
    pub fn add(&mut self, group: Group) -> u16 {
        if self.all.len() >= STILL as usize {
            return self.now();
        }
        self.all.push(group);
        self.going = true;
        self.all.len() as u16 - 1
    }
    pub fn enter(&mut self, group: u16) {
        self.open.push(group)
    }
    pub fn begin(&mut self, group: Group) {
        let group = self.add(group);
        self.enter(group)
    }
    /// All that a shape in this may cover on its way.
    pub fn covers(&self, mut at: u16, bounds: Bounds<ScaledPixels>) -> Bounds<ScaledPixels> {
        let mut all = bounds;
        while let Some(g) = self.all.get(at as usize) {
            let mut far = all;
            far.size.width.0 *= g.of.0.wide.max(1.);
            far.origin.x.0 += g.from.x;
            far.origin.y.0 += g.from.y;
            all = all.union(&far);
            // One that was higher.
            all.size.height.0 += (-g.low).max(0.);
            if let Some((o, small)) = g.grow {
                all = all.union(&Way::out_of(o, small).bounds(all));
            }
            at = g.outer;
        }
        all
    }
    /// Where each has its shapes now.
    pub fn poses(&mut self, now: Instant) -> Vec<Pose> {
        self.going = false;
        self.shown = Some(now);
        self.all.iter().map(|g| {
            let (off, seen, goes) = g.of.at(now);
            self.going |= goes;
            let wide = (g.of.0.wide != 1. && goes).then(|| (g.left, 1. + (g.of.0.wide - 1.) * off));
            let way = match g.grow {
                Some((o, small)) if goes => Way::out_of(o, 1. + (small - 1.) * off),
                _ => Way { k: 1., by: point((g.from.x * off).round(), (g.from.y * off).round()) },
            };
            Pose { wide, way, seen, low: (g.low * off).round(), outer: g.outer, within: g.within.filter(|_| goes || g.always).map(|mut within| {
                within.size.height.0 -= (g.shut * off).round();
                within
            }) }
        }).collect()
    }
}
/// Where the shapes of a movement are: this big against what they were painted, and shifted by so much.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Way {
    pub k: f32,
    pub by: Point<f32>,
}
impl Way {
    pub const STILL: Way = Way { k: 1., by: Point { x: 0., y: 0. } };
    /// This big, with the point staying where it is.
    fn out_of(o: Point<f32>, k: f32) -> Way {
        Way { k, by: point(o.x * (1. - k), o.y * (1. - k)) }
    }
    /// First this, then the one it's in.
    fn then(self, outer: Way) -> Way {
        Way { k: self.k * outer.k, by: outer.point(self.by) }
    }
    pub fn point(&self, p: Point<f32>) -> Point<f32> {
        point(p.x * self.k + self.by.x, p.y * self.k + self.by.y)
    }
    pub fn bounds(&self, b: Bounds<ScaledPixels>) -> Bounds<ScaledPixels> {
        let at = self.point(point(b.origin.x.0, b.origin.y.0));
        Bounds { origin: point(ScaledPixels(at.x), ScaledPixels(at.y)), size: size(b.size.width * self.k, b.size.height * self.k) }
    }
}
pub(crate) struct Pose {
    /// From this side on, and how wide against what it was painted.
    wide: Option<(f32, f32)>,
    low: f32,
    way: Way,
    seen: f32,
    within: Option<Bounds<ScaledPixels>>,
    outer: u16,
}
/// Where a shape of this movement is now, how much of it is seen, and its new mask.
pub(crate) fn placed(poses: &[Pose], mut at: u16, mask: Bounds<ScaledPixels>) -> (Way, f32, Bounds<ScaledPixels>) {
    let (mut way, mut seen, mut mask) = (Way::STILL, 1., mask);
    while let Some(p) = poses.get(at as usize) {
        way = way.then(p.way);
        mask = p.way.bounds(mask);
        if let Some(within) = p.within {
            mask = mask.intersect(&within);
        }
        seen *= p.seen;
        at = p.outer;
    }
    (way, seen, mask)
}

/// A box of this movement as wide and as high as it is now.
pub(crate) fn widened(poses: &[Pose], mut at: u16, mut bounds: Bounds<ScaledPixels>) -> Bounds<ScaledPixels> {
    if let Some((left, wide)) = poses.get(at as usize).and_then(|p| p.wide) {
        bounds.origin.x.0 = left + (bounds.origin.x.0 - left) * wide;
        bounds.size.width.0 *= wide;
    }
    while let Some(p) = poses.get(at as usize) {
        bounds.size.height.0 = (bounds.size.height.0 - p.low).max(0.);
        at = p.outer;
    }
    bounds
}

/// A part as it was painted, by its number.
pub(crate) struct Kept {
    key: u64,
    scene: Range<usize>,
    images: Range<usize>,
    scale: f32,
}

impl Window {
    fn begin_moving(&mut self, moving: &Moving, within: Option<Bounds<Pixels>>) {
        let scale = self.scale_factor();
        let within = within.map(|within| {
            let mut within = within.scale(scale);
            // Only its sides: down it's as long as what is in it.
            (within.origin.y.0, within.size.height.0) = (-1e6, 2e6);
            within
        });
        let outer = self.next_frame.scene.groups.now();
        let group = Group { within, ..Group::new(moving.clone(), outer).slides(scale) };
        self.next_frame.scene.groups.begin(group);
    }
    /// Paints a part that comes into place, or goes.
    pub fn with_moving<R>(&mut self, moving: &Moving, f: impl FnOnce(&mut Self) -> R) -> R {
        self.moving(moving, None, 0., f)
    }
    /// The same, not seen left or right of this box until it's there.
    pub fn with_moving_within<R>(&mut self, moving: &Moving, within: Bounds<Pixels>, f: impl FnOnce(&mut Self) -> R) -> R {
        self.moving(moving, Some(within), 0., f)
    }
    /// Paints boxes that [`Moving::glide`] to where they are; `to` as they were given to it, on the window.
    pub fn with_glide<R>(&mut self, moving: &Moving, to: Bounds<Pixels>, f: impl FnOnce(&mut Self) -> R) -> R {
        self.moving(moving, None, f32::from(to.origin.x) * self.scale_factor(), f)
    }
    fn moving<R>(&mut self, moving: &Moving, within: Option<Bounds<Pixels>>, left: f32, f: impl FnOnce(&mut Self) -> R) -> R {
        let depth = self.next_frame.scene.groups.depth();
        self.begin_moving(moving, within);
        if let Some(group) = self.next_frame.scene.groups.all.last_mut() {
            group.left = left;
        }
        let result = f(self);
        self.next_frame.scene.groups.back_to(depth);
        result
    }
    /// Paints a part so that it can be painted once more when it's gone.
    pub fn with_kept<R>(&mut self, key: u64, f: impl FnOnce(&mut Self) -> R) -> R {
        let (scene, images) = (self.next_frame.scene.len(), self.next_frame.painted_images.len());
        let result = f(self);
        self.keep(key, scene, images);
        result
    }
    fn keep(&mut self, key: u64, scene: usize, images: usize) {
        let scene = scene..self.next_frame.scene.len();
        let images = images..self.next_frame.painted_images.len();
        self.next_frame.kept.push(Kept { key, scene, images, scale: self.scale_factor });
    }
    /// The picture of that part from the frame before, without anything that hears the mouse. False: there is none.
    pub fn paint_kept(&mut self, key: u64, moving: &Moving) -> bool {
        let Some(was) = self.rendered_frame.kept.iter().find(|k| k.key == key && k.scale == self.scale_factor) else { return false };
        let (scene, images) = (was.scene.clone(), was.images.clone());
        let begun = (self.next_frame.scene.len(), self.next_frame.painted_images.len());
        let depth = self.next_frame.scene.groups.depth();
        self.begin_moving(moving, None);
        self.next_frame.scene.replay_picture(scene, &self.rendered_frame.scene);
        self.next_frame.painted_images.extend_from_slice(&self.rendered_frame.painted_images[images]);
        self.next_frame.scene.groups.back_to(depth);
        self.keep(key, begun.0, begun.1);
        true
    }
    /// Something moves, or is about to.
    pub fn is_moving(&self) -> bool {
        self.rendered_frame.scene.groups.going
    }
    /// What the pictures of this frame look like so much later than now, for a test that draws without a screen.
    #[cfg(any(test, feature = "test-support"))]
    pub fn show_at(&mut self, later: Duration, cx: &App) {
        let now = cx.background_executor().now() + later;
        self.rendered_frame.scene.move_groups(now);
    }
}

fn bezier_at(a: f32, b: f32, t: f32) -> f32 {
    3. * a * t * (1. - t) * (1. - t) + 3. * b * t * t * (1. - t) + t * t * t
}
/// How far along the curve `x` is.
fn bezier_part(x1: f32, x2: f32, x: f32) -> f32 {
    let (mut from, mut to) = (0f32, 1f32);
    for _ in 0..14 {
        let half = (from + to) / 2.;
        if bezier_at(x1, x2, half) < x { from = half } else { to = half }
    }
    (from + to) / 2.
}
/// CSS's `cubic-bezier(x1, y1, x2, y2)` at `x`.
pub fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    bezier_at(y1, y2, bezier_part(x1, x2, x))
}
/// As it goes by the clock.
pub fn evenly(x: f32) -> f32 {
    x
}
/// So far under its place.
pub fn from_below(by: f32) -> Point<Pixels> {
    point(px(0.), px(by))
}
