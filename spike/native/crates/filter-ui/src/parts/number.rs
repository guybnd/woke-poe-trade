//! A number you click to type over (ClickNum.vue).
use super::On;
use gpui::{AnyElement, App, Focusable, Entity, SharedString, Subscription, Window, div, prelude::*, px};
use woke_ui::text_input::{Field, FieldEvent, show_number};

#[derive(Default)]
struct Typing { field: Option<Entity<Field>>, _heard: Option<Subscription> }

/// Shows `v`; a click turns it into a box, Enter or leaving it hands over the number.
pub fn number(id: impl Into<SharedString>, v: f64, set: On<f64>, window: &mut Window, cx: &mut App) -> AnyElement { shown(id, show_number(v), v, set, window, cx) }
/// The same with words of its own ("1.2k").
pub fn shown(id: impl Into<SharedString>, text: impl Into<SharedString>, v: f64, set: On<f64>, window: &mut Window, cx: &mut App) -> AnyElement {
    let id = id.into();
    let state = window.use_keyed_state(SharedString::from(format!("{id}-typing")), cx, |_, _| Typing::default());
    if let Some(f) = state.read(cx).field.clone() {
        return div().w(px(48.)).child(f).into_any_element();
    }
    div().id(id).cursor_pointer().hover(|s| s.underline()).child(text.into()).on_click(move |_, window, cx| {
        let set = set.clone();
        state.update(cx, |s, cx| {
            let field = cx.new(|cx| { let mut f = Field::number("", window, cx); f.set_value(Some(v), cx); f.select_all_text(cx); f });
            let focus = field.read(cx).focus_handle(cx);
            window.focus(&focus, cx);
            s._heard = Some(cx.subscribe_in(&field, window, move |s, field, e: &FieldEvent, w, cx| {
                if !matches!(e, FieldEvent::Submit | FieldEvent::Blur) || s.field.is_none() { return }
                let typed = field.read(cx).value();
                s.field = None;
                cx.notify();
                if let Some(n) = typed.filter(|n| *n != v) { let set = set.clone(); w.defer(cx, move |w, cx| set(n, w, cx)) }
            }));
            s.field = Some(field);
            cx.notify();
        });
        cx.stop_propagation();
    }).into_any_element()
}
