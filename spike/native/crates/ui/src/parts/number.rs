//! A number you click to type over (ClickNum.vue).
use crate::places::Placed as _;
use super::{On, on};
use super::bits::dotted;
use super::look::GOLD_HI;
use gpui::{AnyElement, App, Focusable, Entity, KeyDownEvent, ScrollEvent, SharedString, Subscription, Window, div, prelude::*, px};
use std::time::Duration;
use crate::text_input::{Field, FieldEvent, show_number};
use crate::theme::Type as _;

#[derive(Default)]
struct Typing { field: Option<Entity<Field>>, /** What was last handed over. */ given: Option<f64>, /** The wheel's last turn. */ turn: usize, notch: f64, _heard: Option<Subscription> }

/// Wheel turns save together once it rests this long.
const REST: Duration = Duration::from_millis(400);
const NOTCH: f64 = 25.;
/// One notch of the wheel. A price stays above zero: from the smallest it goes
/// back to whole numbers, 1 and not 1.01.
fn notch(now: f64, up: f64, signed: bool) -> f64 {
    let least = 0.01;
    if signed { now + up } else if up > 0. && now <= least { 1. } else { ((now + up) * 1e9).round().max(least * 1e9) / 1e9 }
}

/// Shows `v`; a click turns it into a box, Enter or leaving it hands over the number.
pub fn number(id: impl Into<SharedString>, v: f64, set: On<f64>, window: &mut Window, cx: &mut App) -> AnyElement { shown(id, show_number(v), v, set, window, cx) }
/// The same with a dotted line under it, which says it can be typed over (ClickNum.vue).
pub fn lined(id: impl Into<SharedString>, text: impl Into<SharedString>, v: f64, set: On<f64>, window: &mut Window, cx: &mut App) -> AnyElement {
    typed(id, text, v, 48., Kind::Lined, on(move |n: Option<f64>, w, cx| if let Some(n) = n { set(n, w, cx) }), window, cx)
}
#[derive(Clone, Copy, PartialEq)]
enum Kind { Plain, Lined, Points }
/// What stands before the number, the number, and its unit: only the number has the line.
fn parts(text: &str) -> (&str, &str, &str) {
    let from = usize::from(text.starts_with('+'));
    let to = text[from..].find(|c: char| !c.is_ascii_digit() && !".,-".contains(c)).map_or(text.len(), |i| from + i);
    if to == from { ("", text, "") } else { (&text[..from], &text[from..to], &text[to..]) }
}
/// The same with words of its own ("1.2k").
pub fn shown(id: impl Into<SharedString>, text: impl Into<SharedString>, v: f64, set: On<f64>, window: &mut Window, cx: &mut App) -> AnyElement {
    typed(id, text, v, 48., Kind::Plain, on(move |n: Option<f64>, w, cx| if let Some(n) = n { set(n, w, cx) }), window, cx)
}
/// Points: a sign in front, the wheel steps them, and an emptied box sends None.
pub fn points(id: impl Into<SharedString>, v: f64, set: On<Option<f64>>, window: &mut Window, cx: &mut App) -> AnyElement {
    let v = v.round() + 0.;
    typed(id, if v > 0. { format!("+{v}") } else { format!("{v}") }, v, 30., Kind::Points, set, window, cx)
}
/// Points for several things at once: "mixed" where they differ.
pub fn points_for(id: impl Into<SharedString>, v: Option<f64>, set: On<Option<f64>>, window: &mut Window, cx: &mut App) -> AnyElement {
    match v { Some(v) => points(id, v, set, window, cx), None => typed(id, "mixed", f64::NAN, 30., Kind::Points, set, window, cx) }
}
fn typed(id: impl Into<SharedString>, text: impl Into<SharedString>, v: f64, width: f32, kind: Kind, set: On<Option<f64>>, window: &mut Window, cx: &mut App) -> AnyElement {
    let signed = kind == Kind::Points;
    let id = id.into();
    let state = window.use_keyed_state(SharedString::from(format!("{id}-typing")), cx, |_, _| Typing::default());
    if let Some(f) = state.read(cx).field.clone() {
        let (esc, wheel, field) = (state.clone(), state.clone(), f.clone());
        return div().w(px(width)).child(f)
            .on_key_down(move |e: &KeyDownEvent, _, cx| if e.keystroke.key == "escape" { esc.update(cx, |s, cx| { s.field = None; cx.notify() }); cx.stop_propagation() })
            .on_scroll(move |e: &ScrollEvent, window, cx| {
                // A mouse's own notch counts whole, however few lines it scrolls.
                let by = match e.delta { gpui::ScrollDelta::Lines(l) => f64::from(l.y).signum() * f64::from(l.y != 0.) * NOTCH, gpui::ScrollDelta::Pixels(p) => f64::from(f32::from(p.y)) };
                cx.stop_propagation();
                // A touchpad's many small moves add up to a notch.
                let turned = wheel.update(cx, |s, _| {
                    if by.signum() != s.notch.signum() { s.notch = 0. }
                    s.notch += by;
                    if s.notch.abs() < NOTCH { return None }
                    s.notch = 0.;
                    s.turn += 1;
                    Some(s.turn)
                });
                let Some(turn) = turned.filter(|_| by != 0.) else { return };
                field.update(cx, |f, cx| { let n = notch(f.value().unwrap_or(if v.is_nan() { 0. } else { v }), by.signum(), signed); f.set_value(Some(n), cx) });
                let (state, set) = (wheel.clone(), set.clone());
                window.spawn(cx, async move |cx| {
                    cx.background_executor().timer(REST).await;
                    let _ = cx.update(|window, cx| {
                        let n = state.update(cx, |s, cx| {
                            let n = s.field.as_ref().filter(|_| s.turn == turn)?.read(cx).value()?;
                            (s.given.replace(n) != Some(n)).then_some(n)
                        });
                        if n.is_some() { set(n, window, cx) }
                    });
                }).detach();
            }).into_any_element();
    }
    let text: SharedString = text.into();
    let shown = div().placed(id).digits().cursor_text();
    let shown = if kind == Kind::Plain { shown.hover(|s| s.underline()).child(text) } else {
        let (sign, n, unit) = parts(&text);
        shown.flex().flex_none().hover(|s| s.text_color(GOLD_HI)).when(!sign.is_empty(), |d| d.child(sign.to_string())).child(dotted(n.to_string())).when(!unit.is_empty(), |d| d.child(unit.trim_start().to_string()).when(unit.starts_with(' '), |d| d.gap(px(3.))))
    };
    shown.on_click(move |_, window, cx| {
        let set = set.clone();
        state.update(cx, |s, cx| {
            let field = cx.new(|cx| { let mut f = Field::number("", window, cx).stepped(); f.set_value((!v.is_nan()).then_some(v), cx); f.select_all_text(cx); f });
            let focus = field.read(cx).focus_handle(cx);
            window.focus(&focus, cx);
            s._heard = Some(cx.subscribe_in(&field, window, move |s, field, e: &FieldEvent, w, cx| {
                // The arrows only change what the box shows: Enter or leaving saves it.
                if let FieldEvent::Step(up) = *e { return field.update(cx, |f, cx| { let n = f.value().or(s.given).unwrap_or(0.); f.set_value(Some(notch(n, if up { 1. } else { -1. }, signed)), cx) }) }
                if !matches!(e, FieldEvent::Submit | FieldEvent::Blur) || s.field.is_none() { return }
                s.turn += 1;
                let was = s.given.unwrap_or(v);
                let (typed, empty) = (field.read(cx).value(), field.read(cx).text().trim().is_empty());
                s.field = None;
                cx.notify();
                if (empty && !v.is_nan()) || typed.is_some_and(|n| n != was) { let set = set.clone(); w.defer(cx, move |w, cx| set(typed, w, cx)) }
            }));
            (s.field, s.given, s.notch) = (Some(field), (!v.is_nan()).then_some(v), 0.);
            cx.notify();
        });
        cx.stop_propagation();
    }).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{notch, parts};
    #[test]
    fn the_line_is_under_the_number_alone() {
        assert_eq!((parts("+60"), parts("-12"), parts("0.29ex")), (("+", "60", ""), ("", "-12", ""), ("", "0.29", "ex")));
        assert_eq!((parts("mixed"), parts("1.2k"), parts("3")), (("", "mixed", ""), ("", "1.2", "k"), ("", "3", "")));
    }
    #[test]
    fn a_notch_of_the_wheel() {
        assert_eq!((notch(3., 1., false), notch(3.2, -1., false)), (4., 2.2));
        assert_eq!((notch(1., -1., false), notch(0.01, 1., false)), (0.01, 1.));
        assert_eq!((notch(0., -1., true), notch(-1., 1., true)), (-1., 0.));
    }
}
