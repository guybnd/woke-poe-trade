//! A small line through a week's prices, or any few numbers in a row.
use super::fit::fit;
use super::look::*;
use crate::places::Placed as _;
use crate::widgets::tip;
use gpui::{AnyElement, Bounds, ElementId, Hsla, PathBuilder, Pixels, Point, Rgba, SharedString, Window, canvas, div, fill, point, prelude::*, px, size};

/// Up or down over all of it.
pub fn trend(values: &[f64]) -> Rgba { if values.len() > 1 && values[values.len() - 1] < values[0] { DOWN } else { UP } }

/// As wide and tall as what it's put in.
pub fn spark(week: &[f64], ink: Rgba) -> AnyElement {
    let week = week.to_vec();
    canvas(|_, _, _| (), move |b, _, w, _| line(w, &points(&week, &[], b, (1., 2.)), 1.5, ink)).size_full().into_any_element()
}

/// A thin upright line at a moment, with words on hover. `seen`: paler.
#[derive(Clone)]
pub struct Moment { pub at: f64, pub tip: SharedString, pub seen: bool }
/// A line across at a value: an alert's price.
#[derive(Clone)]
pub struct Level { pub at: f64, pub tip: SharedString }
#[derive(Clone, Default)]
pub struct Spark {
    pub values: Vec<f64>,
    /// When each value was. With them the points stand by time, so a gap stays a
    /// gap; without them, evenly, and `moments` aren't drawn: their place would be a guess.
    pub times: Vec<f64>,
    pub moments: Vec<Moment>,
    pub levels: Vec<Level>,
}
/// The line with the ground under it, its last point, and what is marked on it. Fills its parent.
pub fn marked(id: impl Into<ElementId>, s: Spark) -> AnyElement {
    div().placed(id).relative().size_full().child(fit(move |wide, tall, _, _| {
        let Spark { values, times, moments, levels } = s;
        let ink = trend(&values);
        let moments: Vec<_> = moments.into_iter().filter_map(|m| Some((moment_at(&values, &times, m.at)? * (wide - 4.) + 2., m))).collect();
        let levels: Vec<_> = levels.into_iter().filter_map(|l| Some((tall - 3. - level_at(&values, l.at)? * (tall - 6.), l))).collect();
        let (ups, across): (Vec<_>, Vec<_>) = (moments.iter().map(|(x, m)| (*x, m.seen)).collect(), levels.iter().map(|l| l.0).collect());
        div().relative().size_full()
            .child(canvas(|_, _, _| (), move |b, _, w, _| {
                let at = points(&values, &times, b, (2., 3.));
                let [first, .., last] = at[..] else { return };
                let mut under = PathBuilder::fill();
                under.move_to(point(first.x, b.bottom()));
                for p in &at { under.line_to(*p) }
                under.line_to(point(last.x, b.bottom()));
                under.close();
                if let Ok(p) = under.build() { w.paint_path(p, Hsla::from(Rgba { a: 0.12, ..ink })) }
                line(w, &at, 1.3, ink);
                w.paint_quad(fill(gpui::bounds(last - point(px(1.8), px(1.8)), size(px(3.6), px(3.6))), ink).corner_radii(px(1.8)));
                for y in across { dashes(w, b, (0., y), false, 2., Rgba { a: 0.85, ..GOLD }) }
                for (x, seen) in ups { dashes(w, b, (x, 0.), true, 3., Rgba { a: if seen { 0.5 } else { 0.75 }, ..INFO }) }
            }).absolute().size_full())
            // Wider than the line, to be hit with the mouse.
            .children(levels.into_iter().enumerate().filter(|l| !l.1.1.tip.is_empty()).map(|(i, (y, l))| div().placed(("level", i)).absolute().left_0().right_0().top(px(y - 2.)).h(px(5.)).tooltip(tip(l.tip))))
            .children(moments.into_iter().enumerate().filter(|m| !m.1.1.tip.is_empty()).map(|(i, (x, m))| div().placed(("moment", i)).absolute().top_0().bottom_0().left(px(x - 2.)).w(px(5.)).tooltip(tip(m.tip))))
            .into_any_element()
    })).into_any_element()
}

fn ends(values: &[f64]) -> (f64, f64) { values.iter().fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(*v), h.max(*v))) }
/// Oldest first, one for each value, or they aren't used.
fn timed(values: &[f64], times: &[f64]) -> bool { times.len() == values.len() && times.len() > 1 && times.is_sorted() && times[times.len() - 1] > times[0] }
fn moment_at(values: &[f64], times: &[f64], at: f64) -> Option<f32> {
    if !timed(values, times) { return None }
    let (from, to) = (times[0], times[times.len() - 1]);
    (at > from && at <= to).then(|| ((at - from) / (to - from)) as f32)
}
/// Only inside the line's own range.
fn level_at(values: &[f64], at: f64) -> Option<f32> {
    if values.len() < 2 { return None }
    let (lo, hi) = ends(values);
    (lo <= at && at <= hi).then(|| if hi > lo { ((at - lo) / (hi - lo)) as f32 } else { 0. })
}
/// None when there is no line in it: too few, or a value that's no number.
fn points(values: &[f64], times: &[f64], b: Bounds<Pixels>, (side, end): (f32, f32)) -> Vec<Point<Pixels>> {
    if values.len() < 2 || values.iter().any(|v| !v.is_finite()) { return vec![] }
    let (lo, hi) = ends(values);
    let span = if hi > lo { hi - lo } else { 1. };
    let (wide, tall) = (f32::from(b.size.width) - side * 2., f32::from(b.size.height) - end * 2.);
    let by_time = timed(values, times);
    values.iter().enumerate().map(|(i, v)| {
        let x = if by_time { ((times[i] - times[0]) / (times[times.len() - 1] - times[0])) as f32 } else { i as f32 / (values.len() - 1) as f32 };
        point(b.left() + px(side + wide * x), b.bottom() - px(end + tall * ((v - lo) / span) as f32))
    }).collect()
}
fn line(w: &mut Window, at: &[Point<Pixels>], thick: f32, ink: Rgba) {
    let Some((first, rest)) = at.split_first() else { return };
    let mut p = PathBuilder::stroke(px(thick));
    p.move_to(*first);
    for at in rest { p.line_to(*at) }
    if let Ok(p) = p.build() { w.paint_path(p, Hsla::from(ink)) }
}
fn dashes(w: &mut Window, b: Bounds<Pixels>, from: (f32, f32), down: bool, long: f32, ink: Rgba) {
    let (mut x, mut y) = (b.left() + px(from.0), b.top() + px(from.1));
    if !down { x += px(2.) }
    let end = if down { b.bottom() } else { b.right() - px(2.) };
    loop {
        let now = if down { y } else { x };
        if now >= end { return }
        let n = px(long).min(end - now);
        w.paint_quad(fill(gpui::bounds(point(x, y), if down { size(px(1.), n) } else { size(n, px(1.)) }), ink));
        if down { y += px(long * 2.) } else { x += px(long * 2.) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(values: &[f64], times: &[f64]) -> Vec<(f32, f32)> {
        points(values, times, gpui::bounds(point(px(10.), px(0.)), size(px(104.), px(26.))), (2., 3.)).iter().map(|p| (p.x.into(), p.y.into())).collect()
    }
    #[test]
    fn points_stand_by_time_when_it_is_known() {
        assert_eq!(at(&[1., 3., 2.], &[]), [(12., 23.), (62., 3.), (112., 13.)]);
        assert_eq!(at(&[1., 3., 2.], &[0., 10., 100.]), [(12., 23.), (22., 3.), (112., 13.)]);
        assert_eq!(at(&[1., 3., 2.], &[0., 50., 10.])[1].0, 62., "out of order: evenly");
        assert!(at(&[1.], &[]).is_empty() && at(&[1., f64::NAN], &[]).is_empty());
        assert_eq!(at(&[5., 5.], &[])[0].1, 23., "a flat line");
    }
    #[test]
    fn a_mark_is_only_where_it_is_known() {
        assert_eq!(moment_at(&[1., 2.], &[0., 100.], 25.), Some(0.25));
        assert_eq!([moment_at(&[1., 2.], &[], 25.), moment_at(&[1., 2.], &[0., 100.], 0.), moment_at(&[1., 2.], &[0., 100.], 101.)], [None; 3]);
        assert_eq!([level_at(&[1., 3.], 2.), level_at(&[1., 3.], 4.), level_at(&[1.], 1.)], [Some(0.5), None, None]);
    }
}
