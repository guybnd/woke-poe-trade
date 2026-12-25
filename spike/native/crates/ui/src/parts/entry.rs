//! Boxes to type in: a line of text, several, and a path with what is there.
use super::look::*;
use super::On;
use crate::text_input::{Field, FieldEvent, well};
use crate::widgets::button;
use gpui::{AnyElement, App, Div, Entity, Rgba, SharedString, Subscription, Window, div, prelude::*, px};

/// What a box is for. `now`: what there is.
pub(super) struct Calls<T: 'static> {
    now: T,
    /// Handed over, and what there is doesn't show it yet: its feature answers in its own time.
    given: Option<T>,
    /// Something was typed since: a box just looked into doesn't undo what another one changed meanwhile.
    typed: bool,
    set: On<T>,
}
impl<T: Clone + PartialEq + 'static> Calls<T> {
    pub fn new(now: T, set: On<T>) -> Calls<T> { Calls { now, given: None, typed: false, set } }
    /// As drawn now. `in_use`: somebody types in it.
    pub fn drawn(&mut self, now: T, in_use: bool, set: On<T>) {
        if !in_use || self.given.as_ref() == Some(&now) { self.given = None }
        if !in_use { self.typed = false }
        (self.now, self.set) = (now, set);
    }
    pub fn typed(&mut self) { self.typed = true }
    /// What was typed is no good: what there is shows again.
    pub fn undone(&mut self) -> T { self.typed = false; self.now.clone() }
    pub fn give(me: &Entity<Calls<T>>, v: T, w: &mut Window, cx: &mut App) {
        let set = me.update(cx, |c, _| {
            let new = std::mem::take(&mut c.typed) && v != *c.given.as_ref().unwrap_or(&c.now);
            new.then(|| { c.given = Some(v.clone()); c.set.clone() })
        });
        if let Some(set) = set { set(v, w, cx) }
    }
}
struct Boxed { field: Entity<Field>, /** Somebody types in it, until it has said that it was left. */ focused: bool, _heard: Subscription }
/// The box's own field, with `now` in it while nobody types there. `live`: every letter is handed over, else what is there once it's left.
fn field(id: &SharedString, now: &str, like: &SharedString, tall: bool, live: bool, set: On<String>, window: &mut Window, cx: &mut App) -> Entity<Field> {
    let calls = window.use_keyed_state(SharedString::from(format!("{id}-set")), cx, { let (now, set) = (now.to_string(), set.clone()); move |_, _| Calls::new(now, set) });
    let (first, like_) = (SharedString::from(now.to_string()), like.clone());
    let (its, last) = (calls.clone(), calls.clone());
    let state = window.use_keyed_state(id.clone(), cx, move |window, cx| {
        let field = cx.new(|cx| { let mut f = if tall { Field::lines(like_, window, cx) } else { Field::new(like_, window, cx) }; f.set(first, cx); f });
        // Taken off the screen with the box still in use: a page turned, the overlay shut.
        cx.on_release_in(window, move |me: &mut Boxed, w, cx| {
            let typed = me.field.read(cx).text().to_string();
            if me.focused { w.defer(cx, move |w, cx| Calls::give(&last, typed, w, cx)) }
        }).detach();
        let heard = cx.subscribe_in(&field, window, move |me: &mut Boxed, field, e: &FieldEvent, window, cx| {
            match e { FieldEvent::Focus => me.focused = true, FieldEvent::Blur => me.focused = false, FieldEvent::Changed => its.update(cx, |c, _| c.typed()), _ => {} }
            if !matches!((e, live), (FieldEvent::Changed, true) | (FieldEvent::Submit | FieldEvent::Blur, _)) { return }
            // As it is now: by the time it's handed over the box may show something else.
            let (typed, calls) = (field.read(cx).text().to_string(), its.clone());
            window.defer(cx, move |w, cx| Calls::give(&calls, typed, w, cx));
        });
        Boxed { field, focused: false, _heard: heard }
    });
    let field = state.read(cx).field.clone();
    let typing = field.read(cx).is_focused(window);
    // A box just left still has what was typed: its field says that it was left only after this drawing.
    let typing = typing || state.read(cx).focused;
    calls.update(cx, |c, _| c.drawn(now.into(), typing, set));
    field.update(cx, |f, cx| { f.set_placeholder(like.clone()); if !typing { f.set(now.to_string(), cx) } });
    field
}
/// One line, as wide as its room and no wider than `width`.
pub fn text_box(id: impl Into<SharedString>, now: &str, like: impl Into<SharedString>, width: f32, bad: bool, set: On<String>, window: &mut Window, cx: &mut App) -> Div {
    one(&id.into(), now, &like.into(), bad, true, set, window, cx).w(crate::look::wide(width)).max_w_full()
}
/// The same, handed over once: by Enter, or when it's left.
pub fn whole_box(id: impl Into<SharedString>, now: &str, like: impl Into<SharedString>, width: f32, set: On<String>, window: &mut Window, cx: &mut App) -> Div {
    whole_text_box(id, now, like, width, false, set, window, cx)
}
/// The same, with `bad` as `text_box` has it.
#[allow(clippy::too_many_arguments)]
pub fn whole_text_box(id: impl Into<SharedString>, now: &str, like: impl Into<SharedString>, width: f32, bad: bool, set: On<String>, window: &mut Window, cx: &mut App) -> Div {
    one(&id.into(), now, &like.into(), bad, false, set, window, cx).w(crate::look::wide(width)).max_w_full()
}
fn one(id: &SharedString, now: &str, like: &SharedString, bad: bool, live: bool, set: On<String>, window: &mut Window, cx: &mut App) -> Div {
    let field = field(id, now, like, false, live, set, window, cx);
    let focused = field.read(cx).is_focused(window);
    well(focused).when(bad, |d| d.border_color(DOWN)).flex().items_center().h(crate::look::tall(26.)).px(px(8.)).child(div().flex_1().min_w_0().child(field))
}
/// Several lines: it grows with them, and scrolls past a dozen or so.
pub fn lines_box(id: impl Into<SharedString>, now: &str, like: impl Into<SharedString>, set: On<String>, window: &mut Window, cx: &mut App) -> AnyElement {
    let id = id.into();
    let field = field(&id, now, &like.into(), true, true, set, window, cx);
    let focused = field.read(cx).is_focused(window);
    let to = field.clone();
    well(focused).w_full().min_h(crate::look::tall(64.)).cursor_text().line_height(crate::look::tall(18.)).px(px(8.)).py(px(5.))
        // Under the last line too, the whole box is to click in; the window round it would take the keyboard back.
        .on_mouse_down(gpui::MouseButton::Left, move |_, w, cx| { w.prevent_default(); let f = gpui::Focusable::focus_handle(to.read(cx), cx); if !f.is_focused(w) { w.focus(&f, cx) } })
        .child(field).into_any_element()
}
/// The small letters of a path, all as wide; what it would look like (`empty`) is in the game's.
fn small(d: Div, empty: bool) -> Div { if empty { d.body(SM) } else { d.mono(SM) } }
/// What is at a path, in a word.
#[derive(Clone, PartialEq, Debug)]
pub enum There { /** Still looked up. */ Unknown, Found, /** "Not found", "Not a folder". */ No(&'static str), /** Nothing is typed: what the app does then. */ Empty(SharedString) }
/// A path to type or browse for, and whether it's there.
pub fn path_box(id: impl Into<SharedString>, now: &str, like: impl Into<SharedString>, there: There, set: On<String>, browse: On<()>, window: &mut Window, cx: &mut App) -> Div {
    let id = id.into();
    let word = |w: SharedString, ink: Rgba| div().flex_none().px(px(2.)).body(SM).italic().opacity(0.85).text_color(ink).children(crate::places::word(|| w.clone())).child(w);
    let said = match there {
        There::Unknown => None,
        There::Found => Some(word("Found".into(), UP)),
        There::No(w) => Some(word(w.into(), DOWN)),
        There::Empty(w) => (!w.is_empty()).then(|| word(w, DIM)),
    };
    let button_id = SharedString::from(format!("{id}-browse"));
    div().flex().items_center().gap(px(8.)).w_full()
        .child(small(one(&id, now, &like.into(), false, false, crate::parts::on(move |t: String, w, cx| set(t.trim().into(), w, cx)), window, cx).flex_1().min_w_0(), now.is_empty()))
        .children(said)
        .child(button(button_id).child("Browse").on_click(move |_, w, cx| browse((), w, cx)))
}
