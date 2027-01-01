//! What opens, shuts and slides: seen on its way, and in its place for a click from the first frame on.
use gpui::{Context, IntoElement, Modifiers, MouseButton, Quad, Render, Rgba, TestAppContext, VisualTestContext, Window, div, point, prelude::*, px, rgb, size};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;
use woke_ui::parts::{moves, trace::{Trace, trace}};

const RED: u32 = 0xff0000;
const BLUE: u32 = 0x0000ff;
#[derive(Default)]
struct Stage { still: bool, line: Option<bool>, red: bool, blue: bool, grown: bool, note: Option<u64>, menu: bool, clicks: Rc<Cell<usize>>, drawn: Rc<Cell<usize>> }
struct View(Rc<RefCell<Stage>>);
impl Render for View {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = self.0.borrow();
        let _still = moves::still(s.still);
        s.drawn.set(s.drawn.get() + 1);
        let window = |ink: u32, left: f32, clicks: Rc<Cell<usize>>| div().id(("w", ink as usize)).absolute().left(px(left)).top(px(100.)).size(px(50.)).bg(rgb(ink)).occlude().on_mouse_down(MouseButton::Left, move |_, _, _| clicks.set(clicks.get() + 1));
        let mut all = vec![];
        if s.red { all.push(moves::window(1, window(RED, 100., s.clicks.clone()))) }
        if s.blue { all.push(moves::window(2, window(BLUE, 120., s.clicks.clone()))) }
        if s.grown { all.push(moves::part(3, div().absolute().left(px(200.)).top(px(100.)).size(px(100.)).rounded(px(10.)).border_2().border_color(rgb(0xffffff)).bg(rgb(0x102030)).occlude().on_mouse_down(MouseButton::Left, { let n = s.clicks.clone(); move |_, _, _| n.set(n.get() + 1) }).child(div().text_color(rgb(0x00ffff)).child("Grown"))).comes(|| moves::grows(point(px(40.), px(300.))))) }
        let windows = moves::come_and_go("windows", all, w, cx);
        let notes = moves::come_and_go("notes", s.note.map(|n| moves::note(n, div().absolute().left(px(300.)).top(px(10.)).size(px(20.)).bg(rgb(0x00ff00 + n as u32)))).into_iter().collect(), w, cx);
        div().size_full().children(windows).children(notes).children(s.line.map(|still| div().absolute().left(px(400.)).top(px(100.)).size(px(70.)).child(trace(&Trace::round(size(px(70.), px(70.))), still)))).children(s.menu.then(|| moves::menu("menu", div().absolute().left(px(5.)).top(px(200.)).size(px(30.)).bg(rgb(0xffff00)))))
    }
}
struct Rig<'a> { of: Rc<RefCell<Stage>>, view: gpui::Entity<View>, cx: &'a mut VisualTestContext }
impl Rig<'_> {
    fn new(cx: &mut TestAppContext) -> Rig<'_> {
        let of = Rc::new(RefCell::new(Stage::default()));
        let given = of.clone();
        let (view, cx) = cx.add_window_view(|_, _| View(given));
        Rig { of, view, cx }
    }
    fn set(&mut self, f: impl FnOnce(&mut Stage)) { f(&mut self.of.borrow_mut()); self.view.update(self.cx, |_, cx| cx.notify()); self.cx.run_until_parked(); self.at(0) }
    fn at(&mut self, ms: u64) { self.cx.update(|w, cx| w.show_at(Duration::from_millis(ms), cx)) }
    fn quads(&mut self, ink: u32) -> Vec<Quad> {
        let is = |q: &Quad| q.background.as_solid().is_some_and(|c| { let c = Rgba::from(c); [c.r, c.g, c.b].map(|v| (v * 255.).round() as u32) == [ink >> 16 & 255, ink >> 8 & 255, ink & 255] });
        self.cx.update(|w, _| w.painted_quads()).into_iter().filter(|q| is(q)).collect()
    }
    /// How far off, and how much of it is seen.
    fn one(&mut self, ink: u32) -> (f32, f32, f32) {
        let scale = self.cx.update(|w, _| w.scale_factor());
        let all = self.quads(ink);
        assert_eq!(all.len(), 1);
        (all[0].bounds.origin.x.0 / scale, all[0].bounds.origin.y.0 / scale, all[0].background.as_solid().unwrap().a)
    }
    fn click(&mut self, x: f32, y: f32) -> usize { let was = self.of.borrow().clicks.get(); self.cx.simulate_mouse_down(point(px(x), px(y)), MouseButton::Left, Modifiers::default()); self.of.borrow().clicks.get() - was }
    fn moving(&mut self) -> bool { self.cx.update(|w, _| w.is_moving()) }
}

#[gpui::test]
fn a_window_rises_and_works_at_once(cx: &mut TestAppContext) {
    let mut r = Rig::new(cx);
    r.set(|s| s.red = true);
    let (x, y, seen) = r.one(RED);
    assert!(x == 100. && y > 100. && y <= 106. && seen > 0. && seen < 0.9, "{y} {seen}");
    assert!(r.moving());
    // Not where its picture is still on the way, but where it will be.
    assert_eq!(r.click(101., 100.5), 1);
    let drawn = r.of.borrow().drawn.get();
    r.at(40);
    let half = r.one(RED);
    assert!(half.1 < y && half.2 > seen && r.moving(), "{half:?}");
    r.at(130);
    assert_eq!(r.one(RED), (100., 100., 1.));
    assert!(!r.moving(), "it's at rest");
    assert_eq!(r.of.borrow().drawn.get(), drawn, "nothing was drawn anew for it");
}

#[gpui::test]
fn one_that_shuts_fades_and_takes_no_click(cx: &mut TestAppContext) {
    let mut r = Rig::new(cx);
    r.set(|s| (s.red, s.blue) = (true, true));
    r.cx.executor().advance_clock(Duration::from_millis(300));
    r.set(|_| ());
    // Under the other one, which stays over it.
    r.set(|s| s.red = false);
    let (x, y, seen) = r.one(RED);
    assert!((x, y) == (100., 100.) && seen > 0.8 && r.moving(), "{seen}");
    let inks: Vec<f32> = r.cx.update(|w, _| w.painted_quads()).iter().map(|q| Rgba::from(q.background.as_solid().unwrap()).b).collect();
    assert_eq!(inks, [0., 1.]);
    r.at(60);
    assert!((r.one(RED).2 - 0.45).abs() < 0.1);
    // Drawn anew on its way: it goes on.
    r.cx.executor().advance_clock(Duration::from_millis(60));
    r.set(|_| ());
    assert!((r.one(RED).2 - 0.45).abs() < 0.1);
    // (A click lets some of the time go by.)
    assert_eq!((r.click(105., 110.), r.click(125., 110.)), (0, 1));
    r.at(100);
    assert!(r.one(RED).2 == 0. && !r.moving());
    r.cx.executor().advance_clock(Duration::from_millis(100));
    r.set(|_| ());
    assert!(r.quads(RED).is_empty());
    // Back while it was on its way out: there's one of it, and it works.
    r.set(|s| s.blue = false);
    r.set(|s| s.blue = true);
    assert_eq!((r.quads(BLUE).len(), r.click(125., 110.)), (1, 1));
}

#[gpui::test]
fn off_is_off(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let mut r = Rig::new(cx);
    r.set(|s| (s.red, s.note, s.menu) = (true, Some(1), true));
    assert_eq!((r.one(RED), r.one(0x00ff01), r.one(0xffff00), r.moving()), ((100., 100., 1.), (300., 10., 1.), (5., 200., 1.), false));
    r.set(|s| (s.red, s.note, s.menu) = (false, None, false));
    assert!(r.quads(RED).is_empty() && r.quads(0x00ff01).is_empty() && !r.moving());
}

/// A window's own switch: what it makes stands still, and nothing else does.
#[gpui::test]
fn off_for_one_window(cx: &mut TestAppContext) {
    let mut r = Rig::new(cx);
    r.set(|s| (s.still, s.red, s.note, s.menu) = (true, true, Some(1), true));
    assert_eq!((r.one(RED), r.one(0x00ff01), r.one(0xffff00), r.moving()), ((100., 100., 1.), (300., 10., 1.), (5., 200., 1.), false));
    r.set(|s| (s.red, s.note, s.menu) = (false, None, false));
    assert!(r.quads(RED).is_empty() && r.quads(0x00ff01).is_empty() && !r.moving());
    r.set(|s| (s.still, s.red) = (false, true));
    assert!(r.moving());
}

/// The gold box round a checked item: a line that runs round it, or all of it at once.
#[gpui::test]
fn the_gold_box_is_there_at_once(cx: &mut TestAppContext) {
    let mut r = Rig::new(cx);
    let gold = |r: &mut Rig| r.quads(0xc7a25a).iter().filter(|q| q.background.as_solid().unwrap().a > 0.99).count();
    r.set(|s| s.line = Some(false));
    let all = r.quads(0xc7a25a).len();
    assert!(r.moving() && all > 4 && gold(&mut r) < all);
    r.set(|s| s.line = Some(true));
    assert_eq!((gold(&mut r), r.moving()), (all, false));
}

/// Two parts that fold in a box that scrolls, and something beside it that doesn't move.
struct Folding(Rc<RefCell<(bool, bool)>>);
impl Render for Folding {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        use moves::Folds as _;
        let open = *self.0.borrow();
        let line = |ink: u32, tall: f32| div().flex_none().w(px(80.)).h(px(tall)).bg(rgb(ink));
        let part = |n: usize, open: bool, inside: u32| div().flex_none().flex().flex_col().w(px(100.)).bg(rgb(0x101010 * (n as u32 + 1))).child(line(0x00aa00 + n as u32, 20.).id(("head", n)).folds(open)).children(open.then(|| line(inside, 60.)));
        div().size_full().flex().flex_col().child(div().id("all").h(px(300.)).flex_none().flex().flex_col().overflow_y_scroll().child(part(0, open.0, RED)).child(part(1, open.1, BLUE)).child(line(0xffff00, 10.)))
            .child(line(0x00ffff, 10.))
    }
}
#[gpui::test]
fn a_part_that_opens_glides_and_so_does_what_is_under_it(cx: &mut TestAppContext) {
    let of = Rc::new(RefCell::new((false, false)));
    let given = of.clone();
    let (view, cx) = cx.add_window_view(|_, _| Folding(given));
    let mut r = Rig { of: Rc::default(), view: cx.update(|_, cx| gpui::AppContext::new(cx, |_| View(Rc::default()))), cx };
    let set = |r: &mut Rig, to: (bool, bool)| { *of.borrow_mut() = to; view.update(r.cx, |_, cx| cx.notify()); r.cx.run_until_parked(); r.at(0) };
    let foot = |r: &mut Rig, ink: u32| { let s = r.cx.update(|w, _| w.scale_factor()); let q = &r.quads(ink)[0]; (q.bounds.origin.y.0 / s, q.bounds.size.height.0 / s, (q.content_mask.bounds.origin.y.0 + q.content_mask.bounds.size.height.0) / s) };
    set(&mut r, (false, false));
    assert!(!r.moving());
    set(&mut r, (true, false));
    assert!(r.moving());
    // The next head is still near its old place, and so is the last line. What opened is there, seen a little.
    let (next, last, red) = (r.one(0x00aa01).1, r.one(0xffff00).1, r.one(RED));
    assert!(next > 20. && next < 60. && last - next == 20., "{next} {last}");
    assert!(red.1 == 20. && red.2 > 0. && red.2 < 0.3 && (foot(&mut r, RED).2 - next).abs() <= 1., "{red:?}");
    assert!((foot(&mut r, 0x101010).1 - next).abs() <= 1., "its ground ends there too");
    assert_eq!(r.one(0x00ffff).1, 300., "what is beside the box stays");
    r.at(140);
    assert_eq!((r.one(0x00aa01).1, r.one(0xffff00).1, r.one(RED).2, r.moving()), (80., 100., 1., false));
    // Another draw on the way goes on, and a second click goes back from where it is.
    set(&mut r, (true, true));
    r.cx.executor().advance_clock(Duration::from_millis(40));
    set(&mut r, (true, true));
    let half = r.one(0xffff00).1;
    assert!(half > 130. && half < 160., "{half}");
    set(&mut r, (true, false));
    let back = r.one(0xffff00).1;
    assert!(back <= half + 1. && back > 100. && r.quads(BLUE).is_empty(), "{half} {back}");
    r.at(140);
    assert_eq!((r.one(0xffff00).1, foot(&mut r, 0x202020).1), (100., 20.));
    // Off is off.
    r.cx.update(|_, cx| cx.set_reduce_motion(true));
    set(&mut r, (false, false));
    assert_eq!((r.one(0xffff00).1, r.moving()), (40., false));
}

/// A price check comes out of the item, or out of its icon: all of it small and at that spot, and in its place for a click.
#[gpui::test]
fn a_window_grows_out_of_a_point(cx: &mut TestAppContext) {
    let mut r = Rig::new(cx);
    r.set(|s| s.grown = true);
    let scale = r.cx.update(|w, _| w.scale_factor());
    let at = |r: &mut Rig, ms: u64| {
        r.at(ms);
        let all = r.quads(0x102030);
        // One with round corners is drawn in parts, its border apart.
        let line = r.cx.update(|w, _| w.painted_quads()).iter().map(|q| q.border_widths.top.0).fold(0., f32::max);
        let round = all.iter().map(|q| q.corner_radii.top_left.0).fold(0., f32::max);
        let b = all.iter().map(|q| q.bounds).reduce(|a, b| a.union(&b)).unwrap();
        [b.origin.x.0, b.origin.y.0, b.size.width.0, b.size.height.0, round, line].map(|v| v / scale)
    };
    assert_eq!(r.click(250., 150.), 1);
    let mut last = 0.;
    for ms in [0, 20, 60, 120] {
        let [x, y, w, h, round, line] = at(&mut r, ms);
        let k = w / 100.;
        assert!(k > last && k < 1., "{ms}: {k}");
        last = k;
        // Its spot stays where it is, and all of it is as much smaller.
        for (is, end, spot) in [(x, 200., 40.), (y, 100., 300.)] { assert!((is - (spot + (end - spot) * k)).abs() < 0.1, "{ms}: {is}") }
        assert!((h - w).abs() < 0.1 && (round - 10. * k).abs() < 0.1 && (line - 2. * k).abs() < 0.1, "{ms}: {k} {w} {h} {round} {line}");
    }
    let there = at(&mut r, 400);
    assert!(there.iter().zip([200., 100., 100., 100., 10., 2.]).all(|(a, b)| (a - b).abs() < 0.1), "{there:?}");
    assert!(!r.moving());
}
