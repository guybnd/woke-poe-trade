//! The colours and sections of an item, over the game's own bars (`woke_ui::parts::item_bar`).
use gpui::{AnyElement, Rgba, div, prelude::*, px};
use crate::item::Rarity;
use woke_ui::parts::item_bar::{name_bar, section_line};
use woke_ui::parts::look::*;

/// An item's colours: its name's, and its edge's.
pub fn inks(r: Rarity) -> (Rgba, Rgba) { match r { Rarity::Normal => (NORMAL, NORMAL), Rarity::Magic => (MAGIC, MAGIC), Rarity::Rare => (RARE, RARE), Rarity::Unique => (UNIQUE, UNIQUE) } }
/// Behind the name. `double`: over two lines.
pub fn header(r: Rarity, double: bool, poe2: bool) -> AnyElement { name_bar(Some(r.word()), double, poe2, inks(r).1) }
/// A section of the item, under the game's line but for the first.
pub fn section(first: bool, r: Rarity, poe2: bool) -> gpui::Div { div().relative().flex().flex_none().flex_col().items_center().gap(px(2.)).px(px(8.)).pt(px(if first { 5. } else { 10. })).pb(px(5.)).when(!first, |d| d.child(section_line(Some(r.word()), poe2, inks(r).1))) }
