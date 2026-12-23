//! One thing dragged along a track. The value moves with the mouse and is
//! handed over when you let go.
use super::On;
use gpui::{App, Bounds, DispatchPhase, ElementId, Entity, MouseMoveEvent, MouseUpEvent, Pixels, Window, canvas, prelude::*};
use std::rc::Rc;

/// The handle held, and its value now.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Held(pub Option<(usize, f64)>);
impl Held {
    pub fn value(&self, i: usize) -> Option<f64> { self.0.filter(|h| h.0 == i).map(|h| h.1) }
}
pub fn held(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Entity<Held> { window.use_keyed_state(id, cx, |_, _| Held::default()) }

pub fn part(b: Bounds<Pixels>, x: Pixels) -> f64 { if b.size.width <= Pixels::ZERO { 0. } else { f64::from((x - b.left()) / b.size.width).clamp(0., 1.) } }

/// Lies over the track and follows the mouse while something is held.
/// `value`: the held handle's value at a spot of the track, 0 to 1.
pub fn follow(state: Entity<Held>, value: Rc<dyn Fn(usize, f64) -> f64>, done: On<(usize, f64)>) -> impl IntoElement {
    canvas(|_, _, _| (), move |b, _, window, cx| {
        if state.read(cx).0.is_none() { return }
        let s = state.clone();
        window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
            if phase != DispatchPhase::Capture { return }
            s.update(cx, |s, cx| if let Some(h) = &mut s.0 {
                let v = value(h.0, part(b, e.position.x));
                if v != h.1 { h.1 = v; cx.notify() }
            });
            cx.stop_propagation();
        });
        window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture { return }
            let got = state.update(cx, |s, cx| { cx.notify(); s.0.take() });
            if let Some(h) = got { done(h, window, cx) }
        });
    }).absolute().top_0().left_0().size_full()
}
