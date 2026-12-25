//! The bar at the right edge of what scrolls, 8 wide: it shows how far down
//! you are, and is dragged. Nothing when all of it is in sight.
use super::look::*;
use gpui::{AnyElement, App, Bounds, DispatchPhase, ElementId, HitboxBehavior, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, ScrollHandle, Window, canvas, fill, point, prelude::*, px, size};

const WIDE: Pixels = px(8.);
/// How long the thumb is and how far down, for a view of `high` onto `high + most`.
fn thumb(high: f32, most: f32, at: f32) -> (f32, f32) {
    let long = (high * high / (high + most)).max(24.).min(high);
    (long, (high - long) * (at / most).clamp(0., 1.))
}
/// Put it after what `scroll` tracks, in the same `relative()` box.
pub fn scrollbar(id: impl Into<ElementId>, scroll: &ScrollHandle, w: &mut Window, cx: &mut App) -> AnyElement {
    // Where on the thumb it is held.
    let held = w.use_keyed_state(id, cx, |_, _| None::<Pixels>);
    let scroll = scroll.clone();
    canvas(|b, w, _| w.insert_hitbox(b, HitboxBehavior::Normal), move |b, hitbox, w, cx| {
        let most = f32::from(scroll.max_offset().y);
        if most < 1. || b.size.height < px(1.) { return }
        let high = f32::from(b.size.height);
        let (long, down) = thumb(high, most, -f32::from(scroll.offset().y));
        let thumb = Bounds::new(point(b.left(), b.top() + px(down)), size(b.size.width, px(long)));
        w.paint_quad(fill(thumb, if held.read(cx).is_some() { FRAME } else { PANEL_3 }).corner_radii(px(2.)));
        let to = move |y: Pixels, grab: Pixels, scroll: &ScrollHandle, w: &mut Window| {
            let part = f32::from(y - grab - b.top()) / (high - long).max(1.);
            scroll.set_offset(point(scroll.offset().x, px(-part.clamp(0., 1.) * most)));
            w.refresh();
        };
        let (s, h) = (scroll.clone(), held.clone());
        w.on_mouse_event(move |e: &MouseDownEvent, phase, w, cx| {
            if phase != DispatchPhase::Capture || e.button != MouseButton::Left || !hitbox.is_hovered(w) { return }
            // Beside the thumb it comes to the mouse.
            let grab = if thumb.contains(&e.position) { e.position.y - thumb.top() } else { px(long / 2.) };
            h.update(cx, |h, _| *h = Some(grab));
            to(e.position.y, grab, &s, w);
            cx.stop_propagation();
        });
        if held.read(cx).is_none() { return }
        let (s, h) = (scroll.clone(), held.clone());
        w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| if phase == DispatchPhase::Capture && let Some(grab) = *h.read(cx) {
            // Let go outside the window.
            if e.pressed_button != Some(MouseButton::Left) { h.update(cx, |h, _| *h = None); return w.refresh() }
            to(e.position.y, grab, &s, w);
            cx.stop_propagation();
        });
        w.on_mouse_event(move |_: &MouseUpEvent, phase, w, cx| if phase == DispatchPhase::Capture && held.read(cx).is_some() { held.update(cx, |h, _| *h = None); w.refresh() });
    }).absolute().top_0().right_0().bottom_0().w(WIDE).into_any_element()
}
#[cfg(test)]
mod tests {
    use super::thumb;
    #[test]
    fn it_shows_how_far_down() {
        assert_eq!([thumb(100., 100., 0.), thumb(100., 100., 100.), thumb(100., 9_900., 9_900.)], [(50., 0.), (50., 50.), (24., 76.)]);
    }
}
