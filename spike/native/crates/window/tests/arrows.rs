//! Up and Down go over the rows of a tool's window that has no table, as today's WPanel has it.
use gpui::{AppContext as _, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, Render, ScrollHandle, TestAppContext, VisualTestContext, Window, div, prelude::*, px, size};
use serde_json::json;
use std::cell::RefCell;
use std::rc::Rc;
use woke_ui::parts::popup::{Popups, item, open_menu, suggested};
use woke_ui::parts::in_sight::{Heights, in_sight_of};
use woke_ui::parts::{on, reach::ByKey as _};
use woke_ui::text_input::Field;
use woke_window::{Body, Say, Spec, Tall, Windows};

struct Tool { filter: Entity<Field>, least: Entity<Field>, focus: FocusHandle, popups: Entity<Popups>, clicked: Vec<usize>, none: bool, /** A long list of which only what's near is made. */ long: Option<(Heights, Vec<FocusHandle>)>, scroll: ScrollHandle }
impl EventEmitter<Say> for Tool {}
impl Focusable for Tool { fn focus_handle(&self, _: &gpui::App) -> FocusHandle { self.focus.clone() } }
impl Render for Tool {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let row = |i: usize, cx: &mut Context<Self>| div().id(("row", i)).flex_none().h(px(30.)).reach_row().bg(gpui::rgb(0x200000 + i as u32)).child(format!("Row {i}")).on_click(cx.listener(move |t: &mut Tool, _, _, _| t.clicked.push(i)));
        let long = self.long.clone().map(|(heights, all)| div().id("long").flex_none().h(px(100.)).overflow_y_scroll().track_scroll(&self.scroll).flex().flex_col().children(all.into_iter().enumerate().map(move |(i, f)| {
            let made = f.clone();
            in_sight_of(i as i64, f, &heights, || px(30.), move |_, _| div().id(("long", i)).h(px(30.)).track_focus(&made).arrow_row().child("Long").into_any_element()).into_any_element()
        })));
        div().flex().flex_col().flex_1().min_h_0().children(long).child(self.filter.clone()).child(self.least.clone()).child(div().id("button").reach().child("A button"))
            .when(!self.none, |d| d.child(div().id("list").flex_none().h(px(100.)).overflow_y_scroll().flex().flex_col().children((0..20).map(|i| row(i, cx))))
                .child(row(20, cx)))
            .child(self.popups.clone())
    }
}
impl Body for Tool {
    const KIND: &'static str = "woke-made-up";
    fn spec(_: bool) -> Spec { Spec { title: "Made up", width: 400., tall: Tall::Px(400.), ..Spec::default() } }
}
struct Root(Entity<Windows>);
impl Render for Root { fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement { div().size_full().children(self.0.read(cx).frame(1).cloned()) } }

fn start(poe2: bool, cx: &mut TestAppContext) -> (Entity<Tool>, &mut VisualTestContext) {
    cx.update(|cx| woke_ui::init("nowhere".as_ref(), cx));
    let made: Rc<RefCell<Option<Entity<Tool>>>> = Rc::default();
    let keep = made.clone();
    let (_, cx) = cx.add_window_view(|w, cx| Root(cx.new(|cx| {
        let mut all = Windows::new(poe2);
        all.add::<Tool>(move |_, w, cx| {
            *keep.borrow_mut() = Some(cx.entity());
            Tool { filter: cx.new(|cx| Field::new("Filter", w, cx)), least: cx.new(|cx| Field::number("0", w, cx)), focus: cx.focus_handle(), popups: cx.new(|_| Popups::alone()), clicked: vec![], none: false, long: None, scroll: ScrollHandle::new() }
        });
        all.see(true, cx);
        all.open(&json!({ "wmId": 1, "wmType": "woke-made-up", "wmWants": "show", "anchor": { "pos": "tl", "x": 10., "y": 10. } }), None, w, cx);
        all
    })));
    cx.simulate_resize(size(px(1000.), px(800.)));
    cx.update(|w, _| w.activate_window());
    cx.run_until_parked();
    let tool = made.borrow_mut().take().unwrap();
    to(&tool, |t, _| t.focus.clone(), cx);
    (tool, cx)
}
fn to(tool: &Entity<Tool>, of: impl Fn(&Tool, &gpui::App) -> FocusHandle, cx: &mut VisualTestContext) {
    tool.update_in(cx, |t, w, cx| { let f = of(t, cx); w.focus(&f, cx) });
    cx.run_until_parked();
}
fn keys(k: &str, cx: &mut VisualTestContext) { cx.simulate_keystrokes(k); cx.run_until_parked(); cx.update(|w, _| w.refresh()); cx.run_until_parked() }
fn now(cx: &mut VisualTestContext) -> Option<usize> { cx.update(|w, _| w.arrow_rows().iter().position(|r| r.1)) }

#[gpui::test]
fn the_arrows_go_over_the_rows(cx: &mut TestAppContext) {
    for poe2 in [false, true] {
        let (tool, cx) = start(poe2, cx);
        assert_eq!(now(cx), None);
        keys("up", cx);
        assert_eq!(now(cx), Some(0), "either begins at the first");
        for i in 1..=20 {
            keys("down", cx);
            assert_eq!(now(cx), Some(i));
        }
        keys("down", cx);
        assert_eq!(now(cx), Some(20), "it stays at the last");
        // The list went along no further than it had to: its last three rows and a bit are in sight.
        let high = |i: usize, cx: &mut VisualTestContext| cx.update(|w, _| w.arrow_rows()[i].0);
        let (last, below) = (high(19, cx), high(20, cx));
        assert!((last.bottom() - below.top()).abs() < px(1.), "{last:?} {below:?}");
        for i in (0..20).rev() { keys("up", cx); assert_eq!(now(cx), Some(i)) }
        assert!(high(4, cx).top() > high(0, cx).top() && high(3, cx).bottom() > below.top(), "back at the top");
        keys("down enter", cx);
        cx.simulate_event(gpui::KeyUpEvent { keystroke: gpui::Keystroke::parse("enter").unwrap() });
        assert_eq!(tool.read_with(cx, |t, _| t.clicked.clone()), [1], "Enter is the row's");
        keys("ctrl-down shift-down alt-down", cx);
        assert_eq!(now(cx), Some(1), "only the plain key");
    }
}
#[gpui::test]
fn out_of_a_box_to_the_first_row(cx: &mut TestAppContext) {
    let (tool, cx) = start(false, cx);
    let filter = |t: &Tool, cx: &gpui::App| t.filter.read(cx).focus_handle(cx);
    to(&tool, |t, _| t.focus.clone(), cx);
    keys("down down down", cx);
    to(&tool, filter, cx);
    keys("up", cx);
    assert_eq!(now(cx), None, "Up is nothing in a box");
    keys("down", cx);
    assert_eq!(now(cx), Some(0));
    // A number steps instead.
    to(&tool, |t, cx| t.least.read(cx).focus_handle(cx), cx);
    keys("5 down", cx);
    assert_eq!((now(cx), tool.read_with(cx, |t, cx| t.least.read(cx).value())), (None, Some(4.)));
    // A list under the box has the key first.
    to(&tool, filter, cx);
    let popups = tool.read_with(cx, |t, _| t.popups.clone());
    let inner = popups.clone();
    let line = |_: ()| item("Belt", on(|(), _: &mut Window, _: &mut gpui::App| ())).into();
    popups.update(cx, |p, cx| p.show("names", gpui::point(px(300.), px(300.)), cx, move |_, _| suggested(&inner, vec![line(())])));
    cx.run_until_parked();
    keys("down", cx);
    assert_eq!(now(cx), None);
    popups.update(cx, |p, cx| p.close(cx));
    cx.run_until_parked();
    keys("down", cx);
    assert_eq!(now(cx), Some(0));
    // A menu has its own keys, and gives the keyboard back to the row.
    cx.update(|_, cx| open_menu("menu", vec![line(()), line(())], gpui::point(px(300.), px(300.)), &popups, cx));
    cx.run_until_parked();
    keys("down down", cx);
    assert_eq!(now(cx), None);
    keys("escape down", cx);
    assert_eq!(now(cx), Some(1));
    // No rows: nothing happens.
    tool.update(cx, |t, cx| { t.none = true; cx.notify() });
    to(&tool, |t, _| t.focus.clone(), cx);
    keys("down", cx);
    assert_eq!(now(cx), None);
}
#[gpui::test]
fn a_long_list_knows_the_rows_it_does_not_draw(cx: &mut TestAppContext) {
    let (tool, cx) = start(false, cx);
    tool.update(cx, |t, cx| { t.none = true; t.long = Some((Heights::default(), (0..100).map(|_| cx.focus_handle().tab_index(0).tab_stop(true)).collect())); cx.notify() });
    cx.run_until_parked();
    let top = |cx: &mut VisualTestContext| tool.read_with(cx, |t, _| -t.scroll.offset().y);
    let wheel = |to: f32, cx: &mut VisualTestContext| { tool.update(cx, |t, cx| { t.scroll.set_offset(gpui::point(px(0.), px(-to))); cx.notify() }); cx.run_until_parked() };
    keys("down down down", cx);
    assert_eq!((now(cx), top(cx)), (Some(2), px(0.)));
    // Scrolled far away with the wheel, it goes on from where it was and comes back to it.
    wheel(2000., cx);
    assert_eq!(now(cx), Some(2), "it keeps the keyboard out of sight");
    keys("down", cx);
    assert_eq!((now(cx), top(cx)), (Some(3), px(90.)));
    // Out of a box it's the first of all, not of those in sight.
    wheel(2000., cx);
    to(&tool, |t, cx| t.filter.read(cx).focus_handle(cx), cx);
    keys("down", cx);
    assert_eq!((now(cx), top(cx)), (Some(0), px(0.)));
    // Tab scrolls to where it lands too.
    keys("tab tab tab tab tab", cx);
    assert_eq!((now(cx), top(cx)), (Some(5), px(80.)));
}
#[gpui::test]
fn a_list_with_nothing_in_it_keeps_no_key(cx: &mut TestAppContext) {
    let (tool, cx) = start(false, cx);
    to(&tool, |t, cx| t.filter.read(cx).focus_handle(cx), cx);
    let popups = tool.read_with(cx, |t, _| t.popups.clone());
    popups.update(cx, |p, cx| p.show("names", gpui::point(px(300.), px(300.)), cx, |_, _| div().into_any_element()));
    cx.run_until_parked();
    keys("down", cx);
    assert_eq!(now(cx), Some(0));
}
/// The rows of the list as they're on the screen: which, its top and its foot, cut to the list.
fn shown(cx: &mut VisualTestContext) -> Vec<(usize, f32, f32)> {
    cx.update(|w, cx| w.show_at(std::time::Duration::ZERO, cx));
    let mut all: Vec<_> = cx.update(|w, _| { let z = w.scale_factor(); w.painted_quads().into_iter().filter_map(|q| {
        let c = gpui::Rgba::from(q.background.as_solid()?);
        let [r, g, b] = [c.r, c.g, c.b].map(|v| (v * 255.).round() as usize);
        let (m, q) = (q.content_mask.bounds, q.bounds);
        let (top, foot) = ((q.origin.y.0 / z).max(m.origin.y.0 / z), ((q.origin.y.0 + q.size.height.0) / z).min((m.origin.y.0 + m.size.height.0) / z));
        (r == 0x20 && g == 0 && b < 20 && top < foot).then_some((b, top, foot))
    }).collect() });
    all.sort_by_key(|r| r.0);
    all
}
/// The row with the keyboard is on the screen whole: 30 high, in a window drawn at 75 %.
fn whole(what: &str, i: usize, cx: &mut VisualTestContext) {
    assert_eq!(now(cx), Some(i), "{what}");
    let all = shown(cx);
    assert!(all.iter().any(|r| r.0 == i && r.2 - r.1 > 22.4), "{what}: row {i} isn't whole in {all:?}");
}
#[gpui::test]
fn the_arrows_and_what_glides(cx: &mut TestAppContext) {
    use gpui::{KeyDownEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, ScrollDelta, ScrollEvent, point};
    use std::time::Duration;
    for poe2 in [false, true] {
        let (tool, cx) = start(poe2, cx);
        let wait = |ms: u64, cx: &mut VisualTestContext| { cx.executor().advance_clock(Duration::from_millis(ms)); cx.run_until_parked() };
        let press = |k: &'static str, is_held: bool, cx: &mut VisualTestContext| { cx.simulate_event(KeyDownEvent { keystroke: Keystroke::parse(k).unwrap(), is_held, prefer_character_input: false }); cx.run_until_parked() };
        let at = |i: usize, cx: &mut VisualTestContext| { let r = shown(cx).into_iter().find(|r| r.0 == i).unwrap(); point(cx.update(|w, _| w.arrow_rows()[0].0.center().x), px((r.1 + r.2) / 2.)) };
        let list = at(1, cx);
        let turn = |n: f32, cx: &mut VisualTestContext| { cx.simulate_event(ScrollEvent { position: list, delta: ScrollDelta::Lines(point(0., -3. * n)), ..Default::default() }); cx.run_until_parked() };
        // Held down, all the way and back: no row is ever out of sight.
        press("down", false, cx);
        for i in 1..20 { press("down", true, cx); whole("held Down", i, cx); wait(33, cx); whole("and a moment later", i, cx) }
        for i in (0..19).rev() { press("up", true, cx); whole("held Up", i, cx); wait(33, cx) }
        // While the wheel's turn is on its way.
        for ms in [0, 40, 100, 180] {
            turn(1., cx);
            let (rows, moves) = (shown(cx), cx.update(|w, _| w.is_moving()));
            assert!(rows[0].0 == 0 && moves, "it is on its way after {ms}: {rows:?} {moves}");
            wait(ms, cx);
            press("down", false, cx);
            whole("Down on the way", 1, cx);
            wait(20, cx);
            whole("and after", 1, cx);
            press("up", false, cx);
            wait(300, cx);
            whole("back", 0, cx);
        }
        // Page Down glides from the row, and Down goes on from it.
        press("pagedown", false, cx);
        let before = shown(cx);
        assert_eq!(before[0].0, 0, "it isn't there yet");
        wait(75, cx);
        assert!(cx.update(|w, _| w.is_moving()));
        press("down", false, cx);
        whole("Down while Page Down goes", 1, cx);
        assert!(!cx.update(|w, _| w.is_moving()), "that jumps");
        wait(400, cx);
        whole("and stays", 1, cx);
        // A click on the way is on what one sees.
        press("pagedown", false, cx);
        wait(75, cx);
        let seen = shown(cx)[1].0;
        let spot = at(seen, cx);
        tool.update(cx, |t, _| t.clicked.clear());
        cx.simulate_click(spot, Modifiers::none());
        cx.run_until_parked();
        assert_eq!(tool.read_with(cx, |t, _| t.clicked.clone()), [seen]);
        let from = now(cx).unwrap();
        press("down", false, cx);
        whole("Down after the click", from + 1, cx);
        // A key and a press at once, with no picture between them.
        for _ in 0..from + 1 { press("up", false, cx) }
        turn(1., cx);
        wait(40, cx);
        let seen = shown(cx)[1].0;
        let one = at(seen, cx);
        cx.update(|w, cx| {
            w.dispatch_event(gpui::PlatformInput::KeyDown(KeyDownEvent { keystroke: Keystroke::parse("down").unwrap(), is_held: false, prefer_character_input: false }), cx);
            w.dispatch_event(gpui::PlatformInput::MouseDown(MouseDownEvent { button: MouseButton::Right, position: one, modifiers: Modifiers::none(), click_count: 1, first_mouse: false }), cx);
        });
        cx.run_until_parked();
        let all = shown(cx);
        assert!(all.iter().any(|r| r.0 == 1 && r.2 - r.1 > 22.4), "a key and a press at once: {all:?}");
    }
}
