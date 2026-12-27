//! The strip under a real mouse.
use gpui::{Context, IntoElement, Modifiers, Render, TestAppContext, Window, div, point, prelude::*, px, size};
use std::{cell::RefCell, rc::Rc, time::Duration};
use woke_ui::parts::{look::ACCENT, on, strip::{Fill, Part, strip}};

struct Root(Rc<RefCell<Vec<usize>>>);
impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let heard = self.0.clone();
        let part = |long, opens| Part { long, fill: if opens { Fill::Full(ACCENT) } else { Fill::Ticks }, tip: "words".into(), opens };
        div().size_full().child(div().w(px(202.)).child(strip("s", vec![part(1., true), part(1., false), part(2., true)], vec![], Some(2), Some(on(move |i, _, _| heard.borrow_mut().push(i))))))
    }
}
#[gpui::test]
fn a_click_picks_the_part_under_it_and_hover_says_what_it_is(cx: &mut TestAppContext) {
    let heard = Rc::new(RefCell::new(vec![]));
    let kept = heard.clone();
    let (_, cx) = cx.add_window_view(|_, _| Root(kept));
    cx.simulate_resize(size(px(400.), px(200.)));
    cx.run_until_parked();
    for x in [10., 75., 150., 300.] { cx.simulate_click(point(px(x), px(9.)), Modifiers::default()) }
    assert_eq!(*heard.borrow(), [0, 2], "the one between can't be picked");
    assert!(cx.debug_bounds("tip").is_none());
    cx.simulate_mouse_move(point(px(76.), px(9.)), None, Modifiers::default());
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    assert!(cx.debug_bounds("tip").is_some());
}
