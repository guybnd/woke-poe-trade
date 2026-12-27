//! The strokes the lines, small and big, are made of.
use gpui::{Hsla, PathBuilder, Pixels, Point, Rgba, Window, point, px, size};

/// The ground under a line, down to `base`.
pub fn ground(w: &mut Window, at: &[Point<Pixels>], base: Pixels, ink: Rgba) {
    let (Some(first), Some(last)) = (at.first(), at.last()) else { return };
    let mut fill = PathBuilder::fill();
    fill.move_to(point(first.x, base));
    for p in at { fill.line_to(*p) }
    fill.line_to(point(last.x, base));
    fill.close();
    if let Ok(p) = fill.build() { w.paint_path(p, ink) }
}
/// What lies between two lines.
pub fn strip(w: &mut Window, top: &[Point<Pixels>], under: &[Point<Pixels>], ink: Rgba) {
    let Some(first) = top.first() else { return };
    let mut fill = PathBuilder::fill();
    fill.move_to(*first);
    for p in top[1..].iter().chain(under.iter().rev()) { fill.line_to(*p) }
    fill.close();
    if let Ok(p) = fill.build() { w.paint_path(p, ink) }
}
pub fn stroke(w: &mut Window, at: &[Point<Pixels>], width: f32, dash: &[f32], ink: impl Into<Hsla>) {
    let Some(first) = at.first() else { return };
    let mut line = PathBuilder::stroke(px(width));
    if !dash.is_empty() {
        let dash: Vec<Pixels> = dash.iter().map(|d| px(*d)).collect();
        line = line.dash_array(&dash);
    }
    line.move_to(*first);
    for p in &at[1..] { line.line_to(*p) }
    let ink: Hsla = ink.into();
    if let Ok(p) = line.build() { w.paint_path(p, ink) }
}
pub fn dot(w: &mut Window, at: Point<Pixels>, r: f32, ink: impl Into<Hsla>) {
    let ink: Hsla = ink.into();
    w.paint_quad(gpui::fill(gpui::bounds(at - point(px(r), px(r)), size(px(r * 2.), px(r * 2.))), ink).corner_radii(px(r)));
}
