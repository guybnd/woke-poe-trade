//! A panic costs the part it happened in, not the app (vendor/gpui/src/fault.rs).
use gpui::{Bounds, ContentMask, Context, Entity, IntoElement, Modifiers, MouseButton, Pixels, Render, TestAppContext, VisualTestContext, Window, canvas, div, point, prelude::*, px, size};
use std::cell::Cell;
use std::rc::Rc;

#[derive(Default)]
struct Seen { drawn: Cell<usize>, clicks: Cell<usize>, painted: Cell<bool>, heard: Cell<usize> }
struct Child { seen: Rc<Seen>, broken: bool }
impl Render for Child {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        if self.broken { panic!("render") }
        self.seen.drawn.set(self.seen.drawn.get() + 1);
        div().size(px(10.))
    }
}
struct Root { seen: Rc<Seen>, child: Entity<Child>, other: Entity<Child>, broken_canvas: bool, broken_part: bool }
impl Root {
    fn part(&mut self) -> gpui::Div { if self.broken_part { panic!("part") } div() }
}
impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (seen, broken) = (self.seen.clone(), self.broken_canvas);
        let part = cx.part(self, window, |t, _, _| t.part());
        div().size_full()
            .child(div().id("bad").size(px(20.)).on_click(cx.listener(|_, _, _, _| panic!("listener"))))
            .child(div().id("loose").size(px(20.)).on_mouse_down(MouseButton::Left, |_, _, _| panic!("a closure of its own")))
            .child(div().id("good").size(px(20.)).on_click(cx.listener(|t, _, _, _| t.seen.clicks.set(t.seen.clicks.get() + 1))))
            .child(part)
            .child(self.child.clone())
            .child(canvas(|_, _, _| (), move |b: Bounds<Pixels>, _, w, _| w.with_content_mask(Some(ContentMask { bounds: b, ..w.content_mask() }), |_| if broken { panic!("canvas") })).size(px(10.)))
            // Its mask must be the window's own again, not the broken one's.
            .child(canvas(|_, _, _| (), move |_, _, w, _| seen.painted.set(w.content_mask().bounds.size.width > px(100.))).size(px(10.)))
            .child(self.other.clone())
    }
}

fn open(cx: &mut TestAppContext) -> (Entity<Root>, Rc<Seen>, &mut VisualTestContext) {
    let seen = Rc::new(Seen::default());
    let kept = seen.clone();
    let (root, cx) = cx.add_window_view(|_, cx| {
        let child = |cx: &mut Context<Root>| { let seen = kept.clone(); cx.new(|_| Child { seen, broken: false }) };
        Root { child: child(cx), other: child(cx), seen: kept.clone(), broken_canvas: false, broken_part: false }
    });
    cx.simulate_resize(size(px(400.), px(400.)));
    cx.run_until_parked();
    drawn(&seen);
    (root, seen, cx)
}
/// How many children were drawn since the last look, and whether the last canvas was.
fn drawn(seen: &Seen) -> (usize, bool) { (seen.drawn.replace(0), seen.painted.replace(false)) }

#[gpui::test]
fn a_view_that_cannot_be_drawn_leaves_the_rest(cx: &mut TestAppContext) {
    let (root, seen, cx) = open(cx);
    let child = root.read_with(cx, |r, _| r.child.clone());
    child.update(cx, |c, cx| { c.broken = true; cx.notify() });
    cx.run_until_parked();
    assert_eq!(drawn(&seen), (1, true));
    child.update(cx, |c, cx| { c.broken = false; cx.notify() });
    cx.run_until_parked();
    assert_eq!(drawn(&seen), (2, true));
}

#[gpui::test]
fn so_do_a_part_of_a_render_and_a_canvas(cx: &mut TestAppContext) {
    let (root, seen, cx) = open(cx);
    root.update(cx, |r, cx| { r.broken_canvas = true; r.broken_part = true; cx.notify() });
    cx.run_until_parked();
    assert_eq!(drawn(&seen), (2, true));
}

#[gpui::test]
fn a_click_that_fails_leaves_the_window_working(cx: &mut TestAppContext) {
    let (_, seen, cx) = open(cx);
    for y in [10., 30., 50., 30., 10., 50.] { cx.simulate_click(point(px(5.), px(y)), Modifiers::default()) }
    assert_eq!(seen.clicks.get(), 2);
}

#[gpui::test]
fn observers_and_deferred_calls_that_fail_leave_the_others(cx: &mut TestAppContext) {
    let (root, seen, cx) = open(cx);
    let child = root.read_with(cx, |r, _| r.child.clone());
    let fail = Rc::new(Cell::new(true));
    let _kept = cx.update(|_, cx| {
        let (fail, seen) = (fail.clone(), seen.clone());
        [cx.observe(&child, move |_, _| if fail.get() { panic!("observer") }), cx.observe(&child, move |_, _| seen.heard.set(seen.heard.get() + 1))]
    });
    child.update(cx, |_, cx| { cx.defer(|_| panic!("deferred")); cx.notify() });
    assert_eq!(seen.heard.get(), 1);
    // The entity isn't lost with the call on it.
    assert!(gpui::caught(|| child.update(cx, |_, _| panic!("update"))).is_none());
    fail.set(false);
    child.update(cx, |_, cx| cx.notify());
    assert_eq!(seen.heard.get(), 2);
}

#[gpui::test]
fn a_window_update_that_fails_says_so_and_gives_the_window_back(cx: &mut TestAppContext) {
    let (_, seen, cx) = open(cx);
    let handle = cx.update(|w, _| w.window_handle());
    let ok = cx.cx.update(|cx| [handle.update(cx, |_, _, _| panic!("window")).is_ok(), handle.update(cx, |_, _, _| ()).is_ok()]);
    assert_eq!(ok, [false, true]);
    cx.run_until_parked();
    assert_eq!(drawn(&seen), (2, true));
}
