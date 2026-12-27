//! Bars made of blocks, one under the other: what a stretch was spent on, each
//! block as wide as its share, at least one pixel. Pointing at a block tells which one it is.
use super::On;
use super::look::*;
use super::strip::places;
use crate::look::{tall, wide};
use crate::places as test;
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
                    let at: Vec<_> = places(&all.iter().map(|b| (b.share, 1.)).collect::<Vec<_>>(), b.size.width.into()).into_iter().map(|(x, wide)| w.pixel_snap_bounds(Bounds::new(point(b.left() + px(x), b.top()), size(px(wide), b.size.height)))).collect();
                    if test::is_on() { for (i, b) in at.iter().enumerate() { test::put(&format!("block-{r}-{i}"), b.intersect(&w.content_mask().bounds), w.scale_factor()) } }
                    drawn.borrow_mut()[r] = at;
                    (all, drawn)
                }, move |_, (all, drawn), w, _| for (i, (block, b)) in all.iter().zip(&drawn.borrow()[r]).enumerate() {
                    w.paint_quad(fill(*b, if lit == Some(i) { ACCENT } else { block.ink }));
                    if let Some(ink) = block.under { w.paint_quad(fill(Bounds::new(point(b.left(), b.bottom() - px(2.)), size(b.size.width, px(2.))), ink)) }
                }).flex_1().h(px(HIGH)))
                .child(div().flex_none().w(wide(54.)).h(tall(15.)).flex().items_center().justify_end().text_color(DIM).child(bar.end.clone()))
        }))
}
