//! A checkbox.
use woke_ui::places::Placed as _;
use super::On;
use super::reach::ByKey;
use crate::look::*;
use gpui::{Div, ElementId, Stateful, div, prelude::*, px};

/// `set` gets what it becomes. None: it can't be changed.
pub fn tick(id: impl Into<ElementId>, on: bool, set: Option<On<bool>>) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().justify_center().size(px(13.)).rounded(px(2.)).border_1().border_color(if on { ACCENT } else { LINE_STRONG }).bg(if on { ACCENT } else { c(0x0f0c09) }).text_color(c(0x140f08))
        .when(on, |d| d.child(icon('\u{f00c}', px(8.))))
        .map(|d| match set {
            Some(set) => d.cursor_pointer().reach().hover(|s| s.border_color(GOLD_HI)).on_click(move |_, w, cx| { cx.stop_propagation(); set(!on, w, cx) }),
            None => d.opacity(0.45),
        })
}
