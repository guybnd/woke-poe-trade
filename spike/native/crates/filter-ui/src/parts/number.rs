//! A number you click to type over (ClickNum.vue).
use super::{On, on};
use gpui::{AnyElement, App, Focusable, Entity, KeyDownEvent, ScrollWheelEvent, SharedString, Subscription, Window, div, prelude::*, px};
use woke_ui::text_input::{Field, FieldEvent, show_number};

#[derive(Default)]
struct Typing { field: Option<Entity<Field>>, _heard: Option<Subscription> }

/// Shows `v`; a click turns it into a box, Enter or leaving it hands over the number.
pub fn number(id: impl Into<SharedString>, v: f64, set: On<f64>, window: &mut Window, cx: &mut App) -> AnyElement { shown(id, show_number(v), v, set, window, cx) }
/// The same with words of its own ("1.2k").
pub fn shown(id: impl Into<SharedString>, text: impl Into<SharedString>, v: f64, set: On<f64>, window: &mut Window, cx: &mut App) -> AnyElement {
    typed(id, text, v, 48., on(move |n: Option<f64>, w, cx| if let Some(n) = n { set(n, w, cx) }), window, cx)
}
/// Points: a sign in front, the wheel steps them, and an emptied box sends None.
pub fn points(id: impl Into<SharedString>, v: f64, set: On<Option<f64>>, window: &mut Window, cx: &mut App) -> AnyElement {
    let v = v.round() + 0.;
    typed(id, if v > 0. { format!("+{v}") } else { format!("{v}") }, v, 30., set, window, cx)
}
/// Points for several things at once: "mixed" where they differ.
pub fn points_for(id: impl Into<SharedString>, v: Option<f64>, set: On<Option<f64>>, window: &mut Window, cx: &mut App) -> AnyElement {
    match v { Some(v) => points(id, v, set, window, cx), None => typed(id, "mixed", f64::NAN, 30., set, window, cx) }
}
fn typed(id: impl Into<SharedString>, text: impl Into<SharedString>, v: f64, width: f32, set: On<Option<f64>>, window: &mut Window, cx: &mut App) -> AnyElement {
    let id = id.into();
    let state = window.use_keyed_state(SharedString::from(format!("{id}-typing")), cx, |_, _| Typing::default());
    if let Some(f) = state.read(cx).field.clone() {
        let (esc, wheel) = (state.clone(), f.clone());
        return div().w(px(width)).child(f)
            .on_key_down(move |e: &KeyDownEvent, _, cx| if e.keystroke.key == "escape" { esc.update(cx, |s, cx| { s.field = None; cx.notify() }); cx.stop_propagation() })
            .on_scroll_wheel(move |e: &ScrollWheelEvent, _, cx| {
                let by = f64::from(e.delta.pixel_delta(px(20.)).y);
                if by != 0. { wheel.update(cx, |f, cx| { let n = f.value().unwrap_or(if v.is_nan() { 0. } else { v }) + by.signum(); f.set_value(Some(n), cx) }) }
                cx.stop_propagation();
            }).into_any_element();
    }
    div().id(id).cursor_pointer().hover(|s| s.underline()).child(text.into()).on_click(move |_, window, cx| {
        let set = set.clone();
        state.update(cx, |s, cx| {
            let field = cx.new(|cx| { let mut f = Field::number("", window, cx); f.set_value((!v.is_nan()).then_some(v), cx); f.select_all_text(cx); f });
            let focus = field.read(cx).focus_handle(cx);
            window.focus(&focus, cx);
            s._heard = Some(cx.subscribe_in(&field, window, move |s, field, e: &FieldEvent, w, cx| {
                if !matches!(e, FieldEvent::Submit | FieldEvent::Blur) || s.field.is_none() { return }
                let (typed, empty) = (field.read(cx).value(), field.read(cx).text().trim().is_empty());
                s.field = None;
                cx.notify();
                if (empty && !v.is_nan()) || typed.is_some_and(|n| n != v) { let set = set.clone(); w.defer(cx, move |w, cx| set(typed, w, cx)) }
            }));
            s.field = Some(field);
            cx.notify();
        });
        cx.stop_propagation();
    }).into_any_element()
}
