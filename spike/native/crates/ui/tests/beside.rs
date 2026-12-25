//! A press on the empty screen that shuts a menu shuts only that; the next one leaves.
use gpui::{Context, Entity, IntoElement, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext, Window, div, point, prelude::*, px, size};
use woke_ui::{beside::{self, Beside as _}, parts::popup::{self, Popups}};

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
#[gpui::test]
fn so_does_every_menu_of_a_tools_window(cx: &mut TestAppContext) {
    let (screen, cx) = start(cx);
    let popups = screen.read_with(cx, |s, _| s.popups.clone().unwrap());
    let entry = popup::Entry::Item(popup::item("Line", std::rc::Rc::new(|_, _, _| ())));
    cx.update(|_, cx| popup::open_menu("menu", vec![entry], point(px(200.), px(200.)), &popups, cx));
    press(cx, EMPTY, MouseButton::Left);
    assert_eq!((popups.read_with(cx, |p, _| p.any()), screen.read_with(cx, |s, _| s.leaves)), (false, 0));
    press(cx, EMPTY, MouseButton::Left);
    assert_eq!(screen.read_with(cx, |s, _| s.leaves), 1);
}
/// A box's list that finds nothing is open and draws nothing: there's nothing to shut that a player sees.
#[gpui::test]
fn one_that_draws_nothing_keeps_nobody(cx: &mut TestAppContext) {
    let (screen, cx) = start(cx);
    let popups = screen.read_with(cx, |s, _| s.popups.clone().unwrap());
    let show = |cx: &mut VisualTestContext, some: bool| popups.update(cx, |p, cx| p.show("found", point(px(200.), px(200.)), cx, move |_, _| div().when(some, |d| d.size(px(30.))).into_any_element()));
    let now = |cx: &mut VisualTestContext| (popups.read_with(cx, |p, _| p.any()), screen.read_with(cx, |s, _| s.leaves));
    // First with something in it, then typed on: it's the last drawing that counts.
    show(cx, true);
    cx.run_until_parked();
    show(cx, false);
    press(cx, EMPTY, MouseButton::Left);
    assert_eq!(now(cx), (false, 1));
    show(cx, true);
    press(cx, EMPTY, MouseButton::Left);
    assert_eq!(now(cx), (false, 1));
}
