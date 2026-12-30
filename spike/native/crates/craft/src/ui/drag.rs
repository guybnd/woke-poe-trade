//! A mod from the lists in hand: dragged, or picked up with a click. It goes in place of the one on the item it's
//! dropped or clicked on, or, dragged, onto the item while there is room. And the other way round: "Replace with…"
//! on a mod of the item, for which the lists show what can go there. Both show the numbers it would leave.
use super::bits::*;
use super::{Own, U};
use crate::bench::Bench;
use crate::edits::{Comes, Fits, fits, replace_step};
use crate::feature::{Do, Edit};
use crate::numbers::Numbers;
use crate::pool::{CraftMod, Gen};
use gpui::{App, ClickEvent, Context, Div, DragMoveEvent, IntoElement, Pixels, Point, Render, SharedString, Stateful, Window, div, prelude::*, px};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use woke_ui::parts::look::*;
use woke_ui::places::Placed as _;

/// A press that moved less than this is still a click.
const STILL: f64 = 6.;

/// A mod of the lists, and how it comes.
#[derive(Clone)]
pub struct New { pub data: Arc<CraftMod>, pub comes: Comes }
impl PartialEq for New { fn eq(&self, o: &New) -> bool { Arc::ptr_eq(&self.data, &o.data) && self.comes == o.comes } }
impl New {
    /// The item's numbers with it in that place, at the middle of its rolls.
    fn numbers(&self, b: &Bench, at: usize) -> Numbers { b.numbers(&replace_step(&b.item, at, &self.data, &mut || 0.5, self.comes).item, None) }
}
#[derive(Clone)]
pub struct Dragged { row: SharedString, new: New, rev: u64, from: Cell<Point<Pixels>> }
impl Dragged {
    /// What is at the mouse.
    pub fn face(&self) -> Div {
        let (ink, side) = if self.new.data.side == Gen::Prefix { (PREFIX, "P") } else { (SUFFIX, "S") };
        div().flex().items_center().gap(px(6.)).max_w(px(460.)).overflow_hidden().whitespace_nowrap().px(px(8.)).py(px(3.)).border_1().border_color(UP).rounded(px(2.)).bg(SOLID).body(MD).text_color(FG).child(div().num(XS).text_color(ink).child(side)).child(line(&one_line(&self.new.data.text)))
    }
}
impl Render for Dragged { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { self.face() } }
/// What is in hand now, and where it can go.
#[derive(Clone)]
pub struct Drag { pub of: Dragged, pub fits: Fits, /** Picked up with a click: it stays until it's put down. */ pub picked: bool, /** It was picked up already when this drag of it began. */ again: bool, /** The item's numbers with it in each of those places. */ after: Rc<Vec<(usize, Numbers)>> }
impl Drag { fn new(b: &Bench, of: Dragged, fits: Fits, picked: bool, again: bool) -> Drag { Drag { again, after: Rc::new(fits.on.iter().map(|&at| (at, of.new.numbers(b, at))).collect()), of, fits, picked } } }

pub type Act = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
/// A click that picks a mod up, or puts it down again. What else is in hand goes.
fn pick(u: &U, of: Dragged, fits: Fits) -> Act {
    let (tell, b) = (u.tell.clone(), u.b.clone());
    let set = u.own_click(move |o: &mut Own| { let same = o.drag.as_ref().is_some_and(|d| (d.picked || d.again) && d.of.row == of.row); o.put_down(); if !same { o.drag = Some(Drag::new(&b, of.clone(), fits.clone(), true, false)) } });
    Rc::new(move |e, w, cx| { tell(Do::Drop); set(e, w, cx) })
}
/// A row its mod can be taken from. `act`: what a click on it does; with none, it picks the mod up where that can replace one.
pub fn source(u: &U, d: Stateful<Div>, row: impl Into<SharedString>, data: &Arc<CraftMod>, comes: Comes, act: Option<Act>) -> Stateful<Div> {
    let click = |d: Stateful<Div>, act: Act| d.cursor(woke_ui::cursors::ROW).on_click(move |e, w, cx| act(e, w, cx));
    let fits = fits(&u.b.item, data, comes);
    if fits == Fits::default() { return match act { Some(act) => click(d, act), None => d } }
    let (row, me, b) = (row.into(), u.me.clone(), u.b.clone());
    let of = Dragged { row: row.clone(), new: New { data: data.clone(), comes }, rev: u.b.rev, from: Cell::default() };
    let act = act.or_else(|| (!fits.on.is_empty()).then(|| pick(u, of.clone(), fits.clone())));
    let d = match act.clone() { Some(act) => click(d, act), None => d.cursor_grab() };
    d.when(u.picked().is_some_and(|d| d.of.row == row), |d| d.bg(dim(UP, 0.24)))
        .on_drag(of, move |x, _, w, cx| {
            x.from.set(w.mouse_position());
            let _ = me.update(cx, |this, cx| { let own = Rc::make_mut(&mut this.own); let again = own.drag.as_ref().is_some_and(|d| d.picked && d.of.row == x.row); own.aim = None; own.drag = Some(Drag::new(&b, x.clone(), fits.clone(), false, again)); cx.notify() });
            cx.new(|_| x.clone())
        })
        .on_drop(move |x: &Dragged, w, cx| if let Some(act) = act.as_ref().filter(|_| x.row == row && (w.mouse_position() - x.from.get()).magnitude() < STILL) { act(&ClickEvent::default(), w, cx) })
}
impl U {
    /// The mod picked up with a click.
    pub fn picked(&self) -> Option<&Drag> { self.own.drag.as_ref().filter(|d| d.picked) }
    /// While a mod is in hand: whether it can go in place of the one here.
    pub fn takes(&self, at: usize) -> Option<bool> { self.own.drag.as_ref().map(|d| d.fits.on.contains(&at)) }
    /// A click on a mod of the item with one in hand: it goes there, or nothing happens where it can't. None: the hand is empty.
    pub fn puts(&self, at: usize) -> Option<Option<(u64, New)>> { self.picked().map(|d| d.fits.on.contains(&at).then(|| (d.of.rev, d.of.new.clone()))) }
    /// While one is dragged that the item has room for.
    pub fn adds(&self) -> Option<Gen> { self.own.drag.as_ref().filter(|d| d.fits.add && !d.picked).map(|d| d.of.new.data.side) }
    /// The item's numbers with the mod in hand, or under the mouse in the lists, in place of the one it's about.
    pub fn tried(&self) -> Option<Numbers> {
        match (&self.own.drag, self.own.aim, self.own.place, &self.own.new) {
            (Some(d), Some(at), ..) => d.after.iter().find(|a| a.0 == at).map(|a| a.1.clone()),
            (None, _, Some(at), Some(new)) if at < self.b.item.mods.len() => Some(new.numbers(&self.b, at)),
            _ => None,
        }
    }
    /// Every numbers it could come to: a line one of them brings is there from the start, so nothing moves under the mouse.
    pub fn could(&self) -> Vec<Numbers> { match &self.own.drag { Some(d) => d.after.iter().map(|a| a.1.clone()).collect(), None => self.tried().into_iter().collect() } }
    fn drop(&self, what: impl Fn(&Dragged) -> Edit + 'static) -> impl Fn(&Dragged, &mut Window, &mut App) + 'static { let tell = self.tell.clone(); move |x, _, _| tell(Do::On(x.rev, what(x))) }
}
/// A mod on the item while one is in hand: one it can replace stands out, the others go pale. The one "Replace with…" is about is marked.
pub fn target(u: &U, d: Stateful<Div>, at: usize) -> Stateful<Div> {
    let mark = |says: &'static str| div().placed(("replace", at)).absolute().inset_0().left(px(-4.)).flex().items_center().justify_end().pr(px(3.)).border_1().border_dashed().border_color(UP).rounded(px(2.)).child(tag(UP).bg(SOLID).child(says));
    match u.takes(at) {
        None if u.own.place == Some(at) => d.child(mark("replace")),
        None => d,
        Some(false) => d.opacity(0.35),
        Some(true) => {
            let me = u.me.clone();
            d.child(mark("replace")).when(u.own.aim == Some(at), |d| d.bg(dim(UP, 0.28))).on_hover(u.over(|o| &mut o.aim, at))
                // The mouse is over nothing while it drags.
                .on_drag_move(move |e: &DragMoveEvent<Dragged>, _, cx| {
                    let on = e.bounds.contains(&e.event.position);
                    let _ = me.update(cx, |this, cx| if (this.own.aim == Some(at)) != on { Rc::make_mut(&mut this.own).aim = on.then_some(at); cx.notify() });
                })
                .on_drop(u.drop(move |x| Edit::Replace(at, x.new.data.clone(), x.new.comes)))
        }
    }
}
/// The item itself while one is dragged it has room for.
pub fn whole(u: &U, d: Stateful<Div>) -> Stateful<Div> { if u.adds().is_none() { return d } d.on_drop(u.drop(|x| Edit::Add(x.new.data.clone(), x.new.comes))) }
/// The line it would take there.
pub fn place(u: &U) -> Option<Stateful<Div>> {
    let side = u.adds()?;
    Some(div().placed("drop-add").flex().w_full().items_center().justify_center().px(px(4.)).rounded(px(2.)).border_1().border_dashed().border_color(UP).text_color(UP).child(format!("Drop it here to add a {}", side.word())))
}
