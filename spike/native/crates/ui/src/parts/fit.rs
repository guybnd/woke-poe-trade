//! A piece that needs to know how wide it is before it can be drawn.
use gpui::{AnyElement, App, Window, canvas, prelude::*, size};

/// `make` gets the width and height of the box it's put in, and fills it.
pub fn fit(make: impl FnOnce(f32, f32, &mut Window, &mut App) -> AnyElement + 'static) -> impl IntoElement {
    canvas(move |b, w, cx| {
        let mut it = make(b.size.width.into(), b.size.height.into(), w, cx);
        it.prepaint_as_root(b.origin, size(b.size.width.into(), b.size.height.into()), w, cx);
        it
    }, |_, mut it, w, cx| it.paint(w, cx)).absolute().top_0().left_0().size_full()
}
