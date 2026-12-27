//! The score ruler of gear and flasks (GearScoreRuler.vue on LootRuler.vue):
//! Hidden, Small, Normal, Big and Beam as stretches by points, a gold handle
//! on each join and its points under it.
use woke_ui::places::Placed as _;
use super::On;
use super::bits::{measured, text_width};
use super::drag::{Held, follow};
use super::number::points;
use super::reach::{ByKey, hold};
use super::on;
use crate::scale::spread;
use gpui::{AnyElement, App, Entity, MouseButton, Rgba, SharedString, Window, div, pattern_slash, prelude::*, px, relative};
use std::rc::Rc;
use woke_loot::weights::score::points_text;
use crate::look::*;
use woke_ui::widgets::tip;

pub const NAMES: [&str; 5] = ["Hidden", "Small", "Normal", "Big", "Beam"];
pub const GEAR_CSS: [Rgba; 5] = [c(0x3a3a3a), c(0x8a8a8a), c(0xd8d877), c(0x29d2a0), c(0xa05ae6)];
pub const FLASK_CSS: [Rgba; 5] = [c(0x3a3a3a), c(0x8a8a8a), c(0xd8d877), c(0x29d2a0), c(0xe86ad0)];

/// Room under the line and over Beam.
pub fn range(starts: &[f64; 4]) -> (f64, f64) {
    let (lo, hi) = starts.iter().fold((f64::MAX, f64::MIN), |r, p| (r.0.min(*p), r.1.max(*p)));
    (((lo / 10.).floor() * 10. - 20.).min(-40.), ((hi / 10.).ceil() * 10. + 20.).max(110.))
}
pub struct PointsRuler {
    pub id: &'static str,
    /// In points: the line, then where Normal, Big and Beam start, as they show
    /// now (a handle held moves them).
    pub starts: [f64; 4],
    pub colours: [Rgba; 5],
    /// The share of drops on each step, or empty.
    pub shares: [String; 5],
    pub titles: [String; 4],
}
/// A drag moves only the ruler, by `state`; `set` is told once, on letting go.
pub fn points_ruler(o: PointsRuler, state: &Entity<Held>, set: On<(usize, f64)>, window: &mut Window, cx: &mut App) -> AnyElement {
    let (width, sizer) = measured(SharedString::from(format!("{}-width", o.id)), 780., window, cx);
    // The scale stands still under a drag; the last is where the handle was.
    let kept = window.use_keyed_state(SharedString::from(format!("{}-range", o.id)), cx, |_, _| (range(&o.starts), 0f64));
    let held = state.read(cx).0;
    let (lo, hi) = if held.is_some() { kept.read(cx).0 } else { range(&o.starts) };
    let x = move |p: f64| ((p.clamp(lo, hi) - lo) / (hi - lo)) as f32;
    let edges = [lo, o.starts[0], o.starts[1], o.starts[2], o.starts[3], hi];
    let look = |k: usize| if k == 0 { (c(0x2a251e), c(0x9a8f80), c(0x4a4036)) } else { (o.colours[k], c(0x111111), o.colours[k]) };
    let wide = |short: bool| -> Vec<(f32, f32)> { (0..5).map(|k| ((x(edges[k]) + x(edges[k + 1])) / 2. * width, text_width(if short { &NAMES[k][..1] } else { NAMES[k] }, LABEL, 11., window) + 14.)).collect() };
    let long = spread(&wide(false), width, 3.);
    let fits = long.is_some();
    let lefts = long.unwrap_or_else(|| { let s = wide(true); spread(&s, width, 3.).unwrap_or_else(|| s.iter().map(|w| w.0 - w.1 / 2.).collect()) });
    let tags = lefts.into_iter().enumerate().map(|(k, left)| {
        let (bg, ink, edge) = look(k);
        let says = if o.shares[k].is_empty() { NAMES[k].to_string() } else { format!("{}: {} of map drops", NAMES[k], o.shares[k]) };
        div().placed(k).absolute().top(px(2.)).left(px(left)).px(px(6.)).py(px(1.)).border_1().line_height(relative(1.2)).whitespace_nowrap().bg(bg).text_color(ink).border_color(edge).when(k == 0, |d| d.opacity(0.55).line_through())
            .child(if fits { NAMES[k] } else { &NAMES[k][..1] }).tooltip(tip(says))
    }).collect::<Vec<_>>();
    let lane = (0..5).map(|k| {
        let (a, b) = (x(edges[k]), x(edges[k + 1]));
        let d = div().absolute().top_0().bottom_0().left(relative(a)).w(relative((b - a).max(0.))).when(k > 0, |d| d.border_l_1().border_color(ca(0, 0.7)));
        if k == 0 { d.bg(c(0x2a251e)).child(div().absolute().size_full().bg(pattern_slash(ca(0, 0.55), 3., 4.))) } else { d.bg(o.colours[k]) }
    }).collect::<Vec<_>>();
    let starts = o.starts;
    let handles = (0..4).map(|i| {
        let (state, kept, v) = (state.clone(), kept.clone(), starts[i]);
        let lit = held.is_some_and(|h| h.0 == i);
        let keys = hold(SharedString::from(format!("{}-keys-{i}", o.id)), window, cx);
        let step = { let set = set.clone(); on(move |d: f64, w: &mut Window, cx: &mut App| set((i, v.round() + d), w, cx)) };
        let (from, to) = if lit { (c(0xffe0a0), c(0xc08a3a)) } else { (c(0xe8c27a), c(0x9a6a2a)) };
        div().placed(("handle", i)).absolute().top(px(2.)).left(relative(x(v))).ml(px(-5.)).w(px(10.)).h(px(14.)).bg(vertical(from, to)).border_1().border_color(if lit { ACCENT } else { c(0) }).rounded(px(2.)).cursor_ew_resize().grip(&keys, step)
            .hover(|s| s.bg(vertical(c(0xffe0a0), c(0xc08a3a))).border_color(ACCENT)).tooltip(tip(o.titles[i].clone()))
            .on_mouse_down(MouseButton::Left, move |_, w, cx| { w.focus(&keys, cx); kept.update(cx, |k, _| *k = ((lo, hi), v)); state.update(cx, |s, cx| { *s = Held(Some((i, v))); cx.notify() }); cx.stop_propagation() })
    }).collect::<Vec<_>>();
    let drag = { let (set, kept) = (set.clone(), kept.clone()); follow(state.clone(), Rc::new(move |_, k| (lo + k * (hi - lo)).round()), on(move |(i, p), w, cx| if p != kept.read(cx).1 { set((i, p), w, cx) })) };
    // Joins on one spot show their number once.
    let mut last = f32::MIN;
    let joins = (0..4).filter_map(|i| {
        let w = text_width(&points_text(starts[i]), NUM, 11., window);
        let left = (x(starts[i]) * width - w / 2.).clamp(-2., (width - w + 2.).max(0.));
        if left < last + 4. { return None }
        last = left + w;
        let set = set.clone();
        Some(div().absolute().top_0().left(px(left)).whitespace_nowrap().text_color(GOLD_HI)
            .child(points(format!("{}-{i}", o.id), starts[i], on(move |n: Option<f64>, w, cx| if let Some(n) = n { set((i, n), w, cx) }), window, cx)))
    }).collect::<Vec<_>>();
    div().placed(o.id).flex().flex_none().flex_col().px(px(10.)).pb(px(2.)).child(
        div().relative().flex().flex_col().label(XS).child(sizer)
            .child(div().relative().h(px(22.)).children(tags))
            .child(div().relative().h(px(18.)).child(div().absolute().left_0().right_0().top(px(6.)).h(px(6.)).rounded(px(3.)).overflow_hidden().children(lane)).child(drag).children(handles))
            .child(div().relative().h(px(16.)).num(XS).children(joins))).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn room_on_both_sides() {
        assert_eq!(range(&[38., 43., 50., 65.]), (-40., 110.));
        assert_eq!(range(&[-35., 43., 50., 96.]), (-60., 120.));
    }
}
