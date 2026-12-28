//! What an offer or a sale names: its picture, its name, and the item's own tooltip and menu.
use crate::market::Own;
use crate::read::{label, picture_names};
use crate::book::Offer;
use gpui::{AnyElement, Div, Entity, Rgba, SharedString, Stateful, div, prelude::*};
use woke_ui::parts::item::{Is, Named, Whole, art, is, names, tipped, whole};
use woke_ui::parts::look::*;
use woke_ui::widgets::item_picture;
use woke_ui::parts::item_text::from_text;
use woke_ui::parts::popup::{Entry, Popups};
use woke_ui::places::{Placed as _, word};

pub const PICTURE: f32 = 18.;
/// The item it is, as far as its text tells: a bulk offer names it as it is.
fn of(item: &str, bulk: bool) -> Option<Named> { if bulk { (!item.is_empty()).then(|| Named::new(item.to_owned())) } else { from_text(item) } }
/// Its picture, if it has one: an offer without gives its name the room, as today.
pub fn picture(item: &str, bulk: bool) -> Option<AnyElement> {
    // A unique whose base has another name in the game's data still has its own picture.
    let known = of(item, bulk).or_else(|| picture_names(item).into_iter().find(|n| is(Is::Unique, n) || is(Is::Gem, n)).map(Named::new));
    known.filter(|n| woke_ui::parts::item::picture(n).is_some()).map(|n| art(&n, PICTURE, ' '))
}
/// Its name, cut off where the room ends. `menu`: where its menu opens, and the row's own lines in it.
pub fn name(item: &str, qty: f64, bulk: bool, menu: Option<(&Entity<Popups>, Box<dyn Fn() -> Vec<Entry>>)>) -> Stateful<Div> {
    let text: SharedString = label(item, qty, bulk).into();
    let d = div().placed("item").min_w_0().truncate().children(word(|| text.clone())).child(text);
    match (of(item, bulk), menu) { (Some(n), Some((popups, more))) => names(d, n, popups, more), (Some(n), None) => tipped(d, n), _ => d }
}

/// An offer's item in its parts: its own name, its base, and the colour of its rarity.
pub struct Parts { pub name: SharedString, pub base: SharedString, pub ink: Rgba }
pub fn parts(o: &Offer, own: Option<&Own>) -> Parts {
    if let Some(w) = own {
        let ink = match w.frame { 1 => MAGIC, 2 => RARE, 3 | 9 | 10 => UNIQUE, 4 => GEM, 5 => CURRENCY, 6 => DIVINATION, _ => NORMAL };
        return if w.name.is_empty() { Parts { name: w.type_line.clone().into(), base: "".into(), ink } } else { Parts { name: w.name.clone().into(), base: w.type_line.clone().into(), ink } }
    }
    let all = |ink| Parts { name: label(&o.item, o.qty, o.bulk).into(), base: "".into(), ink };
    let Some(n) = of(&o.item, o.bulk) else { return all(NORMAL) };
    if is(Is::Gem, &n.name) { return all(GEM) }
    if is(Is::Card, &n.name) { return all(DIVINATION) }
    if o.bulk || *n.name == *o.item { return all(if o.bulk { CURRENCY } else if is(Is::Unique, &n.name) { UNIQUE } else { NORMAL }) }
    let text = o.item.replace(", ", " ");
    if is(Is::Unique, &n.name) { return Parts { base: text.strip_prefix(&*n.name).unwrap_or_default().trim().to_owned().into(), name: n.name, ink: UNIQUE } }
    // A magic one has its base within its name.
    match text.strip_suffix(&*n.name).map(str::trim) { Some(own) if !own.is_empty() => Parts { name: own.to_owned().into(), base: n.name, ink: RARE }, _ => all(MAGIC) }
}
/// The tooltip and the menu of an offer's item: with its own mods, once your listing of it is known.
/// Until then the tooltip is its base's, and says so.
pub fn about(d: Stateful<Div>, o: &Offer, own: Option<&Own>, looking: bool, popups: &Entity<Popups>) -> Stateful<Div> {
    if let Some((w, item)) = own.and_then(|w| Some((w, w.item.clone()?))) {
        let named = Named::new(if w.name.is_empty() { w.type_line.clone() } else { w.name.clone() });
        return whole(d, Whole { named, text: w.text.clone().into(), item }, popups, Vec::new)
    }
    let Some(n) = of(&o.item, o.bulk) else { return d };
    // A gem, a card or a plain base is all its name says.
    let has_own = !o.bulk && (*n.name != *o.item || is(Is::Unique, &n.name)) && !is(Is::Gem, &n.name) && !is(Is::Card, &n.name);
    let n = if !has_own { n } else if looking { n.note("Getting this item's own stats") } else { n.note("Not this item's own stats. Check price gets them") };
    names(d, n, popups, Vec::new)
}
/// Its picture in a well.
pub fn tile(o: &Offer, own: Option<&Own>, size: f32) -> Div {
    let inner = (size * 0.83).round();
    let art = match own.filter(|w| !w.icon.is_empty()) {
        Some(w) => item_picture(&w.icon, inner),
        None => art(&of(&o.item, o.bulk).unwrap_or_default(), inner, '\u{f466}'),
    };
    div().flex().flex_none().items_center().justify_center().size(gpui::px(size)).bg(WELL).border_1().border_color(WELL_LINE).rounded(gpui::px(2.)).child(art)
}
