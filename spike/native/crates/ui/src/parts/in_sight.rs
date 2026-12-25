//! A row of a long list that is only made while it's in sight. The rest is
//! room, so a search that opens every section draws a screenful, not hundreds.
use gpui::{AnyElement, App, IntoElement, Pixels, Window, canvas, div, prelude::*, px, size};

/// `make` a row this tall, when any of it can be seen.
pub fn in_sight(tall: f32, make: impl FnOnce(&mut Window, &mut App) -> AnyElement + 'static) -> impl IntoElement {
    canvas(move |b, window: &mut Window, cx: &mut App| {
        let seen = window.content_mask().bounds;
        // The ones next to it too, for a quick turn of the wheel.
        const NEAR: Pixels = px(60.);
        if b.bottom() + NEAR < seen.top() || b.top() - NEAR > seen.bottom() { return None }
        // Alone it would only be as wide as what's in it.
        let mut row = div().flex().flex_col().w(b.size.width).child(make(window, cx)).into_any_element();
        row.prepaint_as_root(b.origin, size(b.size.width.into(), b.size.height.into()), window, cx);
        Some(row)
    }, |_, row, window, cx| if let Some(mut row) = row { row.paint(window, cx) }).flex_none().w_full().h(px(tall))
}
