//! The line round what a click would hit, while the mouse is on it: the web's
//! `:hover { outline: 1px solid; outline-offset: -1px }`, for everything with the pointing hand.
//! It lies over the content and takes no room, so nothing moves.
use crate::{Bounds, CursorStyle, Hsla, Pixels, Style, Window, px, quad, transparent_black};
use std::cell::Cell;

thread_local!(static INK: Cell<Option<Hsla>> = const { Cell::new(None) });

/// Its colour, for every window. None, as at first: no line.
pub fn outline_what_is_clicked(ink: Option<Hsla>) {
    INK.set(ink);
}

pub(crate) fn wanted(cursor: Option<CursorStyle>) -> bool {
    cursor == Some(CursorStyle::PointingHand) && INK.get().is_some()
}

pub(crate) fn paint(style: &Style, bounds: Bounds<Pixels>, window: &mut Window) {
    if let Some(ink) = INK.get().filter(|_| wanted(style.mouse_cursor)) {
        let round = style.corner_radii.to_pixels(window.rem_size()).clamp_radii_for_quad_size(bounds.size);
        window.paint_quad(quad(bounds, round, transparent_black(), px(1.), ink, Default::default()));
    }
}
