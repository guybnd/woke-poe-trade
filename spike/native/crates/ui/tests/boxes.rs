//! The boxes of a settings row, typed into and left as a player does.
use gpui::{prelude::FluentBuilder as _, App, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement, AnyElement, KeyDownEvent, Modifiers, ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window, div, point, px};
use serde_json::{Value, json};
use woke_ui::parts::choose::{number_box, number_or_none};
use woke_ui::parts::entry::{lines_box, text_box, whole_box};
use woke_ui::parts::hotkey::{Rules, ahead, goes_ahead, hotkey, is, set_reader};
use woke_ui::parts::{On, on};

struct Page { now: Value, sets: usize, /** The first box isn't there. */ gone: bool, /** The overlay is shut. */ away: bool, other: FocusHandle, /** Its feature hasn't answered yet. */ late: bool, /** The overlay's own key. */ key: &'static str, /** It was heard. */ own: usize, /** A window that takes Space got one. */ spaces: usize }
impl Page {
    fn put<T: Into<Value> + 'static>(&self, key: &'static str, cx: &Context<Self>) -> On<T> {
        let me = cx.weak_entity();
        on(move |v: T, _: &mut Window, cx: &mut App| { let v = v.into(); let _ = me.update(cx, |p, cx| { if !p.late { p.now[key] = v } p.sets += 1; cx.notify() }); })
    }
}
impl Render for Page {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.away { return div() }
        let n = self.now.clone();
        let text = |k: &str| n[k].as_str().unwrap_or("").to_string();
        let row = |key: &'static str, e: AnyElement| div().h(px(100.)).w(px(300.)).debug_selector(move || key.into()).child(e);
        let (number, may, one, whole, lines, key) = (self.put("number", cx), self.put::<Option<f64>>("may", cx), self.put("one", cx), self.put("whole", cx), self.put("lines", cx), self.put::<Option<String>>("key", cx));
        let me = cx.entity();
        let own = move |_: &KeyDownEvent, _: &mut Window, cx: &mut App| me.update(cx, |p, _| p.own += 1);
        ahead(div(), own).size_full().child(div().track_focus(&self.other).on_key_down(cx.listener(|p, e: &KeyDownEvent, _, cx| if e.keystroke.key == "space" { p.spaces += 1; cx.stop_propagation() })).h(px(20.)).w(px(300.)).debug_selector(|| "other".into()))
            .when(!self.gone, |d| d.child(row("number", number_box("number", n["number"].as_f64().unwrap(), 60., number, w, cx))))
            .child(row("may", number_or_none("may", n["may"].as_f64(), "none", "", 60., may, w, cx)))
            .child(row("one", text_box("one", &text("one"), "", 200., false, one, w, cx).into_any_element()))
            .child(row("whole", whole_box("whole", &text("whole"), "", 200., whole, w, cx).into_any_element()))
            .child(row("lines", lines_box("lines", &text("lines"), "", lines, w, cx).into_any_element()))
            .child(row("key", hotkey("key", n["key"].as_str(), Rules::default(), key, w, cx).into_any_element()))
    }
}
fn page(cx: &mut TestAppContext) -> (Entity<Page>, &mut VisualTestContext) {
    cx.update(woke_ui::text_input::bind_keys);
    let first = json!({ "number": 2., "may": null, "one": "a", "whole": "b", "lines": "c", "key": "F5" });
    let (page, cx) = cx.add_window_view(move |w, cx| {
        let me: gpui::WeakEntity<Page> = cx.weak_entity();
        goes_ahead(move |k, cx| me.upgrade().is_some_and(|p| is(k, p.read(cx).key)), w, cx).detach();
        Page { now: first, sets: 0, gone: false, away: false, other: cx.focus_handle(), late: false, key: "Shift + Space", own: 0, spaces: 0 }
    });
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
    for (key, typed, want) in [("one", "xy", json!("xy")), ("number", "7", json!(7.)), ("may", "8", json!(8.)), ("one", "xy", json!("xy")), ("whole", "zz", json!("zz")), ("lines", "l", json!("l"))] {
        for by_mouse in [false, true] {
            click(cx, key);
            cx.simulate_keystrokes("ctrl-a");
            cx.simulate_input(typed);
            if by_mouse { click(cx, "other") } else { page.update_in(cx, |p, w, cx| w.focus(&p.other, cx)) }
            cx.run_until_parked();
            assert_eq!(now(cx)[key], want, "{key}, by the mouse: {by_mouse}");
            page.update(cx, |p, cx| { p.now[key] = if want.is_number() { 1.into() } else { "a".into() }; cx.notify() });
            cx.run_until_parked();
        }
    }
    // Its box went from the screen with the text still in it.
    for (key, typed, want) in [("number", "7", json!(7.)), ("may", "8", json!(8.)), ("one", "xy", json!("xy")), ("whole", "zz", json!("zz"))] {
        click(cx, key);
        cx.simulate_keystrokes("ctrl-a");
        cx.simulate_input(typed);
        for away in [true, false] { page.update(cx, |p, cx| { p.away = away; cx.notify() }); cx.run_until_parked(); }
        assert_eq!(now(cx)[key], want, "{key}, away");
        page.update(cx, |p, cx| { p.now[key] = if want.is_number() { 1.into() } else { "a".into() }; cx.notify() });
        cx.run_until_parked();
    }
    let before = (now(cx), page.read_with(cx, |p, _| p.sets));
    for key in ["number", "may", "one", "whole", "lines"] { click(cx, key) }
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
    for (key, new) in [("number", json!(45.)), ("may", json!(45.)), ("one", json!("new")), ("whole", json!("new")), ("lines", json!("new"))] {
        click(cx, key);
        page.update(cx, |p, cx| { p.now[key] = new.clone(); cx.notify() });
        cx.run_until_parked();
        page.update_in(cx, |p, w, cx| w.focus(&p.other, cx));
        cx.run_until_parked();
        assert_eq!(page.read_with(cx, |p, _| (p.now[key].clone(), p.sets)), (new, 0), "{key}");
    }
}

/// A feature answers in its own time, and something else may change the value meanwhile.
#[gpui::test]
fn typing_back_to_an_earlier_value_counts(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    let is = |cx: &mut VisualTestContext, key: &str, v: Value| { page.update(cx, |p, cx| { p.now[key] = v; cx.notify() }); cx.run_until_parked() };
    let leave = |cx: &mut VisualTestContext| { page.update_in(cx, |p, w, cx| w.focus(&p.other, cx)); cx.run_until_parked() };
    is(cx, "one", json!(""));
    click(cx, "one");
    // Drawn before the answer is there, and then the answer comes.
    page.update(cx, |p, _| p.late = true);
    cx.simulate_input("x");
    cx.run_until_parked();
    cx.simulate_keystrokes("backspace");
    page.update(cx, |p, _| p.late = false);
    is(cx, "one", json!("x"));
    leave(cx);
    assert_eq!(page.read_with(cx, |p, _| p.sets), 2, "both were handed over");
    click(cx, "number");
    for from in [1, 12] {
        is(cx, "number", json!(from));
        cx.simulate_keystrokes("ctrl-a");
        cx.simulate_input("10");
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        assert_eq!(page.read_with(cx, |p, _| p.now["number"].clone()), json!(10.), "from {from}");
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

#[gpui::test]
fn a_hotkey_is_heard_and_left(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    let now = |cx: &mut VisualTestContext| page.read_with(cx, |p, _| p.now["key"].clone());
    for (press, want) in [("escape", json!("F5")), ("ctrl-alt-j", json!("Ctrl + Alt + J")), ("backspace", Value::Null)] {
        click(cx, "key");
        cx.simulate_keystrokes(press);
        cx.run_until_parked();
        assert_eq!(now(cx), want, "{press}");
        cx.simulate_keystrokes("k");
        assert_eq!(now(cx), want, "after {press} it hears no more");
    }
}

#[gpui::test]
fn the_overlays_own_key_is_heard_before_a_box_or_a_window_that_takes_space(cx: &mut TestAppContext) {
    let (page, cx) = page(cx);
    let own = |cx: &mut VisualTestContext| page.read_with(cx, |p, _| (p.own, p.spaces));
    click(cx, "one");
    cx.simulate_keystrokes("shift-space");
    assert_eq!(own(cx), (1, 0));
    click(cx, "other");
    page.read_with(cx, |p, _| assert_eq!(p.now["one"], "a", "nothing typed"));
    page.update_in(cx, |p, w, cx| w.focus(&p.other, cx));
    cx.simulate_keystrokes("space shift-space");
    assert_eq!(own(cx), (2, 1));
    // A box waiting for a key takes it for itself.
    click(cx, "key");
    cx.simulate_keystrokes("shift-space");
    cx.run_until_parked();
    page.read_with(cx, |p, _| assert_eq!((p.now["key"].clone(), p.own), (json!("Shift + Space"), 2)));
}

thread_local!(static TOLD: std::cell::RefCell<Option<(String, bool)>> = const { std::cell::RefCell::new(None) });
/// What is typed, which key that is, with Shift or not, and what the setting has for it.
const KEYS: [(&str, &str, bool, &str); 15] = [("`", "Backquote", false, "Backquote"), ("alt-`", "Backquote", false, "Alt + Backquote"), ("!", "1", true, "Shift + 1"), ("{", "BracketLeft", true, "Shift + BracketLeft"), ("up", "ArrowUp", false, "ArrowUp"),
    ("pageup", "PageUp", false, "PageUp"), ("4", "Numpad4", false, "Numpad4"), ("+", "NumpadAdd", false, "NumpadAdd"), ("ctrl-space", "Space", false, "Ctrl + Space"), ("f6", "F6", false, "F6"), ("shift-space", "Space", true, "Shift + Space"),
    // What a box does something with itself.
    ("home", "Home", false, "Home"), ("delete", "Delete", false, "Delete"), ("ctrl-a", "A", false, "Ctrl + A"), ("enter", "Enter", false, "Enter")];
#[gpui::test]
fn any_key_picked_for_the_overlay_is_heard_in_a_box_and_types_nothing(cx: &mut TestAppContext) {
    set_reader(|| TOLD.with_borrow(|t| t.clone()));
    let (page, cx) = page(cx);
    let press = |cx: &mut VisualTestContext, typed: &str, key: &str, shift| {
        TOLD.set(Some((key.into(), shift)));
        cx.simulate_keystrokes(typed);
        TOLD.set(None);
        cx.run_until_parked();
    };
    let near = [("4", "4", false, "Numpad4", "4"), ("space", "Space", false, "Shift + Space", " "), ("ctrl-shift-space", "Space", true, "Shift + Space", ""), ("ctrl-shift-space", "Space", true, "Ctrl + Space", ""), ("a", "A", false, "Home", "a")];
    for b in ["one", "number", "lines"] {
        for (typed, key, shift, set) in KEYS {
            page.update(cx, |p, cx| { (p.key, p.own) = (set, 0); (p.now["one"], p.now["lines"], p.now["number"]) = (json!("a"), json!("a"), json!(2.)); cx.notify() });
            click(cx, b);
            press(cx, typed, key, shift);
            assert_eq!(page.read_with(cx, |p, _| p.own), 1, "{set} in {b}");
            // The caret and what is picked are as they were: a number is picked whole as its box is clicked.
            cx.simulate_input("7");
            page.update_in(cx, |p, w, cx| w.focus(&p.other, cx));
            cx.run_until_parked();
            assert_eq!(page.read_with(cx, |p, _| p.now[b].clone()), if b == "number" { json!(7.) } else { json!("a7") }, "{set} in {b}");
        }
    }
    for (typed, key, shift, set, types) in near {
        page.update(cx, |p, cx| { (p.key, p.own, p.now["one"]) = (set, 0, json!("x")); cx.notify() });
        click(cx, "one");
        press(cx, typed, key, shift);
        page.update_in(cx, |p, w, cx| w.focus(&p.other, cx));
        cx.run_until_parked();
        assert_eq!(page.read_with(cx, |p, _| (p.own, p.now["one"].clone())), (0, json!(format!("x{types}"))), "{key} for {set}");
    }
}
