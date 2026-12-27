//! The mouse as what it holds: its own cursor for each picture, over all of the window, and nothing drawn as it moves.
use gpui::{Context, CursorStyle, IntoElement, Modifiers, Render, RenderImage, TestAppContext, Window, div, point, prelude::*, px, size};
use std::sync::Arc;
use woke_ui::cursors::{draw, hold, lens_with_ctrl, which};

const HELD: CursorStyle = CursorStyle::ResizeRight;
fn picture(w: u32, h: u32, blue_first: [u8; 4]) -> Arc<RenderImage> { Arc::new(RenderImage::new(vec![image::Frame::new(image::RgbaImage::from_pixel(w, h, image::Rgba(blue_first)))])) }

struct Page { held: Option<(&'static str, Arc<RenderImage>)>, drawn: usize }
impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.drawn += 1;
        div().size_full().child(div().id("a").size(px(100.)).cursor_pointer().child(lens_with_ctrl())).children(self.held.as_ref().and_then(|(name, p)| hold(name, p)))
    }
}

#[gpui::test]
fn what_is_held_is_the_mouse(cx: &mut TestAppContext) {
    cx.update(|cx| woke_ui::init("nowhere".as_ref(), cx));
    let (page, cx) = cx.add_window_view(|_, _| Page { held: None, drawn: 0 });
    cx.simulate_resize(size(px(300.), px(300.)));
    cx.simulate_hover();
    let (none, ctrl) = (Modifiers::none(), Modifiers { control: true, ..Default::default() });
    cx.simulate_mouse_move(point(px(50.), px(50.)), None, none);
    assert_eq!((cx.cursor_style(), which(HELD)), (CursorStyle::PointingHand, 0));
    let take = |cx: &mut gpui::VisualTestContext, held| { page.update(cx, |p, cx| { p.held = held; cx.notify() }); cx.run_until_parked(); (cx.cursor_style(), which(HELD)) };
    let (red, blue) = (picture(64, 64, [0, 0, 255, 255]), picture(64, 64, [255, 0, 0, 255]));
    let (style, chaos) = take(cx, Some(("chaos", red.clone())));
    assert_eq!(style, HELD, "at once, with the mouse still");
    let p = draw(HELD, 1.).unwrap();
    assert_eq!((p.side, p.hot, &p.rgba[..4]), (64, (32, 32), &[255, 0, 0, 255][..]));
    assert_eq!(draw(HELD, 1.5).unwrap().side, 96);
    // Over all of it, moving, with Ctrl too, and not one drawing for it once the button's own line is off.
    cx.simulate_mouse_move(point(px(120.), px(120.)), None, none);
    cx.run_until_parked();
    let before = page.read_with(cx, |p, _| p.drawn);
    for i in 0..40 { cx.simulate_mouse_move(point(px(120. + 4. * i as f32), px(280. - 3. * i as f32)), None, if i % 2 == 0 { none } else { ctrl }); assert_eq!(cx.cursor_style(), HELD) }
    cx.run_until_parked();
    assert_eq!(page.read_with(cx, |p, _| p.drawn), before);
    let take = |cx: &mut gpui::VisualTestContext, held| { page.update(cx, |p, cx| { p.held = held; cx.notify() }); cx.run_until_parked(); (cx.cursor_style(), which(HELD)) };
    let (style, divine) = take(cx, Some(("divine", blue)));
    assert_eq!((style, divine != chaos), (HELD, true), "another orb is another cursor");
    assert_eq!(draw(HELD, 1.).unwrap().rgba[..4], [0, 0, 255, 255]);
    assert_eq!(take(cx, Some(("chaos", red))), (HELD, chaos), "the same one again is the one made before");
    // Taller than wide: in the middle, see-through beside it.
    take(cx, Some(("tall", picture(32, 64, [0, 0, 255, 255]))));
    let p = draw(HELD, 1.).unwrap();
    assert_eq!((p.side, p.rgba[3], p.rgba[(32 * 64 + 32) * 4 + 3]), (64, 0, 255));
    // Too big for a cursor: the window draws it itself.
    assert!(take(cx, Some(("big", picture(200, 200, [0, 0, 255, 255])))).0 != HELD);
    assert!(take(cx, None).0 != HELD, "put down");
    cx.simulate_mouse_move(point(px(50.), px(50.)), None, none);
    assert_eq!(cx.cursor_style(), CursorStyle::PointingHand);
}
