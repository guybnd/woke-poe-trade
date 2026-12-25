//! Number boxes, typed into and left as a player does.
use gpui::{prelude::FluentBuilder as _, App, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement, AnyElement, Modifiers, ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window, div, point, px};
use serde_json::{Value, json};
use woke_ui::parts::choose::{number_box, number_or_none};
use woke_ui::parts::{On, on};

struct Page { now: Value, sets: usize, gone: bool, other: FocusHandle }
impl Page {
    fn put<T: Into<Value> + 'static>(&self, key: &'static str, cx: &Context<Self>) -> On<T> {
        let me = cx.weak_entity();
        on(move |v: T, _: &mut Window, cx: &mut App| { let v = v.into(); let _ = me.update(cx, |p, cx| { p.now[key] = v; p.sets += 1; cx.notify() }); })
    }
}
impl Render for Page {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let n = self.now.clone();
        let row = |key: &'static str, e: AnyElement| div().h(px(100.)).w(px(300.)).debug_selector(move || key.into()).child(e);
        let (number, may) = (self.put("number", cx), self.put::<Option<f64>>("may", cx));
        div().size_full().child(div().track_focus(&self.other).h(px(20.)).w(px(300.)).debug_selector(|| "other".into()))
            .when(!self.gone, |d| d.child(row("number", number_box("number", n["number"].as_f64().unwrap(), 60., number, w, cx))))
            .child(row("may", number_or_none("may", n["may"].as_f64(), "none", "", 60., may, w, cx)))
    }
}
fn page(cx: &mut TestAppContext) -> (Entity<Page>, &mut VisualTestContext) {
    cx.update(woke_ui::text_input::bind_keys);
    let first = json!({ "number": 2., "may": null });
    let (page, cx) = cx.add_window_view(move |_, cx| Page { now: first, sets: 0, gone: false, other: cx.focus_handle() });
    // Nothing hears that it was left in a window that isn't in front.
    cx.update(|w, _| w.activate_window());
    cx.run_until_parked();
    (page, cx)
}
fn click(cx: &mut VisualTestContext, name: &'static str) {
    let b = cx.debug_bounds(name).unwrap();
    cx.simulate_click(b.origin + point(px(20.), px(8.)), Modifiers::default());
    cx.run_until_parked();
}

#[gpui::test]
fn what_was_typed_is_kept_however_the_box_is_left(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    let now = |cx: &mut VisualTestContext| page.read_with(cx, |p, _| p.now.clone());
    for (key, typed, want) in [("number", "7", json!(7.)), ("may", "8", json!(8.))] {
        for by_mouse in [false, true] {
            click(cx, key);
            cx.simulate_keystrokes("ctrl-a");
            cx.simulate_input(typed);
            if by_mouse { click(cx, "other") } else { page.update_in(cx, |p, w, cx| w.focus(&p.other, cx)) }
            cx.run_until_parked();
            assert_eq!(now(cx)[key], want, "{key}, by the mouse: {by_mouse}");
            page.update(cx, |p, cx| { p.now[key] = 1.into(); cx.notify() });
            cx.run_until_parked();
        }
    }
    let before = (now(cx), page.read_with(cx, |p, _| p.sets));
    for key in ["number", "may"] { click(cx, key) }
    page.update_in(cx, |p, w, cx| w.focus(&p.other, cx));
    cx.run_until_parked();
    assert_eq!((now(cx), page.read_with(cx, |p, _| p.sets)), before, "a box only looked into changes nothing");
}

/// A tab or the overlay goes with somebody still typing.
#[gpui::test]
fn what_was_typed_is_kept_when_its_page_goes(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    let goes = |cx: &mut VisualTestContext, gone: bool| { page.update(cx, |p, cx| { p.gone = gone; cx.notify() }); cx.run_until_parked() };
    click(cx, "number");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("40");
    goes(cx, true);
    assert_eq!(page.read_with(cx, |p, _| (p.now["number"].clone(), p.sets)), (json!(40.), 1));
    goes(cx, false);
    click(cx, "number");
    goes(cx, true);
    assert_eq!(page.read_with(cx, |p, _| p.sets), 1, "nothing was typed");
}

/// Something else changes the number while its box is only looked into.
#[gpui::test]
fn a_box_looked_into_undoes_nothing(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    for key in ["number", "may"] {
        click(cx, key);
        page.update(cx, |p, cx| { p.now[key] = json!(45.); cx.notify() });
        cx.run_until_parked();
        page.update_in(cx, |p, w, cx| w.focus(&p.other, cx));
        cx.run_until_parked();
        assert_eq!(page.read_with(cx, |p, _| (p.now[key].clone(), p.sets)), (json!(45.), 0), "{key}");
    }
}

/// A number there needn't be counts letter by letter, a plain one only once it's whole.
#[gpui::test]
fn a_number_there_need_not_be_counts_as_it_is_typed(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    let seen = |cx: &mut VisualTestContext, key: &str| page.read_with(cx, |p, _| (p.now[key].clone(), p.sets));
    click(cx, "may");
    for (typed, want, sets) in [("4", json!(4.), 1), ("5", json!(45.), 2), (".", json!(45.), 2), ("5", json!(45.5), 3)] {
        cx.simulate_input(typed);
        cx.run_until_parked();
        assert_eq!(seen(cx, "may"), (want, sets), "after {typed}");
    }
    cx.simulate_keystrokes("ctrl-a backspace");
    cx.run_until_parked();
    assert_eq!(seen(cx, "may"), (Value::Null, 4), "emptied");
    page.update_in(cx, |p, w, cx| w.focus(&p.other, cx));
    cx.run_until_parked();
    assert_eq!(seen(cx, "may"), (Value::Null, 4), "leaving it says nothing twice");
    click(cx, "number");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("45");
    cx.run_until_parked();
    assert_eq!(seen(cx, "number"), (json!(2.), 4), "still being typed");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(seen(cx, "number"), (json!(45.), 5));
}
