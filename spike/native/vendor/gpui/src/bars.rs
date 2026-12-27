//! Not in the published crate: the bar at the right edge of whatever scrolls down, in a part of a window
//! that is drawn `with_scroll_bars`. The part never knows: an element with `overflow_y_scroll` and an id gets
//! one while there is more than fits, as does a `list` (`reset_with_uniform_height` tells it about how long it is before all of it was drawn), and its children have that much less room, as with the web's `overflow: auto`.
//! What is put off till later (popups, tooltips) has none.
use crate::fault::and_then_always;
use crate::{
    AnyElement, App, Bounds, DispatchPhase, Element, ElementId, GlobalElementId, Hitbox,
    InspectorElementId, IntoElement, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Size, Window, point, px, size,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// How such a bar looks.
pub trait ScrollBars {
    /// How wide it is, and how much less room there is beside it.
    fn width(&self) -> Pixels;
    /// `lit`: the mouse is on the thumb, or holds it. The thumb is painted in [`Window::with_thumb`].
    fn paint(&self, bar: Bounds<Pixels>, thumb: Bounds<Pixels>, lit: bool, window: &mut Window);
}
thread_local! { static NOW: RefCell<Option<Rc<dyn ScrollBars>>> = const { RefCell::new(None) }; }

/// Draws `child` with a bar on all that scrolls down in it.
pub fn with_scroll_bars(bars: Rc<dyn ScrollBars>, child: impl IntoElement) -> Barred {
    Barred { bars, child: child.into_any_element() }
}
/// See [`with_scroll_bars`].
pub struct Barred {
    bars: Rc<dyn ScrollBars>,
    child: AnyElement,
}
impl Barred {
    fn run<R>(&mut self, f: impl FnOnce(&mut AnyElement) -> R) -> R {
        let mut was = NOW.replace(Some(self.bars.clone()));
        and_then_always(&mut was, |_| f(&mut self.child), |was| NOW.set(was.take()))
    }
}
impl Element for Barred {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }
    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.run(|child| child.request_layout(window, cx)), ())
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.run(|child| {
            child.prepaint(window, cx);
        });
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.run(|child| child.paint(window, cx));
    }
}

pub(crate) fn now() -> Option<Rc<dyn ScrollBars>> {
    NOW.with_borrow(Clone::clone)
}

/// What an element keeps of its bar between frames.
#[derive(Default)]
pub(crate) struct BarState {
    /// It had more than fits, so the room of a bar is kept free.
    pub needed: bool,
    /// The box and its content when the bar last went, and how many frames ago.
    went: Option<(Size<Pixels>, Pixels, u8)>,
    /// Beside a bar this content fits in this box, and without one it doesn't: the room stays.
    tight: Option<(Size<Pixels>, Pixels)>,
    /// How often in a row it came straight back in a box of this size.
    back: u8,
    /// Where on the thumb it is held.
    held: Rc<Cell<Option<Pixels>>>,
}
impl BarState {
    /// Thought to be needed till a frame knows better: a long list needs no second frame then.
    pub fn likely() -> BarState {
        BarState { needed: true, ..Default::default() }
    }
    /// `most`: how far it scrolls now, in a box of this size. True: the next frame is laid out anew.
    /// A bar whose going makes the content too high again would come and go with every frame, so its room stays then.
    pub fn see(&mut self, most: Pixels, of: Size<Pixels>, content: Pixels) -> bool {
        let over = most >= px(1.);
        if self.tight.is_some_and(|t| t.0 != of) {
            (self.tight, self.back) = (None, 0);
        }
        // What is in it may take a frame or two to follow the width it got.
        let went = self.went.take().filter(|w| w.0 == of && w.2 < SETTLES);
        if self.needed {
            if over {
                return false;
            }
            // Content that is thrown anew each time is never the same twice: it had its tries.
            if self.back >= TRIES || self.tight == Some((of, content)) {
                return false;
            }
            self.went = Some((of, content, 0));
        } else {
            if !over {
                self.went = went.map(|w| (w.0, w.1, w.2 + 1));
                if self.went.is_none() {
                    self.back = 0;
                }
                return false;
            }
            if let Some((of, content, _)) = went {
                self.tight = Some((of, content));
                self.back += 1;
            }
        }
        self.needed = !self.needed;
        true
    }
}
const SETTLES: u8 = 3;
const TRIES: u8 = 3;
/// The bar of this frame.
pub(crate) struct Bar {
    bars: Rc<dyn ScrollBars>,
    hitbox: Hitbox,
    most: Pixels,
    held: Rc<Cell<Option<Pixels>>>,
}
/// How long the thumb is and how far down, for a view of `high` onto `high + most`.
fn thumb(high: f32, most: f32, at: f32) -> (f32, f32) {
    let long = (high * high / (high + most)).max(24.).min(high);
    (long, (high - long) * (at / most).clamp(0., 1.))
}
impl Bar {
    /// `most`: how far it scrolls. The children have their place already, so the bar is over them.
    pub fn place(
        bars: Rc<dyn ScrollBars>,
        inside: Bounds<Pixels>,
        most: Pixels,
        state: &BarState,
        window: &mut Window,
    ) -> Bar {
        let wide = bars.width();
        let bar = Bounds::new(point(inside.right() - wide, inside.top()), size(wide, inside.size.height));
        let hitbox = window.insert_hitbox(bar, crate::HitboxBehavior::Normal);
        Bar { bars, hitbox, most, held: state.held.clone() }
    }
    /// `at`: how far down it is. `go` scrolls it to there.
    pub fn paint(self, at: Pixels, glided: Option<&crate::wheel::Glided>, go: impl Fn(Pixels) + 'static, window: &mut Window) {
        let (bar, most) = (self.hitbox.bounds, f32::from(self.most));
        let high = f32::from(bar.size.height);
        if high < 1. || most <= 0. {
            return;
        }
        let (long, down) = thumb(high, most, f32::from(at));
        let thumb = Bounds::new(point(bar.left(), bar.top() + px(down)), size(bar.size.width, px(long)));
        let on = move |window: &Window, hitbox: &Hitbox| hitbox.is_hovered(window) && thumb.contains(&window.mouse_position());
        let lit = self.held.get().is_some() || on(window, &self.hitbox);
        window.thumb = glided.map(|g| g.along((high - long) / most));
        self.bars.paint(bar, thumb, lit, window);
        window.thumb = None;
        window.set_cursor_style(crate::CursorStyle::Arrow, &self.hitbox);
        let to = Rc::new(move |y: Pixels, grab: Pixels, window: &mut Window| {
            let part = f32::from(y - grab - bar.top()) / (high - long).max(1.);
            go(px(part.clamp(0., 1.) * most));
            window.refresh();
        });
        let (held, hitbox, come) = (self.held.clone(), self.hitbox.clone(), to.clone());
        window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
            // Not on the way in: a press beside a menu shuts it, here too.
            if phase != DispatchPhase::Bubble || e.button != MouseButton::Left || !hitbox.is_hovered(window) {
                return;
            }
            // Beside the thumb it comes to the mouse.
            let grab = if thumb.contains(&e.position) { e.position.y - thumb.top() } else { px(long / 2.) };
            held.set(Some(grab));
            come(e.position.y, grab, window);
            cx.stop_propagation();
        });
        let (held, hitbox) = (self.held.clone(), self.hitbox);
        window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture {
                return;
            }
            let Some(grab) = held.get() else {
                if on(window, &hitbox) != lit {
                    window.refresh();
                }
                return;
            };
            // Let go outside the window.
            if e.pressed_button != Some(MouseButton::Left) {
                held.set(None);
                return window.refresh();
            }
            to(e.position.y, grab, window);
            cx.stop_propagation();
        });
        let held = self.held;
        window.on_mouse_event(move |_: &MouseUpEvent, phase, window, _| {
            if phase == DispatchPhase::Capture && held.take().is_some() {
                window.refresh();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::thumb;
    #[test]
    fn it_shows_how_far_down() {
        assert_eq!(
            [thumb(100., 100., 0.), thumb(100., 100., 100.), thumb(100., 9_900., 9_900.)],
            [(50., 0.), (50., 50.), (24., 76.)]
        );
    }
}
