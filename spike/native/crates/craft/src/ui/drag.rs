//! A mod dragged from the lists: onto the one on the item it goes in place of, or onto the item while there is room.
use super::bits::*;
use super::U;
use crate::edits::{Comes, Fits, fits};
use crate::feature::{Do, Edit};
use crate::pool::{CraftMod, Gen};
use gpui::{App, ClickEvent, Context, Div, IntoElement, Pixels, Point, Render, SharedString, Stateful, Window, div, prelude::*, px};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use woke_ui::parts::look::*;
use woke_ui::places::Placed as _;

/// A press that moved less than this is still a click.
const STILL: f64 = 6.;

#[derive(Clone)]
pub struct Dragged { row: SharedString, data: Arc<CraftMod>, comes: Comes, rev: u64, from: Cell<Point<Pixels>> }
impl Render for Dragged {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (ink, side) = if self.data.side == Gen::Prefix { (PREFIX, "P") } else { (SUFFIX, "S") };
        div().flex().items_center().gap(px(6.)).max_w(px(460.)).overflow_hidden().whitespace_nowrap().px(px(8.)).py(px(3.)).border_1().border_color(UP).rounded(px(2.)).bg(SOLID).body(MD).text_color(FG).child(div().num(XS).text_color(ink).child(side)).child(line(&one_line(&self.data.text)))
    }
}
/// What is dragged now, and where it can go.
#[derive(Clone)]
pub struct Drag { of: Dragged, pub fits: Fits }

pub type Act = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
/// A row its mod can be dragged from. `act`: what a click on it does.
pub fn source(u: &U, d: Stateful<Div>, row: impl Into<SharedString>, data: &Arc<CraftMod>, comes: Comes, act: Option<Act>) -> Stateful<Div> {
    let fits = fits(&u.b.item, data, comes);
    if fits == Fits::default() { return d }
    let (row, me) = (row.into(), u.me.clone());
    let of = Dragged { row: row.clone(), data: data.clone(), comes, rev: u.b.rev, from: Cell::default() };
    d.when(act.is_none(), |d| d.cursor_grab())
        .on_drag(of, move |x, _, w, cx| {
            x.from.set(w.mouse_position());
            let _ = me.update(cx, |this, cx| { Rc::make_mut(&mut this.own).drag = Some(Drag { of: x.clone(), fits: fits.clone() }); cx.notify() });
            cx.new(|_| x.clone())
        })
        .on_drop(move |x: &Dragged, w, cx| if let Some(act) = act.as_ref().filter(|_| x.row == row && (w.mouse_position() - x.from.get()).magnitude() < STILL) { act(&ClickEvent::default(), w, cx) })
}
impl U {
    /// While a mod is dragged: whether it can go in place of the one here.
    pub fn takes(&self, at: usize) -> Option<bool> { self.own.drag.as_ref().map(|d| d.fits.on.contains(&at)) }
    /// While one is dragged that the item has room for.
    pub fn adds(&self) -> Option<Gen> { self.own.drag.as_ref().filter(|d| d.fits.add).map(|d| d.of.data.side) }
    fn drop(&self, what: impl Fn(&Dragged) -> Edit + 'static) -> impl Fn(&Dragged, &mut Window, &mut App) + 'static { let tell = self.tell.clone(); move |x, _, _| tell(Do::On(x.rev, what(x))) }
}
/// A mod on the item while one is dragged: one it can replace stands out, the others go pale.
pub fn target(u: &U, d: Stateful<Div>, at: usize) -> Stateful<Div> {
    match u.takes(at) {
        None => d,
        Some(false) => d.opacity(0.35),
        Some(true) => d.child(div().placed(("replace", at)).absolute().inset_0().left(px(-4.)).flex().items_center().justify_end().pr(px(3.)).border_1().border_dashed().border_color(UP).rounded(px(2.)).child(tag(UP).bg(SOLID).child("replace")))
            .drag_over::<Dragged>(|s, _, _, _| s.bg(dim(UP, 0.28))).on_drop(u.drop(move |x| Edit::Replace(at, x.data.clone(), x.comes))),
    }
}
/// The item itself while one is dragged it has room for.
pub fn whole(u: &U, d: Stateful<Div>) -> Stateful<Div> { if u.adds().is_none() { return d } d.on_drop(u.drop(|x| Edit::Add(x.data.clone(), x.comes))) }
/// The line it would take there.
pub fn place(u: &U) -> Option<Stateful<Div>> {
    let side = u.adds()?;
    Some(div().placed("drop-add").flex().w_full().items_center().justify_center().px(px(4.)).rounded(px(2.)).border_1().border_dashed().border_color(UP).text_color(UP).child(format!("Drop it here to add a {}", side.word())))
}
