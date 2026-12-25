//! The list at the foot of a tooltip: the uniques on a base, what each effect of a Viscera sells for.
use super::Look;
use super::text::*;
use crate::ninja::price_text;
use gpui::{Div, Rgba, Window, div, prelude::*, px};
use std::rc::Rc;
use woke_ui::theme::*;

/// `mark`: beside the name, such as that it never drops at random; those rows are fainter.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Row { pub name: String, pub ink: Rgba, pub mark: Option<String>, pub price: Option<String>, pub word: (&'static str, Rgba) }
/// `notes`: under it, faint.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct List { pub head: &'static str, pub rows: Vec<Row>, pub notes: Vec<String> }

const FACE: Face = FOOT_FACE;
const GAP: f32 = 10.;
/// A coin beside a price.
const COIN: f32 = 18.;
struct Drawn { name: Rc<Rich>, mark: Option<Rc<Rich>>, price: Option<String>, word: Rc<Rich> }
/// Its columns as wide as their widest.
pub(super) struct Lines { head: Option<Rc<Rich>>, rows: Vec<Drawn>, notes: Vec<Rc<Rich>>, name: f32, price: f32, word: f32, edge: u32, poe2: bool }
impl Lines {
    pub fn read(l: &List, look: &Look, max: f32, w: &Window) -> Lines {
        let one = |t: &str, ink: Rgba, room: f32| Rc::new(lay(&[span(t, FACE, ink)], FACE, room, true, w));
        let wide = |t: &str| lay(&[span(t, FACE, FG)], FACE, max, true, w).w.ceil();
        let price = l.rows.iter().filter_map(|r| r.price.as_deref()).map(|p| wide(p) + COIN).fold(0., f32::max);
        let word = l.rows.iter().map(|r| wide(r.word.0)).fold(0., f32::max);
        let mark = |r: &Row| r.mark.as_deref().map(|m| one(m, DOWN, max));
        let left = max - 26. - [price, word].into_iter().filter(|w| *w > 0.).map(|w| w + GAP).sum::<f32>();
        let rows: Vec<Drawn> = l.rows.iter().map(|r| {
            let mark = mark(r);
            Drawn { name: one(&r.name, r.ink, left - mark.as_ref().map_or(0., |m| m.w + 8.)), mark, price: r.price.clone(), word: one(r.word.0, r.word.1, max) }
        }).collect();
        let name = rows.iter().map(|r| r.name.w + r.mark.as_ref().map_or(0., |m| m.w + 8.)).fold(128., f32::max).ceil();
        let faint = |t: &str| one(t, look.label, max - 26.);
        Lines { head: Some(l.head).filter(|h| !h.is_empty()).map(faint), notes: l.notes.iter().map(|n| faint(n)).collect(), rows, name, price, word, edge: look.edge, poe2: look.poe2 }
    }
    pub fn width(&self) -> f32 {
        let columns = [self.name, self.price, self.word].into_iter().filter(|w| *w > 0.).map(|w| w + GAP).sum::<f32>() - GAP;
        self.head.iter().chain(&self.notes).map(|l| l.w).fold(columns, f32::max) + 24.
    }
    pub fn draw(&self) -> Div {
        div().w_full().flex().flex_col().gap(px(2.)).px(px(12.)).py(px(6.)).bg(ca(0xffffff, 0.03)).border_t_1().border_color(ca(self.edge, 0.4))
            .children(self.head.as_ref().map(|h| h.draw()))
            .children(self.rows.iter().map(|r| div().flex().items_center().gap(px(GAP)).min_h(px(if self.head.is_some() { 20. } else { 17. })).when(r.mark.is_some(), |d| d.opacity(0.6))
                .child(div().flex_1().min_w(px(self.name)).flex().items_center().gap(px(8.)).child(r.name.draw()).children(r.mark.as_ref().map(|m| m.draw())))
                .when(self.price > 0., |d| d.child(div().flex().flex_none().w(px(self.price)).when(self.word == 0., |d| d.justify_end()).game_num(px(FACE.size)).map(|d| match &r.price {
                    Some(p) => d.child(price_text(p, FACE.size, self.poe2).text_color(FG)),
                    None => d.text_color(FAINT).child("\u{2014}"),
                })))
                .when(self.word > 0., |d| d.child(div().flex_none().w(px(self.word)).child(r.word.draw())))))
            .children(self.notes.iter().map(|n| n.draw()))
    }
}
