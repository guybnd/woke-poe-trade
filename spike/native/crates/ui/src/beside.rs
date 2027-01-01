//! Menus, lists and pop-ups that shut when something beside them is pressed. The press goes on to what lies
//! under it: another window, a button, the dock. Only the empty screen behind it all heeds that it shut
//! something: it doesn't leave the overlay as well, the next press does that.
use crate::text_input::Field;
use gpui::{App, Context, Entity, InteractiveElement, IntoElement, MouseDownEvent, Styled, canvas};
use std::cell::Cell;

thread_local! { static SHUT: Cell<bool> = const { Cell::new(false) }; static WAS: Cell<bool> = const { Cell::new(false) } }

/// The first thing painted in the window with the empty screen: each press starts anew there, whatever lies over it.
pub fn starts() -> impl IntoElement {
    canvas(|_, _, _| (), |_, _, w, _| w.on_mouse_event(|_: &MouseDownEvent, phase, _, _| if phase.capture() { SHUT.set(false); WAS.set(false) })).absolute().size_0()
}
/// This press shut something of its own. For the empty screen alone.
pub fn shut_one(_: &App) -> bool { SHUT.get() }
/// For the click on a button with `shuts_again`: what it opens was open as the mouse went down. That press shut it, so the click must not open it again.
pub fn was_open() -> bool { WAS.take() }

pub trait Beside: InteractiveElement + Sized {
    /// A list under a box, drawn only while the box has the keyboard. A press beside both takes the keyboard from the
    /// box, which shuts the list: most of what lies round it in a window wouldn't take it by itself.
    fn shuts_with_its_box(self, field: &Entity<Field>) -> Self {
        let field = field.downgrade();
        self.on_mouse_down_out(move |e, w, cx| {
            SHUT.set(true);
            let Some(field) = field.upgrade() else { return };
            let f = field.read(cx);
            if f.is_focused(w) && !f.at().is_some_and(|b| b.contains(&e.position)) { w.blur(cx) }
        })
    }
    /// On a button that opens what `shuts_beside`: a second click shuts it. Its click asks `was_open`.
    fn shuts_again<T: 'static>(self, cx: &Context<T>, is_open: impl Fn(&mut T) -> bool + 'static) -> Self {
        let me = cx.entity().downgrade();
        self.capture_any_mouse_down(move |_, _, cx| WAS.set(me.update(cx, |this, _| is_open(this)).unwrap_or(false)))
    }
    /// `shut` tells whether something was open: a list may stand there shut, or a box only lose the keyboard.
    fn shuts_beside<T: 'static>(self, cx: &Context<T>, shut: impl Fn(&mut T, &mut Context<T>) -> bool + 'static) -> Self {
        let me = cx.entity().downgrade();
        self.on_mouse_down_out(move |_, _, cx| {
            let did = me.update(cx, |this, cx| { let did = shut(this, cx); if did { cx.notify() } did });
            if did.unwrap_or(false) { SHUT.set(true) }
        })
    }
}
impl<E: InteractiveElement> Beside for E {}
