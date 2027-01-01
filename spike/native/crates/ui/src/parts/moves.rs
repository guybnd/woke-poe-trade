//! What moves, how far and for how long, as today's app has it (motion.ts, theme.css). A part is there and works
//! from its first frame on: only its picture moves, with nothing drawn anew for it (`gpui::Moving`). With animations
//! off, by the app's setting or by Windows' own, nothing of this is done at all.
use gpui::{AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId, Moving, Pixels, Point, Position, SharedString, Style, Window, bezier, evenly, from_below, point, prelude::*, px};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

const fn ms(n: u64) -> Duration { Duration::from_millis(n) }
/// `--w-ease`: quick at first, slow at the end.
pub fn ease(x: f32) -> f32 { bezier(0.2, 0.8, 0.2, 1., x) }
/// A window or a menu that opens (`.w-enter`).
pub fn opens() -> Moving { Moving::new().slide(from_below(6.), ms(120), ease).fade(0., 1., ms(120), ease) }
/// A window that grows out of what was pressed: a search on the toolbar, an item in the game.
pub fn grows(out_of: Point<Pixels>) -> Moving { Moving::new().grow(out_of, 0.08, ms(200), ease).fade(0.2, 1., ms(200), ease) }
/// A window that shuts (`w-close`).
pub fn shuts() -> Moving { Moving::new().fade(1., 0., SHUTS, evenly) }
pub const SHUTS: Duration = ms(120);
pub const NOTE_GOES: Duration = ms(160);
/// A note comes in from the side, and fades away (`w-toast`).
pub fn note_comes() -> Moving { Moving::new().slide(point(px(14.), px(0.)), ms(160), ease).fade(0., 1., ms(120), ease) }
pub fn note_goes() -> Moving { Moving::new().fade(1., 0., NOTE_GOES, evenly) }
/// The shade behind the windows (`.w-backdrop`).
pub fn shade_comes() -> Moving { Moving::new().fade(0., 1., ms(140), ease) }
/// The note that the app is ready (LoadingAnimation.vue).
pub fn ready_comes() -> Moving { Moving::new().slide(from_below(10.), ms(250), css_ease).fade(0., 1., ms(250), css_ease) }
pub fn ready_goes() -> Moving { Moving::new().fade(1., 0., READY_GOES, css_ease) }
pub const READY_GOES: Duration = ms(400);
/// CSS's own `ease`.
fn css_ease(x: f32) -> f32 { bezier(0.25, 0.1, 0.25, 1., x) }
/// A small list beside what opened it (`w-popover`).
pub fn popover_comes() -> Moving { Moving::new().fade(0., 1., ms(120), evenly) }
/// The page of another tab, from the side that tab is on.
pub fn page_comes(right: bool) -> Moving { Moving::new().slide(point(px(if right { 28. } else { -28. }), px(0.)), ms(150), ease).fade(0., 1., ms(150), ease) }

/// The head of a part that opens and shuts under it: what that moves glides there (motion.ts, `glideFold`).
/// Not for one that opens a menu. The head needs an id of its own.
pub trait Folds: ParentElement + Sized { fn folds(self, open: bool) -> Self { self.child(FoldMark(open, HERE.get())) } }
impl<T: ParentElement> Folds for T {}
struct FoldMark(bool, /** It opens and shuts at once. */ bool);
impl Element for FoldMark {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> { Some("folds".into()) }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> { None }
    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, w: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        let all = gpui::Edges::all(px(0.).into());
        (w.request_layout(Style { position: Position::Absolute, inset: all, ..Style::default() }, None, cx), ())
    }
    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut Window, _: &mut App) {}
    fn paint(&mut self, id: Option<&GlobalElementId>, _: Option<&InspectorElementId>, b: Bounds<Pixels>, _: &mut (), _: &mut (), w: &mut Window, cx: &mut App) { if let Some(id) = id.filter(|_| !self.1) { w.fold_head(id, b, self.0, ms(130), ease, cx) } }
}

thread_local! { static HERE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) } }
/// What is made till this goes stands still, for a window with a switch of its own. Held through its `render`.
pub struct Still(bool);
pub fn still(on: bool) -> Still { Still(HERE.replace(on)) }
impl Drop for Still { fn drop(&mut self) { HERE.set(self.0) } }
/// This window's own switch alone.
pub fn here() -> bool { HERE.get() }
/// Nothing moves in what is made now: switched off for all of Woke, or for this window.
pub fn off(cx: &App) -> bool { HERE.get() || cx.reduce_motion() }
/// Something that goes on and on, drawn at `t` of each round. Standing still it's as at its start.
pub fn rounds<E: IntoElement + 'static>(id: impl Into<ElementId>, round: gpui::Animation, el: E, draw: impl Fn(E, f32) -> E + 'static) -> AnyElement {
    if HERE.get() { draw(el, 0.).into_any_element() } else { gpui::AnimationExt::with_animation(el, id, round.repeat(), draw).into_any_element() }
}

/// Something that is there or isn't: what it's called among those beside it, and how it comes and goes.
pub struct Part { n: u64, el: Option<AnyElement>, comes: Option<fn() -> Moving>, now: Option<Moving>, turn: usize, goes: Option<fn() -> Moving> }
pub fn part(n: u64, el: impl IntoElement) -> Part { Part { n, el: Some(el.into_any_element()), comes: None, now: None, turn: 0, goes: None } }
impl Part {
    pub fn comes(mut self, how: fn() -> Moving) -> Part { self.comes = Some(how); self }
    /// It's in this movement now, whenever that began. `turn`: the how many-th of its kind, which starts with nothing of the last one's.
    pub fn moving(mut self, now: Option<Moving>, turn: usize) -> Part { (self.now, self.turn) = (now, turn); self }
    pub fn goes(mut self, how: fn() -> Moving) -> Part { self.goes = Some(how); self }
}
pub fn window(n: u64, el: impl IntoElement) -> Part { part(n, el).comes(opens).goes(shuts) }
/// One that is drawn elsewhere, as `Came::kept` with the number `key` gives. Only its picture is wanted here once it went.
pub fn elsewhere(n: u64) -> Part { Part { el: None, ..part(n, gpui::Empty) } }
pub fn key(id: &'static str, n: u64) -> u64 { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); (id, n).hash(&mut h); h.finish() }
pub fn note(n: u64, el: impl IntoElement) -> Part { part(n, el).comes(note_comes).goes(note_goes) }

/// One that was drawn last, or is on its way out since that time.
struct Was { n: u64, key: u64, comes: Option<Moving>, how: Option<fn() -> Moving>, going: Option<(Moving, Instant)> }
#[derive(Default)]
struct Shown(Vec<Was>);
/// One that went may be drawn a little late, and is gone all the same after this.
const LATE: Duration = ms(600);

/// Those that are there now, each on its way in if it just came, and between them the pictures of those that just went.
/// Asked for on every draw, also with none: that's how it hears that they went.
pub fn come_and_go(id: &'static str, all: Vec<Part>, w: &mut Window, cx: &mut App) -> Vec<AnyElement> {
    let kept = w.use_keyed_state(id, cx, |_, _| Rc::new(RefCell::new(Shown::default()))).read(cx).clone();
    let (moves, now) = (!off(cx), cx.background_executor().now());
    let mut was = std::mem::take(&mut kept.borrow_mut().0);
    was.retain(|x| moves && x.going.as_ref().is_none_or(|(m, since)| !m.done(cx) && now.saturating_duration_since(*since) < LATE));
    let mut out = Vec::with_capacity(all.len());
    let mut next = Vec::with_capacity(all.len());
    let here: Vec<u64> = all.iter().map(|p| p.n).collect();
    // Those that went stay over the one they were drawn over.
    let mut gone: Vec<(Option<u64>, Was)> = vec![];
    let mut under = None;
    let mut old = vec![];
    for mut x in was {
        if x.going.is_none() && here.contains(&x.n) { under = Some(x.n); old.push(x); continue }
        // Back before it was gone: it comes anew.
        if here.contains(&x.n) { continue }
        if x.going.is_none() { let Some(how) = x.how else { continue }; let m = how(); drawn_out(m.clone(), w, cx); x.going = Some((m, now)) }
        gone.push((under, x));
    }
    let mut ghosts = |at: Option<u64>, out: &mut Vec<AnyElement>, next: &mut Vec<Was>| for (_, x) in gone.extract_if(.., |g| g.0 == at) {
        if let Some((m, _)) = &x.going { out.push(Ghost { key: x.key, moving: m.clone() }.into_any_element()) }
        next.push(x);
    };
    ghosts(None, &mut out, &mut next);
    for p in all {
        let x = old.iter().position(|x| x.n == p.n).map(|i| old.swap_remove(i));
        let mut x = x.unwrap_or_else(|| Was { n: p.n, key: key(id, p.n), comes: p.comes.filter(|_| moves).map(|f| f()), how: None, going: None });
        if p.comes.is_none() { x.comes = p.now.filter(|_| moves) }
        if !moves || x.comes.as_ref().is_some_and(|m| m.done(cx)) { x.comes = None }
        x.how = p.goes;
        if let Some(child) = p.el { out.push(Moved { id: Some(ElementId::from((SharedString::from(format!("part-{}", x.key)), p.turn))), child, moving: x.comes.clone(), key: p.goes.map(|_| x.key) }.into_any_element()) }
        next.push(x);
        ghosts(Some(p.n), &mut out, &mut next);
    }
    kept.borrow_mut().0 = next;
    out
}

/// Drawn once more when it's over: the last picture would hold on to all that went, pictures and words.
fn drawn_out(m: Moving, w: &mut Window, cx: &mut App) {
    let view = w.current_view();
    cx.spawn(async move |cx| {
        cx.background_executor().timer(m.lasts() + ms(20)).await;
        // Its first frame may have been a little late.
        for _ in 0..15 { if cx.update(|cx| m.done(cx)) { break } cx.background_executor().timer(ms(20)).await }
        cx.update(|cx| cx.notify(view));
    }).detach();
}

/// The same thing in a movement, laid out as if it weren't.
pub fn moved(el: impl IntoElement, moving: Option<Moving>) -> Moved { Moved { id: None, child: el.into_any_element(), moving, key: None } }
pub struct Moved { id: Option<ElementId>, child: AnyElement, moving: Option<Moving>, key: Option<u64> }
impl Element for Moved {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> { self.id.clone() }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> { None }
    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, w: &mut Window, cx: &mut App) -> (LayoutId, ()) { (self.child.request_layout(w, cx), ()) }
    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), w: &mut Window, cx: &mut App) { self.child.prepaint(w, cx); }
    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), w: &mut Window, cx: &mut App) {
        let child = &mut self.child;
        let mut paint = |w: &mut Window| match &self.moving { Some(m) => w.with_moving(m, |w| child.paint(w, cx)), None => child.paint(w, cx) };
        match self.key { Some(key) => w.with_kept(key, paint), None => paint(w) }
    }
}

/// The picture of one that went. Nothing in it hears the mouse.
struct Ghost { key: u64, moving: Moving }
impl Element for Ghost {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> { None }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> { None }
    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, w: &mut Window, cx: &mut App) -> (LayoutId, ()) { (w.request_layout(Style { position: Position::Absolute, ..Style::default() }, None, cx), ()) }
    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut Window, _: &mut App) {}
    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), w: &mut Window, _: &mut App) { w.paint_kept(self.key, &self.moving); }
}

/// Something that just opened, for as long as it's there without a frame between. `id`: another one in its place comes anew.
pub fn came(id: impl Into<ElementId>, how: fn() -> Moving, el: impl IntoElement) -> Came { Came { id: id.into(), how, child: el.into_any_element(), key: None, still: HERE.get() } }
/// A menu that just opened.
pub fn menu(id: impl Into<ElementId>, el: impl IntoElement) -> Came { came(id, opens, el) }
pub struct Came { id: ElementId, how: fn() -> Moving, child: AnyElement, key: Option<u64>, still: bool }
impl Came { /** Its picture stays for when it's gone. */ pub fn kept(mut self, key: u64) -> Came { self.key = Some(key); self } }
impl Element for Came {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> { Some(self.id.clone()) }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> { None }
    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, w: &mut Window, cx: &mut App) -> (LayoutId, ()) { (self.child.request_layout(w, cx), ()) }
    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), w: &mut Window, cx: &mut App) { self.child.prepaint(w, cx); }
    fn paint(&mut self, id: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), w: &mut Window, cx: &mut App) {
        let still = self.still || cx.reduce_motion();
        let moving = id.map(|id| w.with_element_state(id, |was: Option<Moving>, _| { let m = was.unwrap_or_else(|| if still { Moving::new() } else { (self.how)() }); (m.clone(), m) }));
        let (key, child) = (self.key, &mut self.child);
        let paint = |w: &mut Window| match moving.filter(|m| !still && !m.done(cx)) { Some(m) => w.with_moving(&m, |w| child.paint(w, cx)), None => child.paint(w, cx) };
        match key { Some(key) => w.with_kept(key, paint), None => paint(w) }
    }
}
