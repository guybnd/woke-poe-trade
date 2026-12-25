//! A checkbox: the game's coin, ticked when on.
use crate::places::Placed as _;
use super::On;
use super::reach::ByKey;
use gpui::{Div, ElementId, Stateful, prelude::*};

/// `set` gets what it becomes. None: it can't be changed.
pub fn tick(id: impl Into<ElementId>, on: bool, set: Option<On<bool>>) -> Stateful<Div> {
    super::bits::coin_of(if on { "checkbox-on" } else { "checkbox-off" }, 22.).placed(id)
        .map(|d| match set {
            Some(set) => d.cursor(crate::cursors::ROW).reach().on_click(move |_, w, cx| { cx.stop_propagation(); set(!on, w, cx) }),
            None => d.opacity(0.45),
        })
}
