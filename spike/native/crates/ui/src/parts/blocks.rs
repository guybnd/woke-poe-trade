//! Bars made of blocks, one under the other: what a stretch was spent on, each
//! block as wide as its share. Pointing at a block tells which one it is.
use super::On;
use super::look::*;
use crate::look::{tall, wide};
use crate::places;
use crate::widgets::tip;
use gpui::{App, Bounds, ElementId, MouseMoveEvent, Pixels, Rgba, SharedString, Stateful, Window, canvas, div, fill, point, prelude::*, px, size};
use std::cell::RefCell;
use std::rc::Rc;

pub const PLAIN: Rgba = LINE_STRONG;
pub const QUIET: Rgba = LINE;

#[derive(Clone, Copy)]
pub struct Block {
    /// Its share of the bar. A tiny one can still be seen.
    pub share: f64,
    /// `PLAIN`, `QUIET`, or a colour that means something.
    pub ink: Rgba,
    /// A line at its bottom, for what went wrong in it.
    pub under: Option<Rgba>,
}
#[derive(Clone)]
pub struct Bar {
    pub label: SharedString,
    /// The label's words in full, on hover.
    pub title: Option<SharedString>,
    pub blocks: Rc<[Block]>,
    /// At its right.
    pub end: SharedString,
}
/// (bar, block).
pub type At = (usize, usize);

const HIGH: f32 = 9.;

/// `lit` is the block pointed at: `point_at` says when that changes, None once
/// the mouse has left them all. Beside a block, the last one stays.
pub fn blocks(id: impl Into<ElementId>, bars: &[Bar], lit: Option<At>, point_at: On<Option<At>>) -> Stateful<gpui::Div> {
    // Where each block was drawn, for the mouse.
    let drawn: Rc<RefCell<Vec<Vec<Bounds<Pixels>>>>> = Rc::new(RefCell::new(vec![vec![]; bars.len()]));
    let (seen, gone) = (drawn.clone(), point_at.clone());
    div().id(id).w_full().flex().flex_col().gap(px(3.)).num(XS)
        .on_mouse_move(move |e: &MouseMoveEvent, w: &mut Window, cx: &mut App| {
            let hit = seen.borrow().iter().enumerate().find_map(|(r, all)| all.iter().position(|b| b.contains(&e.position)).map(|i| (r, i)));
            if hit.is_some() && hit != lit { point_at(hit, w, cx) }
        })
        .on_hover(move |over, w, cx| if !over && lit.is_some() { gone(None, w, cx) })
        .children(bars.iter().enumerate().map(|(r, bar)| {
            let (all, drawn) = (bar.blocks.clone(), drawn.clone());
            let lit = lit.filter(|l| l.0 == r).map(|l| l.1);
            div().flex().items_center().gap(px(6.))
                .child(div().id(("bar", r)).flex_none().w(wide(21.)).text_color(FAINT).child(bar.label.clone()).when_some(bar.title.clone(), |d, t| d.tooltip(tip(t))))
                .child(canvas(move |b, w, _| {
                    let at: Vec<_> = widths(&all, b.size.width.into()).into_iter().map(|(x, wide)| w.pixel_snap_bounds(Bounds::new(point(b.left() + px(x), b.top()), size(px(wide), b.size.height)))).collect();
                    if places::is_on() { for (i, b) in at.iter().enumerate() { places::put(&format!("block-{r}-{i}"), b.intersect(&w.content_mask().bounds), w.scale_factor()) } }
                    drawn.borrow_mut()[r] = at;
                    (all, drawn)
                }, move |_, (all, drawn), w, _| for (i, (block, b)) in all.iter().zip(&drawn.borrow()[r]).enumerate() {
                    w.paint_quad(fill(*b, if lit == Some(i) { ACCENT } else { block.ink }));
                    if let Some(ink) = block.under { w.paint_quad(fill(Bounds::new(point(b.left(), b.bottom() - px(2.)), size(b.size.width, px(2.))), ink)) }
                }).flex_1().h(px(HIGH)))
                .child(div().flex_none().w(wide(54.)).h(tall(15.)).flex().items_center().justify_end().text_color(DIM).child(bar.end.clone()))
        }))
}

/// Where each block starts and how wide it is: a gap of one between them and
/// none under one wide, as long as there is room for that.
fn widths(all: &[Block], room: f32) -> Vec<(f32, f32)> {
    let n = all.len() as f32;
    if all.is_empty() || room <= 0. { return vec![] }
    // More blocks than pixels: they share what there is.
    let unit = 1f32.min(room / (2. * n - 1.));
    let room = room - unit * (n - 1.);
    let share: Vec<f32> = all.iter().map(|b| if b.share.is_finite() { b.share.max(0.) as f32 } else { 0. }).collect();
    let mut small = vec![false; all.len()];
    // Those that would be too thin take their one from the rest, which may make another too thin.
    let per = loop {
        let (sum, left) = share.iter().zip(&small).fold((0., room), |(s, l), (v, small)| if *small { (s, l - unit) } else { (s + v, l) });
        let per = if sum > 0. { left / sum } else { 0. };
        let before = small.iter().filter(|s| **s).count();
        for (v, small) in share.iter().zip(&mut small) { *small |= v * per < unit }
        if small.iter().filter(|s| **s).count() == before { break per }
    };
    // All of them equally empty: the same width each.
    let even = small.iter().all(|s| *s).then_some(room / n);
    let mut x = 0.;
    share.iter().zip(small).map(|(v, small)| {
        let wide = even.unwrap_or(if small { unit } else { v * per });
        let at = (x, wide);
        x += wide + unit;
        at
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn of(shares: &[f64], room: f32) -> Vec<(f32, f32)> { widths(&shares.iter().map(|s| Block { share: *s, ink: PLAIN, under: None }).collect::<Vec<_>>(), room) }

    #[test]
    fn each_block_has_its_share_with_gaps_between() {
        assert_eq!(of(&[1., 3.], 101.), [(0., 25.), (26., 75.)]);
        assert_eq!(of(&[7.], 50.), [(0., 50.)]);
        assert!(of(&[], 50.).is_empty() && of(&[1.], 0.).is_empty());
    }
    #[test]
    fn a_tiny_one_is_still_seen_and_they_fill_the_bar() {
        let all = of(&[1000., 1., 0., f64::NAN, 1000.], 104.);
        assert_eq!(all.iter().map(|b| b.1).collect::<Vec<_>>(), [48.5, 1., 1., 1., 48.5]);
        assert_eq!(all[4].0 + all[4].1, 104.);
        assert_eq!(of(&[0., 0.], 21.), [(0., 10.), (11., 10.)]);
    }
    #[test]
    fn more_blocks_than_pixels_stay_inside() {
        let all = of(&vec![1.; 300], 100.);
        let last = all.last().unwrap();
        assert!(all.len() == 300 && (last.0 + last.1 - 100.).abs() < 0.01, "{last:?}");
    }
}
