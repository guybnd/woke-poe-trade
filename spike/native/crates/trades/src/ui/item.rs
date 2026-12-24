//! What an offer or a sale names, with its picture and the item's tooltip.
use crate::read::label;
use gpui::{Div, SharedString, div, prelude::*, px};
use woke_ui::places::word;

pub const PICTURE: f32 = 18.;
/// Room for the picture: a row without one still lines up.
pub fn picture(_item: &str, _bulk: bool) -> Div { div().flex_none().size(px(PICTURE)) }
/// Its name, cut off where the room ends.
pub fn name(item: &str, qty: f64, bulk: bool) -> Div {
    let text: SharedString = label(item, qty, bulk).into();
    div().min_w_0().truncate().children(word(|| text.clone())).child(text)
}
