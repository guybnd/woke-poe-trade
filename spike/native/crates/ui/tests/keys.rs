//! What a window's keyboard and mouse do in every tool: number boxes, lists that scroll, words that are cut off, words to
//! select, and menus, as today's app does them.
use gpui::{Context, Entity, FocusHandle, IntoElement, Modifiers, MouseButton, Render, ScrollDelta, ScrollEvent, ScrollHandle, TestAppContext, VisualTestContext, Window, div, point, prelude::*, px, size};
use std::time::Duration;
use woke_ui::parts::choose::{adder, choose, maybe_number, number_box, number_or_none};
use woke_ui::parts::{look::DOWN, on, popup::{Entry, Popups, item, open_menu}};
use woke_ui::steps::Steps;
use woke_ui::text_input::Field;

struct Page { n: f64, maybe: Option<f64>, some: Option<f64>, sets: usize, pick: &'static str, picked: Vec<String>, list: ScrollHandle, focus: FocusHandle, field: Entity<Field>, popups: Entity<Popups>, away: bool }
impl Render for Page {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.entity();
        let set = { let me = me.clone(); on(move |n: f64, _: &mut Window, cx: &mut gpui::App| me.update(cx, |p, cx| { p.n = n; p.sets += 1; cx.notify() })) };
        let maybe = { let me = me.clone(); on(move |n: Option<f64>, _: &mut Window, cx: &mut gpui::App| me.update(cx, |p, cx| { p.maybe = n; p.sets += 1; cx.notify() })) };
        let some = { let me = me.clone(); on(move |n: Option<f64>, _: &mut Window, cx: &mut gpui::App| me.update(cx, |p, cx| { p.some = n; p.sets += 1; cx.notify() })) };
        let pick = { let me = me.clone(); on(move |v: &'static str, _: &mut Window, cx: &mut gpui::App| me.update(cx, |p, cx| { p.pick = v; cx.notify() })) };
        let add = on(move |v: String, _: &mut Window, cx: &mut gpui::App| me.update(cx, |p, cx| { p.picked.push(v); cx.notify() }));
        let all = ["Shaper", "Elder", "Sirus", "Maven", "Shaped Elder", "Off"].map(|v| (v, v.into())).to_vec();
        div().size_full().flex().flex_col().track_focus(&self.focus).text_size(px(12.))
            .when(!self.away, |d| d.child(div().debug_selector(|| "n".into()).w(px(60.)).child(number_box("n", Steps::within(0., 100.).by(5.).at(self.n), 60., set, w, cx)))
                .child(div().debug_selector(|| "maybe".into()).w(px(60.)).child(maybe_number("maybe", Steps::from(0.).at(self.maybe), "any", 60., maybe, w, cx)))
                .child(div().debug_selector(|| "some".into()).w(px(60.)).child(number_or_none("some", self.some, "any", "", 60., some, w, cx))))
            .child(div().debug_selector(|| "field".into()).w(px(200.)).child(self.field.clone()))
            .child(div().debug_selector(|| "choose".into()).w(px(90.)).child(choose("boss", &self.pick, all, &self.popups, pick)))
            .child(div().debug_selector(|| "adder".into()).w(px(120.)).child(adder("adder", "Add", std::sync::Arc::new(vec!["Shaper", "Elder"]), &self.popups, add, w, cx)))
            .child(div().debug_selector(|| "long".into()).w(px(60.)).truncate().child("A name much too long for its place"))
            .child(div().debug_selector(|| "short".into()).w(px(60.)).truncate().child("Short"))
            .child(gpui::selectable("words", div().debug_selector(|| "words".into()).w(px(300.)).h(px(40.)).flex().flex_col()
                .child(div().debug_selector(|| "line".into()).child("+45 to Fire Resistance"))
                .child(div().id("button").debug_selector(|| "button".into()).on_click(|_, _, _| ()).child("A button"))
                .child(div().debug_selector(|| "last".into()).child("Item level 84"))))
            .child(div().id("list").debug_selector(|| "list".into()).h(px(200.)).flex_none().overflow_y_scroll().track_scroll(&self.list).children((0..100).map(|i| div().h(px(20.)).flex_none().child(format!("Row {i}")))))
            .child(self.popups.clone())
    }
}
fn start(cx: &mut TestAppContext) -> (Entity<Page>, &mut VisualTestContext) {
    cx.update(|cx| woke_ui::init("nowhere".as_ref(), cx));
    let (page, cx) = cx.add_window_view(|w, cx| Page { n: 20., maybe: None, some: Some(3.), sets: 0, pick: "Elder", picked: vec![], list: ScrollHandle::new(), focus: cx.focus_handle(), field: cx.new(|cx| Field::new("", w, cx)), popups: cx.new(|_| Popups::alone()), away: false });
    cx.simulate_resize(size(px(500.), px(600.)));
    cx.update(|w, _| w.activate_window());
    page.update_in(cx, |p, w, cx| w.focus(&p.focus, cx));
    cx.run_until_parked();
    (page, cx)
}
fn at(cx: &mut VisualTestContext, name: &'static str) -> gpui::Point<gpui::Pixels> { cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} isn't drawn")).center() }
fn wheel(cx: &mut VisualTestContext, name: &'static str, up: bool) {
    let position = at(cx, name);
    cx.simulate_mouse_move(position, None, Modifiers::default());
    cx.simulate_event(ScrollEvent { position, delta: ScrollDelta::Lines(point(0., if up { 3. } else { -3. })), ..Default::default() });
    cx.run_until_parked();
}
fn rest(cx: &mut VisualTestContext) { cx.executor().advance_clock(Duration::from_millis(350)); cx.run_until_parked() }
fn click(cx: &mut VisualTestContext, name: &'static str) { let p = at(cx, name); cx.simulate_click(p, Modifiers::default()); cx.run_until_parked() }

#[gpui::test]
fn the_wheel_and_the_arrows_step_a_number(cx: &mut TestAppContext) {
    let (page, cx) = start(cx);
    let now = |cx: &mut VisualTestContext| page.read_with(cx, |p, _| (p.n, p.maybe, p.some, p.sets));
    // Not clicked into: a burst is one change, once it rests.
    for _ in 0..3 { wheel(cx, "n", true) }
    assert_eq!(now(cx), (20., None, Some(3.), 0));
    rest(cx);
    assert_eq!(now(cx), (35., None, Some(3.), 1));
    click(cx, "n");
    cx.simulate_keystrokes("down down");
    rest(cx);
    assert_eq!(now(cx), (25., None, Some(3.), 2));
    // Stepped and left at once is kept, once.
    cx.simulate_keystrokes("up enter");
    cx.run_until_parked();
    rest(cx);
    assert_eq!(now(cx), (30., None, Some(3.), 3));
    // The box goes before it rests.
    cx.simulate_keystrokes("up");
    page.update(cx, |p, cx| { p.away = true; cx.notify() });
    cx.run_until_parked();
    page.update(cx, |p, cx| { p.away = false; cx.notify() });
    rest(cx);
    assert_eq!(now(cx), (35., None, Some(3.), 4));
    // Typed after a step: half a number isn't handed over.
    click(cx, "n");
    cx.simulate_keystrokes("up ctrl-a 7");
    rest(cx);
    assert_eq!(now(cx).0, 35.);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(now(cx).0, 7.);
}
#[gpui::test]
fn an_empty_number_steps_from_its_least(cx: &mut TestAppContext) {
    let (page, cx) = start(cx);
    click(cx, "maybe");
    cx.simulate_keystrokes("up up down down down");
    rest(cx);
    assert_eq!(page.read_with(cx, |p, _| p.maybe), Some(0.), "never under nothing");
    click(cx, "some");
    cx.simulate_keystrokes("up");
    cx.run_until_parked();
    assert_eq!(page.read_with(cx, |p, _| p.some), Some(4.), "this one takes each letter at once");
    let sets = page.read_with(cx, |p, _| p.sets);
    rest(cx);
    assert_eq!(page.read_with(cx, |p, _| p.sets), sets, "and not a second time");
}
#[gpui::test]
fn a_list_going_by_steps_no_number(cx: &mut TestAppContext) {
    let (page, cx) = start(cx);
    wheel(cx, "list", false);
    wheel(cx, "n", true);
    rest(cx);
    assert_eq!(page.read_with(cx, |p, _| p.sets), 0);
}
#[gpui::test]
fn words_in_a_box(cx: &mut TestAppContext) {
    let (page, cx) = start(cx);
    let field = page.read_with(cx, |p, _| p.field.clone());
    let text = |cx: &mut VisualTestContext| field.read_with(cx, |f, _| f.text().to_string());
    let press = |cx: &mut VisualTestContext, x: f32, times: usize| {
        let b = cx.debug_bounds("field").unwrap();
        let position = point(b.left() + px(x), b.center().y);
        cx.simulate_mouse_move(position, None, Modifiers::default());
        for n in 1..=times {
            cx.simulate_event(gpui::MouseDownEvent { button: MouseButton::Left, position, click_count: n, ..Default::default() });
            cx.simulate_event(gpui::MouseUpEvent { button: MouseButton::Left, position, click_count: n, ..Default::default() });
        }
        cx.run_until_parked();
    };
    field.update(cx, |f, cx| f.set("movement speed boots", cx));
    cx.run_until_parked();
    press(cx, 4., 2);
    cx.simulate_keystrokes("x");
    assert_eq!(text(cx), "xspeed boots", "a double click takes the word and the space after it");
    press(cx, 4., 3);
    cx.simulate_keystrokes("y");
    assert_eq!(text(cx), "y", "a third takes all of it");
    field.update(cx, |f, cx| f.set("one two three", cx));
    press(cx, 4., 1);
    cx.simulate_keystrokes("ctrl-home ctrl-delete");
    assert_eq!(text(cx), "two three");
    cx.simulate_keystrokes("ctrl-shift-end shift-delete");
    assert_eq!(text(cx), "");
    cx.simulate_keystrokes("shift-insert shift-insert");
    assert_eq!(text(cx), "two threetwo three");
    // Its text goes while the mouse is held in it.
    field.update(cx, |f, cx| f.set("abc", cx));
    cx.run_until_parked();
    let b = cx.debug_bounds("field").unwrap();
    let (from, to) = (point(b.left() + px(60.), b.center().y), point(b.left() + px(1.), b.center().y));
    cx.simulate_event(gpui::MouseDownEvent { button: MouseButton::Left, position: from, click_count: 1, ..Default::default() });
    cx.simulate_keystrokes("backspace backspace backspace");
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
    cx.simulate_keystrokes("ctrl-c z");
    assert_eq!(text(cx), "z");
}
#[gpui::test]
fn the_keys_that_scroll(cx: &mut TestAppContext) {
    let (page, cx) = start(cx);
    let y = |cx: &mut VisualTestContext| -f32::from(page.read_with(cx, |p, _| p.list.offset().y));
    // Nothing pressed and the mouse elsewhere: no list is meant.
    cx.simulate_keystrokes("pagedown");
    assert_eq!(y(cx), 0.);
    let p = at(cx, "list");
    cx.simulate_mouse_move(p, None, Modifiers::default());
    cx.simulate_keystrokes("pagedown");
    cx.run_until_parked();
    assert_eq!(y(cx), 175., "the one under the mouse, by 87.5 %");
    // Seen there: a press would stop it on its way.
    cx.executor().advance_clock(std::time::Duration::from_millis(200));
    cx.update(|w, cx| w.show_at(std::time::Duration::ZERO, cx));
    cx.simulate_click(p, Modifiers::default());
    let away = at(cx, "short");
    cx.simulate_mouse_move(away, None, Modifiers::default());
    cx.simulate_keystrokes("pagedown");
    cx.run_until_parked();
    assert_eq!(y(cx), 350., "the one clicked in");
    cx.simulate_keystrokes("end");
    cx.run_until_parked();
    assert_eq!(y(cx), 1800.);
    cx.simulate_keystrokes("pageup home");
    cx.run_until_parked();
    assert_eq!(y(cx), 0.);
    // In a box they are the box's. Seen at its top first, as above.
    cx.executor().advance_clock(std::time::Duration::from_millis(200));
    cx.update(|w, cx| w.show_at(std::time::Duration::ZERO, cx));
    click(cx, "list");
    click(cx, "field");
    cx.simulate_keystrokes("end");
    assert_eq!(y(cx), 0.);
}
/// A long list that draws only the rows in sight, as Map mods' is.
#[gpui::test]
fn the_keys_scroll_a_list_of_rows(cx: &mut TestAppContext) {
    struct Long(gpui::ListState);
    impl Render for Long {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().flex().flex_col().child(div().debug_selector(|| "rows".into()).h(px(200.)).flex().flex_col()
                .child(gpui::list(self.0.clone(), |i, _, _| div().h(px(20.)).child(format!("Row {i}")).into_any_element()).flex_1().min_h_0()))
        }
    }
    cx.update(|cx| woke_ui::init("nowhere".as_ref(), cx));
    let state = gpui::ListState::new(0, gpui::ListAlignment::Top, px(50.));
    state.reset_with_uniform_height(100, px(20.));
    let of = state.clone();
    let (_, cx) = cx.add_window_view(|_, _| Long(of));
    cx.simulate_resize(size(px(300.), px(400.)));
    cx.update(|w, _| w.activate_window());
    cx.run_until_parked();
    click(cx, "rows");
    for (key, to) in [("pagedown", 175.), ("pagedown", 350.), ("pageup", 175.), ("end", 1800.), ("end", 1800.), ("home", 0.)] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        assert_eq!(-state.scroll_px_offset_for_scrollbar().y, px(to), "{key}");
    }
}
#[gpui::test]
fn a_name_that_is_cut_off_shows_whole(cx: &mut TestAppContext) {
    let (_, cx) = start(cx);
    for (name, shows) in [("short", false), ("long", true)] {
        let p = at(cx, name);
        cx.simulate_mouse_move(p, None, Modifiers::default());
        cx.executor().advance_clock(Duration::from_millis(1000));
        cx.run_until_parked();
        assert_eq!(cx.debug_bounds("tip").is_some(), shows, "{name}");
    }
}
#[gpui::test]
fn words_are_selected_and_copied(cx: &mut TestAppContext) {
    let (page, cx) = start(cx);
    let copied = |cx: &mut VisualTestContext| { cx.write_to_clipboard(gpui::ClipboardItem::new_string("before".into())); cx.simulate_keystrokes("ctrl-c"); cx.read_from_clipboard().and_then(|c| c.text()).unwrap_or_default() };
    let down = |cx: &mut VisualTestContext, position, click_count| cx.simulate_event(gpui::MouseDownEvent { button: MouseButton::Left, position, click_count, ..Default::default() });
    let up = |cx: &mut VisualTestContext, position| { cx.simulate_event(gpui::MouseUpEvent { button: MouseButton::Left, position, click_count: 1, ..Default::default() }); cx.run_until_parked() };
    assert_eq!(copied(cx), "before", "nothing is selected");
    let (line, last) = (cx.debug_bounds("line").unwrap(), cx.debug_bounds("last").unwrap());
    let (a, b) = (point(line.left() + px(1.), line.center().y), point(last.left() + px(299.), last.center().y));
    cx.simulate_mouse_move(a, None, Modifiers::default());
    down(cx, a, 1);
    cx.simulate_mouse_move(b, Some(MouseButton::Left), Modifiers::default());
    up(cx, b);
    assert_eq!(copied(cx), "+45 to Fire Resistance\nItem level 84", "from one line to the other, without the button between");
    down(cx, a, 1);
    up(cx, a);
    assert_eq!(copied(cx), "before", "a click lets go of it");
    let word = point(line.left() + px(10.), line.center().y);
    down(cx, word, 1);
    up(cx, word);
    down(cx, word, 2);
    up(cx, word);
    assert_eq!(copied(cx).trim(), "45");
    down(cx, word, 3);
    up(cx, word);
    assert_eq!(copied(cx), "+45 to Fire Resistance");
    // The keyboard is in a box, with nothing selected there, as Ctrl + Space keeps it.
    click(cx, "field");
    down(cx, word, 3);
    up(cx, word);
    page.update_in(cx, |p, w, cx| { let to = gpui::Focusable::focus_handle(p.field.read(cx), cx); w.focus(&to, cx) });
    cx.run_until_parked();
    assert_eq!(copied(cx), "+45 to Fire Resistance", "a box in use doesn't keep Ctrl + C to itself");
    cx.simulate_keystrokes("a shift-left");
    assert_eq!(copied(cx), "a", "one selection at a time");
    let button = at(cx, "button");
    down(cx, button, 2);
    up(cx, button);
    assert_eq!(copied(cx), "before", "a button's words aren't text");
}
/// A selected name whose column gets narrower, and what is left when its part is gone.
#[gpui::test]
fn a_selected_name_is_cut_off_and_goes(cx: &mut TestAppContext) {
    struct Name(f32);
    impl Render for Name { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().text_size(px(12.)).when(self.0 > 0., |d| d.child(gpui::selectable("words", div().debug_selector(|| "name".into()).w(px(self.0)).truncate().child("Head-hunter")))) } }
    cx.update(|cx| woke_ui::init("nowhere".as_ref(), cx));
    let (view, cx) = cx.add_window_view(|_, _| Name(300.));
    cx.update(|w, _| w.activate_window());
    cx.run_until_parked();
    let b = cx.debug_bounds("name").unwrap();
    let position = point(b.left() + px(4.), b.center().y);
    cx.simulate_mouse_move(position, None, Modifiers::default());
    for click_count in 1..=2 {
        cx.simulate_event(gpui::MouseDownEvent { button: MouseButton::Left, position, click_count, ..Default::default() });
        cx.simulate_event(gpui::MouseUpEvent { button: MouseButton::Left, position, click_count, ..Default::default() });
    }
    assert_eq!(gpui::selected_text().as_deref(), Some("Head"));
    for wide in 8..80 {
        view.update(cx, |v, cx| { v.0 = wide as f32; cx.notify() });
        cx.run_until_parked();
        assert!(gpui::selected_text().is_none_or(|t| "Head-hunter".starts_with(&t)));
    }
    assert_eq!(gpui::selected_text().as_deref(), Some("Head"));
    view.update(cx, |v, cx| { v.0 = 0.; cx.notify() });
    cx.run_until_parked();
    assert_eq!(gpui::selected_text(), None, "nothing is copied that isn't there");
}
#[gpui::test]
fn a_dropdown_by_keyboard(cx: &mut TestAppContext) {
    let (page, cx) = start(cx);
    let pick = |cx: &mut VisualTestContext| page.read_with(cx, |p, _| p.pick);
    let open = |cx: &mut VisualTestContext| page.read_with(cx, |p, cx| p.popups.read(cx).any());
    let away = at(cx, "list");
    let opens = |cx: &mut VisualTestContext| { click(cx, "choose"); cx.simulate_mouse_move(away, None, Modifiers::default()); cx.run_until_parked() };
    opens(cx);
    cx.simulate_keystrokes("down enter");
    cx.run_until_parked();
    assert_eq!((pick(cx), open(cx)), ("Sirus", false), "from the one that is chosen");
    opens(cx);
    cx.simulate_keystrokes("s enter");
    cx.run_until_parked();
    assert_eq!(pick(cx), "Shaped Elder", "the next with that letter");
    opens(cx);
    cx.simulate_keystrokes("s h a p e r enter");
    cx.run_until_parked();
    assert_eq!(pick(cx), "Shaper", "a whole word");
    opens(cx);
    cx.simulate_keystrokes("up space");
    cx.run_until_parked();
    assert_eq!(pick(cx), "Off", "round to the last");
    opens(cx);
    cx.simulate_keystrokes("home escape");
    cx.run_until_parked();
    assert_eq!((pick(cx), open(cx)), ("Off", false));
}
/// Drawn smaller than the window: it's still no higher than that, so its last line can be scrolled to.
#[gpui::test]
fn a_long_menu_stays_on_the_screen(cx: &mut TestAppContext) {
    struct Small(f32, Entity<Popups>);
    impl Render for Small { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().size_full().child(gpui::zoomed(self.0, div().size_full().child(self.1.clone()).into_any_element())) } }
    for zoom in [0.75, 1., 1.5] {
        cx.update(|cx| woke_ui::init("nowhere".as_ref(), cx));
        let popups = cx.update(|cx| cx.new(|_| Popups::alone()));
        let of = popups.clone();
        let (_, cx) = cx.add_window_view(|_, _| Small(zoom, of));
        cx.simulate_resize(size(px(600.), px(600.)));
        cx.update(|w, _| w.activate_window());
        let all = (0..80).map(|i| item(format!("Line {i}"), on(|(), _: &mut Window, _: &mut gpui::App| ())).into()).collect();
        cx.update(|_, cx| open_menu("menu", all, point(px(10.), px(10.)), &popups, cx));
        cx.run_until_parked();
        let menu = popups.read_with(cx, |p, _| p.place()).unwrap();
        assert!(menu.top() >= px(0.) && menu.bottom() <= px(600.) && menu.size.height > px(500.), "{zoom}: {menu:?}");
    }
}
#[gpui::test]
fn a_menu_by_keyboard(cx: &mut TestAppContext) {
    let (page, cx) = start(cx);
    let opens = |cx: &mut VisualTestContext, from_field: bool| {
        page.update_in(cx, |p, w, cx| {
            let to = if from_field { gpui::Focusable::focus_handle(p.field.read(cx), cx) } else { p.focus.clone() };
            w.focus(&to, cx);
        });
        cx.run_until_parked();
        let (me, popups) = (page.clone(), page.read_with(cx, |p, _| p.popups.clone()));
        let line = |name: &'static str| { let me = me.clone(); item(name, on(move |(), _: &mut Window, cx: &mut gpui::App| me.update(cx, |p, _| p.picked.push(name.into())))) };
        let all = vec![Entry::Head("Open".into()), line("Open the wiki").off(true).into(), line("Copy name").into(), Entry::Line, line("Hide").checked(true).into(), line("Remove").ink(DOWN).into()];
        cx.update(|_, cx| open_menu("menu", all, point(px(250.), px(20.)), &popups, cx));
        cx.run_until_parked();
    };
    let picked = |cx: &mut VisualTestContext| page.update(cx, |p, _| std::mem::take(&mut p.picked));
    let holds = |cx: &mut VisualTestContext, field: bool| page.update_in(cx, |p, w, cx| if field { p.field.read(cx).is_focused(w) } else { p.focus.is_focused(w) });
    opens(cx, false);
    cx.simulate_keystrokes("enter");
    assert!(picked(cx).is_empty(), "nothing is lit yet");
    cx.simulate_keystrokes("down enter");
    cx.run_until_parked();
    assert_eq!(picked(cx), ["Copy name"], "past the heading and the line that is off");
    assert!(holds(cx, false), "the keyboard goes back");
    opens(cx, false);
    cx.simulate_keystrokes("up up up up enter");
    cx.run_until_parked();
    assert_eq!(picked(cx), ["Remove"], "round and round, past the line between");
    opens(cx, true);
    assert!(!holds(cx, true));
    cx.simulate_keystrokes("h");
    cx.simulate_keystrokes("space");
    assert!(picked(cx).is_empty(), "Space is no pick in a menu");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(picked(cx), ["Hide"]);
    assert!(holds(cx, true), "to the box it was in");
    opens(cx, true);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(holds(cx, true) && page.read_with(cx, |p, cx| !p.popups.read(cx).any()));
}
/// The list under a box only suggests: the keyboard stays in the box.
#[gpui::test]
fn suggestions_leave_the_keyboard(cx: &mut TestAppContext) {
    let (page, cx) = start(cx);
    click(cx, "adder");
    cx.simulate_input("sh");
    cx.run_until_parked();
    assert!(page.read_with(cx, |p, cx| p.popups.read(cx).is_open("adder")));
    cx.simulate_input("a");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(page.read_with(cx, |p, _| p.picked.clone()), ["sha"]);
}
