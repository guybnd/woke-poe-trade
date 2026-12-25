//! Small bars that go with a number in a row or a card.
use super::look::*;
use gpui::{AnyElement, Div, Rgba, canvas, div, fill, point, prelude::*, px, relative, size};

fn part(v: f64) -> f32 { if v.is_finite() { v.clamp(0., 1.) as f32 } else { 0. } }

/// How much of a whole, 0 to 1, as wide as its parent. `mark`: a line to compare with.
pub fn share(v: f64, ink: Rgba, mark: Option<f64>) -> Div {
    div().relative().w_full().h(px(6.)).min_h(px(6.)).rounded(px(2.)).bg(PANEL_3)
        .child(div().absolute().left_0().top_0().bottom_0().w(relative(part(v))).rounded(px(2.)).bg(ink))
        .children(mark.map(|m| div().absolute().left(relative(part(m))).top(px(-2.)).bottom(px(-2.)).w(px(1.)).bg(Rgba { a: 0.6, ..FG })))
}

/// How far along something is, 0 to 1: a thin line that fills with gold.
pub fn progress(v: f64) -> Div {
    div().w_full().flex_none().h(px(4.)).rounded(px(2.)).bg(LINE).overflow_hidden().child(div().h_full().w(relative(part(v))).bg(ACCENT))
}

/// A hairline from the usual, the tick in the middle, to this one: -1 is all
/// the way left (less than usual), 1 all the way right.
pub fn pace(by: f64, ink: Rgba) -> Div {
    let by = if by.is_finite() { by.clamp(-1., 1.) as f32 } else { 0. };
    div().relative().w_full().max_w(px(40.)).h(px(2.)).min_h(px(2.)).bg(LINE)
        .child(div().absolute().top_0().bottom_0().left(relative(0.5 + by.min(0.) / 2.)).w(relative(by.abs() / 2.)).bg(ink))
        .child(div().absolute().left(relative(0.5)).top(px(-2.)).w(px(1.)).h(px(6.)).bg(DIM))
}

/// The least and most of every row, with 0 in it: one scale for a column of `whisker`s.
pub fn scale(all: impl IntoIterator<Item = f64>) -> (f64, f64) {
    let (lo, hi) = all.into_iter().filter(|v| v.is_finite()).fold((0f64, 0f64), |(l, h), v| (l.min(v), h.max(v)));
    if lo == hi { (0., 1.) } else { (lo, hi) }
}
fn on_scale(v: f64, (lo, hi): (f64, f64)) -> f32 { if hi > lo { part((v - lo) / (hi - lo)) } else { 0. } }

/// A bar from 0 to `v`, with the range it may really be in as a line with two
/// ends. As wide as its parent, 16 high.
pub fn whisker(v: Option<f64>, range: Option<(f64, f64)>, scale: (f64, f64)) -> AnyElement {
    canvas(|_, _, _| (), move |b, _, w, _| {
        let x = |v: f64| b.left() + px(1.) + (b.size.width - px(2.)) * on_scale(v, scale);
        let mut quad = |from, to, top: f32, tall: f32, ink: Rgba, round: f32| w.paint_quad(fill(gpui::bounds(point(from, b.top() + px(top)), size(to - from, px(tall))), ink).corner_radii(px(round)));
        quad(x(0.), x(0.) + px(1.), 2., 12., LINE_STRONG, 0.);
        if let Some(v) = v.filter(|v| v.is_finite()) {
            let ink = if v >= 0. { ACCENT } else { DOWN };
            quad(x(v.min(0.)), x(v.max(0.)), 5., 6., Rgba { a: 0.85, ..ink }, 2.);
        }
        if let Some((from, to)) = range.filter(|r| r.0.is_finite() && r.1.is_finite()) {
            let ink = Rgba { a: 0.7, ..FG };
            let (from, to) = (x(from.min(to)), x(from.max(to)));
            quad(from, to, 7.5, 1., ink, 0.);
            quad(from, from + px(1.), 4., 8., ink, 0.);
            quad(to - px(1.), to, 4., 8., ink, 0.);
        }
    }).w_full().h(px(16.)).min_h(px(16.)).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_scale_for_all_rows_has_nought_in_it() {
        assert_eq!(scale([5., 20., f64::NAN]), (0., 20.));
        assert_eq!(scale([-10., 30.]), (-10., 30.));
        assert_eq!(scale([]), (0., 1.));
        assert_eq!((on_scale(0., (-10., 30.)), on_scale(99., (0., 1.)), on_scale(f64::NAN, (0., 1.))), (0.25, 1., 0.));
    }
}
