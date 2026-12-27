//! A range with one thumb, and the Price bias made of it (BiasSlider.vue).
use crate::places::Placed as _;
use super::bits::{Spot, icon_button};
use super::drag::{Held, follow, held, part};
use super::number::number;
use super::reach::{ByKey, hold};
use super::{On, on};
use gpui::{AnyElement, App, Bounds, ElementId, HitboxBehavior, MouseButton, MouseDownEvent, MouseMoveEvent, SharedString, Window, canvas, div, fill, prelude::*, px, relative, size};
use std::rc::Rc;
use super::look::*;

#[derive(Clone, Copy)]
pub struct Range { pub min: f64, pub max: f64, pub step: f64 }
impl Range {
    fn at(&self, k: f64) -> f64 { (((self.max - self.min) * k / self.step).round() * self.step + self.min).clamp(self.min, self.max) }
    /// One step on, by the arrow keys.
    fn next(&self, v: f64, d: f64) -> f64 { (v + d * self.step).clamp(self.min, self.max) }
    fn of(&self, v: f64) -> f32 { ((v - self.min) / (self.max - self.min)).clamp(0., 1.) as f32 }
}
/// Fills its parent's width. `words` draws the number beside it, as it moves.
pub fn slider(id: impl Into<ElementId>, v: f64, r: Range, off: bool, set: On<f64>, window: &mut Window, cx: &mut App) -> (f64, AnyElement) {
    let id = id.into();
    let state = held(id.clone(), window, cx);
    let keys = hold(ElementId::from((id.clone(), "keys")), window, cx);
    let now = state.read(cx).value(0).unwrap_or(v);
    let spot = Spot::default();
    let press = {
        let (state, spot, keys) = (state.clone(), spot.clone(), keys.clone());
        move |e: &MouseDownEvent, window: &mut Window, cx: &mut App| {
            window.focus(&keys, cx);
            state.update(cx, |s, cx| { *s = Held(Some((0, r.at(part(spot.get(), e.position.x))))); cx.notify() });
            cx.stop_propagation();
        }
    };
    let k = r.of(now);
    let step = { let set = set.clone(); on(move |d: f64, w: &mut Window, cx: &mut App| { let n = r.next(v, d); if n != v { set(n, w, cx) } }) };
    // The handle stays inside the track.
    let way = || div().absolute().top_0().bottom_0().left(px(HANDLE / 2.)).right(px(HANDLE / 2.));
    let el = div().placed(id).relative().flex_1().min_w(px(40.)).h(px(18.)).when(off, |d| d.opacity(0.5)).when(!off, |d| d.cursor(crate::cursors::ROW).grip(&keys, step).on_mouse_down(MouseButton::Left, press))
        .child(div().absolute().left_0().right_0().top(px(2.)).h(px(14.)).bg(c(0)).border_1().border_l_3().border_r_3().border_color(c(0x4a3522)))
        .child(way().child(spot.mark()).child(handle(off).absolute().left(relative(k)).ml(px(-HANDLE / 2.)).top_0())
            .child(follow(state, Rc::new(move |_, k| r.at(k)), on(move |(_, n), w, cx| if n != v { set(n, w, cx) }))));
    (now, el.into_any_element())
}

/// How wide the handle is: its middle goes from half of that to as far from the other end.
pub const HANDLE: f32 = 30.;
/// The game's copper handle, a little brighter under the mouse; grey while it can't be moved.
fn handle(off: bool) -> gpui::Div {
    let set = crate::look::worn();
    div().w(px(HANDLE)).h(px(18.)).child(canvas(|b, w, _| w.insert_hitbox(b, HitboxBehavior::Normal), move |b, hit, w, _| {
        let Some(img) = set.get("slider-thumb") else { return };
        let (wide, high) = crate::art::natural(&img);
        let fits = (f32::from(b.size.width) / wide).min(f32::from(b.size.height) / high);
        let b = Bounds::centered_at(b.center(), size(px(wide * fits), px(high * fits)));
        let _ = w.paint_image(b, b, Default::default(), img, 0, off);
        let over = !off && hit.is_hovered(w);
        if over { w.paint_quad(fill(b.inset(px(2.)), ca(0xffe2a0, 0.12))) }
        w.on_mouse_event(move |_: &MouseMoveEvent, phase, w, _| if phase.capture() && !off && hit.is_hovered(w) != over { w.refresh() });
    }).size_full())
}

pub const BIAS: Range = Range { min: 20., max: 300., step: 5. };
/// 20% to 300% of the price: the slider, a box for an exact one, and back to none.
pub fn bias(id: &'static str, title: &str, v: f64, off: bool, set: On<f64>, window: &mut Window, cx: &mut App) -> AnyElement {
    let (now, track) = slider(SharedString::from(format!("{id}-range")), v, BIAS, off, set.clone(), window, cx);
    let typed = set.clone();
    let field = number(format!("{id}-num"), now, on(move |n: f64, w, cx| typed(if n.round() == 0. { 100. } else { n.round().clamp(BIAS.min, BIAS.max) }, w, cx)), window, cx);
    div().flex().flex_1().items_center().gap(px(6.)).child(div().flex().flex_1().min_w(px(120.)).child(track))
        .child(div().w(px(46.)).px(px(4.)).bg(PANEL_2).border_1().border_color(LINE).rounded(px(2.)).num(SM).when(off, |d| d.opacity(0.45)).child(field))
        .child(div().num(SM).text_color(DIM).child("%"))
        .when(v != 100. && !off, |d| d.child(icon_button("none", '\u{f2ea}', format!("{title} back to none (100%)")).on_click(move |_, w, cx| set(100., w, cx))))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_arrow_moves_one_step_and_stays_inside() {
        assert_eq!((BIAS.next(100., 1.), BIAS.next(100., -1.)), (105., 95.));
        assert_eq!((BIAS.next(300., 1.), BIAS.next(20., -1.)), (300., 20.));
    }
}
