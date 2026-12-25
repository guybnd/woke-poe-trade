//! The roll bar under a ticked row: this item's roll as a white tick, and a
//! handle at each end of what is searched.
use super::{Drag, Panel};
use gpui::{App, Bounds, Context, MouseButton, MouseDownEvent, Pixels, Window, canvas, div, prelude::*, px, relative};
use std::cell::Cell;
use std::rc::Rc;
use woke_price::look::slider::{self, End};
use woke_price::*;
use woke_ui::text_input::show_number;
use woke_ui::theme::*;

const OPEN: f64 = 4503599627370495.;

impl Panel {
    pub(crate) fn roll_bar(&self, f: &StatFilter, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let r = f.roll.as_ref()?;
        // Map numbers have no top: a placeholder stands in for it.
        let b = r.bounds.filter(|b| b.max > b.min && b.max.abs() < OPEN && b.min.abs() < OPEN)?;
        let id = f.id;
        let (lo, hi) = slider::handles(r, b);
        let catalysed = slider::only_catalysed(r).is_some();
        let ink = if catalysed { MAGIC } else { ACCENT };
        let dragged = match &self.drag { Some(Drag::Slide { row, end, .. }) if *row == id => Some(*end), _ => None };
        let panel = cx.entity();
        let track: Rc<Cell<Bounds<Pixels>>> = Rc::default();

        let press = |button: MouseButton, grabbed: Option<End>| {
            let (track, roll, panel) = (track.clone(), r.clone(), panel.clone());
            move |e: &MouseDownEvent, _: &mut Window, cx: &mut App| {
                let t = track.get();
                let k = f64::from((e.position.x - t.left()) / t.size.width).clamp(0., 1.);
                let end = grabbed.unwrap_or(if button == MouseButton::Right { End::Max } else { slider::click_end(k, &roll, b) });
                panel.update(cx, |this, cx| {
                    this.drag = Some(Drag::Slide { row: id, end, track: t, moved: grabbed.is_none() });
                    // A grabbed handle waits for the mouse to move.
                    if grabbed.is_none() { this.slide(id, end, k, cx) }
                    cx.notify();
                });
                cx.stop_propagation();
            }
        };
        let bound = |v: f64, within: bool| div().flex_none().min_w(px(18.)).semibold().text_color(if within { FG } else { DIM }).child(show_number(v));
        let handle = |end: End, k: f64, set: bool| {
            div().absolute().top(px(-4.)).bottom(px(-4.)).left(relative(k as f32)).ml(px(-4.)).w(px(7.)).rounded(px(2.))
                .bg(c(0x211a12)).border_1().border_color(GOLD).cursor_ew_resize().when(!set, |d| d.opacity(0.45))
                .hover(|s| s.border_color(GOLD_HI))
                .on_mouse_down(MouseButton::Left, press(MouseButton::Left, Some(end)))
        };
        let popup = dragged.and_then(|end| {
            let (k, v) = match end { End::Min => (lo, r.min?), End::Max => (hi, r.max?) };
            Some(div().absolute().bottom(px(16.)).left(relative(k as f32)).ml(px(-15.)).min_w(px(30.)).px(px(4.)).rounded(px(2.))
                .bg(ACCENT).text_color(c(0x1a1209)).text_center().semibold().child(show_number(v)))
        });
        Some(div().flex().flex_1().min_w(px(96.)).items_center().gap(px(6.)).pt(px(2.)).pb(px(6.)).mt(px(-2.)).mb(px(-6.)).num(XS).cursor(woke_ui::cursors::ROW)
            .on_mouse_down(MouseButton::Left, press(MouseButton::Left, None))
            .on_mouse_down(MouseButton::Right, press(MouseButton::Right, None))
            .child(bound(b.min, r.min.is_none_or(|m| m <= b.min)))
            .child(div().relative().children(woke_ui::places::spot(move || format!("slider-{}", id.0))).flex_1().min_w_0().h(px(10.)).rounded(px(2.)).bg(c(0x211a12)).border_1().border_color(LINE)
                .child(canvas({ let track = track.clone(); move |b, _, _| track.set(b) }, |_, _, _, _| ()).absolute().size_full())
                .children(slider::catalyst_bands(b, r.plain).into_iter().map(|(from, to)|
                    div().absolute().top_0().bottom_0().left(relative(from as f32)).w(relative((to - from) as f32)).bg(ca(0x8888ff, 0.2))))
                .when(r.min.is_some() || r.max.is_some(), |d| d.child(
                    div().absolute().top_0().bottom_0().left(relative(lo as f32)).w(relative((hi - lo).max(0.) as f32)).min_w(px(2.))
                        .bg(gpui::Rgba { a: 0.32, ..ink })
                        .when(r.min.is_some(), |d| d.border_l_2()).when(r.max.is_some(), |d| d.border_r_2()).border_color(ink)))
                .child(div().absolute().top(px(-3.)).bottom(px(-3.)).left(relative(slider::tick(r, b) as f32)).ml(px(-1.)).w(px(2.)).rounded(px(1.)).bg(FG))
                .child(handle(End::Min, lo, r.min.is_some()))
                .child(handle(End::Max, hi, r.max.is_some()))
                .children(popup))
            .child(bound(b.max, r.max.is_none_or(|m| m >= b.max)).text_right())
            .into_any_element())
    }
}
