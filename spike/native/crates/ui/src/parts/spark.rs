//! A small line through a week's prices.
use gpui::{AnyElement, Hsla, PathBuilder, Rgba, canvas, point, prelude::*, px};

/// As wide and tall as what it's put in.
pub fn spark(week: &[f64], ink: Rgba) -> AnyElement {
    let week = week.to_vec();
    canvas(|_, _, _| (), move |b, _, w, _| {
        if week.len() < 2 { return }
        let (lo, hi) = week.iter().fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
        let span = if hi > lo { hi - lo } else { 1. };
        let (wide, tall) = (f32::from(b.size.width) - 2., f32::from(b.size.height) - 4.);
        let at = |i: usize, v: f64| point(b.left() + px(1. + wide * i as f32 / (week.len() - 1) as f32), b.bottom() - px(2. + tall * ((v - lo) / span) as f32));
        let mut p = PathBuilder::stroke(px(1.5));
        p.move_to(at(0, week[0]));
        for (i, v) in week.iter().enumerate().skip(1) { p.line_to(at(i, *v)) }
        if let Ok(p) = p.build() { w.paint_path(p, Hsla::from(ink)) }
    }).size_full().into_any_element()
}
