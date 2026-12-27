//! A picture that fits the room it has, and on a click shows at its real size
//! to scroll around in.
use super::look::*;
use super::reach::ByKey;
use super::{On, on};
use crate::places::Placed as _;
use crate::widgets::{Act, tip};
use gpui::{App, ElementId, ImageSource, IntoElement, ObjectFit, RenderImage, SharedString, Window, div, img, prelude::*, px};
use std::sync::Arc;

/// Fills its parent. `big`: at its real size; `set` gets what a click makes it.
pub fn zoomable(id: impl Into<ElementId>, picture: Arc<RenderImage>, big: bool, set: On<bool>, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let id = id.into();
    let words: SharedString = if big { "Click to fit" } else { "Click to zoom" }.into();
    let natural = picture.size(0);
    let (w, h) = (natural.width.0 as f32, natural.height.0 as f32);
    let click = on(move |_: (), w: &mut Window, cx: &mut App| set(!big, w, cx));
    let chip = click.clone();
    let at = window.use_keyed_state(ElementId::from((id.clone(), "at")), cx, |_, _| gpui::ScrollHandle::new()).read(cx).clone();
    let shown = img(ImageSource::Render(picture));
    div().id(id).relative().size_full().min_h_0().bg(c(0)).overflow_hidden()
        .child(if big {
            div().placed("picture").size_full().overflow_scroll().track_scroll(&at).cursor(crate::cursors::FARTHER).on_click(move |_, w, cx| click((), w, cx)).tooltip(tip(words.clone()))
                // In the middle of the room it doesn't need.
                .child(div().flex().min_w_full().min_h_full().w(px(w)).h(px(h)).flex_none().items_center().justify_center().child(shown.w(px(w)).h(px(h)).flex_none()))
        } else {
            div().placed("picture").size_full().flex().items_center().justify_center().cursor(crate::cursors::CLOSER).on_click(move |_, w, cx| click((), w, cx)).tooltip(tip(words.clone()))
                // Never bigger than it is.
                .child(shown.size_full().max_w(px(w)).max_h(px(h)).object_fit(ObjectFit::Contain))
        })
        .child(div().placed("zoom").absolute().right(px(if big { 14. } else { 8. })).bottom(px(if big { 14. } else { 8. })).flex().items_center().gap(px(4.)).px(px(7.)).h(crate::look::tall(18.))
            .bg(CHIP_GROUND).border_1().border_color(CHIP_LINE).rounded(px(2.)).text_color(DIM).cursor_pointer().occlude().reach()
            .hover(|s| s.text_color(GOLD_HI).border_color(FRAME_HI)).tooltip(tip(words)).on_click(move |_, w, cx| chip((), w, cx))
            .child(icon(if big { '\u{f010}' } else { '\u{f00e}' }, XS)).child(Act::Click.sign()))
}
/// As wide as its parent and as high as that makes it: for a card.
pub fn across(picture: Arc<RenderImage>) -> impl IntoElement {
    let s = picture.size(0);
    div().w_full().flex_none().aspect_ratio(s.width.0.max(1) as f32 / s.height.0.max(1) as f32).bg(c(0)).child(img(ImageSource::Render(picture)).size_full())
}
