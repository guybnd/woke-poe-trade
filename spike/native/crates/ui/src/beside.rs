//! Menus, lists and pop-ups that shut when something beside them is pressed. The press goes on to what lies
//! under it: another window, a button, the dock. Only the empty screen behind it all heeds that it shut
//! something: it doesn't leave the overlay as well, the next press does that.
use gpui::{App, Context, InteractiveElement, IntoElement, MouseDownEvent, Styled, canvas};
use std::cell::Cell;

thread_local! { static SHUT: Cell<bool> = const { Cell::new(false) } }

/// The first thing painted in the window with the empty screen: each press starts anew there, whatever lies over it.
pub fn starts() -> impl IntoElement {
    canvas(|_, _, _| (), |_, _, w, _| w.on_mouse_event(|_: &MouseDownEvent, phase, _, _| if phase.capture() { SHUT.set(false) })).absolute().size_0()
}
/// This press shut something of its own. For the empty screen alone.
pub fn shut_one(_: &App) -> bool { SHUT.get() }

pub trait Beside: InteractiveElement + Sized {
    /// A list under a box, drawn only while it's open: it shuts by itself as the box loses the keyboard, which is
    /// after the press. In its own box a press shuts nothing, and nobody heeds this there.
    fn shuts_with_its_box(self) -> Self { self.on_mouse_down_out(|_, _, _| SHUT.set(true)) }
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
