//! An item by its name, anywhere it stands: its picture, the game's tooltip
//! on hover and its menu on a right-click. What the app knows of items comes
//! from outside, since nothing here knows the game's data.
use super::popup::{Entry, Popups};
use crate::widgets::{item_picture, picture_or};
use gpui::{AnyElement, AnyView, App, Div, Entity, MouseButton, MouseDownEvent, Pixels, Point, Rgba, SharedString, Stateful, Window, div, prelude::*, px};
use super::look::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

/// `kind`: poe.ninja's word for what it is ("UniqueArmour"), where it's known:
/// some names are two things. `variant`: which of its versions. `note`: your own lines under its tooltip's.
/// `instead`: what its tooltip says when nothing is known of the name. `unpriced`: the name's price isn't this one's, so its menu says none.
/// `gear`: the class of the item it's to be used on, whose lines its tooltip puts first (`on_gear`).
/// `count`: how many of it there are, so its tooltip says what they are worth together. `prices`: a name with several
/// prices, the least, the most and how many: no one price is its own. `on_base`: what a unique's base can drop as.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Named { pub name: SharedString, pub kind: Option<SharedString>, pub variant: Option<SharedString>, pub note: Option<SharedString>, pub instead: Option<SharedString>, pub unpriced: bool, pub gear: Option<SharedString>, pub count: f64, pub prices: Option<(f64, f64, usize)>, pub on_base: Vec<OnBase> }
/// A unique on a base: `word` says how good or how rare it is, in its own colour.
#[derive(Clone, Debug, PartialEq)]
pub struct OnBase { pub name: SharedString, pub chaos: Option<f64>, pub word: &'static str, pub ink: Rgba }
impl Named {
    pub fn new(name: impl Into<SharedString>) -> Named { Named { name: name.into(), ..Named::default() } }
    pub fn kind(self, kind: Option<impl Into<SharedString>>) -> Named { Named { kind: kind.map(Into::into), ..self } }
    pub fn variant(self, v: Option<impl Into<SharedString>>) -> Named { Named { variant: v.map(Into::into), ..self } }
    pub fn note(self, text: impl Into<SharedString>) -> Named { Named { note: Some(text.into()), ..self } }
    pub fn instead(self, text: impl Into<SharedString>) -> Named { Named { instead: Some(text.into()), ..self } }
    pub fn count(self, n: f64) -> Named { Named { count: n.abs(), ..self } }
    /// `all`: every price of it. One is its own.
    pub fn prices(self, all: impl IntoIterator<Item = f64>) -> Named {
        let of = all.into_iter().fold(None, |r: Option<(f64, f64, usize)>, p| Some(r.map_or((p, p, 1), |r| (r.0.min(p), r.1.max(p), r.2 + 1))));
        Named { prices: of.filter(|r| r.2 > 1), ..self }
    }
    pub fn unpriced(self) -> Named { Named { unpriced: true, ..self } }
}
/// One item with its own mods, a build's or a saved one: more than its name.
/// `named`: its own name, a rare's too; its `note` stands under the tooltip. `text`: as the game copies it, for the price
/// check. `item`: as the trade site sends a listing's `item`, for the tooltip.
#[derive(Clone, Debug)]
pub struct Whole { pub named: Named, pub text: SharedString, pub item: Arc<serde_json::Value> }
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
    /// The same of one item. One with nothing to show but its name is a name.
    fn whole_tip(&self, of: &Whole, w: &mut Window, cx: &mut App) -> AnyView { self.tip(&of.named, w, cx) }
    fn whole_menu(&self, of: &Whole, more: Vec<Entry>, at: Point<Pixels>, popups: &Entity<Popups>, w: &mut Window, cx: &mut App) { self.menu(&of.named, more, at, popups, w, cx) }
    /// Opens its price check. `listing`: which of your listings it is, for the new price set there.
    /// False: the text is of nothing the price check can read.
    fn check(&self, _text: &str, _listing: Option<&str>, _at: Point<Pixels>, _w: &mut Window, _cx: &mut App) -> bool { false }
}
thread_local! { static ITEMS: RefCell<Option<Rc<dyn Items>>> = const { RefCell::new(None) }; }
/// Once the game's data is in, and again for the other game.
pub fn set(items: Option<Rc<dyn Items>>) { ITEMS.set(items) }
fn items() -> Option<Rc<dyn Items>> { ITEMS.with_borrow(Clone::clone) }
/// `Items::is`; false while nothing is known yet.
pub fn is(what: Is, name: &str) -> bool { items().is_some_and(|i| i.is(what, name)) }
/// `Items::bases`.
pub fn bases(unique: &str) -> Vec<String> { items().map_or(vec![], |i| i.bases(unique)) }

thread_local! { static GEAR: RefCell<Option<SharedString>> = const { RefCell::new(None) } }
fn gear() -> Option<SharedString> { GEAR.with_borrow(Clone::clone) }
/// Every item named while `draw` runs is there to be used on one of this class: the Craft window's.
pub fn on_gear<T>(class: &str, draw: impl FnOnce() -> T) -> T {
    let was = GEAR.replace(Some(class.to_owned().into()).filter(|c: &SharedString| !c.is_empty()));
    let out = draw();
    GEAR.set(was);
    out
}

/// Its picture alone, as `widgets::item_picture` takes it.
pub fn picture(of: &Named) -> Option<String> { items().and_then(|i| i.picture(of)) }
/// Its picture, or `instead`, a Font Awesome sign.
pub fn art(of: &Named, size: f32, instead: char) -> AnyElement {
    let sign = move || div().flex_none().size(px(size)).flex().items_center().justify_center().text_color(FAINT).child(icon(instead, px(size * 0.7))).into_any_element();
    match picture(of) {
        Some(p) if p.starts_with("/images/") => item_picture(&p, size),
        Some(p) => picture_or(&p, size, sign),
        None => sign(),
    }
}
/// The first of these that has a picture.
pub fn first_art(of: impl IntoIterator<Item = Named>, size: f32, instead: char) -> AnyElement {
    let known = items();
    let first = of.into_iter().find(|n| known.as_ref().is_some_and(|i| i.picture(n).is_some()));
    art(&first.unwrap_or_default(), size, instead)
}
/// What names an item: its tooltip, and its menu. `more`: the lines of the row it stands in, made when the menu opens.
pub fn names(d: Stateful<Div>, of: Named, popups: &Entity<Popups>, more: impl Fn() -> Vec<Entry> + 'static) -> Stateful<Div> {
    with_menu(tipped(d, of.clone()), of, popups, more)
}
/// Its menu alone, where its tooltip is drawn beside it.
pub fn with_menu(d: Stateful<Div>, of: Named, popups: &Entity<Popups>, more: impl Fn() -> Vec<Entry> + 'static) -> Stateful<Div> {
    let popups = popups.clone();
    d.on_mouse_down(MouseButton::Right, move |e: &MouseDownEvent, w, cx| {
        cx.stop_propagation();
        menu(&of, more(), e.position, &popups, w, cx);
    })
}
/// Its tooltip, for a name in the middle of a text. None before the app has items to look in.
pub fn tooltip(of: &Named, w: &mut Window, cx: &mut App) -> Option<gpui::AnyView> { Some(items()?.tip(of, w, cx)) }
/// Its tooltip alone.
pub fn tipped(d: Stateful<Div>, of: Named) -> Stateful<Div> {
    let of = Named { gear: of.gear.clone().or_else(gear), ..of };
    if items().is_none() { return d }
    d.tooltip(move |w, cx| tooltip(&of, w, cx).unwrap_or_else(|| cx.new(|_| gpui::Empty).into()))
}
/// The same after `wait`, and also while something is held on the mouse, when the others stay away.
pub fn tipped_in_hand(d: Stateful<Div>, of: Named, wait: std::time::Duration) -> Stateful<Div> {
    let of = Named { gear: of.gear.clone().or_else(gear), ..of };
    if items().is_none() { return d }
    d.tooltip(move |w, cx| {
        let tip = tooltip(&of, w, cx).unwrap_or_else(|| cx.new(|_| gpui::Empty).into());
        gpui::tooltip_waits(wait);
        gpui::tooltip_while_quiet();
        tip
    })
}
/// Its menu, for a button that opens it.
pub fn menu(of: &Named, more: Vec<Entry>, at: Point<Pixels>, popups: &Entity<Popups>, w: &mut Window, cx: &mut App) {
    match items() {
        Some(i) => i.menu(of, more.into_iter().chain(super::price::offered(at)).collect(), at, popups, w, cx),
        None => super::popup::open_menu("item-menu", more, at, popups, cx),
    }
}

/// What stands for one item with its own mods: its tooltip, and its menu with a check of that very item.
pub fn whole(d: Stateful<Div>, of: Whole, popups: &Entity<Popups>, more: impl Fn() -> Vec<Entry> + 'static) -> Stateful<Div> {
    let popups = popups.clone();
    whole_tip(d, of.clone()).on_mouse_down(MouseButton::Right, move |e: &MouseDownEvent, w, cx| {
        cx.stop_propagation();
        match items() {
            Some(i) => i.whole_menu(&of, more(), e.position, &popups, w, cx),
            None => super::popup::open_menu("item-menu", more(), e.position, &popups, cx),
        }
    })
}
/// Its tooltip alone.
pub fn whole_tip(d: Stateful<Div>, of: Whole) -> Stateful<Div> {
    if items().is_none() { return d }
    d.tooltip(move |w, cx| match items() { Some(i) => i.whole_tip(&of, w, cx), None => cx.new(|_| gpui::Empty).into() })
}
/// Opens the price check on a copied item's text, for a button: `at` is where it was clicked.
/// `listing`: as in `Items::check`. False: nothing the price check can read, or no items known yet.
pub fn check(text: &str, listing: Option<&str>, at: Point<Pixels>, w: &mut Window, cx: &mut App) -> bool { items().is_some_and(|i| i.check(text, listing, at, w, cx)) }
