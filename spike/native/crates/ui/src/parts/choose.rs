//! Picking one of a few: a dropdown, a row of buttons, and a box that
//! suggests names as you type.
use crate::places::Placed as _;
use super::bits::Spot;
use super::popup::{Entry, Popups, item, menu, suggested};
use super::reach::ByKey;
use super::{On, on};
use super::look::*;
use gpui::{AnyElement, App, Div, ElementId, Entity, Rgba, SharedString, Stateful, Subscription, Window, div, linear_color_stop, linear_gradient, prelude::*, px};
use std::sync::Arc;
use crate::steps::Stepped;
use crate::text_input::{Field, FieldEvent, well};

/// The box of a dropdown; a click opens what `draw` makes under it.
pub fn select(id: impl Into<SharedString>, shown: impl Into<SharedString>, popups: &Entity<Popups>, draw: impl Fn(&Entity<Popups>) -> AnyElement + 'static) -> Stateful<Div> {
    let id: SharedString = id.into();
    let spot = Spot::default();
    let opens = super::popup::opens(true, &spot, popups, id.to_string(), draw);
    well(false).placed(id).relative().flex().flex_none().items_center().gap(px(5.)).h(crate::look::tall(26.)).px(px(6.)).text_color(FG).cursor(crate::cursors::ROW).reach()
        .child(spot.mark()).child(div().flex_1().min_w_0().truncate().child(shown.into())).child(arrow()).on_click(opens)
}
/// Its gold arrow, in place of the browser's.
fn arrow() -> impl IntoElement {
    gpui::canvas(|_, _, _| (), |b, _, w, _| {
        let at = |x: f32, y: f32| b.origin + gpui::point(b.size.width * (x / 10.), b.size.height * (y / 6.));
        let mut line = gpui::PathBuilder::stroke(px(1.45));
        line.move_to(at(1., 1.));
        line.line_to(at(5., 5.));
        line.line_to(at(9., 1.));
        if let Ok(line) = line.build() { w.paint_path(line, c(0xd9c08a)) }
    }).flex_none().w(px(9.)).h(px(6.))
}
/// A dropdown of plain choices.
pub fn choose<T: Clone + PartialEq + 'static>(id: impl Into<SharedString>, now: &T, all: Vec<(T, SharedString)>, popups: &Entity<Popups>, set: On<T>) -> Stateful<Div> {
    let shown = all.iter().find(|x| x.0 == *now).map_or("".into(), |x| x.1.clone());
    let now = now.clone();
    select(id, shown, popups, move |pop| {
        let entries = all.iter().map(|(v, label)| { let (set, v) = (set.clone(), v.clone()); let lit = v == now; item(label.clone(), on(move |(), w: &mut Window, cx: &mut App| if !lit { set(v.clone(), w, cx) })).checked(lit).into() });
        menu(pop, entries.collect::<Vec<Entry>>())
    })
}
/// A long row of choices as one button (WDropChip): the picked one's sign and name, and the list under it on a click.
pub fn drop_chip(id: &'static str, sign: Option<AnyElement>, shown: impl Into<SharedString>, popups: &Entity<Popups>, entries: impl Fn() -> Vec<Entry> + 'static) -> Stateful<Div> {
    let (shown, spot): (SharedString, _) = (shown.into(), Spot::default());
    let opens = super::popup::opens(true, &spot, popups, format!("{id}-list"), move |p| menu(p, entries()));
    div().placed(id).relative().flex().flex_initial().min_w_0().max_w(crate::look::wide(240.)).items_center().gap(px(6.)).h(crate::look::tall(23.)).px(px(9.)).border_1().border_color(c(0x6a5030)).rounded(px(2.)).bg(linear_gradient(180., linear_color_stop(c(0x211a12), 0.), linear_color_stop(c(0x16110c), 1.)))
        .label(MD).text_color(c(0xe6c98a)).cursor_pointer().reach().hover(|s| s.text_color(c(0xf2d38c)).border_color(c(0xa07a44))).child(spot.mark()).children(sign).child(div().relative().min_w_0().truncate().children(crate::places::word(|| shown.to_string())).child(shown)).child(icon('\u{f0d7}', px(9.))).on_click(opens)
}
/// Buttons side by side, one lit (WSegmented). Each: value, words, icon, colour when lit.
pub fn segmented<T: Copy + PartialEq + 'static, S: Clone + Into<SharedString>>(id: impl Into<ElementId>, now: T, all: &[(T, S, Option<char>, Rgba)], set: On<T>) -> Stateful<Div> {
    parts_of(id, now, all.iter().map(|(v, label, sign, ink)| (*v, label.clone().into(), *sign, *ink, "".into(), true)), set)
}
/// The same, each part with its words on hover.
pub fn segmented_told<T: Copy + PartialEq + 'static>(id: impl Into<ElementId>, now: T, all: &[(T, &'static str, &'static str)], set: On<T>) -> Stateful<Div> {
    parts_of(id, now, all.iter().map(|(v, label, says)| (*v, (*label).into(), None, GOLD_HI, (*says).into(), true)), set)
}
/// Each part with a sign, its colour when lit, and its words on hover.
pub fn segmented_signs<T: Copy + PartialEq + 'static>(id: impl Into<ElementId>, now: T, all: &[(T, &'static str, char, Rgba, &'static str)], set: On<T>) -> Stateful<Div> {
    parts_of(id, now, all.iter().map(|(v, label, sign, ink, says)| (*v, (*label).into(), Some(*sign), *ink, (*says).into(), true)), set)
}
/// The same; a part with false can't be picked now, and its words say why.
pub fn segmented_some<T: Copy + PartialEq + 'static>(id: impl Into<ElementId>, now: T, all: impl IntoIterator<Item = (T, SharedString, SharedString, bool)>, set: On<T>) -> Stateful<Div> {
    parts_of(id, now, all.into_iter().map(|(v, label, says, can)| (v, label, None, GOLD_HI, says, can)), set)
}
/// The frame of a switch whose parts its caller makes, each with `switch_part`.
pub fn switch_frame() -> gpui::Div {
    div().flex().flex_none().p(px(1.)).rounded(px(2.)).bg(sheen(0x8a6a3a, 0x4a3418)).shadow(vec![shadow(0., 0., 0., 1., c(0), false)])
}
fn sheen(a: u32, z: u32) -> gpui::Background { linear_gradient(180., linear_color_stop(c(a), 0.), linear_color_stop(c(z), 1.)) }
/// One part of a switch, the first or not, lit or not (controls.css, `.w-seg > button`).
pub fn switch_part<D: Styled + ParentElement + InteractiveElement + FluentBuilder>(d: D, first: bool, lit: bool) -> D {
    d.relative().flex().items_center().justify_center().px(px(9.)).min_h(crate::look::tall(22.)).label(MD).spaced(0.03).whitespace_nowrap().cursor_pointer()
        .when(!first, |d| d.border_l_1().border_color(c(0)))
        .map(|d| if lit { d.bg(sheen(0x3a2a16, 0x241a0e)).text_color(super::tabs::lit_ink()).child(super::tabs::lit_foot()) }
            else { d.bg(sheen(0x211a12, 0x16110c)).text_color(c(0xa89878)).hover(|s| s.text_color(c(0xe6d2a8))) })
}
fn parts_of<T: Copy + PartialEq + 'static>(id: impl Into<ElementId>, now: T, all: impl Iterator<Item = (T, SharedString, Option<char>, Rgba, SharedString, bool)>, set: On<T>) -> Stateful<Div> {
    switch_frame().placed(id).children(all.enumerate().map(|(i, (v, label, sign, ink, says, can))| {
        let (lit, set) = (v == now, set.clone());
        // Good and bad keep their own colour; any other lights up as the open tab does.
        let tone = ink == UP || ink == DOWN;
        div().placed(i).relative().flex().flex_1().items_center().justify_center().gap(px(5.)).px(px(9.)).min_h(crate::look::tall(22.)).label(MD).spaced(0.03).whitespace_nowrap().map(|d| if can { d.cursor_pointer().reach() } else { d.opacity(0.45) })
            .when(i > 0, |d| d.border_l_1().border_color(c(0)))
            .map(|d| if !lit { d.bg(sheen(0x211a12, 0x16110c)).text_color(c(0xa89878)).when(can, |d| d.hover(|s| s.text_color(c(0xe6d2a8)))) } else {
                let d = d.bg(sheen(0x3a2a16, 0x241a0e)).text_color(if tone { ink } else { super::tabs::lit_ink() });
                if tone { d.child(div().absolute().left_0().right_0().bottom_0().h(px(1.)).bg(ink)) } else { d.child(super::tabs::lit_foot()) }
            })
            .children(sign.map(|s| icon(s, XS))).children(crate::places::word(|| label.clone())).child(label).when(!says.is_empty(), |d| d.tooltip(crate::widgets::tip(says)))
            .on_click(move |_, w, cx| if !lit && can { set(v, w, cx) })
    }))
}

struct Adding { field: Entity<Field>, _heard: Subscription }
/// A box that takes a name: typed and Enter, or picked from what `names` has
/// with those letters.
pub fn adder<N: std::ops::Deref<Target = str> + 'static>(id: impl Into<SharedString>, placeholder: &'static str, names: Arc<Vec<N>>, popups: &Entity<Popups>, add: On<String>, window: &mut Window, cx: &mut App) -> AnyElement {
    let id: SharedString = id.into();
    // The box outlives a draw; what it calls must be today's.
    let calls = window.use_keyed_state(SharedString::from(format!("{id}-add")), cx, |_, _| None::<On<String>>);
    calls.update(cx, |c, _| *c = Some(add));
    let at = window.use_keyed_state(SharedString::from(format!("{id}-at")), cx, |_, _| Spot::default());
    let spot = at.read(cx).clone();
    let state = {
        let (calls, popups, id, spot) = (calls.clone(), popups.clone(), id.clone(), spot.clone());
        window.use_keyed_state(SharedString::from(format!("{id}-box")), cx, move |window, cx| {
            let field = cx.new(|cx| Field::new(placeholder, window, cx));
            let heard = cx.subscribe_in(&field, window, move |_: &mut Adding, field, e: &FieldEvent, window, cx| match e {
                FieldEvent::Changed => {
                    let (field, names, calls) = (field.clone(), names.clone(), calls.clone());
                    let inner = popups.clone();
                    popups.update(cx, |p, cx| p.show(id.clone(), spot.under(), cx, move |_, cx| suggestions(&inner, &field, &names, &calls, cx)));
                }
                FieldEvent::Submit | FieldEvent::Blur => {
                    let typed = field.read(cx).text().to_string();
                    if typed.trim().is_empty() { return }
                    field.update(cx, |f, cx| f.set("", cx));
                    popups.update(cx, |p, cx| if p.is_open(&id) { p.close(cx) });
                    let calls = calls.clone();
                    window.defer(cx, move |w, cx| if let Some(add) = calls.read(cx).clone() { add(typed, w, cx) });
                }
                FieldEvent::Focus | FieldEvent::Step(_) | FieldEvent::Rest => {}
            });
            Adding { field, _heard: heard }
        })
    };
    let field = state.read(cx).field.clone();
    let focused = field.read(cx).is_focused(window);
    well(focused).relative().flex().items_center().h(crate::look::tall(22.)).px(px(6.)).children(crate::places::spot(|| "adder")).child(spot.mark()).child(div().flex_1().min_w_0().child(field)).into_any_element()
}
const SHOWN: usize = 40;
fn suggestions<N: std::ops::Deref<Target = str>>(popups: &Entity<Popups>, field: &Entity<Field>, names: &[N], calls: &Entity<Option<On<String>>>, cx: &App) -> AnyElement {
    let typed = field.read(cx).text().trim().to_lowercase();
    let found: Vec<&N> = if typed.is_empty() { vec![] } else { names.iter().filter(|n| n.to_lowercase().contains(&typed)).take(SHOWN).collect() };
    if found.is_empty() { return div().into_any_element() }
    suggested(popups, found.into_iter().map(|n| {
        let (n, field, calls) = (n.to_string(), field.clone(), calls.clone());
        item(n.clone(), on(move |(), w: &mut Window, cx: &mut App| {
            field.update(cx, |f, cx| f.set("", cx));
            if let Some(add) = calls.read(cx).clone() { add(n.clone(), w, cx) }
        })).into()
    }).collect())
}

use super::entry::Calls;
struct Boxed { field: Entity<Field>, /** Somebody types in it, until it has said that it was left. */ focused: bool, /** The wheel or the arrows turned it, and what they came to isn't handed over yet. */ turned: bool, _heard: Subscription }
/// A box with a number in it; Enter or leaving it hands over what was typed. What it's for never sees half a number.
/// `v`: a bare number steps by one with the wheel and the arrows; `Steps::within(0., 100.).by(5.).at(v)` says more.
pub fn number_box(id: impl Into<SharedString>, v: impl Into<Stepped>, width: f32, set: On<f64>, window: &mut Window, cx: &mut App) -> AnyElement {
    boxed(id.into(), v.into(), "", "", width, Takes::ANumber, on(move |n: Option<f64>, w: &mut Window, cx: &mut App| if let Some(n) = n { set(n, w, cx) }), window, cx)
}
/// The same for a number there needn't be: empty it shows `none`, and emptied it hands over None. Each letter typed
/// counts at once, as in today's app. `unit` stands behind it.
pub fn number_or_none(id: impl Into<SharedString>, v: impl Into<Stepped>, none: &'static str, unit: &'static str, width: f32, set: On<Option<f64>>, window: &mut Window, cx: &mut App) -> AnyElement {
    boxed(id.into(), v.into(), none, unit, width, Takes::EachLetter, set, window, cx)
}
/// `number_or_none` with no box of its own, as wide as it's told and to the right: for a chip.
pub fn plain_number(id: impl Into<SharedString>, v: impl Into<Stepped>, none: &'static str, width: f32, set: On<Option<f64>>, window: &mut Window, cx: &mut App) -> AnyElement {
    let id = id.into();
    let (field, _) = field_of(id.clone(), v.into(), none.into(), Takes::EachLetter, true, set, window, cx);
    div().relative().flex_none().w(px(width)).children(crate::places::spot(move || id.clone())).child(field).into_any_element()
}
/// `number_box` for a number there needn't be: empty it shows `none`, and Enter or leaving it hands over what's there.
pub fn maybe_number(id: impl Into<SharedString>, v: impl Into<Stepped>, none: impl Into<SharedString>, width: f32, set: On<Option<f64>>, window: &mut Window, cx: &mut App) -> AnyElement {
    let (field, focused) = number_field(id, v, none, set, window, cx);
    field.update(cx, |f, _| { f.set_align(gpui::TextAlign::Left); f.set_colour(crate::theme::FG) });
    well(focused).flex().items_center().w(crate::look::wide(width)).max_w_full().h(crate::look::tall(26.)).px(px(8.)).child(div().flex_1().min_w_0().child(field)).into_any_element()
}
#[derive(Clone, Copy, PartialEq)]
enum Takes { ANumber, /** None too. */ Nothing, /** None too, and what is typed at once. */ EachLetter }
/// The bare field of a number there needn't be, for a box of your own: Enter or leaving it hands over what was typed,
/// None for nothing. With it, whether it has the keyboard.
pub fn number_field(id: impl Into<SharedString>, v: impl Into<Stepped>, none: impl Into<SharedString>, set: On<Option<f64>>, window: &mut Window, cx: &mut App) -> (Entity<Field>, bool) { field_of(id.into(), v.into(), none.into(), Takes::Nothing, false, set, window, cx) }
#[allow(clippy::too_many_arguments)]
fn field_of(id: SharedString, Stepped { v, steps }: Stepped, none: SharedString, takes: Takes, plain: bool, set: On<Option<f64>>, window: &mut Window, cx: &mut App) -> (Entity<Field>, bool) {
    let can_be_none = takes != Takes::ANumber;
    let first = set.clone();
    let calls = window.use_keyed_state(SharedString::from(format!("{id}-set")), cx, move |_, _| Calls::new(v, first));
    let (its, last) = (calls.clone(), calls.clone());
    let empty = none.clone();
    let state = window.use_keyed_state(id, cx, move |window, cx| {
        let field = cx.new(|cx| { let f = Field::number(empty, window, cx); let mut f = if plain { f.plain() } else { f }; f.set_value(v, cx); f });
        let heard = cx.subscribe_in(&field, window, move |me: &mut Boxed, field, e: &FieldEvent, window, cx| {
            match e { FieldEvent::Focus => me.focused = true, FieldEvent::Blur => me.focused = false, FieldEvent::Changed => { me.turned = field.read(cx).is_stepping(); its.update(cx, |c, _| c.typed()) } _ => {} }
            if !matches!(e, FieldEvent::Changed | FieldEvent::Focus) { me.turned = false }
            let typing = takes == Takes::EachLetter && matches!(e, FieldEvent::Changed);
            if !typing && !matches!(e, FieldEvent::Submit | FieldEvent::Blur | FieldEvent::Rest) { return }
            // As it is now: by the time it's handed over the box may show something else.
            let (now, blank) = { let f = field.read(cx); (f.value(), f.text().trim().is_empty()) };
            let (field, calls) = (field.clone(), its.clone());
            window.defer(cx, move |w, cx| {
                // What is no number goes, though there was none before either.
                if now.is_some() || (can_be_none && blank) { Calls::give(&calls, now, w, cx) } else if !typing { let was = calls.update(cx, |c, _| c.undone()); field.update(cx, |f, cx| f.set_value(was, cx)) }
            });
        });
        // Its page went with somebody still in it, so nobody hears that it was left.
        cx.on_release_in(window, move |me: &mut Boxed, w, cx| {
            let (now, blank) = { let f = me.field.read(cx); (f.value(), f.text().trim().is_empty()) };
            if (me.focused || me.turned) && (now.is_some() || (can_be_none && blank)) { w.defer(cx, move |w, cx| Calls::give(&last, now, w, cx)) }
        }).detach();
        Boxed { field, focused: false, turned: false, _heard: heard }
    });
    let field = state.read(cx).field.clone();
    let focused = field.read(cx).is_focused(window);
    // A box just left still has what was typed: its field says that it was left only after this drawing.
    let in_use = focused || state.read(cx).focused || state.read(cx).turned || field.read(cx).is_stepping();
    calls.update(cx, |c, _| c.drawn(v, in_use, set));
    if !in_use && field.read(cx).value() != v { field.update(cx, |f, cx| f.set_value(v, cx)) }
    field.update(cx, |f, _| { f.set_steps(steps); if takes == Takes::Nothing { f.set_placeholder(none) } });
    (field, focused)
}
#[allow(clippy::too_many_arguments)]
fn boxed(id: SharedString, v: Stepped, none: &'static str, unit: &'static str, width: f32, takes: Takes, set: On<Option<f64>>, window: &mut Window, cx: &mut App) -> AnyElement {
    let (field, focused) = field_of(id.clone(), v, none.into(), takes, false, set, window, cx);
    let at = (takes != Takes::ANumber).then(|| crate::places::spot(move || id.clone())).flatten();
    well(focused).relative().flex().flex_none().items_center().w(px(width)).h(crate::look::tall(22.)).px(px(5.)).children(at).child(div().flex_1().min_w_0().child(field))
        .when(!unit.is_empty(), |d| d.child(div().flex_none().num(XS).text_color(FAINT).child(unit))).into_any_element()
}
