//! Numbers that go up in steps over a stretch of time: a line, others to
//! compare it with, and marks where something began.
use super::look::*;
use crate::look::tall;
use gpui::{Hsla, IntoElement, PathBuilder, Pixels, Point, Rgba, SharedString, Window, canvas, div, fill, point, prelude::*, px, relative, size};

/// The one looked at, and the one it's compared with.
pub const MINE: (Rgba, f32) = (ACCENT, 1.5);
pub const OTHER: (Rgba, f32) = (INFO, 1.2);

#[derive(Clone)]
pub struct Line {
    /// (when, how much), in order. It starts at `Chart::first` and holds each
    /// number until the next.
    pub steps: Vec<(f64, f64)>,
    /// Where it ends, which may be before the chart does.
    pub end: f64,
    /// Colour and thickness: `MINE` or `OTHER`.
    pub ink: (Rgba, f32),
}
#[derive(Clone, Default)]
pub struct Chart {
    /// The last one lies on top.
    pub lines: Vec<Line>,
    /// Dashed lines from top to bottom.
    pub marks: Vec<f64>,
    /// What every line has before its first step.
    pub first: f64,
    /// The scale ends on a multiple of this, and never below it.
    pub round: f64,
    /// Under its two ends.
    pub from: SharedString,
    pub to: SharedString,
}
impl Chart {
    fn end(&self) -> f64 { self.lines.iter().map(|l| l.end).filter(|e| e.is_finite()).fold(0., f64::max) }
    /// The number at the top.
    fn top(&self) -> f64 {
        let round = if self.round > 0. { self.round } else { 1. };
        let most = self.lines.iter().flat_map(|l| &l.steps).map(|s| s.1).filter(|v| v.is_finite()).fold(round, f64::max);
        (most / round).ceil() * round
    }
    /// The corners of a line, both ways from 0 to 1, up being more.
    fn corners(&self, l: &Line) -> Vec<(f32, f32)> {
        let (end, top) = (self.end(), self.top());
        let x = |t: f64| if end > 0. { (t / end).clamp(0., 1.) as f32 } else { 0. };
        let y = |v: f64| (v / top).clamp(0., 1.) as f32;
        let mut now = y(self.first);
        let mut all = vec![(0., now)];
        for (t, v) in l.steps.iter().filter(|s| s.0.is_finite() && s.1.is_finite()) {
            all.push((x(*t), now));
            now = y(*v);
            all.push((x(*t), now));
        }
        all.push((x(l.end), now));
        all.dedup();
        all
    }
}

/// Room over the top line, for half of its number.
const OVER: f32 = 6.;

/// As wide as its parent, `height` high with the words under it left out.
pub fn chart(c: Chart, height: f32) -> impl IntoElement {
    let top = c.top();
    let half = tall(15.) / 2.;
    let number = |k: f32| {
        let v = top * f64::from(k);
        div().absolute().right(px(5.)).top(px(OVER + height * (1. - k)) - half).h(half * 2.).flex().items_center().child(if v.fract() == 0. { format!("{v}") } else { format!("{v:.1}") })
    };
    let longest = format!("{top}").len().max(2) as f32;
    let gutter = tall(longest * 7. + 7.);
    let plot = c.clone();
    div().w_full().flex().flex_col().num(XS).text_color(FAINT)
        .child(div().flex().h(px(OVER + height))
            .child(div().relative().flex_none().w(gutter).h_full().child(number(1.)).child(number(0.5)))
            .child(canvas(|_, _, _| (), move |b, _, w, _| {
                let at = |(x, y): (f32, f32)| point(b.left() + b.size.width * x, b.bottom() - px(height * y));
                for k in [0.5, 1.] { w.paint_quad(fill(gpui::bounds(at((0., k)), size(b.size.width, px(1.))), LINE)) }
                let end = plot.end();
                for m in plot.marks.iter().filter(|m| end > 0. && (0. ..=end).contains(*m)) { dashed(at(((m / end) as f32, 1.)), px(height), w) }
                for l in &plot.lines { stroke(plot.corners(l).into_iter().map(at), l.ink, w) }
            }).flex_1().h_full()))
        .child(div().flex().justify_between().pl(gutter).pt(px(2.)).line_height(relative(1.3)).child(c.from).child(c.to))
}
fn dashed(from: Point<Pixels>, height: Pixels, w: &mut Window) {
    let mut y = px(0.);
    while y < height {
        w.paint_quad(fill(gpui::bounds(point(from.x, from.y + y), size(px(1.), px(2.).min(height - y))), Rgba { a: LINE_STRONG.a * 0.7, ..LINE_STRONG }));
        y += px(5.);
    }
}
fn stroke(mut at: impl Iterator<Item = Point<Pixels>>, (ink, thick): (Rgba, f32), w: &mut Window) {
    let Some(first) = at.next() else { return };
    let mut p = PathBuilder::stroke(px(thick));
    p.move_to(first);
    let mut n = 0;
    for q in at { p.line_to(q); n += 1 }
    if n > 0 && let Ok(p) = p.build() { w.paint_path(p, Hsla::from(ink)) }
}

/// What a line's colour stands for: put these in a row under the chart.
pub fn key(ink: (Rgba, f32), words: impl Into<SharedString>) -> impl IntoElement {
    div().flex().items_center().gap(px(4.)).num(XS).text_color(DIM).child(div().flex_none().w(px(10.)).h(px(2.)).bg(ink.0)).child(words.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn line(steps: &[(f64, f64)], end: f64) -> Line { Line { steps: steps.to_vec(), end, ink: MINE } }

    #[test]
    fn a_line_holds_each_number_until_the_next_and_ends_at_its_own_end() {
        let c = Chart { lines: vec![line(&[(50., 5.), (100., 8.)], 200.), line(&[], 400.)], round: 10., ..Chart::default() };
        assert_eq!((c.end(), c.top()), (400., 10.));
        assert_eq!(c.corners(&c.lines[0]), [(0., 0.), (0.125, 0.), (0.125, 0.5), (0.25, 0.5), (0.25, 0.8), (0.5, 0.8)]);
        assert_eq!(c.corners(&c.lines[1]), [(0., 0.), (1., 0.)]);
    }
    #[test]
    fn the_scale_ends_on_a_round_number() {
        let top = |v: f64, round: f64| Chart { lines: vec![line(&[(1., v)], 1.)], round, ..Chart::default() }.top();
        assert_eq!((top(3., 10.), top(10., 10.), top(31., 10.), top(2.5, 0.)), (10., 10., 40., 3.));
    }
    #[test]
    fn nothing_and_nonsense_are_drawn_as_flat() {
        let c = Chart { lines: vec![line(&[(f64::NAN, 1.), (0., f64::INFINITY)], 0.)], ..Chart::default() };
        assert_eq!((c.end(), c.top()), (0., 1.));
        assert_eq!(c.corners(&c.lines[0]), [(0., 0.)]);
        assert_eq!(Chart::default().top(), 1.);
    }
}
