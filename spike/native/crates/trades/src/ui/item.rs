//! What an offer or a sale names: its picture, its name, and the item's own tooltip and menu.
use crate::read::{label, picture_names};
use gpui::{AnyElement, Div, Entity, SharedString, Stateful, div, prelude::*};
use woke_ui::parts::item::{Is, Named, art, is, names, tipped};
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
