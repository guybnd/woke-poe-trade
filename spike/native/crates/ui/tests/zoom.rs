//! A part of a window drawn bigger, and all text drawn bigger (vendor/gpui/src/zoom.rs).
use gpui::{Bounds, Context, IntoElement, Modifiers, MouseButton, MouseDownEvent, Pixels, Point, Render, ScrollDelta, ScrollEvent, TestAppContext, TouchPhase, VisualTestContext, Window, canvas, deferred, div, point, prelude::*, px, set_text_scale, size, zoomed};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Default)]
struct Seen { clicks: RefCell<Vec<Point<Pixels>>>, viewport: Cell<Pixels>, inside: Cell<Bounds<Pixels>>, scrolled: Cell<Pixels>, mask: Cell<Bounds<Pixels>> }
struct Root { zoom: f32, seen: Rc<Seen> }
impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (clicks, drawn, scrolls) = (self.seen.clone(), self.seen.clone(), self.seen.clone());
        let part = div().w(px(100.)).p(px(10.)).flex().flex_col()
            .child(div().debug_selector(|| "box".into()).size(px(20.)).on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, _, _| clicks.clicks.borrow_mut().push(e.position)))
            .child(div().debug_selector(|| "scroll".into()).size(px(20.)).on_scroll(move |e, _, _| if let ScrollDelta::Pixels(d) = e.delta { scrolls.scrolled.set(d.y) }))
            .child(canvas(|_, w, _| w.viewport_size().width, move |b, width, w, _| { drawn.viewport.set(width); drawn.inside.set(b); drawn.mask.set(w.content_mask().bounds) }).size(px(20.)))
            .child(div().debug_selector(|| "text".into()).self_start().whitespace_nowrap().text_size(px(20.)).line_height(px(24.)).child("Exalted Orb"))
            .child(deferred(div().debug_selector(|| "popup".into()).absolute().left(px(50.)).top(px(5.)).size(px(10.))));
        div().size_full().flex().flex_col().items_start()
            .child(div().debug_selector(|| "before".into()).size(px(40.)))
            .child(div().debug_selector(|| "part".into()).child(zoomed(self.zoom, part)))
            .child(div().debug_selector(|| "after".into()).size(px(40.)))
    }
}
fn open(zoom: f32, cx: &mut TestAppContext) -> (Rc<Seen>, &mut VisualTestContext) {
    let seen = Rc::new(Seen::default());
    let kept = seen.clone();
    let (_, cx) = cx.add_window_view(|_, _| Root { zoom, seen: kept });
    cx.simulate_resize(size(px(600.), px(600.)));
    cx.run_until_parked();
    (seen, cx)
}
fn at(cx: &mut VisualTestContext, name: &'static str) -> (f32, f32, f32, f32) {
    let b = cx.debug_bounds(name).unwrap_or_else(|| panic!("no {name}"));
    (b.origin.x.into(), b.origin.y.into(), b.size.width.into(), b.size.height.into())
}

#[gpui::test]
fn a_zoomed_part_takes_its_room_and_hears_the_mouse_in_its_own_pixels(cx: &mut TestAppContext) {
    let (seen, cx) = open(1.5, cx);
    assert_eq!(at(cx, "before"), (0., 0., 40., 40.));
    assert_eq!(at(cx, "box"), (15., 55., 30., 30.));
    let part = at(cx, "part");
    assert_eq!((part.0, part.1, part.2), (0., 40., 150.));
    assert_eq!(at(cx, "after").1, part.1 + part.3, "what follows stands below it");
    assert_eq!(at(cx, "popup").2, 15., "a popup is as big");
    assert_eq!(seen.viewport.get(), px(400.));
    assert_eq!(seen.inside.get().size, size(px(20.), px(20.)));
    assert_eq!(seen.mask.get().size, size(px(400.), px(400.)));

    cx.simulate_click(point(px(44.), px(84.)), Modifiers::default());
    cx.simulate_click(point(px(46.), px(84.)), Modifiers::default());
    let clicks = seen.clicks.borrow().clone();
    assert_eq!(clicks.len(), 1, "only the click on it");
    assert!((f32::from(clicks[0].x) - 44. / 1.5).abs() < 0.01 && (f32::from(clicks[0].y) - 84. / 1.5).abs() < 0.01, "{clicks:?}");
    cx.simulate_event(ScrollEvent { position: point(px(20.), px(90.)), delta: ScrollDelta::Pixels(point(px(0.), px(30.))), touch_phase: TouchPhase::Moved, ..Default::default() });
    assert_eq!(seen.scrolled.get(), px(20.));
}

/// Something that is drawn once the mouse is on it, as a passive of a tree is.
struct Meets { zoom: f32, met: Rc<RefCell<Vec<Point<Pixels>>>>, left: Rc<Cell<bool>> }
impl Render for Meets {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (met, left) = (self.met.clone(), self.left.clone());
        let part = div().id("part").size(px(40.))
            .on_mouse_move(move |e, w, _| { if met.borrow().is_empty() { woke_ui::meet_again(w) } met.borrow_mut().push(e.position) })
            .on_hover(move |over, _, _| if !over { left.set(true) });
        div().size_full().pt(px(300.)).pl(px(300.)).child(zoomed(self.zoom, part))
    }
}
#[gpui::test]
fn a_mouse_that_rests_is_met_again_where_it_is(cx: &mut TestAppContext) {
    for zoom in [0.7, 1., 1.35] {
        let (met, left) = (Rc::new(RefCell::new(vec![])), Rc::new(Cell::new(false)));
        let kept = (met.clone(), left.clone());
        let (_, cx) = cx.add_window_view(|_, _| Meets { zoom, met: kept.0, left: kept.1 });
        cx.simulate_resize(size(px(600.), px(600.)));
        cx.run_until_parked();
        let at = point(px(310.), px(312.));
        cx.simulate_mouse_move(at, None, Modifiers::default());
        for _ in 0..2 { cx.update(|w, cx| w.simulate_next_frame(cx)); cx.run_until_parked() }
        let met = met.borrow();
        assert_eq!(met.len(), 2, "{zoom}: {met:?}");
        for m in met.iter() { assert!((*m * zoom - at).magnitude() < 0.01, "{zoom}: {met:?}") }
        assert!(!left.get(), "{zoom}: it never left");
        cx.update(|w, _| assert_eq!(w.mouse_position(), at));
    }
}

#[gpui::test]
fn text_grows_with_the_zoom_and_with_the_text_size(cx: &mut TestAppContext) {
    let plain = { let (_, cx) = open(1., cx); at(cx, "text") };
    let big = { let (_, cx) = open(2., cx); at(cx, "text") };
    assert_eq!(big.3, plain.3 * 2.);
    assert!((big.2 - plain.2 * 2.).abs() <= 2., "{plain:?} {big:?}");
    let (_, cx) = open(1., cx);
    set_text_scale(1.5);
    cx.update(|w, _| w.refresh());
    cx.run_until_parked();
    let (text, boxed) = (at(cx, "text"), at(cx, "box"));
    set_text_scale(1.);
    assert_eq!((text.3, boxed.2), (36., 20.), "boxes stay");
    assert!((text.2 - plain.2 * 1.5).abs() <= 2., "{plain:?} {text:?}");
}

#[gpui::test]
fn the_same_part_can_change_its_zoom(cx: &mut TestAppContext) {
    let seen = Rc::new(Seen::default());
    let kept = seen.clone();
    let (root, cx) = cx.add_window_view(|_, _| Root { zoom: 1., seen: kept });
    cx.simulate_resize(size(px(600.), px(600.)));
    for zoom in [0.7, 1.6, 1.15, 1.] {
        root.update(cx, |r, cx| { r.zoom = zoom; cx.notify() });
        cx.run_until_parked();
        let b = at(cx, "box");
        assert!((b.2 - 20. * zoom).abs() <= 0.5 && (b.1 - 40. - 10. * zoom).abs() <= 0.5, "{zoom}: {b:?}");
        cx.simulate_click(point(px(b.0 + b.2 - 1.), px(b.1 + 1.)), Modifiers::default());
        assert_eq!(seen.clicks.borrow_mut().drain(..).count(), 1, "{zoom}");
    }
}
