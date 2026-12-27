//! What scrolls glides there as in the web, is there for a click at once, and is drawn once for it.
use gpui::{Context, IntoElement, ListAlignment, ListState, Modifiers, MouseButton, Render, Rgba, ScrollDelta, ScrollEvent, ScrollHandle, TestAppContext, UniformListScrollHandle, VisualTestContext, Window, div, list, point, prelude::*, px, rgb, uniform_list};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;
use woke_ui::parts::in_sight::in_sight;

const ROW: f32 = 20.;
const TOP: f32 = 50.;
const HIGH: f32 = 200.;
const ROWS: usize = 200;
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind { Plain, InSight, Uniform, List }
const ALL: [Kind; 4] = [Kind::Plain, Kind::InSight, Kind::Uniform, Kind::List];
struct View { kind: Kind, rows: usize, scroll: ScrollHandle, uniform: UniformListScrollHandle, list: ListState, drawn: Rc<Cell<usize>>, pressed: Rc<RefCell<Vec<usize>>> }
fn row(i: usize, pressed: Rc<RefCell<Vec<usize>>>) -> gpui::Stateful<gpui::Div> {
    div().id(("row", i)).h(px(ROW)).w_full().flex_none().bg(rgb(0x100000 + i as u32)).on_mouse_down(MouseButton::Left, move |_, _, _| pressed.borrow_mut().push(i))
}
impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.drawn.set(self.drawn.get() + 1);
        let (p, rows) = (self.pressed.clone(), self.rows);
        let hold = div().absolute().left(px(10.)).top(px(TOP)).w(px(100.)).h(px(HIGH)).flex().flex_col();
        let all = || div().id("all").size_full().flex().flex_col().overflow_y_scroll().track_scroll(&self.scroll);
        div().size_full().child(match self.kind {
            Kind::Plain => hold.child(all().children((0..rows).map(|i| row(i, p.clone())))),
            Kind::InSight => hold.child(all().children((0..rows).map(|i| { let p = p.clone(); in_sight(ROW, move |_, _| row(i, p).into_any_element()) }))),
            Kind::Uniform => hold.child(uniform_list("all", rows, move |r, _, _| r.map(|i| row(i, p.clone())).collect()).size_full().track_scroll(&self.uniform)),
            Kind::List => hold.child(list(self.list.clone(), move |i, _, _| row(i, p.clone()).into_any_element()).size_full()),
        })
    }
}
struct Rig<'a> { view: gpui::Entity<View>, drawn: Rc<Cell<usize>>, pressed: Rc<RefCell<Vec<usize>>>, cx: &'a mut VisualTestContext }
impl Rig<'_> {
    fn new(kind: Kind, rows: usize, cx: &mut TestAppContext) -> Rig<'_> {
        let (drawn, pressed) = (Rc::new(Cell::new(0)), Rc::new(RefCell::new(vec![])));
        let (d, p) = (drawn.clone(), pressed.clone());
        let (view, cx) = cx.add_window_view(|_, _| View { kind, rows, scroll: ScrollHandle::new(), uniform: UniformListScrollHandle::new(), list: ListState::new(rows, ListAlignment::Top, px(0.)).with_uniform_item_height(px(ROW)), drawn: d, pressed: p });
        cx.run_until_parked();
        Rig { view, drawn, pressed, cx }
    }
    fn wheel(&mut self, notches: f32) {
        self.cx.simulate_event(ScrollEvent { position: point(px(50.), px(150.)), delta: ScrollDelta::Lines(point(0., -3. * notches)), ..Default::default() });
        self.cx.run_until_parked();
    }
    fn wait(&mut self, ms: u64) { self.cx.executor().advance_clock(Duration::from_millis(ms)); self.cx.run_until_parked() }
    /// How far down it's seen so much later, with no hole in it and nothing outside.
    fn seen(&mut self, later: u64) -> f32 {
        self.cx.update(|w, cx| w.show_at(Duration::from_millis(later), cx));
        let mut all: Vec<_> = self.cx.update(|w, _| { let z = w.scale_factor(); w.painted_quads().into_iter().filter_map(|q| {
            let c = Rgba::from(q.background.as_solid()?);
            let [r, g, b] = [c.r, c.g, c.b].map(|v| (v * 255.).round() as usize);
            let (top, foot) = (q.bounds.origin.y.0 / z, (q.bounds.origin.y.0 + q.bounds.size.height.0) / z);
            let (from, to) = (q.content_mask.bounds.origin.y.0 / z, (q.content_mask.bounds.origin.y.0 + q.content_mask.bounds.size.height.0) / z);
            (r == 0x10 && top.max(from) < foot.min(to)).then_some((g * 256 + b, top, top.max(from), foot.min(to)))
        }).collect() });
        all.sort_by_key(|r| r.0);
        assert!((all[0].2 - TOP).abs() < 0.01 && (all.last().unwrap().3 - TOP - HIGH).abs() < 0.01, "a hole or too much: {all:?}");
        assert!(all.windows(2).all(|w| w[1].0 == w[0].0 + 1 && (w[1].2 - w[0].3).abs() < 0.01), "a hole: {all:?}");
        all[0].0 as f32 * ROW + TOP - all[0].1
    }
    fn put(&mut self) -> f32 { self.view.read_with(self.cx, |v, _| -f32::from(match v.kind { Kind::Uniform => v.uniform.0.borrow().base_handle.offset().y, Kind::List => v.list.scroll_px_offset_for_scrollbar().y, _ => v.scroll.offset().y })) }
    fn moving(&mut self) -> bool { self.cx.update(|w, _| w.is_moving()) }
    fn button(&mut self, down: bool, b: MouseButton, at: (f32, f32)) {
        let at = point(px(at.0), px(at.1));
        if down { self.cx.simulate_mouse_down(at, b, Modifiers::default()) } else { self.cx.simulate_mouse_up(at, b, Modifiers::default()) }
    }
    fn mouse(&mut self, at: (f32, f32), b: Option<MouseButton>) { self.cx.simulate_mouse_move(point(px(at.0), px(at.1)), b, Modifiers::default()) }
}

#[gpui::test]
fn a_notch_glides_and_is_drawn_once(cx: &mut TestAppContext) {
    for kind in ALL {
        let mut r = Rig::new(kind, ROWS, cx);
        let drawn = r.drawn.get();
        r.wheel(1.);
        assert_eq!((r.put(), r.seen(0)), (100., 0.), "{kind:?}");
        // CSS's ease-in-out, in 200 ms.
        for (ms, down) in [(50, 13.), (100, 50.), (150, 87.), (200, 100.), (900, 100.)] {
            assert!((r.seen(ms) - down).abs() <= 1., "{kind:?} at {ms}: {}", r.seen(ms));
        }
        assert!(!r.moving());
        r.wait(300);
        assert_eq!(r.drawn.get(), drawn + 1, "{kind:?}: nothing is drawn anew for it");
        // Back up, with the strip it comes from.
        r.wheel(-0.6);
        assert_eq!(r.seen(0), 100., "{kind:?}");
        assert!((r.seen(100) - 70.).abs() <= 1.);
        assert_eq!(r.seen(200), 40., "{kind:?}");
    }
}

#[gpui::test]
fn a_quick_spin_keeps_up_and_never_goes_past(cx: &mut TestAppContext) {
    for kind in ALL {
        let mut r = Rig::new(kind, ROWS, cx);
        let (mut last, mut turned) = (0., 0.);
        for _ in 0..25 {
            r.wheel(1.);
            turned += 100.;
            for _ in 0..2 {
                let now = r.seen(0);
                assert!(now >= last && now <= turned, "{kind:?}: {last} {now} {turned}");
                assert!(turned - now <= HIGH, "{kind:?}: never further behind than what one sees");
                last = now;
                r.wait(10);
            }
        }
        assert_eq!(r.put(), 2500.);
        assert_eq!(r.seen(200), 2500., "{kind:?}: there when one glide is over");
        // The other way it doesn't go on first.
        r.wheel(1.);
        r.wait(100);
        let now = r.seen(0);
        r.wheel(-1.);
        let all: Vec<_> = (0..=200).step_by(10).map(|ms| r.seen(ms)).collect();
        assert!(all.is_sorted_by(|a, b| a >= b) && all[0] == now && all[20] == 2500., "{kind:?} {now} {all:?}");
    }
}

#[gpui::test]
fn it_goes_on_as_fast_as_it_was(cx: &mut TestAppContext) {
    let mut r = Rig::new(Kind::Plain, ROWS, cx);
    r.wheel(1.);
    r.wait(100);
    let speed = |r: &mut Rig, at: u64| (r.seen(at + 10) - r.seen(at)) / 10.;
    let before = speed(&mut r, 0);
    r.wheel(1.);
    let after = speed(&mut r, 0);
    assert!(before > 0.5 && (after - before).abs() < 0.2, "{before} {after}");
}

#[gpui::test]
fn a_press_is_on_what_is_seen(cx: &mut TestAppContext) {
    for kind in ALL {
        let mut r = Rig::new(kind, ROWS, cx);
        r.mouse((50., 151.), None);
        r.wheel(1.);
        r.wait(100);
        let seen = r.seen(0);
        assert!((seen - 50.).abs() <= 1.);
        r.button(true, MouseButton::Left, (50., 151.));
        let under = ((151. - TOP + seen) / ROW) as usize;
        assert_eq!(r.pressed.borrow_mut().drain(..).collect::<Vec<_>>(), [under], "{kind:?}");
        r.button(false, MouseButton::Left, (50., 151.));
        r.cx.run_until_parked();
        // It stays where it was pressed.
        assert!((r.put() - seen).abs() <= 1. && !r.moving() && (r.seen(500) - seen).abs() <= 1., "{kind:?} {} {seen}", r.put());
        // At rest a press changes nothing.
        let put = r.put();
        r.button(true, MouseButton::Left, (50., 151.));
        r.cx.run_until_parked();
        assert_eq!(r.put(), put, "{kind:?}");
    }
}

#[gpui::test]
fn it_ends_at_its_end(cx: &mut TestAppContext) {
    for kind in ALL {
        let mut r = Rig::new(kind, 13, cx);
        r.wheel(1.);
        assert_eq!((r.put(), r.seen(0), r.seen(200)), (60., 0., 60.), "{kind:?}");
        r.wait(300);
        r.wheel(1.);
        assert_eq!((r.seen(0), r.moving(), r.put()), (60., false, 60.), "{kind:?}: at its end nothing moves");
        // What moves it otherwise is there at once.
        r.wheel(-1.);
        r.wait(50);
        r.view.update(r.cx, |v, cx| { match v.kind { Kind::Uniform => v.uniform.0.borrow().base_handle.set_offset(point(px(0.), px(-40.))), Kind::List => v.list.scroll_to(gpui::ListOffset { item_ix: 2, offset_in_item: px(0.) }), _ => v.scroll.set_offset(point(px(0.), px(-40.))) }; cx.notify() });
        r.cx.run_until_parked();
        assert_eq!((r.seen(0), r.moving()), (40., false), "{kind:?}");
    }
}

#[gpui::test]
fn off_means_off(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    for kind in ALL {
        let mut r = Rig::new(kind, ROWS, cx);
        r.wheel(1.);
        assert_eq!((r.seen(0), r.moving()), (100., false), "{kind:?}");
        r.cx.simulate_keystrokes("pagedown");
        assert!(!r.moving());
    }
}

#[gpui::test]
fn a_touchpad_is_smooth_by_itself(cx: &mut TestAppContext) {
    for kind in ALL {
        let mut r = Rig::new(kind, ROWS, cx);
        r.wheel(0.2);
        assert!(!r.moving() && r.seen(0) == 20., "{kind:?}");
    }
}

#[gpui::test]
fn page_down_glides_too(cx: &mut TestAppContext) {
    for kind in ALL {
        let mut r = Rig::new(kind, ROWS, cx);
        r.mouse((50., 151.), None);
        r.cx.simulate_keystrokes("pagedown");
        r.cx.run_until_parked();
        assert_eq!((r.put(), r.seen(0), r.seen(150)), (175., 0., 175.), "{kind:?}");
        assert!((r.seen(75) - 87.5).abs() <= 1.5);
    }
}

#[gpui::test]
fn the_middle_button_pans(cx: &mut TestAppContext) {
    for kind in ALL {
        let mut r = Rig::new(kind, ROWS, cx);
        // Pressed and let go: it stays on till the next press.
        r.mouse((50., 100.), None);
        r.button(true, MouseButton::Middle, (50., 100.));
        r.button(false, MouseButton::Middle, (50., 100.));
        r.mouse((50., 110.), None);
        r.cx.run_until_parked();
        let drawn = r.drawn.get();
        r.wait(500);
        assert_eq!((r.seen(0), r.moving(), r.drawn.get()), (0., false, drawn), "{kind:?}: at rest nothing is drawn");
        r.mouse((50., 200.), None);
        // 100 off is 0.2 pixels a millisecond.
        let mut last = r.seen(0);
        for _ in 0..40 {
            r.wait(25);
            let now = r.seen(0);
            assert!((now - last - 5.).abs() <= 1.5, "{kind:?}: evenly, {last} {now}");
            last = now;
        }
        assert!((last - 200.).abs() < 6., "{kind:?} {last}");
        assert!(r.drawn.get() - drawn <= 13, "{kind:?}: ten pictures a second, {}", r.drawn.get() - drawn);
        // The press that ends it does nothing else.
        r.button(true, MouseButton::Left, (50., 100.));
        r.button(false, MouseButton::Left, (50., 100.));
        r.cx.run_until_parked();
        assert!(r.pressed.borrow().is_empty());
        let (at, drawn) = (r.seen(0), r.drawn.get());
        r.wait(1000);
        assert_eq!((r.seen(0), r.moving(), r.drawn.get()), (at, false, drawn), "{kind:?}: it's over");
        // Held and dragged up: over when it's let go. At the top nothing is drawn any more.
        r.button(true, MouseButton::Middle, (50., 240.));
        r.mouse((50., 60.), Some(MouseButton::Middle));
        r.wait(2000);
        assert_eq!((r.seen(0), r.moving()), (0., false), "{kind:?}");
        let drawn = r.drawn.get();
        r.wait(1000);
        assert_eq!(r.drawn.get(), drawn);
        r.button(false, MouseButton::Middle, (50., 60.));
        r.button(true, MouseButton::Left, (50., 60.));
        assert_eq!(r.pressed.borrow().len(), 1, "{kind:?}");
    }
}

#[gpui::test]
fn a_window_that_scrolls_nothing_has_no_middle_button(cx: &mut TestAppContext) {
    let mut r = Rig::new(Kind::Plain, 5, cx);
    r.button(true, MouseButton::Middle, (50., 100.));
    r.button(false, MouseButton::Middle, (50., 100.));
    r.button(true, MouseButton::Left, (50., 100.));
    assert_eq!(*r.pressed.borrow(), [2]);
}

struct Bars;
impl gpui::ScrollBars for Bars {
    fn width(&self) -> gpui::Pixels { px(8.) }
    fn paint(&self, bar: gpui::Bounds<gpui::Pixels>, thumb: gpui::Bounds<gpui::Pixels>, _: bool, w: &mut Window) {
        w.paint_quad(gpui::fill(bar, rgb(0x0000ff)));
        w.with_thumb(|w| w.paint_quad(gpui::fill(thumb, rgb(0x00ff00))));
    }
}
struct Barred(ListState, bool);
impl Render for Barred {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let row = |i: usize| div().id(i).h(px(ROW)).flex_none();
        let of = if self.1 { list(self.0.clone(), move |i, _, _| row(i).into_any_element()).size_full().into_any_element() } else { div().id("all").size_full().flex().flex_col().overflow_y_scroll().children((0..20).map(row)).into_any_element() };
        gpui::with_scroll_bars(Rc::new(Bars), div().absolute().left(px(10.)).top(px(TOP)).w(px(100.)).h(px(HIGH)).child(of))
    }
}
#[gpui::test]
fn the_thumb_goes_along(cx: &mut TestAppContext) {
    for long in [false, true] {
        let (_, cx) = cx.add_window_view(|_, _| Barred(ListState::new(20, ListAlignment::Top, px(0.)).with_uniform_item_height(px(ROW)), long));
        cx.run_until_parked();
        cx.simulate_event(ScrollEvent { position: point(px(50.), px(150.)), delta: ScrollDelta::Lines(point(0., -3.)), ..Default::default() });
        cx.run_until_parked();
        let mut at = |ms: u64| cx.update(|w, cx| {
            w.show_at(Duration::from_millis(ms), cx);
            let z = w.scale_factor();
            let find = |ink: gpui::Rgba| w.painted_quads().into_iter().find(|q| q.background.as_solid().map(Rgba::from) == Some(ink)).unwrap().bounds.origin.y.0 / z;
            (find(rgb(0x0000ff)), find(rgb(0x00ff00)))
        });
        // 100 of 200 is half of the thumb's way, 100 long in 200.
        assert_eq!((at(0), at(100), at(200)), ((TOP, TOP), (TOP, TOP + 25.), (TOP, TOP + 50.)), "{long}");
    }
}

#[gpui::test]
fn a_pan_ends_with_its_window_or_its_list(cx: &mut TestAppContext) {
    let begins = |r: &mut Rig| {
        r.mouse((50., 100.), None);
        r.button(true, MouseButton::Middle, (50., 100.));
        r.button(false, MouseButton::Middle, (50., 100.));
        r.mouse((50., 200.), None);
        r.wait(300);
        assert!(r.moving());
    };
    let rests = |r: &mut Rig, why: &str| {
        r.cx.run_until_parked();
        let drawn = r.drawn.get();
        r.wait(2000);
        assert_eq!((r.drawn.get(), r.moving()), (drawn, false), "{why}");
        // And a press is one again.
        r.pressed.borrow_mut().clear();
        r.button(true, MouseButton::Left, (50., 100.));
        r.button(false, MouseButton::Left, (50., 100.));
        assert_eq!(r.pressed.borrow().len(), 1, "{why}");
    };
    for kind in ALL {
        let mut r = Rig::new(kind, ROWS, cx);
        r.cx.update(|w, _| w.activate_window());
        r.cx.run_until_parked();
        begins(&mut r);
        r.cx.deactivate_window();
        rests(&mut r, "another window is in front");
        r.cx.update(|w, _| w.activate_window());
        r.cx.run_until_parked();
        begins(&mut r);
        r.view.update(r.cx, |v, cx| { v.kind = if kind == Kind::Uniform { Kind::Plain } else { Kind::Uniform }; cx.notify() });
        rests(&mut r, "its list is gone");
    }
}
