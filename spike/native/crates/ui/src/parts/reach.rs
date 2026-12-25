//! What the keyboard reaches: Tab goes to it, Enter or Space clicks it, and
//! the arrows move what is held on a track.
use super::On;
use gpui::{App, Div, ElementId, FocusHandle, KeyDownEvent, SharedString, Stateful, Window, prelude::*};
use super::look::*;

pub trait ByKey { fn reach(self) -> Self; /** A row: Up and Down go to it too. */ fn reach_row(self) -> Self; /** The same for what is only seen with the mouse in its group, or with the keyboard on it. */ fn reach_in(self, group: SharedString) -> Self; fn grip(self, at: &FocusHandle, step: On<f64>) -> Self; }
impl ByKey for Stateful<Div> {
    /// Tab stops here; gpui clicks what has the keyboard on Enter and Space.
    fn reach(self) -> Self { self.tab_index(0).focus_visible(|s| s.shadow(ring(ACCENT))) }
    fn reach_row(self) -> Self { self.reach().arrow_row() }
    fn reach_in(self, group: SharedString) -> Self { self.tab_index(0).opacity(0.).group_hover(group, |s| s.opacity(1.)).focus_visible(|s| s.opacity(1.).shadow(ring(ACCENT))) }
    /// The arrow keys move it: +1 for right and up, -1 for left and down.
    fn grip(self, at: &FocusHandle, step: On<f64>) -> Self {
        self.track_focus(at).focus_visible(|s| s.shadow(ring(FG))).on_key_down(move |e, w, cx| if let Some(d) = arrow(e) { cx.stop_propagation(); step(d, w, cx) })
    }
}
/// Inside the edge: a shadow outside fills all of what is see-through. A thumb
/// is gold itself, so what the arrows move gets a white one. Two wide: a border lies over the first.
fn ring(ink: gpui::Rgba) -> Vec<gpui::BoxShadow> { vec![shadow(0., 0., 0., 2., ink, true)] }
/// The keyboard's hold on one thumb. A press on it takes it by hand, since it
/// stops the event before gpui would.
pub fn hold(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> FocusHandle {
    window.use_keyed_state(id, cx, |_, cx| cx.focus_handle().tab_index(0).tab_stop(true)).read(cx).clone()
}
fn arrow(e: &KeyDownEvent) -> Option<f64> {
    let m = e.keystroke.modifiers;
    if m.control || m.alt || m.platform { return None }
    match e.keystroke.key.as_str() { "right" | "up" => Some(1.), "left" | "down" => Some(-1.), _ => None }
}
/// A box has the keyboard: the keys are its own.
pub fn typing(window: &Window) -> bool { window.context_stack().iter().any(|c| c.contains("Field")) }
/// The box with the keyboard has one line of words: Down does nothing in it, and may go to the rows.
pub fn typing_words(window: &Window) -> bool { typing(window) && !window.context_stack().iter().any(|c| c.contains("Steps") || c.contains("Lines")) }
/// Tab, or Shift + Tab: the next thing in reach inside `root`, round and round.
/// The window's other stops (the dock's) are passed over.
pub fn walk(root: &FocusHandle, back: bool, window: &mut Window, cx: &mut App) {
    let from = window.focused(cx);
    for _ in 0..4000 {
        if back { window.focus_prev(cx) } else { window.focus_next(cx) }
        if window.focused(cx) == from { break }
        if root.contains_focused(window, cx) && !root.is_focused(window) { return window.reveal_row() }
    }
    if !root.contains_focused(window, cx) { window.focus(root, cx) }
}
