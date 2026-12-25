//! `gpui::spare::let_go`: the room of a big screen goes back, what is shown stays, and the
//! next big screen is drawn as before.
use gpui::{Context, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, TestAppContext, Window, div, px, rgb};

struct Rows { many: bool, clicks: usize }
impl Render for Rows {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(div().id("top").debug_selector(|| "top".into()).h(px(20.)).w(px(50.)).bg(rgb(0x112233)).on_click(cx.listener(|this, _, _, _| this.clicks += 1)))
            .children((0..if self.many { 3000 } else { 0 }).map(|i| div().id(i).debug_selector(move || format!("row {i}")).absolute().top(px(30. + (i % 90) as f32 * 4.)).left(px((i / 90) as f32 * 9.)).h(px(3.)).w(px(8.)).bg(rgb(i as u32))))
    }
}

#[gpui::test]
fn a_big_screens_room_goes_back(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Rows { many: true, clicks: 0 });
    let room = |cx: &mut gpui::VisualTestContext| cx.update(|w, _| w.spare_room());
    let last = cx.debug_bounds("row 2999").expect("drawn");
    let small = |cx: &mut gpui::VisualTestContext| { view.update(cx, |v, cx| { v.many = false; cx.notify() }); cx.run_until_parked(); };
    small(cx);
    assert!(room(cx) > 6000, "the lists kept their size: {}", room(cx));
    // The app calls it outside of a window's own turn.
    cx.cx.update(gpui::spare::let_go);
    assert!(room(cx) < 50, "still room for {}", room(cx));

    // What stands on the screen still hears the mouse, with no frame in between.
    let top = cx.debug_bounds("top").expect("still there").center();
    cx.simulate_click(top, Default::default());
    assert_eq!(view.read_with(cx, |v, _| v.clicks), 1);

    // The same again, as often as you like.
    for _ in 0..3 {
        view.update(cx, |v, cx| { v.many = true; cx.notify() });
        cx.run_until_parked();
        assert_eq!(cx.debug_bounds("row 2999"), Some(last));
        small(cx);
        cx.cx.update(gpui::spare::let_go);
        assert!(room(cx) < 50);
    }
}
