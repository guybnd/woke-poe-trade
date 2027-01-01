//! The left ornament of a name plate, on gloves.
use super::Panel;
use super::item_tip::text::{LINE_FACE, lay};
use super::row::kind_colour;
use super::tooltip::Marked as _;
use super::tooltip_item::inked;
use gpui::{AnyElement, App, Context, IntoElement, Render, Window, div, prelude::*, px};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use woke_core::parser::item::ParsedItem;
use woke_core::parser::meta::ItemCategory;
use woke_price::look::kind::Kind;
use woke_price::look::text;
use woke_ui::widgets::tip_frame;

/// From 3 to 9 in steps of 0.1. Worked out from the item, so the same one keeps it, whatever price is noted on it.
pub(crate) fn rolled(item: &ParsedItem) -> f64 {
    let mut h = DefaultHasher::new();
    item.info.ref_name.hash(&mut h);
    for l in item.raw_text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("Note:") && !l.chars().all(|c| c == '-')) { l.hash(&mut h) }
    (30 + h.finish() % 61) as f64 / 10.
}

struct Said(String);
impl Render for Said {
    fn render(&mut self, w: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut pieces = vec![];
        text::words(&self.0, &mut pieces);
        let words = Rc::new(lay(&inked(pieces, kind_colour(Kind::Explicit), false), LINE_FACE, 400., true, w));
        tip_frame().debug_selector(|| "plate-said".into()).child(div().w(px(words.w)).h(px(words.h)).child(words.draw()))
    }
}

impl Panel {
    /// Over the middle of the ornament. It only listens for the mouse resting there: presses and drags go through.
    pub(crate) fn plate_end(&self) -> Option<AnyElement> {
        if self.item.category != Some(ItemCategory::Gloves) { return None }
        let said = format!("Fits up to {}(3-9) inches", rolled(&self.item));
        // The middle of the game's own picture, which differs between the two.
        let left = if self.data.is_poe2() { 13. } else { 4. };
        Some(div().marked("plate-end").absolute().left(px(left)).top(px(16.)).w(px(21.)).h(px(22.))
            .tooltip(move |_: &mut Window, cx: &mut App| cx.new(|_| Said(said.clone())).into()).into_any_element())
    }
}
