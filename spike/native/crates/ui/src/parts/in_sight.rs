//! A row of a long list that is only made while it's in sight. The rest is
//! room, so a search that opens every section draws a screenful, not hundreds.
use gpui::{AnyElement, App, AvailableSpace, Bounds, FocusHandle, IntoElement, Pixels, Window, canvas, div, prelude::*, px, size};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// The ones next to it too, for a quick turn of the wheel.
fn near(b: Bounds<Pixels>, window: &Window) -> bool {
    const NEAR: Pixels = px(60.);
    let seen = window.content_mask().bounds;
    b.bottom() + NEAR >= seen.top() && b.top() - NEAR <= seen.bottom()
}
/// `make` a row this tall, when any of it can be seen.
pub fn in_sight(tall: f32, make: impl FnOnce(&mut Window, &mut App) -> AnyElement + 'static) -> impl IntoElement {
    canvas(move |b, window: &mut Window, cx: &mut App| {
        if !near(b, window) { return None }
        // Alone it would only be as wide as what's in it.
        let mut row = div().flex().flex_col().w(b.size.width).child(make(window, cx)).into_any_element();
        row.prepaint_as_root(b.origin, size(b.size.width.into(), b.size.height.into()), window, cx);
        Some(row)
    }, |_, row, window, cx| if let Some(mut row) = row { row.paint(window, cx) }).flex_none().w_full().h(px(tall))
}

/// How high rows are that differ: as they were last drawn, by a number of their own.
#[derive(Clone, Default)]
pub struct Heights(Rc<RefCell<HashMap<i64, Pixels>>>);
impl Heights {
    /// `guess`: for one that was never in sight.
    pub fn of(&self, id: i64, guess: impl FnOnce() -> Pixels) -> Pixels { *self.0.borrow_mut().entry(id).or_insert_with(guess) }
    pub fn keep(&self, on: impl Fn(i64) -> bool) { self.0.borrow_mut().retain(|id, _| on(*id)) }
}
/// The same for a row that is as high as what is in it. The next picture has the right room for it. `focus` is the row's:
/// out of sight it can still have the keyboard, and Tab and the arrows get to it.
pub fn in_sight_of(id: i64, focus: FocusHandle, all: &Heights, guess: impl FnOnce() -> Pixels, make: impl FnOnce(&mut Window, &mut App) -> AnyElement + 'static) -> impl IntoElement {
    let (tall, all) = (all.of(id, guess), all.clone());
    canvas(move |b, window: &mut Window, cx: &mut App| {
        if !near(b, window) {
            let mut row = div().size_full().track_focus(&focus).arrow_row().into_any_element();
            row.prepaint_as_root(b.origin, size(b.size.width.into(), b.size.height.into()), window, cx);
            return Some(row)
        }
        let mut row = div().flex().flex_col().w(b.size.width).child(make(window, cx)).into_any_element();
        let real = row.layout_as_root(size(b.size.width.into(), AvailableSpace::MinContent), window, cx).height;
        if (real - tall).abs() > px(0.5) { all.0.borrow_mut().insert(id, real); window.request_animation_frame() }
        row.prepaint_at(b.origin, window, cx);
        Some(row)
    }, |_, row, window, cx| if let Some(mut row) = row { row.paint(window, cx) }).flex_none().w_full().h(tall)
}
