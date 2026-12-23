//! The score card's ruler (ScoreRuler.vue): the steps as a bar by points, each
//! start under its join, and a needle at the score that can be dragged.
use super::On;
use super::bits::{Spot, measured, text_width};
use super::drag::{Held, follow, held, part};
use super::on;
use super::points_ruler::{GEAR_CSS, NAMES};
use crate::look::*;
use gpui::{AnyElement, App, MouseButton, MouseDownEvent, SharedString, Window, div, prelude::*, px, relative};
use std::rc::Rc;
use woke_loot::weights::score::points_text;
use woke_ui::widgets::tip;

/// Room on both sides of the score, the line and Beam.
pub fn range(pts: f64, line: f64, beam: f64) -> (f64, f64) {
    let p = if pts.is_finite() { pts } else { line - 30. };
    (p.min(line) - 15., p.max(beam).max(line) + 12.)
}
pub struct NeedleRuler {
    pub id: &'static str,
    /// In points: the score, the line, and where Normal, Big and Beam start.
    pub pts: f64,
    pub line: f64,
    pub loud: [f64; 3],
    pub step: u8,
}
/// Where the needle is held now, if it is; `set` is told once, on letting go.
pub fn needle_at(id: &'static str, window: &mut Window, cx: &mut App) -> Option<f64> { held(SharedString::from(format!("{id}-needle")), window, cx).read(cx).value(0) }
pub fn needle_ruler(o: NeedleRuler, set: Option<On<f64>>, window: &mut Window, cx: &mut App) -> AnyElement {
    let state = held(SharedString::from(format!("{}-needle", o.id)), window, cx);
    let live = range(o.pts, o.line, o.loud[2]);
    // Kept while the needle is dragged, so the scale doesn't move under it.
    let kept = window.use_keyed_state(SharedString::from(format!("{}-range", o.id)), cx, |_, _| live);
    let (lo, hi) = if state.read(cx).0.is_some() { *kept.read(cx) } else { live };
    let (width, sizer) = measured(SharedString::from(format!("{}-width", o.id)), 380., window, cx);
    let x = move |p: f64| ((p.clamp(lo, hi) - lo) / (hi - lo)) as f32;
    let starts = [lo, o.line, o.loud[0].max(o.line), o.loud[1].max(o.line), o.loud[2].max(o.line), hi];
    let zones: Vec<(usize, f32, f32)> = (0..5).map(|k| (k, x(starts[k]), x(starts[k + 1]))).filter(|z| z.2 > z.1).collect();
    let bar = zones.iter().map(|(k, a, b)| {
        let room = (b - a) * width;
        let name = if text_width(NAMES[*k], LABEL, 11., window) + 6. <= room { NAMES[*k] } else if room > 10. { &NAMES[*k][..1] } else { "" };
        div().absolute().top_0().bottom_0().left(relative(*a)).w(relative(b - a)).flex().items_center().justify_center().overflow_hidden().whitespace_nowrap().bg(GEAR_CSS[*k]).text_color(if *k > 0 { c(0x111111) } else { c(0xdddddd) })
            .when(*k > 0, |d| d.border_l_1().border_color(ca(0, 0.7))).when(*k != o.step as usize, |d| d.opacity(0.6)).child(name)
    }).collect::<Vec<_>>();
    // Joins on one spot show their number once.
    let mut last = f32::MIN;
    let joins = zones.iter().filter(|z| z.0 > 0).filter_map(|(k, a, _)| {
        let text = points_text(starts[*k]);
        let w = text_width(&text, NUM, 11., window);
        let left = (a * width - w / 2.).clamp(0., (width - w).max(0.));
        if left < last + 4. { return None }
        last = left + w;
        Some(div().absolute().top_0().left(px(left)).whitespace_nowrap().text_color(if *k == o.step as usize { GOLD_HI } else { DIM }).child(text))
    }).collect::<Vec<_>>();
    let at = x(if o.pts.is_finite() { o.pts } else { lo });
    let says = points_text(o.pts);
    let w = text_width(&says, NUM, 11., window);
    let needle = div().absolute().top_0().left(px((at * width - w / 2.).clamp(0., (width - w).max(0.)))).whitespace_nowrap().semibold().text_color(GOLD_HI).child(says);
    let spot = Spot::default();
    let to = move |k: f64| lo + k * (hi - lo);
    let mut lane = div().id(o.id).relative().h(px(18.)).label(XS).rounded(px(2.)).child(spot.mark()).children(bar)
        .child(div().absolute().top(px(-3.)).bottom(px(-3.)).left(relative(at)).ml(px(-1.)).w(px(3.)).bg(c(0xfff0c8)).border_1().border_color(c(0)));
    if let Some(set) = set {
        let (state, down) = (state.clone(), state);
        lane = lane.cursor_ew_resize().tooltip(tip("Drag the needle to change the base rank"))
            .on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, _, cx| {
                kept.update(cx, |k, _| *k = live);
                down.update(cx, |s, cx| { *s = Held(Some((0, to(part(spot.get(), e.position.x))))); cx.notify() });
                cx.stop_propagation();
            })
            .child(follow(state, Rc::new(move |_, k| to(k)), on(move |(_, p), w, cx| set(p, w, cx))));
    }
    div().relative().flex().flex_none().flex_col().gap(px(3.)).child(sizer).child(div().relative().h(px(13.)).num(XS).child(needle)).child(lane).child(div().relative().h(px(13.)).num(XS).children(joins)).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::range;
    #[test]
    fn room_for_the_needle() {
        assert_eq!(range(20., 38., 65.), (5., 77.));
        assert_eq!(range(f64::NEG_INFINITY, 38., 65.), (-7., 77.));
        assert_eq!(range(80., 38., 65.), (23., 92.));
    }
}
