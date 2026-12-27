//! A press anywhere in a window brings it to the front, and windows put aside for the one that was picked.
use gpui::{AnyElement, Context, Entity, EventEmitter, FocusHandle, Focusable, Modifiers, MouseButton, TestAppContext, Window, div, point, prelude::*, px};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use woke_window::{Body, Say, Spec, Tall, Told, Windows, pressed};

/// All of it keeps the mouse for itself, as a list or a text box does.
struct Tool { focus: FocusHandle, shown: Rc<RefCell<Vec<bool>>> }
impl Render for Tool { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().id("list").size_full().occlude().on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()) } }
impl Focusable for Tool { fn focus_handle(&self, _: &gpui::App) -> FocusHandle { self.focus.clone() } }
impl EventEmitter<Say> for Tool {}
impl Body for Tool {
    const KIND: &'static str = "tool";
    fn spec(_: bool) -> Spec { Spec { title: "Made up", width: 400., tall: Tall::Px(300.), ..Spec::default() } }
    fn shown(&mut self, on: bool, _: &mut Context<Self>) { self.shown.borrow_mut().push(on) }
}
/// Two windows that overlap, the first under the second.
struct Stage(Entity<Windows>);
impl Render for Stage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let all = self.0.read(cx);
        div().size_full().children([1, 2].into_iter().filter(|id| all.is_drawn(*id)).filter_map(|id| all.frame(id).cloned()))
    }
}
fn entry(id: i64) -> Value { json!({ "wmId": id, "wmType": "tool", "wmWants": "show", "anchor": { "pos": "tl", "x": 5. * id as f64, "y": 5. } }) }

#[gpui::test]
fn a_press_on_anything_in_it_raises_a_window(cx: &mut TestAppContext) {
    cx.update(|cx| woke_ui::init("nowhere".as_ref(), cx));
    for poe2 in [false, true] {
        let shown = Rc::<RefCell<Vec<bool>>>::default();
        let one = shown.clone();
        let (stage, cx) = cx.add_window_view(|_, cx| {
            let mut all = Windows::new(poe2);
            all.add::<Tool>(move |_, _, cx| Tool { focus: cx.focus_handle(), shown: one.clone() });
            Stage(cx.new(|_| all))
        });
        let all = stage.read_with(cx, |s, _| s.0.clone());
        cx.update(|w, cx| all.update(cx, |a, cx| { a.see(true, cx); for id in [1, 2] { a.open(&entry(id), None, w, cx); } }));
        for _ in 0..3 { cx.update(|w, _| w.refresh()); cx.run_until_parked() }
        let raised = Rc::<RefCell<Vec<i64>>>::default();
        let heard = raised.clone();
        cx.update(|_, cx| cx.subscribe(&all, move |_, e: &Told, _| if let Told::Front(id) = e { heard.borrow_mut().push(*id) }).detach());
        let at = |id: i64, cx: &mut gpui::VisualTestContext| all.read_with(cx, |a, cx| a.frame(id).unwrap().read(cx).place(cx).0);
        let (first, second) = (at(1, cx), at(2, cx));
        let mut press = |p, cx: &mut gpui::VisualTestContext| {
            cx.simulate_mouse_move(p, None, Modifiers::none());
            cx.simulate_mouse_down(p, MouseButton::Left, Modifiers::none());
            cx.simulate_mouse_up(p, MouseButton::Left, Modifiers::none());
            std::mem::take(&mut *raised.borrow_mut())
        };
        // On what keeps the mouse, on the title bar, and on an edge.
        let left = first.left() + (second.left() - first.left()) / 2.;
        for y in [150., 20.] { assert_eq!(press(point(left, first.top() + px(y)), cx), [1], "poe2 {poe2}, at {y}") }
        assert_eq!(press(point(first.left() + px(2.), first.top() + px(150.)), cx), [1], "its edge");
        // Where they overlap it is the upper one's.
        assert_eq!(press(point(second.left() + px(60.), second.top() + px(150.)), cx), [2]);
        assert!(cx.update(|w, cx| all.read(cx).focus(2, cx).unwrap().is_focused(w)));

        // Put aside it's open still, and knows that nobody sees it.
        shown.borrow_mut().clear();
        cx.update(|_, cx| all.update(cx, |a, cx| { a.put_aside(vec![1], cx); a.put_aside(vec![1], cx) }));
        cx.run_until_parked();
        assert!(all.read_with(cx, |a, _| a.is_open(1) && !a.is_drawn(1) && a.is_drawn(2)));
        assert_eq!(std::mem::take(&mut *shown.borrow_mut()), [false]);
        cx.update(|_, cx| all.update(cx, |a, cx| a.put_aside(vec![], cx)));
        assert_eq!((std::mem::take(&mut *shown.borrow_mut()), at(1, cx)), (vec![true], first), "back where it was");
    }
}

/// The loot filter's window and the price check stand in none of these frames: their whole ground keeps the mouse.
#[gpui::test]
fn a_press_is_heard_over_all_that_keeps_the_mouse(cx: &mut TestAppContext) {
    struct Two(Rc<Cell<u32>>, Rc<Cell<u32>>);
    impl Render for Two {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (heard, clicked) = (self.0.clone(), self.1.clone());
            let window = |inside: AnyElement| div().absolute().top_0().left_0().size(px(200.)).occlude().child(inside);
            div().size_full().child(window(div().id("editor").size_full().occlude().on_click(move |_, _, _| clicked.set(clicked.get() + 1)).into_any_element()).child(pressed(move |_, _| heard.set(heard.get() + 1))))
                // Another window over its right half.
                .child(div().absolute().top_0().left(px(100.)).size(px(200.)).occlude())
        }
    }
    let (heard, clicked) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let (a, b) = (heard.clone(), clicked.clone());
    let (_, cx) = cx.add_window_view(|_, _| Two(a, b));
    for (x, n) in [(50., 1), (150., 1), (60., 2)] {
        cx.simulate_mouse_move(point(px(x), px(50.)), None, Modifiers::none());
        cx.simulate_click(point(px(x), px(50.)), Modifiers::none());
        assert_eq!((heard.get(), clicked.get()), (n, n), "at {x}: heard, and what was pressed got it too");
    }
}

/// The price check's Back, with all of it keeping the mouse: it is heard there, and what is behind it hears nothing.
#[gpui::test]
fn back_is_heard_over_all_that_keeps_the_mouse(cx: &mut TestAppContext) {
    struct Check(Rc<Cell<u32>>, Rc<Cell<u32>>);
    impl Render for Check {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (heard, behind) = (self.0.clone(), self.1.clone());
            div().size_full().on_mouse_up(BACK, move |_, _, _| behind.set(behind.get() + 1))
                .child(div().absolute().top_0().left_0().size(px(200.)).occlude().child(div().size_full().occlude())
                    .child(woke_window::let_go_back(move |_, cx| { cx.stop_propagation(); heard.set(heard.get() + 1) })))
        }
    }
    let (heard, behind) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let (a, b) = (heard.clone(), behind.clone());
    let (_, cx) = cx.add_window_view(|_, _| Check(a, b));
    for (x, told) in [(50., (1, 0)), (300., (1, 1))] {
        let p = point(px(x), px(50.));
        cx.simulate_mouse_move(p, None, Modifiers::none());
        cx.simulate_mouse_down(p, BACK, Modifiers::none());
        cx.simulate_mouse_up(p, BACK, Modifiers::none());
        assert_eq!((heard.get(), behind.get()), told, "at {x}");
    }
}

/// A tool that has one step back.
struct Steps { focus: FocusHandle, open: bool }
impl Render for Steps {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().on_mouse_down(BACK, cx.listener(|this, _, _, cx| if std::mem::take(&mut this.open) { cx.stop_propagation() }))
    }
}
const BACK: MouseButton = MouseButton::Navigate(gpui::NavigationDirection::Back);
impl Focusable for Steps { fn focus_handle(&self, _: &gpui::App) -> FocusHandle { self.focus.clone() } }
impl EventEmitter<Say> for Steps {}
impl Body for Steps {
    const KIND: &'static str = "tool";
    fn spec(_: bool) -> Spec { Spec { title: "Made up", width: 400., tall: Tall::Px(300.), ..Spec::default() } }
}
/// The tool's own step first, then its window: what is behind it hears neither.
#[gpui::test]
fn the_mouses_back_is_the_windows(cx: &mut TestAppContext) {
    cx.update(|cx| woke_ui::init("nowhere".as_ref(), cx));
    let (stage, cx) = cx.add_window_view(|_, cx| {
        let mut all = Windows::new(false);
        all.add::<Steps>(|_, _, cx| Steps { focus: cx.focus_handle(), open: true });
        Stage(cx.new(|_| all))
    });
    let all = stage.read_with(cx, |s, _| s.0.clone());
    cx.update(|w, cx| all.update(cx, |a, cx| { a.see(true, cx); a.open(&entry(1), None, w, cx); }));
    for _ in 0..3 { cx.update(|w, _| w.refresh()); cx.run_until_parked() }
    let back = Rc::<Cell<u32>>::default();
    let heard = back.clone();
    cx.update(|_, cx| cx.subscribe(&all, move |_, e: &Told, _| if let Told::Back(1) = e { heard.set(heard.get() + 1) }).detach());
    let at = all.read_with(cx, |a, cx| a.frame(1).unwrap().read(cx).place(cx).0);
    for (nth, told) in [(1, 0), (2, 1)] {
        let p = point(at.left() + px(100.), at.top() + px(150.));
        cx.simulate_mouse_move(p, None, Modifiers::none());
        cx.simulate_mouse_down(p, BACK, Modifiers::none());
        cx.simulate_mouse_up(p, BACK, Modifiers::none());
        assert_eq!(back.get(), told, "press {nth}");
    }
}
