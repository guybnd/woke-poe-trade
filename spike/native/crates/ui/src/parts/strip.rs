//! A stretch of time as one line of blocks, each as long as it took, with
//! marks at moments in it. Hover a block for its words; click one to pick it.
use super::On;
use super::fit::fit;
use super::look::*;
use crate::places::Placed as _;
use crate::widgets::tip;
use gpui::{AnyElement, ElementId, Rgba, SharedString, canvas, div, fill, point, prelude::*, px, size};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fill { Full(Rgba), /** Small upright lines: time that was something else. */ Ticks, Faint, Nothing }
impl Fill {
    /// The narrowest it's drawn, however short it was.
    fn least(self) -> f32 { if matches!(self, Fill::Full(_)) { 2. } else { 1. } }
}
#[derive(Clone)]
pub struct Part { pub long: f64, pub fill: Fill, pub tip: SharedString, /** A click picks it. */ pub opens: bool }
/// `at`: how far in, counted as the parts' `long` is.
#[derive(Clone, Copy)]
pub struct Mark { pub at: f64, pub ink: Rgba }

pub const TALL: f32 = 18.;
const GAP: f32 = 1.;

/// Where each part starts and how wide it is. The short ones get their least,
/// the others share what's left by length. Too many to fit: no gaps, and all narrower.
pub(super) fn places(parts: &[(f64, f32)], wide: f32) -> Vec<(f32, f32)> {
    let long = |p: &(f64, f32)| if p.0.is_finite() { p.0.max(0.) } else { 0. };
    let least: f32 = parts.iter().map(|p| p.1).sum();
    let gaps = GAP * parts.len().saturating_sub(1) as f32;
    let (gap, room) = if least + gaps > wide { (0., wide.max(0.)) } else { (GAP, wide - gaps) };
    let mut widths: Vec<Option<f32>> = vec![None; parts.len()];
    if least >= room {
        for (w, p) in widths.iter_mut().zip(parts) { *w = Some(p.1 * room / least) }
    }
    loop {
        let open = || parts.iter().zip(&widths).filter(|x| x.1.is_none()).map(|x| x.0);
        let (total, taken): (f64, f32) = (open().map(long).sum(), widths.iter().flatten().sum());
        let share = |p: &(f64, f32)| if total > 0. { ((room - taken) as f64 * long(p) / total) as f32 } else { 0. };
        let short: Vec<usize> = (0..parts.len()).filter(|i| widths[*i].is_none() && share(&parts[*i]) < parts[*i].1).collect();
        if short.is_empty() {
            let shares: Vec<f32> = parts.iter().map(share).collect();
            let mut x = 0.;
            return widths.iter().zip(shares).map(|(w, s)| { let w = w.unwrap_or(s); let at = x; x += w + gap; (at, w) }).collect();
        }
        for i in short { widths[i] = Some(parts[i].1) }
    }
}
/// Where a moment falls: inside the part it was in, also when that one is drawn wider than its time.
fn moment(parts: &[(f64, f32)], places: &[(f32, f32)], at: f64) -> f32 {
    let mut left = at.max(0.);
    for (p, (x, w)) in parts.iter().zip(places) {
        let long = p.0.max(0.);
        if left <= long && long > 0. { return x + w * (left / long) as f32 }
        left -= long;
    }
    places.last().map_or(0., |(x, w)| x + w)
}

/// As wide as its parent. `picked` has a light frame; `pick` hears which part was clicked.
pub fn strip(id: impl Into<ElementId>, parts: Vec<Part>, marks: Vec<Mark>, picked: Option<usize>, pick: Option<On<usize>>) -> AnyElement { draw(id, TALL, parts, marks, picked, pick) }
/// The same in little, for a row of a list.
pub fn thin(id: impl Into<ElementId>, parts: Vec<Part>) -> AnyElement { draw(id, 6., parts, vec![], None, None) }
fn draw(id: impl Into<ElementId>, tall: f32, parts: Vec<Part>, marks: Vec<Mark>, picked: Option<usize>, pick: Option<On<usize>>) -> AnyElement {
    div().placed(id).relative().w_full().h(px(tall)).min_h(px(tall)).child(fit(move |wide, _, _, _| {
        let sizes: Vec<(f64, f32)> = parts.iter().map(|p| (p.long, p.fill.least())).collect();
        let at = places(&sizes, wide);
        let frame = picked.and_then(|i| at.get(i)).map(|(x, w)| div().absolute().left(px(x - 3.)).w(px(w + 6.)).top(px(-3.)).bottom(px(-3.)).border_2().border_color(FG));
        let lines: Vec<_> = marks.iter().map(|m| div().absolute().left(px((moment(&sizes, &at, m.at) - 1.).clamp(0., (wide - 2.).max(0.)))).w(px(2.)).top(px(-3.)).bottom(px(-3.)).bg(m.ink)).collect();
        div().relative().size_full()
            .children(parts.into_iter().zip(at).enumerate().map(|(i, (p, (x, w)))| {
                let pick = pick.clone().filter(|_| p.opens);
                div().placed(("part", i)).absolute().left(px(x)).w(px(w)).top_0().bottom_0()
                    .map(|d| match p.fill {
                        Fill::Full(ink) => d.bg(Rgba { a: ink.a * if picked == Some(i) { 1. } else { 0.75 }, ..ink }).hover(move |s| s.bg(ink)),
                        Fill::Ticks => d.child(canvas(|_, _, _| (), |b, _, w, _| {
                            let mut x = b.left();
                            while x < b.right() {
                                w.paint_quad(fill(gpui::bounds(point(x, b.top()), size(px(3.).min(b.right() - x), b.size.height)), LINE));
                                x += px(6.);
                            }
                        }).size_full()),
                        Fill::Faint => d.bg(Rgba { a: LINE.a * 0.45, ..LINE }),
                        Fill::Nothing => d,
                    })
                    .when(!p.tip.is_empty(), |d| d.tooltip(tip(p.tip)))
                    .when_some(pick, |d, pick| d.cursor(crate::cursors::ROW).on_click(move |_, w, cx| pick(i, w, cx)))
            }))
            .children(frame).children(lines).into_any_element()
    })).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn end(p: &[(f32, f32)]) -> f32 { p.last().map_or(0., |p| p.0 + p.1) }
    #[test]
    fn parts_are_as_long_as_they_took() {
        assert_eq!(places(&[(1., 2.), (3., 1.)], 101.), [(0., 25.), (26., 75.)]);
        assert_eq!(places(&[], 100.), []);
        assert_eq!(places(&[(0., 2.)], 100.), [(0., 2.)]);
    }
    #[test]
    fn a_short_one_can_still_be_seen() {
        let p = places(&[(1., 2.), (1_000_000., 1.), (f64::NAN, 1.)], 100.);
        assert_eq!((p[0].1, p[2].1), (2., 1.));
        assert!((end(&p) - 100.).abs() < 0.01);
    }
    #[test]
    fn a_long_night_stays_inside() {
        let p = places(&vec![(60., 2.); 400], 300.);
        assert!((end(&p) - 300.).abs() < 0.1 && p.iter().all(|p| p.1 > 0.7), "{:?}", p.last());
        assert!(places(&[(1., 2.)], 0.).iter().all(|p| p.1 == 0.));
    }
    #[test]
    fn a_mark_lands_in_the_part_it_was_in() {
        let parts = [(1., 2.), (1_000_000., 1.), (10., 2.)];
        let at = places(&parts, 100.);
        let x = moment(&parts, &at, 1_000_005.);
        assert!(x > at[2].0 && x < end(&at), "{x} in {:?}", at[2]);
        assert_eq!((moment(&parts, &at, -5.), moment(&parts, &at, 9e9)), (0., end(&at)));
        assert_eq!(moment(&[], &[], 5.), 0.);
    }
}
