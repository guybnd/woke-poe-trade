//! The colour picker: shade and hue to drag, and the colour as #rrggbb. A drag
//! shows at once and is saved when it rests, so nothing is built anew for
//! every step of it.
use crate::places::Placed as _;
use super::bits::Spot;
use super::drag::part;
use super::popup::Popups;
use super::On;
use super::look::*;
use gpui::{App, Bounds, ClickEvent, Context, DispatchPhase, Entity, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Rgba, Subscription, Window, canvas, div, linear_color_stop, linear_gradient, prelude::*, px, relative};
use std::time::Duration;
use crate::text_input::{Field, FieldEvent, well};

/// Red, green and blue, 0 to 255.
pub type Colour = [f64; 3];
const REST: Duration = Duration::from_millis(300);
const SIZE: (f32, f32) = (220., 130.);

/// Red, green, blue (0 to 255) as hue, how full and how bright (0 to 1).
pub fn hsv([r, g, b]: [f64; 3]) -> [f64; 3] {
    let (r, g, b) = (r / 255., g / 255., b / 255.);
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let d = hi - lo;
    let h = if d == 0. { 0. } else if hi == r { ((g - b) / d).rem_euclid(6.) } else if hi == g { (b - r) / d + 2. } else { (r - g) / d + 4. };
    [h / 6., if hi == 0. { 0. } else { d / hi }, hi]
}
pub fn rgb([h, s, v]: [f64; 3]) -> [f64; 3] {
    let f = |n: f64| { let k = (n + h * 6.) % 6.; ((v - v * s * k.min(4. - k).clamp(0., 1.)) * 255.).round() };
    [f(5.), f(3.), f(1.)]
}
pub fn hex(c: [f64; 3]) -> String { format!("#{:02x}{:02x}{:02x}", c[0] as u8, c[1] as u8, c[2] as u8) }
/// Its place filled with that very colour, whatever colours the window wears. `other`: a round one, half of each.
pub fn swatch(ink: Rgba, other: Option<Rgba>) -> impl IntoElement {
    canvas(|_, _, _| (), move |b, _, w, _| w.plain(|w| {
        let Some(other) = other else { return w.paint_quad(gpui::fill(b, ink)) };
        let (r, half) = (b.size.width / 2., gpui::size(b.size.width / 2., b.size.height));
        w.paint_quad(gpui::fill(Bounds { origin: b.origin, size: half }, ink).corner_radii(gpui::Corners { top_left: r, bottom_left: r, ..Default::default() }));
        w.paint_quad(gpui::fill(Bounds { origin: b.origin + gpui::point(r, px(0.)), size: half }, other).corner_radii(gpui::Corners { top_right: r, bottom_right: r, ..Default::default() }));
    })).size_full()
}
pub fn from_hex(t: &str) -> Option<[f64; 3]> {
    let t = t.trim().trim_start_matches('#');
    if t.len() != 6 || !t.is_ascii() { return None }
    let n = u32::from_str_radix(t, 16).ok()?;
    Some([(n >> 16) as f64, (n >> 8 & 255) as f64, (n & 255) as f64])
}
fn ink(c: [f64; 3]) -> Rgba { Rgba { r: (c[0] / 255.) as f32, g: (c[1] / 255.) as f32, b: (c[2] / 255.) as f32, a: 1. } }

#[derive(Clone, Copy, PartialEq)]
enum Grip { Shade, Hue }
pub struct Picker {
    now: [f64; 3],
    field: Entity<Field>,
    held: Option<Grip>,
    moved: On<Colour>,
    done: On<Colour>,
    beat: usize,
    waits: bool,
    _heard: Subscription,
}
impl Picker {
    fn new(now: Colour, moved: On<Colour>, done: On<Colour>, window: &mut Window, cx: &mut Context<Picker>) -> Picker {
        let field = cx.new(|cx| { let mut f = Field::new("#rrggbb", window, cx); f.set(hex(now), cx); f });
        let heard = cx.subscribe_in(&field, window, |this, field, e: &FieldEvent, w, cx| match e {
            FieldEvent::Changed => if let Some(c) = from_hex(field.read(cx).text()) { this.now = hsv(c); this.change(w, cx) },
            FieldEvent::Submit | FieldEvent::Blur => this.save(w, cx),
            FieldEvent::Focus | FieldEvent::Step(_) | FieldEvent::Rest => {}
        });
        Picker { now: hsv(now), field, held: None, moved, done, beat: 0, waits: false, _heard: heard }
    }
    fn colour(&self) -> Colour { rgb(self.now) }
    fn change(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.beat += 1;
        self.waits = true;
        let (mine, me) = (self.beat, cx.entity());
        // Holds on to itself: closing the picker mustn't lose the colour.
        window.spawn(cx, async move |cx| {
            cx.background_executor().timer(REST).await;
            let _ = cx.update(|w, cx| me.update(cx, |this, cx| if this.beat == mine { this.save(w, cx) }));
        }).detach();
        (self.moved.clone())(self.colour(), window, cx);
        cx.notify();
    }
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.waits) { return }
        let (done, c) = (self.done.clone(), self.colour());
        window.defer(cx, move |w, cx| done(c, w, cx));
    }
    fn drag(&mut self, at: Point<Pixels>, b: Bounds<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let (x, y) = (part(b, at.x), f64::from((at.y - b.top()) / b.size.height).clamp(0., 1.));
        match self.held { Some(Grip::Shade) => { self.now[1] = x; self.now[2] = 1. - y } Some(Grip::Hue) => self.now[0] = x.min(0.9999), None => return }
        let text = hex(rgb(self.now));
        self.field.update(cx, |f, cx| f.set(text, cx));
        self.change(window, cx);
    }
    fn follow(grip: Grip, cx: &Context<Self>) -> impl IntoElement + use<> {
        let me = cx.entity();
        canvas(|_, _, _| (), move |b, _, window, cx| {
            if me.read(cx).held != Some(grip) { return }
            let m = me.clone();
            window.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| if phase == DispatchPhase::Capture { m.update(cx, |this, cx| this.drag(e.position, b, w, cx)); cx.stop_propagation() });
            window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| if phase == DispatchPhase::Capture { me.update(cx, |this, cx| { this.held = None; cx.notify() }) });
        }).absolute().top_0().left_0().size_full()
    }
}
impl Render for Picker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let [h, s, v] = self.now;
        let press = |grip: Grip, spot: Spot| cx.listener(move |this, e: &MouseDownEvent, w, cx| { this.held = Some(grip); this.drag(e.position, spot.get(), w, cx); cx.stop_propagation() });
        let (shade, hue) = (Spot::default(), Spot::default());
        let full = ink(rgb([h, 1., 1.]));
        let ring = |size: f32| div().absolute().size(px(size)).rounded_full().border_2().border_color(c(0xffffff)).shadow(vec![shadow(0., 0., 0., 1., c(0), false)]);
        let focused = self.field.read(cx).is_focused(window);
        div().w(px(SIZE.0 + 18.)).p(px(8.)).flex().flex_col().gap(px(8.)).bg(BEVEL).border_1().border_color(FRAME).rounded(px(2.)).shadow(vec![shadow(0., 8., 22., 0., ca(0, 0.7), false)])
            .child(div().placed("shade").relative().w(px(SIZE.0)).h(px(SIZE.1)).cursor(crate::cursors::ROW).bg(full).child(shade.mark())
                .child(div().absolute().size_full().bg(linear_gradient(90., linear_color_stop(c(0xffffff), 0.), linear_color_stop(ca(0xffffff, 0.), 1.))))
                .child(div().absolute().size_full().bg(linear_gradient(180., linear_color_stop(ca(0, 0.), 0.), linear_color_stop(c(0), 1.))))
                .child(ring(12.).left(relative(s as f32)).top(relative(1. - v as f32)).ml(px(-6.)).mt(px(-6.)))
                .on_mouse_down(MouseButton::Left, press(Grip::Shade, shade)).child(Self::follow(Grip::Shade, cx)))
            .child(div().placed("hue").relative().w(px(SIZE.0)).h(px(12.)).cursor(crate::cursors::ROW).child(hue.mark())
                .child(div().absolute().size_full().flex().children((0..6).map(|i| { let at = |n: i32| ink(rgb([f64::from(n) / 6., 1., 1.])); div().flex_1().h_full().bg(linear_gradient(90., linear_color_stop(at(i), 0.), linear_color_stop(at(i + 1), 1.))) })))
                .child(ring(14.).left(relative(h as f32)).top(px(-1.)).ml(px(-7.)))
                .on_mouse_down(MouseButton::Left, press(Grip::Hue, hue)).child(Self::follow(Grip::Hue, cx)))
            .child(div().flex().items_center().gap(px(8.)).child(div().size(px(22.)).border_1().border_color(LINE_STRONG).bg(ink(rgb(self.now))))
                .child(well(focused).flex().items_center().h(crate::look::tall(24.)).w(px(92.)).px(px(6.)).child(self.field.clone())))
    }
}
/// Opens the picker under `spot`. `moved` as it's dragged, `done` once it rests.
pub fn opens(spot: &Spot, popups: &Entity<Popups>, id: String, now: Colour, moved: On<Colour>, done: On<Colour>) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let (spot, popups) = (spot.clone(), popups.clone());
    move |_, window, cx| {
        cx.stop_propagation();
        let picker = cx.new(|cx| Picker::new(now, moved.clone(), done.clone(), window, cx));
        popups.update(cx, |p, cx| p.toggle(id.clone(), spot.under(), cx, move |_, _| picker.clone().into_any_element()));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn there_and_back() {
        for c in [[0., 0., 0.], [255., 255., 255.], [170., 158., 130.], [224., 69., 58.], [27., 162., 155.], [136., 136., 255.], [240., 122., 200.]] { assert_eq!(rgb(hsv(c)), c) }
        assert_eq!(hex([10., 255., 0.]), "#0aff00");
        assert_eq!(from_hex("#0AFF00"), Some([10., 255., 0.]));
        assert_eq!(from_hex("#0AFF0"), None);
    }
}
