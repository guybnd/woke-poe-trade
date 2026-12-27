//! The blocks, the chart and the picture under a real mouse.
use gpui::{Context, IntoElement, Modifiers, Render, RenderImage, TestAppContext, VisualTestContext, Window, div, point, prelude::*, px, size};
use std::{cell::RefCell, rc::Rc, sync::Arc};
use woke_ui::parts::blocks::{At, Bar, Block, PLAIN, blocks};
use woke_ui::parts::chart::{Chart, Hover, Line, chart};
use woke_ui::parts::{on, zoomable::zoomable};

#[derive(Default)]
struct Root { lit: Option<At>, part: Option<f32>, big: bool, read: Rc<RefCell<Vec<f64>>> }
impl Render for Root {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (a, b, c, read) = (cx.entity(), cx.entity(), cx.entity(), self.read.clone());
        let bar = |shares: &[f64]| Bar { label: "A".into(), title: None, blocks: shares.iter().map(|s| Block { share: *s, ink: PLAIN, under: None }).collect(), end: "1:00".into() };
        let line = vec![(0., 1.), (50., 3.), (100., 2.)];
        div().size_full().flex().flex_col()
            .child(div().debug_selector(|| "blocks".into()).w(px(188.)).child(blocks("b", &[bar(&[1., 1.]), bar(&[1.])], self.lit, on(move |at, _, cx| a.update(cx, |s, cx| { s.lit = at; cx.notify() })))))
            .child(div().debug_selector(|| "chart".into()).w(px(300.)).child(chart("c", Chart { lines: vec![Line::price(line.clone())], ..Default::default() },
                Some(Hover::points(self.part, on(move |p, _, cx| b.update(cx, |s, cx| { s.part = p; cx.notify() })), line, move |p| { read.borrow_mut().push(p.0); vec![] })))))
            .child(div().debug_selector(|| "picture".into()).size(px(100.)).child(zoomable("p", Arc::new(RenderImage::new(vec![image::Frame::new(image::RgbaImage::new(400, 300))])), self.big, on(move |big, _, cx| c.update(cx, |s, cx| { s.big = big; cx.notify() })), w, cx)))
    }
}
fn to(cx: &mut VisualTestContext, x: f32, y: f32) { cx.simulate_mouse_move(point(px(x), px(y)), None, Modifiers::default()); cx.run_until_parked() }

#[gpui::test]
fn they_say_what_the_mouse_does(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| Root::default());
    cx.simulate_resize(size(px(400.), px(400.)));
    cx.run_until_parked();
    // The bars are between a label of 21 and a time of 54, with 6 beside each: 101 wide.
    let top = f32::from(cx.debug_bounds("blocks").unwrap().origin.y);
    let mut lit = |x: f32, y: f32| { to(cx, x, y); root.read_with(cx, |r, _| r.lit) };
    let row = 7.;
    assert_eq!([lit(40., top + row), lit(100., top + row), lit(5., top + row)], [Some((0, 0)), Some((0, 1)), Some((0, 1))], "beside them the last one stays");
    let b = cx.debug_bounds("chart").unwrap();
    to(cx, f32::from(b.right()) - 8., f32::from(b.center().y));
    root.read_with(cx, |r, _| assert_eq!((r.lit, r.read.borrow().last().copied()), (None, Some(100.)), "left them all"));
    to(cx, f32::from(b.left()) + 1., f32::from(b.center().y));
    root.read_with(cx, |r, _| assert_eq!(r.read.borrow().last().copied(), Some(0.)));
    let p = cx.debug_bounds("picture").unwrap().center();
    to(cx, p.x.into(), p.y.into());
    root.read_with(cx, |r, _| assert_eq!(r.part, None));
    for big in [true, false] {
        cx.simulate_click(p, Modifiers::default());
        cx.run_until_parked();
        root.read_with(cx, |r, _| assert_eq!(r.big, big));
    }
}
#[gpui::test]
fn a_draw_with_nothing_in_it(cx: &mut TestAppContext) {
    struct Empty;
    impl Render for Empty { fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement { div().w(px(3.)).child(chart("c", Chart::default(), None)).child(chart("d", Chart { lines: vec![Line::price(vec![(1., 1.)])], ..Default::default() }, None)).child(blocks("b", &[], None, on(|_, _, _| ()))) } }
    let (_, cx) = cx.add_window_view(|_, _| Empty);
    cx.run_until_parked();
}
