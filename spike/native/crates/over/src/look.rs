//! What every mark is drawn with: today's panel, prices with their coin.
use gpui::{AnyView, App, Bounds, BoxShadow, Canvas, Div, ElementId, Img, PathBuilder, RenderImage, Pixels, Rgba, SharedString, Stateful, Window, canvas, div, point, prelude::*, px, size};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, LazyLock};
use woke_net::prices::units::{Rates, group_amount};
use woke_ui::theme::*;
use woke_ui::widgets::{picture, tip};

/// theme.css --w-corrupt.
pub const CORRUPT: Rgba = c(0xc58bd6);
/// theme.css --w-panel: a little of the game shows through.
pub const PANEL: Rgba = ca(0x0a0806, 0.96);
/// How tall a line of text is, as a share of its size.
pub const LINE_HEIGHT: f32 = 1.5;

pub fn faded(c: Rgba, a: f32) -> Rgba { Rgba { a: c.a * a, ..c } }

/// theme.css --w-shadow.
pub fn panel_shadow() -> Vec<BoxShadow> { vec![shadow(0., 10., 30., 0., ca(0, 0.55), false)] }
pub fn panel() -> Div {
    div().bg(PANEL).border_1().border_color(LINE_STRONG).rounded(px(2.)).shadow(panel_shadow())
        .body(MD).line_height(MD * LINE_HEIGHT).text_color(FG).whitespace_nowrap()
}

pub fn coin(unit: &str, poe2: bool) -> &'static str {
    match (unit, poe2) {
        ("div", false) => "divine.png",
        ("div", true) => "poe2/divine.png",
        ("ex", false) => "exa.png",
        ("ex", true) => "poe2/exa.png",
        (_, false) => "chaos.png",
        (_, true) => "poe2/chaos.png",
    }
}
/// A price as today's WPrice: the number, then its coin.
pub fn price(rates: &Rates, chaos: Option<f64>, size: Pixels, poe2: bool) -> Div {
    let row = div().flex().flex_none().items_center().gap(px(3.)).num(size);
    let Some(chaos) = chaos else { return row.child(div().text_color(FAINT).child("—")) };
    let text = rates.price(chaos);
    let (n, unit) = text.rsplit_once(' ').unwrap_or((&text, "c"));
    row.child(group_amount(n)).child(picture(coin(unit, poe2), 16.))
}
/// A gain or loss with a small coin in the text.
pub fn signed(rates: &Rates, n: f64, size: Pixels, poe2: bool) -> Div {
    let text = woke_net::prices::gems::signed(n, |v| rates.price(v));
    let (n, unit) = text.rsplit_once(' ').unwrap_or((&text, "c"));
    div().flex().flex_none().items_center().gap(px(1.)).num(size).child(n.to_owned()).child(picture(coin(unit, poe2), 12.))
}
/// Fontin's small caps have no bold: Chromium thickens the plain letters, here they're drawn twice.
pub fn heavy(text: &'static str) -> Div {
    div().relative().label(MD).child(text).child(div().absolute().top_0().left(px(0.45)).child(text))
}

/// What shows an item's tooltip.
pub type ItemTip = Rc<dyn Fn(&mut Window, &mut App) -> AnyView>;
/// The tooltips of the marks. Only with the overlay open: else the game has the mouse.
#[derive(Clone, Copy)]
pub struct Tips<'a> { pub open: bool, pub item: &'a dyn Fn(&str) -> Option<ItemTip> }
impl Tips<'_> {
    pub fn words(&self, of: Div, id: impl Into<ElementId>, text: impl Into<SharedString>) -> Stateful<Div> {
        let (text, id) = (text.into(), id.into());
        of.id(id).when(self.open, |d| {
            let show = tip(text.clone());
            d.tooltip(move |w, cx| { woke_ui::places::say(|| format!("marks tooltip {text:?}")); show(w, cx) })
        })
    }
    pub fn item(&self, of: Div, id: impl Into<ElementId>, name: &str) -> Stateful<Div> {
        let show = self.open.then(|| (self.item)(name)).flatten();
        let name = SharedString::from(name.to_owned());
        of.id(id).when_some(show, |d, show| d.tooltip(move |w, cx| { woke_ui::places::say(|| format!("marks tooltip {name:?}")); show(w, cx) }))
    }
}

/// Where the marks are drawn this time, with their shadows.
#[derive(Clone, Default)]
pub struct Places(pub Rc<RefCell<Vec<Bounds<Pixels>>>>);
/// What a panel's shadow darkens around it: sides and top, foot.
const SHADOW: (f32, f32) = (30., 40.);
impl Places {
    /// Goes in a mark as its child: notes where that ends up.
    pub fn note(&self) -> Canvas<()> { self.note_with(SHADOW.0, SHADOW.1) }
    pub fn note_with(&self, side: f32, foot: f32) -> Canvas<()> {
        let to = self.0.clone();
        canvas(move |b, _, _| to.borrow_mut().push(Bounds { origin: b.origin - point(px(side), px(side)), size: b.size + size(px(2. * side), px(side + foot)) }), |_, _, _, _| {}).absolute().top_0().left_0().size_full()
    }
}

/// The stars on what's best.
pub const STAR: Rgba = c(0xffd76a);
/// A line `out` outside its parent, `wide` across, round corners from `r`.
pub fn ring(out: f32, wide: f32, colour: Rgba, r: f32) -> Div {
    div().absolute().top(px(-out)).left(px(-out)).right(px(-out)).bottom(px(-out)).border(px(wide)).border_color(colour).rounded(px(r + out))
}
/// A CSS glow round a see-through box: a shadow here would show inside it too.
/// `border`: the parent's own, which its children start within.
pub fn glow(colour: Rgba, strength: f32, blur: f32, spread: f32, r: f32, border: f32) -> Vec<Div> {
    let soft = blur / 2. * std::f32::consts::SQRT_2;
    (0..(blur + spread) as i32).map(|i| {
        let x = (i as f32 + 0.5 - spread) / soft;
        // 1 - erf(x), near enough.
        let t = 1. / (1. + 0.47047 * x.abs());
        let tail = t * (0.3480242 + t * (-0.0958798 + t * 0.7478556)) * (-x * x).exp();
        let a = strength * if x < 0. { 2. - tail } else { tail } / 2.;
        ring(border + i as f32 + 1., 1., Rgba { a, ..colour }, r - border)
    }).collect()
}
/// From its top left to its bottom right corner, as wide as today's slash.
pub fn slash(colour: Rgba) -> Canvas<()> {
    canvas(|_, _, _| {}, move |b, _, window, _| {
        let (w, h) = (b.size.width.as_f32(), b.size.height.as_f32());
        let mut p = PathBuilder::stroke(px(0.05 * 2. * w * h / w.hypot(h).max(1.)));
        p.move_to(b.origin - point(px(w * 0.1), px(h * 0.1)));
        p.line_to(b.bottom_right() + point(px(w * 0.1), px(h * 0.1)));
        if let Ok(p) = p.build() { window.paint_path(p, colour) }
    }).absolute().top_0().left_0().size_full()
}
/// The bronze circle under the best rune's star: lit from its top left.
pub fn star_ground() -> Img {
    static ROUND: LazyLock<Arc<RenderImage>> = LazyLock::new(|| {
        const N: u32 = 80;
        let mix = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t);
        let mut img = image::RgbaImage::new(N, N);
        for (x, y, p) in img.enumerate_pixels_mut() {
            // In parts of today's 20 px, whose line is 1.
            let (x, y) = ((x as f32 + 0.5) / 4., (y as f32 + 0.5) / 4.);
            let out = (x - 10.).hypot(y - 10.);
            // To the farthest corner of what's inside the line.
            let (cx, cy) = (1. + 18. * 0.35, 1. + 18. * 0.3);
            let t = ((x - cx).hypot(y - cy) / (18. * 0.65f32).hypot(18. * 0.7)).min(1.);
            let c = mix(mix([168., 116., 58.], [92., 58., 23.], t), [201., 154., 91.], ((out - 9.) * 4. + 0.5).clamp(0., 1.));
            *p = image::Rgba([c[2] as u8, c[1] as u8, c[0] as u8, (((10. - out) * 4. + 0.5).clamp(0., 1.) * 255.) as u8]);
        }
        Arc::new(RenderImage::new(vec![image::Frame::new(img)]))
    });
    gpui::img(ROUND.clone())
}
/// A line of text this size, at the player's text size.
pub fn high(size: Pixels) -> Pixels { woke_ui::look::tall((size * LINE_HEIGHT).as_f32()) }
