//! A press on the empty screen that shuts a menu shuts only that; the next one leaves.
use gpui::{Context, Entity, IntoElement, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext, Window, div, point, prelude::*, px, size};
use woke_ui::{beside::{self, Beside as _}, parts::popup::Popups};

/// The overlay in small: the empty screen, a window with a list and one over that, and a tool's menus.
#[derive(Default)]
struct Screen { list: bool, inner: bool, leaves: usize, clicks: usize, popups: Option<Entity<Popups>>, }
impl Render for Screen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().relative().child(beside::starts())
            .child(div().id("ground").absolute().size_full().on_mouse_down(MouseButton::Left, cx.listener(|s, _, _, cx| if !beside::shut_one(cx) { s.leaves += 1 })))
            .child(div().id("window").absolute().top_0().left_0().size(px(100.)).occlude().on_mouse_down(MouseButton::Left, cx.listener(|s, _, _, _| s.clicks += 1))
                // It stands there shut, too.
                .child(div().id("list").size(px(40.)).shuts_beside(cx, |s: &mut Screen, _| std::mem::take(&mut s.list)))
                .children(self.inner.then(|| div().id("inner").size(px(20.)).shuts_beside(cx, |s: &mut Screen, _| std::mem::take(&mut s.inner)))))
            .children(self.popups.clone())
    }
}
const EMPTY: gpui::Point<gpui::Pixels> = point(px(700.), px(500.));
fn start(cx: &mut TestAppContext) -> (Entity<Screen>, &mut VisualTestContext) {
    let (screen, cx) = cx.add_window_view(|_, cx| Screen { popups: Some(cx.new(|_| Popups::alone())), ..Screen::default() });
    cx.simulate_resize(size(px(800.), px(600.)));
    (screen, cx)
}
fn press(cx: &mut VisualTestContext, at: gpui::Point<gpui::Pixels>, button: MouseButton) {
    cx.run_until_parked();
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_mouse_down(at, button, Modifiers::none());
    cx.simulate_mouse_up(at, button, Modifiers::none());
    cx.run_until_parked();
}

#[gpui::test]
fn the_empty_screen_shuts_the_list_first(cx: &mut TestAppContext) {
    let (screen, cx) = start(cx);
    let set = |cx: &mut VisualTestContext, list, inner| screen.update(cx, |s, cx| { (s.list, s.inner, s.leaves, s.clicks) = (list, inner, 0, 0); cx.notify() });
    let now = |cx: &mut VisualTestContext| screen.read_with(cx, |s, _| (s.list, s.inner, s.leaves, s.clicks));
    set(cx, true, false);
    press(cx, EMPTY, MouseButton::Left);
    assert_eq!(now(cx), (false, false, 0, 0));
    press(cx, EMPTY, MouseButton::Left);
    assert_eq!(now(cx), (false, false, 1, 0), "nothing was open any more");
    // One in the other: both are shut beside, as the press is beside both.
    set(cx, true, true);
    press(cx, EMPTY, MouseButton::Left);
    assert_eq!(now(cx), (false, false, 0, 0));
    // On another part of the window: the list goes, and the part hears the click. That says nothing of the next press.
    set(cx, true, false);
    press(cx, point(px(80.), px(80.)), MouseButton::Left);
    assert_eq!(now(cx), (false, false, 0, 1));
    press(cx, EMPTY, MouseButton::Left);
    assert_eq!(now(cx), (false, false, 1, 1));
    // The right button shuts it and never left the overlay.
    set(cx, true, false);
    press(cx, EMPTY, MouseButton::Right);
    assert_eq!(now(cx), (false, false, 0, 0));
    press(cx, EMPTY, MouseButton::Left);
    assert_eq!(now(cx), (false, false, 1, 0));
    // In the list itself nothing shuts.
    set(cx, true, false);
    press(cx, point(px(10.), px(10.)), MouseButton::Left);
    assert!(now(cx).0);
}

/// A button's menu: its second click shuts it, one on another button opens that one's. A right-click always opens.
#[gpui::test]
fn a_second_click_shuts_a_menu(cx: &mut TestAppContext) {
    use woke_ui::parts::{on, popup::{Entry, click_menu, item, open_menu}};
    struct Two(Entity<Popups>);
    impl Render for Two {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let all = || -> Vec<Entry> { vec![item("One", on(|(), _: &mut Window, _: &mut gpui::App| ())).into()] };
            div().size_full().relative().child(beside::starts()).children((0..2usize).map(|i| {
                let (a, b) = (self.0.clone(), self.0.clone());
                div().id(("more", i)).absolute().top_0().left(px(300. * i as f32)).size(px(20.))
                    .on_click(move |_, _, cx| click_menu(format!("more-{i}"), all(), point(px(300. * i as f32), px(40.)), &a, cx))
                    .on_mouse_down(MouseButton::Right, move |_, _, cx| open_menu("right", all(), point(px(300. * i as f32), px(40.)), &b, cx))
            })).children((0..2usize).map(|i| {
                // Two rows whose buttons open one menu, each its own.
                let (p, from) = (self.0.clone(), gpui::SharedString::from(format!("row-{i}")));
                div().id(("row", i)).absolute().top(px(100.)).left(px(300. * i as f32)).size(px(20.)).on_click(move |_, _, cx| {
                    if p.update(cx, |p, cx| p.shut_by(&from, cx)) { return }
                    open_menu("item", all(), point(px(300. * i as f32), px(140.)), &p, cx);
                    p.update(cx, |p, _| p.came_from(from.clone()));
                })
            })).child(self.0.clone())
        }
    }
    let (two, cx) = cx.add_window_view(|_, cx| Two(cx.new(|_| Popups::alone())));
    cx.simulate_resize(size(px(800.), px(600.)));
    let popups = two.read_with(cx, |t, _| t.0.clone());
    let (one, other, row, next) = (point(px(10.), px(10.)), point(px(310.), px(10.)), point(px(10.), px(110.)), point(px(310.), px(110.)));
    for (at, button, open) in [(one, MouseButton::Left, Some("more-0")), (one, MouseButton::Left, None), (one, MouseButton::Left, Some("more-0")), (other, MouseButton::Left, Some("more-1")), (one, MouseButton::Right, Some("right")), (one, MouseButton::Right, Some("right")),
        (row, MouseButton::Left, Some("item")), (row, MouseButton::Left, None), (row, MouseButton::Left, Some("item")), (next, MouseButton::Left, Some("item")), (next, MouseButton::Left, None)] {
        press(cx, at, button);
        popups.read_with(cx, |p, _| assert_eq!((p.any(), open.is_none_or(|o| p.is_open(o))), (open.is_some(), true), "{open:?}"));
    }
}
