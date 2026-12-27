//! The bar of what scrolls in a tool's window: when it's there, and that it never comes and goes by itself.
use gpui::{Bounds, Context, Entity, IntoElement, Modifiers, MouseButton, Pixels, Render, ScrollHandle, TestAppContext, VisualTestContext, Window, canvas, div, point, prelude::*, px, size};
use std::{cell::{Cell, RefCell}, rc::Rc};

type High = Rc<dyn Fn(Pixels) -> f32>;
struct Root {
    scroll: ScrollHandle,
    /** How high its content is in this width. */ high: Option<High>,
    /** The width it was given in the last frame, as a pile of drops takes it. */ width: Rc<Cell<Pixels>>,
    over: bool,
    pad: f32,
    /** How big, and how far from the corner. */ zoom: (f32, f32),
    beside: Rc<Cell<bool>>,
    frames: Rc<RefCell<Vec<bool>>>,
}
impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.frames.borrow_mut().push(self.scroll.bar_room() > px(0.));
        let (width, beside) = (self.width.clone(), self.beside.clone());
        let list = div().id("list").size_full().overflow_y_scroll().track_scroll(&self.scroll).p(px(self.pad))
            .when(self.over, |d| d.child(div().absolute().top_0().left_0().size_full()))
            .children(self.high.as_ref().map(|h| div().w_full().h(px(h(self.width.get()))).child(canvas(move |b: Bounds<Pixels>, _, _| width.set(b.size.width), |_, _, _, _| ()).size_full())));
        woke_ui::look::panel(self.zoom.0, div().size_full().p(px(self.zoom.1)).child(div().relative().size_full().child(list).child(div().id("menu").absolute().top_0().left_0().size(px(20.)).on_mouse_down_out(move |_, _, _| beside.set(true)))))
    }
}
fn start(cx: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = cx.add_window_view(|_, _| Root { scroll: ScrollHandle::new(), high: None, width: Rc::new(Cell::new(px(200.))), over: false, pad: 0., zoom: (1., 0.), beside: Rc::default(), frames: Rc::default() });
    cx.simulate_resize(size(px(200.), px(100.)));
    (root, cx)
}
/// How often the bar came or went in 40 frames, and whether it's there at last.
fn frames(root: &Entity<Root>, cx: &mut VisualTestContext, high: Option<High>) -> (usize, bool) {
    root.update(cx, |r, _| { r.high = high; r.frames.borrow_mut().clear() });
    for _ in 0..40 { root.update(cx, |_, cx| cx.notify()); cx.run_until_parked() }
    root.read_with(cx, |r, _| { let f = r.frames.borrow(); (f.windows(2).filter(|f| f[0] != f[1]).count(), *f.last().unwrap()) })
}

#[gpui::test]
fn it_never_comes_and_goes(cx: &mut TestAppContext) {
    let (root, cx) = start(cx);
    let narrow = px(190.);
    assert_eq!(frames(&root, cx, Some(Rc::new(|_| 90.))), (0, false));
    assert_eq!(frames(&root, cx, Some(Rc::new(|_| 150.))), (1, true));
    assert_eq!(frames(&root, cx, Some(Rc::new(|_| 90.))), (1, false), "less in it");
    // It fits beside a bar and not without one: the room stays.
    let (changed, there) = frames(&root, cx, Some(Rc::new(move |w| if w < narrow { 95. } else { 120. })));
    assert!(changed <= 3 && there, "{changed}");
    assert_eq!(frames(&root, cx, Some(Rc::new(|_| 80.))), (1, false), "less in it after all");
    // Another height each time, as a pile that is thrown anew.
    let n = Cell::new(0.);
    let (changed, there) = frames(&root, cx, Some(Rc::new(move |w| { n.set(n.get() + 0.3); if w < narrow { 60. + n.get() } else { 120. + n.get() } })));
    assert!(changed <= 7 && there, "{changed}");
    // The box is another: it is tried again.
    cx.simulate_resize(size(px(200.), px(140.)));
    assert!(!frames(&root, cx, Some(Rc::new(|_| 90.))).1);
}
#[gpui::test]
fn nothing_in_it_is_nothing_to_scroll(cx: &mut TestAppContext) {
    let (root, cx) = start(cx);
    root.update(cx, |r, _| r.pad = 6.);
    assert_eq!(frames(&root, cx, None), (0, false));
    // What lies over all of it, a mark or a line to drag, doesn't count.
    root.update(cx, |r, _| r.over = true);
    assert_eq!(frames(&root, cx, None), (0, false));
    assert_eq!(frames(&root, cx, Some(Rc::new(|_| 60.))), (0, false));
    // Nor where pixels don't add up, at another size.
    root.update(cx, |r, _| r.pad = 10.);
    for zoom in [1.25, 1.35, 1.5] { for at in 0..12 {
        root.update(cx, |r, _| r.zoom = (zoom, at as f32 * 0.37));
        assert_eq!(frames(&root, cx, Some(Rc::new(|_| 20.))), (0, false), "at {zoom}, {at}");
    } }
    root.update(cx, |r, _| (r.zoom, r.pad) = ((1., 0.), 6.));
    // A child as big as the box does, with room round it.
    root.update(cx, |r, _| r.over = false);
    assert_eq!(frames(&root, cx, Some(Rc::new(|_| 100.))), (1, true));
}
#[gpui::test]
fn a_press_on_it_is_beside_a_menu(cx: &mut TestAppContext) {
    let (root, cx) = start(cx);
    frames(&root, cx, Some(Rc::new(|_| 400.)));
    let at = point(px(196.), px(80.));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    assert!(root.read_with(cx, |r, _| r.scroll.offset().y) < px(-100.), "it came to the mouse");
    assert!(root.read_with(cx, |r, _| r.beside.get()), "a menu that is open hears of it, and shuts");
}
/// A part that isn't a tool's window, with a list too long for it: `look` says which bars it has.
struct Part { scroll: ScrollHandle, look: fn(gpui::AnyElement) -> gpui::AnyElement }
impl Render for Part {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        (self.look)(div().id("list").size_full().overflow_y_scroll().track_scroll(&self.scroll).child(div().h(px(500.))).into_any_element())
    }
}
#[gpui::test]
fn what_is_no_window_has_one_too(cx: &mut TestAppContext) {
    let looks: [(fn(gpui::AnyElement) -> gpui::AnyElement, bool); 4] = [
        (|c| c, false),
        (|c| woke_ui::look::window(1., woke_ui::look::barred(c)).into_any_element(), true),
        // A menu, put off till all else is drawn.
        (|c| gpui::deferred(div().size_full().child(woke_ui::look::dented(c))).into_any_element(), true),
        // Its own bar, not the window's round it.
        (|c| woke_ui::look::barred(gpui::deferred(div().size_full().child(woke_ui::look::dented(c)))).into_any_element(), true),
    ];
    for (n, (look, there)) in looks.into_iter().enumerate() {
        let (part, cx) = cx.add_window_view(|_, _| Part { scroll: ScrollHandle::new(), look });
        cx.simulate_resize(size(px(200.), px(100.)));
        for _ in 0..3 { part.update(cx, |_, cx| cx.notify()); cx.run_until_parked() }
        assert_eq!(part.read_with(cx, |p, _| p.scroll.bar_room()), px(if there { 14. } else { 0. }), "look {n}");
        if there {
            let at = point(px(196.), px(80.));
            cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
            cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
            assert!(part.read_with(cx, |p, _| p.scroll.offset().y) < px(-100.), "look {n}: it came to the mouse");
        }
    }
}
