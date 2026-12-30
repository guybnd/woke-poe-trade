//! What moves in the tooltip look, all of it short: a light that glides to what is picked, a line that lights up,
//! a number that counts, a listing that comes in. What a first drawing shows is just there, and nothing changes its place for it.
//! With animations off nothing of this is done.
use super::numbers::NumberBox;
use super::tooltip::LineId;
use super::tooltip_tablet::ANY_LINE;
use gpui::{AnimationExt as _, AnyElement, App, BorderStyle, Corners, SharedString, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId, Moving, Pixels, Window, canvas, evenly, fill, linear_color_stop, linear_gradient, point, div, prelude::*, px, quad, relative, size};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};
use woke_ui::parts::moves::{self, ease};
use woke_ui::theme::*;

const fn ms(n: u64) -> Duration { Duration::from_millis(n) }
const GLIDE: Duration = ms(180);
const FADE: Duration = ms(140);
const FLARE: Duration = ms(500);
const COUNTS: Duration = ms(260);
/// A tier was pressed: the numbers run to it and the range goes along, slow enough to follow.
const PRESSED: Duration = ms(420);
/// The light under the mouse comes at once, nearly, and stays a moment behind it.
const POINTS: Duration = ms(60);
const LEAVES: Duration = ms(180);
/// A listing comes in, each a little after the one above it.
const COMES: u64 = 130;
const AFTER: u64 = 20;
/// Standing still for the first `N` listings' turns, then in as usual.
fn late<const N: u64>(x: f32) -> f32 { let wait = (N * AFTER) as f32 / (COMES + N * AFTER) as f32; ease(((x - wait) / (1. - wait)).max(0.)) }
const TURNS: [fn(f32) -> f32; 10] = [late::<0>, late::<1>, late::<2>, late::<3>, late::<4>, late::<5>, late::<6>, late::<7>, late::<8>, late::<9>];

/// Where a thing was last laid out, on the window.
pub(crate) type Spot = Rc<Cell<Option<Bounds<Pixels>>>>;
/// Writes down where the part it is put in stands.
pub(crate) fn spotted(at: &Spot) -> impl IntoElement + use<> { let at = at.clone(); canvas(move |b, _, _| at.set(Some(b)), |_, _, _, _| ()).absolute().top_0().left_0().size_full() }

/// Round a word that is searched: a bright gold frame, lightly filled, with a soft light round it.
pub(crate) fn framed(b: Bounds<Pixels>, w: &mut Window) {
    let round = Corners::all(px(2.));
    // The light lies under the frame too, and is most of what fills it.
    w.paint_drop_shadows(b, round, &[shadow(0., 0., 7., 0., ca(0xffc85a, 0.22), false)]);
    w.paint_quad(quad(b, round, ca(0xd4a64a, 0.10), px(1.), c(0xffcf6a), BorderStyle::Solid));
}
/// The frame as a part of the word: it takes no room.
pub(crate) fn frame() -> AnyElement { canvas(|_, _, _| (), |b, _, w, _| framed(b, w)).absolute().top_0().left_0().size_full().into_any_element() }

/// What a picked line is filled with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Fill { Wanted, /** One of several will do. */ Any, Not }
impl Fill {
    fn paint(self, b: Bounds<Pixels>, w: &mut Window) {
        let ink = match self { Fill::Wanted => ca(0xd4a64a, 0.22), Fill::Any => ca(0x3f8f88, 0.28), Fill::Not => ca(0xd23a2a, 0.22) };
        from_both_sides(b, ink, 0.04, w);
    }
    fn edge(self, b: Bounds<Pixels>, w: &mut Window) {
        let ink = match self { Fill::Wanted => ACCENT, Fill::Any => ANY_LINE, Fill::Not => MOD_CORRUPTED };
        bars(b, ink, w);
    }
    /// What a line has over its ground the moment it's picked, all of it gone soon after.
    fn flare(self, b: Bounds<Pixels>, w: &mut Window) {
        let ink = match self { Fill::Wanted => c(0xffd98a), Fill::Any => c(0x7fe0d6), Fill::Not => c(0xff8a78) };
        from_both_sides(b, gpui::Rgba { a: 0.34, ..ink }, 0.04, w);
        bars(b, ink, w);
    }
}
/// `ink` at both ends of a line, `mid` of it left where they meet, under its words.
fn from_both_sides(b: Bounds<Pixels>, ink: gpui::Rgba, mid: f32, w: &mut Window) {
    let far = gpui::Rgba { a: mid, ..ink };
    // They meet on a whole pixel of the screen: no seam between them.
    let k = w.scale_factor();
    let half = px((f32::from(b.origin.x + b.size.width / 2.) * k).round() / k) - b.origin.x;
    let part = |x: Pixels, wide: Pixels, from, to| fill(Bounds { origin: point(b.origin.x + x, b.origin.y), size: size(wide, b.size.height) }, linear_gradient(90., linear_color_stop(from, 0.), linear_color_stop(to, 1.)));
    w.paint_quad(part(px(0.), half, ink, far));
    w.paint_quad(part(half, b.size.width - half, far, ink));
}
/// The bar at each end of a line.
fn bars(b: Bounds<Pixels>, ink: gpui::Rgba, w: &mut Window) {
    for x in [b.origin.x, b.origin.x + b.size.width - px(3.)] { w.paint_quad(fill(Bounds { origin: point(x, b.origin.y), size: size(px(3.), b.size.height) }, ink)) }
}

#[derive(Default)]
struct Light { now: Option<Bounds<Pixels>>, way: Option<(Moving, Bounds<Pixels>)>, gone: Option<(Moving, Bounds<Pixels>)>, within: Pixels }
#[derive(Default)]
struct Filled { now: Option<Fill>, comes: Option<(Moving, Moving)>, was: Option<(Fill, Moving)> }
struct Number { now: Option<f64>, way: Option<(f64, Instant, Duration)> }

/// What moved last, by its name: kept with the check.
#[derive(Default)]
pub(crate) struct Motion { lights: RefCell<HashMap<ElementId, Light>>, fills: RefCell<HashMap<LineId, Filled>>, numbers: RefCell<HashMap<NumberBox, Number>>, still: Cell<bool>, pressed: Cell<Option<Instant>>, came: RefCell<HashMap<SharedString, Option<Moving>>>, turn: Cell<usize>, over: RefCell<HashMap<LineId, (bool, Option<Moving>)>>, lit: RefCell<HashMap<ElementId, (bool, Option<Moving>)>> }
impl Motion {
    /// The window is drawn anew. `still`: nothing moves in it.
    pub fn begins(&self, still: bool) { self.still.set(still); self.turn.set(0) }
    pub fn off(&self, cx: &App) -> bool { self.still.get() || cx.reduce_motion() }
    /// Another search: its listings come in one after another.
    pub fn searched(&self) { self.came.borrow_mut().clear() }
    /// The light that runs along the top of the listings while they are searched for.
    pub fn runs(&self, on: bool, cx: &App) -> Option<AnyElement> {
        if !on || self.off(cx) { return None }
        let half = |from: f32, to: f32| div().w(relative(0.5)).h_full().bg(linear_gradient(90., linear_color_stop(gpui::Rgba { a: from, ..GOLD_HI }, 0.), linear_color_stop(gpui::Rgba { a: to, ..GOLD_HI }, 1.)));
        let light = div().absolute().top_0().h_full().w(relative(0.4)).flex().child(half(0., 1.)).child(half(1., 0.))
            .with_animation("search runs", gpui::Animation::new(ms(900)).repeat(), |d, t| d.left(relative(1.4 * t - 0.4)));
        Some(div().debug_selector(|| "search-runs".into()).relative().w_full().h(px(0.)).child(div().absolute().left_0().right_0().top(px(-2.)).h(px(2.)).overflow_hidden().child(light)).into_any_element())
    }
    /// A box or a part that wasn't there before.
    pub fn came(&self, id: impl Into<ElementId>, how: fn() -> Moving, el: impl IntoElement) -> AnyElement { if self.still.get() { el.into_any_element() } else { moves::came(id, how, el).into_any_element() } }
    /// The light on the line the mouse is on, which fades out behind it.
    pub fn points(self: &Rc<Self>, id: LineId, ink: gpui::Rgba, over: bool) -> impl IntoElement + use<> {
        let me = self.clone();
        canvas(|_, _, _| (), move |b, _, w, cx| {
            let lights = |w: &mut Window| w.paint_quad(fill(b, ink));
            match me.pointed(id, over, cx) { Some(m) => w.with_moving(&m, lights), None if over => lights(w), None => {} }
        }).absolute().top_0().left_0().size_full()
    }
    fn pointed(&self, id: LineId, over: bool, cx: &App) -> Option<Moving> {
        let mut all = self.over.borrow_mut();
        let (was, way) = all.entry(id).or_insert((over, None));
        if std::mem::replace(was, over) != over { *way = Some(if over { Moving::new().fade(0., 1., POINTS, evenly) } else { Moving::new().fade(1., 0., LEAVES, evenly) }) }
        way.take_if(|m| m.done(cx) || self.off(cx));
        way.clone()
    }
    /// A listing, by its id.
    pub fn arrives(self: &Rc<Self>, id: SharedString, el: impl IntoElement) -> Does { Does { motion: self.clone(), id: id.into(), what: What::Arrives, child: el.into_any_element() } }
    fn arrived(&self, id: &ElementId, cx: &App) -> Option<Moving> {
        let ElementId::Name(id) = id else { return None };
        let mut all = self.came.borrow_mut();
        let way = all.entry(id.clone()).or_insert_with(|| {
            let n = self.turn.replace(self.turn.get() + 1).min(TURNS.len() - 1);
            let takes = ms(COMES + AFTER * n as u64);
            Some(Moving::new().slide(gpui::from_below(6.), takes, TURNS[n]).fade(0., 1., takes, TURNS[n]))
        });
        way.take_if(|m| m.done(cx) || self.off(cx));
        way.clone()
    }
    /// The one light of a row, under what `at` says is picked: it glides to the next, and fades with none. `still`: it follows at once.
    pub fn light(self: &Rc<Self>, id: impl Into<ElementId>, at: Option<Spot>, still: bool, paint: impl Fn(Bounds<Pixels>, &mut Window) + 'static) -> AnyElement {
        let (me, id) = (self.clone(), id.into());
        let paint: Rc<dyn Fn(Bounds<Pixels>, &mut Window)> = Rc::new(paint);
        canvas(|_, _, _| (), move |b, _, w, cx| {
            let to = at.and_then(|s| s.get()).map(|t| Bounds { origin: t.origin - b.origin, ..t });
            let (way, gone) = me.way(id, to, b.size.width, still, cx);
            if let Some((m, was)) = gone { w.with_moving(&m, |w| paint(was + b.origin, w)) }
            let Some(to) = to.map(|t| t + b.origin) else { return };
            match way { Some(m) => w.with_glide(&m, to, |w| paint(to, w)), None => paint(to, w) }
        }).absolute().top_0().left_0().size_full().into_any_element()
    }
    /// A tier was pressed. `from`: what the boxes said, for one that asked for nothing.
    pub fn presses(&self, from: [(NumberBox, f64); 2], cx: &App) {
        self.pressed.set(Some(cx.background_executor().now()));
        for (id, v) in from { self.numbers.borrow_mut().insert(id, Number { now: Some(v), way: None }); }
    }
    /// How long a movement that starts now takes.
    fn takes(&self, usual: Duration, cx: &App) -> Duration { if self.pressed.get().is_some_and(|at| cx.background_executor().now().saturating_duration_since(at) < ms(100)) { PRESSED } else { usual } }
    /// What is searched on a line's bar, from and to so much of it. It glides there but while it's dragged.
    pub fn stretch(self: &Rc<Self>, id: impl Into<ElementId>, from: f64, to: f64, still: bool) -> AnyElement { self.stretch_in(id, from, to, still, FRAME_HI) }
    pub fn stretch_in(self: &Rc<Self>, id: impl Into<ElementId>, from: f64, to: f64, still: bool, ink: gpui::Rgba) -> AnyElement {
        let (me, id) = (self.clone(), id.into());
        canvas(|_, _, _| (), move |b, _, w, cx| {
            let to = Bounds { origin: point(b.size.width * from as f32, px(0.)), size: size(b.size.width * (to - from).max(0.) as f32, b.size.height) };
            let way = me.way(id, Some(to), b.size.width, still, cx).0;
            let to = to + b.origin;
            let gold = |w: &mut Window| w.paint_quad(fill(to, ink));
            match way { Some(m) => w.with_glide(&m, to, gold), None => gold(w) }
        }).absolute().top_0().left_0().size_full().into_any_element()
    }
    /// The way to `to`, a place in something `within` wide, and what is still going out.
    fn way(&self, id: ElementId, to: Option<Bounds<Pixels>>, within: Pixels, still: bool, cx: &App) -> (Option<Moving>, Option<(Moving, Bounds<Pixels>)>) {
        let mut all = self.lights.borrow_mut();
        let first = !all.contains_key(&id);
        let l = all.entry(id).or_default();
        // Another width: all of it was laid out anew.
        let moves = !self.off(cx) && !first && l.within == within;
        l.within = within;
        if !moves { (l.way, l.gone) = (None, None) }
        let was = std::mem::replace(&mut l.now, to);
        if moves && was != to {
            // From where it is, if it was still on its way.
            let at = was.map(|was| l.way.as_ref().map_or(was, |(m, from)| between(was, *from, m.off(cx))));
            l.way = match (at, to) {
                (Some(at), Some(to)) if !still => Some((Moving::new().glide(at, to, self.takes(GLIDE, cx), ease), at)),
                (None, Some(to)) => Some((Moving::new().fade(0., 1., FADE, evenly), to)),
                _ => None,
            };
            l.gone = at.filter(|_| to.is_none()).map(|at| (Moving::new().fade(1., 0., FADE, evenly), at));
        }
        l.way.take_if(|(m, _)| m.done(cx));
        l.gone.take_if(|(m, _)| m.done(cx));
        (l.way.as_ref().map(|w| w.0.clone()), l.gone.clone())
    }

    /// The ground of a line: it lights up as the line is picked and settles, and fades as it's let go.
    pub fn fill(self: &Rc<Self>, id: Option<LineId>, now: Option<Fill>) -> impl IntoElement + use<> {
        let me = self.clone();
        canvas(|_, _, _| (), move |b, _, w, cx| {
            let (comes, was) = id.map_or((None, None), |id| me.filled(id, now, cx));
            if let Some((was, m)) = was { w.with_moving(&m, |w| { was.paint(b, w); was.edge(b, w) }) }
            let Some(now) = now else { return };
            match comes {
                Some((comes, flare)) => { w.with_moving(&comes, |w| { now.paint(b, w); now.edge(b, w) }); w.with_moving(&flare, |w| now.flare(b, w)) }
                None => { now.paint(b, w); now.edge(b, w) }
            }
        }).absolute().top_0().left_0().size_full()
    }
    fn filled(&self, id: LineId, now: Option<Fill>, cx: &App) -> (Option<(Moving, Moving)>, Option<(Fill, Moving)>) {
        let mut all = self.fills.borrow_mut();
        let first = !all.contains_key(&id);
        let f = all.entry(id).or_default();
        let was = std::mem::replace(&mut f.now, now);
        if self.off(cx) { (f.comes, f.was) = (None, None) }
        else if !first && was != now {
            f.comes = now.map(|_| (Moving::new().fade(0., 1., FADE, evenly), Moving::new().fade(1., 0., FLARE, ease)));
            f.was = was.map(|was| (was, Moving::new().fade(1., 0., FADE, evenly)));
        }
        f.comes.take_if(|(_, m)| m.done(cx));
        f.was.take_if(|(_, m)| m.done(cx));
        (f.comes.clone(), f.was.clone())
    }

    /// What that number says while it runs to where it's going; none once it's there. `still`: it's typed or dragged.
    pub fn number(&self, id: NumberBox, now: Option<f64>, still: bool, w: &mut Window, cx: &App) -> Option<f64> {
        let time = cx.background_executor().now();
        let mut all = self.numbers.borrow_mut();
        let n = all.entry(id).or_insert(Number { now, way: None });
        let says = |from: f64, to: f64, began: Instant, takes: Duration| {
            let t = f64::from(ease(time.saturating_duration_since(began).as_secs_f32() / takes.as_secs_f32()));
            let whole = 10f64.powi(places(from).max(places(to)) as i32);
            ((from + (to - from) * t) * whole).round() / whole
        };
        if n.now != now {
            // From what it says by now, if it was still on its way.
            let was = n.now.map(|was| n.way.map_or(was, |(from, began, takes)| says(from, was, began, takes)));
            n.now = now;
            n.way = was.zip(now).map(|(was, _)| (was, time, self.takes(COUNTS, cx)));
        }
        if still || self.off(cx) { n.way = None }
        n.way.take_if(|(_, began, takes)| time.saturating_duration_since(*began) >= *takes);
        let ((from, began, takes), to) = n.way.zip(now)?;
        w.request_animation_frame();
        Some(says(from, to, began, takes))
    }

    /// Where a number is running from and how long it still has, as a share of its way.
    #[cfg(test)]
    pub fn runs_from(&self, id: NumberBox, cx: &App) -> Option<(f64, f32)> {
        let (from, began, takes) = self.numbers.borrow().get(&id)?.way?;
        let left = 1. - cx.background_executor().now().saturating_duration_since(began).as_secs_f32() / takes.as_secs_f32();
        (left > 0.).then_some((from, left))
    }

    /// A handle on `track`, which glides to where it's put. `still`: it's held.
    pub fn shifts(self: &Rc<Self>, id: impl Into<ElementId>, track: Rc<Cell<Bounds<Pixels>>>, still: bool, el: impl IntoElement) -> Does { Does { motion: self.clone(), id: id.into(), what: What::Shifts(track, still), child: el.into_any_element() } }
    /// Something small that pops as it's lit, the `turn`-th of its row a little later than the one before.
    pub fn pops(self: &Rc<Self>, id: impl Into<ElementId>, lit: bool, turn: usize, el: impl IntoElement) -> Does { Does { motion: self.clone(), id: id.into(), what: What::Pops(lit, turn), child: el.into_any_element() } }
    fn popped(&self, id: ElementId, lit: bool, turn: usize, b: Bounds<Pixels>, cx: &App) -> Option<Moving> {
        let mut all = self.lit.borrow_mut();
        let (was, way) = all.entry(id).or_insert((lit, None));
        if std::mem::replace(was, lit) != lit { *way = lit.then(|| { let takes = ms(140 + 50 * turn.min(6) as u64); Moving::new().grow(b.center(), 0.4, takes, ease).fade(0.2, 1., takes, evenly) }) }
        way.take_if(|m| m.done(cx) || self.off(cx));
        way.clone()
    }
}
/// `off` of the way from `to` back to `from`.
fn between(to: Bounds<Pixels>, from: Bounds<Pixels>, off: f32) -> Bounds<Pixels> {
    let mix = |to: Pixels, from: Pixels| to + (from - to) * off;
    Bounds { origin: point(mix(to.origin.x, from.origin.x), mix(to.origin.y, from.origin.y)), size: size(mix(to.size.width, from.size.width), to.size.height) }
}
/// How many figures it has after the point.
fn places(v: f64) -> usize { woke_ui::text_input::show_number(v).split_once('.').map_or(0, |(_, d)| d.len().min(3)) }

enum What { Shifts(Rc<Cell<Bounds<Pixels>>>, bool), Pops(bool, usize), Arrives }
/// A part with a movement of its own, laid out as if it had none.
pub(crate) struct Does { motion: Rc<Motion>, id: ElementId, what: What, child: AnyElement }
impl Element for Does {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> { None }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> { None }
    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, w: &mut Window, cx: &mut App) -> (LayoutId, ()) { (self.child.request_layout(w, cx), ()) }
    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), w: &mut Window, cx: &mut App) { self.child.prepaint(w, cx); }
    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, b: Bounds<Pixels>, _: &mut (), _: &mut (), w: &mut Window, cx: &mut App) {
        let way = match &self.what {
            What::Shifts(track, still) => { let t = track.get(); self.motion.way(self.id.clone(), Some(Bounds { origin: b.origin - t.origin, ..b }), t.size.width, *still, cx).0 }
            What::Arrives => self.motion.arrived(&self.id, cx),
            What::Pops(lit, turn) => self.motion.popped(self.id.clone(), *lit, *turn, b, cx),
        };
        let child = &mut self.child;
        match way { Some(m) => w.with_moving(&m, |w| child.paint(w, cx)), None => child.paint(w, cx) }
    }
}
