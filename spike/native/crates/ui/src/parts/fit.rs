//! A piece that needs to know how wide it is before it can be drawn.
use gpui::{AnyElement, App, AvailableSpace, Bounds, Pixels, Window, canvas, prelude::*, size};

/// `make` gets the width and height of the box it's put in, and fills it.
pub fn fit(make: impl FnOnce(f32, f32, &mut Window, &mut App) -> AnyElement + 'static) -> impl IntoElement {
    within(move |b, w, cx| make(b.size.width.into(), b.size.height.into(), w, cx))
}
/// A row that stays one line: the first of these that fits as wide as the box is, or the last. The widest first.
pub fn first_that_fits(ways: Vec<AnyElement>) -> impl IntoElement {
    fit(move |wide, _, w, cx| {
        let mut ways = ways.into_iter();
        let mut now = ways.next().unwrap_or_else(|| gpui::Empty.into_any_element());
        for next in ways {
            if f32::from(now.layout_as_root(size(AvailableSpace::MaxContent, AvailableSpace::MaxContent), w, cx).width) <= wide { break }
            now = next;
        }
        now
    })
}
/// The same, where its place in the window matters too.
pub fn within(make: impl FnOnce(Bounds<Pixels>, &mut Window, &mut App) -> AnyElement + 'static) -> impl IntoElement {
    canvas(move |b, w, cx| {
        let mut it = make(b, w, cx);
        it.prepaint_as_root(b.origin, size(b.size.width.into(), b.size.height.into()), w, cx);
        it
    }, |_, mut it, w, cx| it.paint(w, cx)).absolute().top_0().left_0().size_full()
}
