//! Fields that find an item: a box with the magnifier and a clear button.
use super::bits::icon_button;
use gpui::{AnyElement, App, Entity, Window, div, prelude::*, px};
use woke_ui::text_input::{Field, FieldEvent, well};
use crate::look::*;

/// Draws a field you keep; listen to its `FieldEvent::Changed`. A width of 0 fills the row.
pub fn search(field: &Entity<Field>, width: f32, window: &Window, cx: &App) -> AnyElement {
    let f = field.read(cx);
    let (focused, any) = (f.is_focused(window), !f.text().is_empty());
    let clear = field.clone();
    well(focused).flex().flex_none().items_center().gap(px(6.)).map(|d| if width > 0. { d.w(px(width)) } else { d.w_full() }).h(woke_ui::look::tall(24.)).px(px(7.))
        .child(icon('\u{f002}', XS).text_color(FAINT)).child(div().flex_1().min_w_0().child(field.clone()))
        .when(any, |d| d.child(icon_button("clear", '\u{f00d}', "Clear").on_click(move |_, _, cx| clear.update(cx, |f, cx| { f.set("", cx); cx.emit(FieldEvent::Changed) }))))
        .into_any_element()
}
/// Whether an item's name has every word of what was typed.
pub fn found(name: &str, typed: &str) -> bool {
    let name = name.to_lowercase();
    typed.to_lowercase().split_whitespace().all(|w| name.contains(w))
}
#[cfg(test)]
mod tests {
    use super::found;
    #[test]
    fn every_word() {
        assert!(found("Deafening Essence of Greed", "greed deaf"));
        assert!(found("Chaos Orb", ""));
        assert!(!found("Chaos Orb", "chaos shard"));
    }
}
