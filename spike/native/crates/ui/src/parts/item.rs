//! An item by its name, anywhere it stands: its picture, the game's tooltip
//! on hover and its menu on a right-click. What the app knows of items comes
//! from outside, since nothing here knows the game's data.
use super::popup::{Entry, Popups};
use crate::widgets::{item_picture, picture_or, tip_frame};
use gpui::{AnyElement, AnyView, App, Context, Div, Entity, MouseButton, MouseDownEvent, Pixels, Point, Render, SharedString, Stateful, Window, div, prelude::*, px};
use super::look::*;
use std::cell::RefCell;
use std::rc::Rc;

/// `kind`: poe.ninja's word for what it is ("UniqueArmour"), where it's known:
/// some names are two things. `variant`: which of its versions. `note`: your own lines under its tooltip's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Named { pub name: SharedString, pub kind: Option<SharedString>, pub variant: Option<SharedString>, pub note: Option<SharedString> }
impl Named {
    pub fn new(name: impl Into<SharedString>) -> Named { Named { name: name.into(), ..Named::default() } }
    pub fn kind(self, kind: Option<impl Into<SharedString>>) -> Named { Named { kind: kind.map(Into::into), ..self } }
    pub fn variant(self, v: Option<impl Into<SharedString>>) -> Named { Named { variant: v.map(Into::into), ..self } }
    pub fn note(self, text: impl Into<SharedString>) -> Named { Named { note: Some(text.into()), ..self } }
}
/// What a name can be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Is { Unique, Gem, Card, /** Currency, a base: anything else. */ Item }
/// What the app knows of the played game's items.
pub trait Items {
    /// Whether there is one of exactly this name. A Foulborn unique counts as its unique.
    fn is(&self, what: Is, name: &str) -> bool;
    /// The bases a unique comes on: mostly one. None for what is no unique.
    fn bases(&self, unique: &str) -> Vec<String>;
    /// As `widgets::item_picture` takes it.
    fn picture(&self, of: &Named) -> Option<String>;
    fn tip(&self, of: &Named, w: &mut Window, cx: &mut App) -> AnyView;
    /// Opens its menu, with the row's own lines (`more`) under the item's.
    fn menu(&self, of: &Named, more: Vec<Entry>, at: Point<Pixels>, popups: &Entity<Popups>, w: &mut Window, cx: &mut App);
}
thread_local! { static ITEMS: RefCell<Option<Rc<dyn Items>>> = const { RefCell::new(None) }; }
/// Once the game's data is in, and again for the other game.
pub fn set(items: Option<Rc<dyn Items>>) { ITEMS.set(items) }
fn items() -> Option<Rc<dyn Items>> { ITEMS.with_borrow(Clone::clone) }
/// `Items::is`; false while nothing is known yet.
pub fn is(what: Is, name: &str) -> bool { items().is_some_and(|i| i.is(what, name)) }
/// `Items::bases`.
pub fn bases(unique: &str) -> Vec<String> { items().map_or(vec![], |i| i.bases(unique)) }

/// Its picture, or `instead`, a Font Awesome sign.
pub fn art(of: &Named, size: f32, instead: char) -> AnyElement {
    let sign = move || div().flex_none().size(px(size)).flex().items_center().justify_center().text_color(FAINT).child(icon(instead, px(size * 0.7))).into_any_element();
    match items().and_then(|i| i.picture(of)) {
        Some(p) if p.starts_with("/images/") => item_picture(&p, size),
        Some(p) => picture_or(&p, size, sign),
        None => sign(),
    }
}
/// What names an item: its tooltip, and its menu. `more`: the lines of the row it stands in, made when the menu opens.
pub fn names(d: Stateful<Div>, of: Named, popups: &Entity<Popups>, more: impl Fn() -> Vec<Entry> + 'static) -> Stateful<Div> {
    let popups = popups.clone();
    tipped(d, of.clone()).on_mouse_down(MouseButton::Right, move |e: &MouseDownEvent, w, cx| {
        cx.stop_propagation();
        menu(&of, more(), e.position, &popups, w, cx);
    })
}
/// Its tooltip, for a name in the middle of a text. None before the app has items to look in.
pub fn tooltip(of: &Named, w: &mut Window, cx: &mut App) -> Option<gpui::AnyView> { Some(items()?.tip(of, w, cx)) }
/// Its tooltip alone.
pub fn tipped(d: Stateful<Div>, of: Named) -> Stateful<Div> {
    if items().is_none() { return d }
    d.tooltip(move |w, cx| tooltip(&of, w, cx).unwrap_or_else(|| cx.new(|_| gpui::Empty).into()))
}
/// The same with a few lines of what this row is about under it: a map with how its run went.
/// Where the name is no item's it stands over them alone.
pub fn tipped_with(d: Stateful<Div>, of: Named, says: SharedString) -> Stateful<Div> {
    d.tooltip(move |w, cx| {
        let known = [Is::Item, Is::Unique, Is::Gem, Is::Card].into_iter().any(|k| is(k, &of.name));
        let top = items().filter(|_| known).map(|i| i.tip(&of, w, cx));
        let (name, says) = (of.name.clone(), says.clone());
        cx.new(|_| With { top, name, says }).into()
    })
}
struct With { top: Option<AnyView>, name: SharedString, says: SharedString }
impl Render for With {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut under = tip_frame().relative().children(crate::places::spot(|| "hint")).children(crate::places::word(|| self.says.clone()));
        if self.top.is_none() { under = under.child(div().body(LG).text_color(GOLD_HI).mb(px(3.)).child(self.name.clone())) }
        div().flex().flex_col().items_start().gap(px(4.)).children(self.top.clone()).child(under.child(self.says.clone()))
    }
}
/// Its menu, for a button that opens it.
pub fn menu(of: &Named, more: Vec<Entry>, at: Point<Pixels>, popups: &Entity<Popups>, w: &mut Window, cx: &mut App) {
    match items() {
        Some(i) => i.menu(of, more, at, popups, w, cx),
        None => super::popup::open_menu("item-menu", more, at, popups, cx),
    }
}
