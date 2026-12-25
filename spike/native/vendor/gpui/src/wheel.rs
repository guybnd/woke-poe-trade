//! Not in the published crate: what scrolls glides there, as in the web, and the middle button pans it.
//!
//! A turn of the wheel moves what scrolls to where it ends at once: it's laid out and drawn there, one time, with the
//! strip it comes from as well. What glides is the finished picture (`moves.rs`). A turn meanwhile starts from where it's
//! seen and as fast as it goes, so a quick spin is never behind by more than one glide. A press stops it where it is
//! seen: what is under the mouse is what is pressed.
//!
//! The curve, the times and how far a notch goes are Chromium's (`scroll_offset_animation_curve.cc`,
//! `web_input_event_builders_win.cc`), as is how fast the middle button pans (`autoscroll_controller.cc`).
use crate::moves::Group;
use crate::scroll_keys::Of;
use crate::{
    App, Bounds, ContentMask, CursorStyle, Edges, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Moving, Pixels, Point, ScrollDelta, ScrollEvent, Size, Task, Window, WindowId, point, px,
};
use std::any::Any;
use std::cell::RefCell;
use std::time::Duration;

/// What the wheel's line is worth: three of them are a notch.
const LINE: f32 = 100. / 3.;
/// Less than this at a time is a wheel without notches, or a touchpad: that is smooth by itself.
const FINE: f32 = 30.;
/// How long a key takes.
const KEY: Duration = Duration::from_millis(150);
/// Nothing pans while the mouse is this near to where the button went down.
const REST: f32 = 15.;
/// The picture of a pan reaches so far on, and is drawn anew this often.
const AHEAD: f32 = 150.;
const ANEW: Duration = Duration::from_millis(100);
/// The same with nothing that glides.
const JUMPS: Duration = Duration::from_millis(50);

/// How it goes to its new place.
pub(crate) enum How {
    Wheel,
    Key,
    /// As fast all the way.
    Even(Duration),
}
struct Glide {
    window: WindowId,
    of: Of,
    way: Moving,
    /// From how far off.
    from: Point<Pixels>,
    takes: Duration,
    /// Where it was put, to know when something else moved it.
    put: (usize, Point<Pixels>),
}
#[derive(PartialEq)]
enum Held {
    /// It went down.
    Down,
    /// It went off with the button down, which ends it.
    Drags,
    /// The button is up again: the next press ends it.
    Stays,
}
struct Pan {
    window: WindowId,
    of: Of,
    from: Point<Pixels>,
    held: Held,
    /// Pixels in a millisecond, down.
    speed: f32,
    next: Option<Task<()>>,
}
thread_local! {
    static GLIDES: RefCell<Vec<Glide>> = const { RefCell::new(vec![]) };
    static PAN: RefCell<Option<Pan>> = const { RefCell::new(None) };
}

/// How far it goes, and whether it glides there. `high`: of what scrolls.
pub(crate) fn far(delta: &ScrollDelta, high: Pixels) -> (Point<Pixels>, bool) {
    let ScrollDelta::Lines(lines) = delta else { return (delta.pixel_delta(px(LINE)), false) };
    // Windows can be told to go a page at a time, and says that with its largest number.
    let of = |l: f32| if l.abs() > 1e6 { crate::scroll_keys::page(high) * (l / u32::MAX as f32) } else { px(l * LINE) };
    let by = point(of(lines.x), of(lines.y));
    (by, by.x.abs().max(by.y.abs()) >= px(FINE))
}
/// The larger of both, with its sign.
fn most(p: Point<Pixels>) -> f32 {
    let (x, y) = (f32::from(p.x), f32::from(p.y));
    if x.abs() > y.abs() { x } else { y }
}
/// How long the wheel's glide takes: the shorter the further.
fn takes(far: f32) -> Duration {
    Duration::from_secs_f32((14. - far.abs() / 60.).clamp(6., 12.) / 60.)
}

/// It has just been moved by `by`, in a view of this size: it glides there.
pub(crate) fn went(of: &Of, by: Point<Pixels>, high: Size<Pixels>, how: How, window: &Window, cx: &App) {
    let id = window.handle.window_id();
    GLIDES.with_borrow_mut(|all| {
        let now = cx.background_executor().now();
        let old = all.iter().position(|g| g.window == id && g.of.same(of)).map(|i| all.swap_remove(i)).filter(|g| !g.way.is_over(now));
        all.retain(|g| g.of.is_there() && !g.way.is_over(now));
        let Some(put) = of.put().filter(|_| !cx.reduce_motion()) else { return };
        let left = old.as_ref().map_or(Point::default(), |g| g.from * g.way.off(cx));
        // What it shows on its way is never further off than what one can see.
        let from = left - by;
        let from = point(from.x.clamp(-high.width, high.width), from.y.clamp(-high.height, high.height));
        let to_go = -most(from);
        if to_go.abs() < 0.5 {
            return;
        }
        let (takes, even) = match how {
            How::Wheel => (takes(to_go), false),
            How::Key => (KEY, false),
            How::Even(takes) => (takes, true),
        };
        let way = Moving::new();
        let (way, takes) = if even {
            (way.slide(from, takes, crate::evenly), takes)
        } else {
            // Pixels a second.
            let speed = old.map_or(0., |g| -most(g.from) * g.way.slope(now) / g.takes.as_secs_f32());
            // Back the other way it starts from rest.
            let speed = if speed * to_go > 0. { speed } else { 0. };
            let takes = if speed == 0. { takes } else { takes.min(Duration::from_secs_f32(to_go / speed * 2.5)) };
            (way.slide_on(from, takes, speed * takes.as_secs_f32() / to_go), takes)
        };
        way.begin_at(now);
        all.push(Glide { window: id, of: of.clone(), way, from, takes, put });
    })
}

/// One that glides, while it's drawn.
#[derive(Clone)]
pub(crate) struct Glided {
    way: Moving,
    /// How far past its edges it's seen on its way.
    pub over: Edges<Pixels>,
}
impl Glided {
    /// What goes along with it, the other way and so much less far.
    pub fn along(&self, part: f32) -> (Moving, f32) {
        (self.way.clone(), -f32::from(self.way.from().y) * part)
    }
}
/// More of it is drawn under its foot: what a part that opens in it pushes out there.
pub(crate) fn roomier(glided: Option<Glided>, under: Pixels) -> Option<Glided> {
    if under <= px(0.) {
        return glided;
    }
    let mut g = glided.unwrap_or_else(|| Glided { way: Moving::new(), over: Edges::default() });
    g.over.bottom += under;
    Some(g)
}
/// How this glides now. Asked once a frame, before what is in it has its place.
pub(crate) fn glided(of: &Of, window: &Window, cx: &App) -> Option<Glided> {
    let id = window.handle.window_id();
    GLIDES.with_borrow_mut(|all| {
        let i = all.iter().position(|g| g.window == id && g.of.same(of))?;
        let g = &all[i];
        // It's somewhere else by now: that jumps.
        let elsewhere = of.put().is_none_or(|(n, at)| n != g.put.0 || (at.x - g.put.1.x).abs() > px(0.5) || (at.y - g.put.1.y).abs() > px(0.5));
        if elsewhere || g.way.done(cx) || cx.reduce_motion() {
            all.swap_remove(i);
            return None;
        }
        let left = g.from * g.way.off(cx);
        let over = Edges { top: left.y.max(px(0.)), bottom: (-left.y).max(px(0.)), left: left.x.max(px(0.)), right: (-left.x).max(px(0.)) };
        Some(Glided { way: g.way.clone(), over })
    })
}
/// How far off this is seen from its place, for a part that draws only what can be seen.
pub(crate) fn left(of: &Of, window: Option<WindowId>, cx: &App) -> Point<Pixels> {
    GLIDES.with_borrow(|all| all.iter().find(|g| g.of.same(of) && window.is_none_or(|w| g.window == w)).map_or(Point::default(), |g| g.from * g.way.off(cx)))
}
/// It was laid out, and its place is counted otherwise now.
pub(crate) fn settle(of: &Of, window: &Window) {
    let id = window.handle.window_id();
    GLIDES.with_borrow_mut(|all| if let Some(g) = all.iter_mut().find(|g| g.window == id && g.of.same(of)) && let Some(put) = of.put() { g.put = put })
}
/// All that glides in this window stays where it's seen. True: there was something.
fn stop(window: &Window) -> bool {
    let id = window.handle.window_id();
    // Not shown yet at all: it's where it was.
    let seen = window.rendered_frame.scene.groups.shown;
    let mine: Vec<_> = GLIDES.with_borrow_mut(|all| all.extract_if(.., |g| g.window == id).collect());
    let mut any = false;
    for g in mine {
        let left = g.from * seen.map_or(1., |seen| g.way.off_at(seen));
        if most(left).abs() >= 0.5 && !seen.is_some_and(|seen| g.way.is_over(seen)) {
            g.of.shift(left);
            any = true;
        }
    }
    any
}

impl Window {
    /// What is worth drawing here: all that can be seen, and what a part that glides shows on its way.
    /// For what draws only that; asked while it gets its place.
    pub fn in_reach(&self) -> Bounds<Pixels> {
        self.content_mask().bounds.extend(self.reach)
    }
    /// What is in a part that glides gets its place.
    pub(crate) fn reaching<R>(&mut self, g: Option<&Glided>, f: impl FnOnce(&mut Self) -> R) -> R {
        let Some(g) = g else { return f(self) };
        let was = self.reach;
        // A wide reach of the one around it is of no use past this one's own edge.
        self.reach = Edges { top: was.top + g.over.top, right: was.right + g.over.right, bottom: was.bottom + g.over.bottom, left: was.left + g.over.left };
        let result = f(self);
        self.reach = was;
        result
    }
    /// Paints what is in it, on its way.
    pub(crate) fn gliding<R>(&mut self, g: Option<&Glided>, f: impl FnOnce(&mut Self) -> R) -> R {
        let Some(g) = g else { return f(self) };
        let seen = self.content_mask().bounds;
        let depth = self.next_frame.scene.groups.depth();
        let outer = self.next_frame.scene.groups.now();
        let scale = self.scale_factor();
        self.next_frame.scene.groups.begin(Group::new(g.way.clone(), outer).slides(scale).always_within(seen.scale(scale)));
        // Not cut to what was seen before: the picture is, once it's in its place.
        self.content_mask_stack.push(ContentMask { bounds: seen.extend(g.over) });
        let result = f(self);
        self.content_mask_stack.pop();
        self.next_frame.scene.groups.back_to(depth);
        result
    }

    /// Paints the thumb of a scroll bar ([`crate::ScrollBars`]): it goes along with what glides.
    pub fn with_thumb<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let Some((way, from)) = self.thumb.take() else { return f(self) };
        let depth = self.next_frame.scene.groups.depth();
        let (outer, scale) = (self.next_frame.scene.groups.now(), self.scale_factor());
        self.next_frame.scene.groups.begin(Group::new(way, outer).from(from * scale));
        let result = f(self);
        self.next_frame.scene.groups.back_to(depth);
        result
    }

    /// Before the parts hear of it. True: none of them does.
    pub(crate) fn wheel_hears(&mut self, event: &dyn Any, cx: &mut App) -> bool {
        let id = self.handle.window_id();
        let pans = PAN.with_borrow(|p| p.as_ref().is_some_and(|p| p.window == id));
        if event.is::<MouseDownEvent>() {
            let ends = pans && end_pan();
            if stop(self) {
                self.refresh();
                self.draw(cx).clear(cx);
            }
            if ends {
                self.reset_cursor_style(cx);
            }
            return ends;
        }
        if !pans {
            return false;
        }
        if event.is::<ScrollEvent>() {
            self.pan_ends(cx);
        } else if let Some(e) = event.downcast_ref::<MouseMoveEvent>() {
            self.pan_to(e.position, cx);
        } else if let Some(e) = event.downcast_ref::<MouseUpEvent>() {
            let ends = PAN.with_borrow_mut(|p| p.as_mut().is_some_and(|p| {
                if p.held == Held::Down && e.button == MouseButton::Middle {
                    p.held = Held::Stays;
                }
                p.held == Held::Drags
            }));
            if ends {
                self.pan_ends(cx);
            }
        }
        false
    }
    /// Where it's seen it stays, and the mouse has its own sign again.
    pub(crate) fn pan_ends(&mut self, cx: &mut App) {
        let id = self.handle.window_id();
        if !PAN.with_borrow(|p| p.as_ref().is_some_and(|p| p.window == id)) {
            return;
        }
        end_pan();
        if stop(self) {
            self.refresh();
        }
        self.reset_cursor_style(cx);
    }
    /// After a draw: what panned isn't there any more.
    pub(crate) fn pan_seen(&mut self) {
        let id = self.handle.window_id();
        if PAN.with_borrow(|p| p.as_ref().is_some_and(|p| p.window == id && crate::scroll_keys::part(&p.of, id).is_none())) {
            end_pan();
        }
    }
    /// A press that nothing took.
    pub(crate) fn wheel_pressed(&mut self, e: &MouseDownEvent) {
        if e.button != MouseButton::Middle {
            return;
        }
        let Some(of) = crate::scroll_keys::under_mouse(self) else { return };
        let window = self.handle.window_id();
        PAN.set(Some(Pan { window, of, from: e.position, held: Held::Down, speed: 0., next: None }));
    }
    fn pan_to(&mut self, at: Point<Pixels>, cx: &mut App) {
        let starts = PAN.with_borrow_mut(|p| {
            let p = p.as_mut()?;
            let by = f32::from(at.y - p.from.y);
            let speed = speed(by);
            if speed == p.speed {
                return None;
            }
            if p.held == Held::Down {
                p.held = Held::Drags;
            }
            let turned = speed * p.speed <= 0.;
            p.speed = speed;
            // One that goes takes its new speed with its next picture.
            (turned || p.next.is_none()).then_some(())
        });
        if starts.is_some() {
            self.pan(cx);
        }
    }
    /// The next bit of the way.
    fn pan(&mut self, cx: &mut App) {
        let id = self.handle.window_id();
        let Some((of, speed)) = PAN.with_borrow_mut(|p| p.as_mut().filter(|p| p.window == id).map(|p| { p.next = None; (p.of.clone(), p.speed) })) else { return };
        let Some((view, size, end)) = crate::scroll_keys::part(&of, id) else { return self.pan_ends(cx) };
        let Some(now) = of.now() else { return self.pan_ends(cx) };
        let left = left(&of, Some(id), cx);
        // Where it's seen, and where that will be.
        let seen = now - left.y;
        let still = cx.reduce_motion();
        let far = speed * if still { JUMPS.as_millis() as f32 } else { AHEAD };
        let far = far.clamp(-f32::from(size.height), f32::from(size.height));
        let to = (seen + px(far)).clamp(px(0.), end);
        let goes = (to - seen).abs();
        if (to - now).abs() > px(0.01) || left.y != px(0.) {
            of.go(to);
            crate::scroll_keys::moved();
            let takes = if speed == 0. { 0. } else { f32::from(goes) / speed.abs() };
            went(&of, point(px(0.), now - to), size, How::Even(Duration::from_secs_f32(takes.max(1.) / 1000.)), self, cx);
            cx.notify(view);
        }
        if speed == 0. || goes < px(0.01) {
            return;
        }
        let next = self.spawn(cx, async move |cx| {
            cx.background_executor().timer(if still { JUMPS } else { ANEW }).await;
            cx.update(|window, cx| window.pan(cx)).ok();
        });
        PAN.with_borrow_mut(|p| if let Some(p) = p { p.next = Some(next) });
    }
}
/// Pixels in a millisecond, for so far from where the button went down.
fn speed(by: f32) -> f32 {
    if by.abs() <= REST { 0. } else { by.abs().powf(2.2) * 0.000008 * by.signum() }
}
fn end_pan() -> bool {
    PAN.take().is_some()
}
/// A key ends it too, and is heard all the same.
pub(crate) fn key(_: &KeyDownEvent, window: &mut Window, cx: &mut App) {
    window.pan_ends(cx);
}
/// The mouse's sign while the middle button pans.
pub(crate) fn cursor(window: WindowId) -> Option<CursorStyle> {
    PAN.with_borrow(|p| p.as_ref().filter(|p| p.window == window).map(|p| match p.speed {
        s if s < 0. => CursorStyle::ResizeUp,
        s if s > 0. => CursorStyle::ResizeDown,
        _ => CursorStyle::ResizeUpDown,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_notch_is_as_far_as_in_the_web() {
        let notch = |lines| far(&ScrollDelta::Lines(point(0., lines)), px(400.));
        assert_eq!((notch(-3.).0.y, notch(-3.).1), (px(-100.), true));
        assert!(!notch(-0.5).1, "a wheel without notches doesn't glide");
        // A page at a time.
        assert_eq!(f32::from(notch(-(u32::MAX as f32)).0.y).round(), -360.);
        assert_eq!(far(&ScrollDelta::Pixels(point(px(0.), px(-70.))), px(400.)), (point(px(0.), px(-70.)), false));
    }
    #[test]
    fn the_further_the_faster() {
        let ms = |far| takes(far).as_secs_f32() * 1000.;
        assert_eq!([ms(100.).round(), ms(-300.).round(), ms(600.).round()], [200., 150., 100.]);
    }
    #[test]
    fn it_pans_faster_further_off() {
        assert_eq!([speed(10.), speed(-15.)], [0., 0.]);
        assert!((speed(100.) - 0.201).abs() < 0.001 && (speed(-300.) + 2.25).abs() < 0.01);
    }
}
