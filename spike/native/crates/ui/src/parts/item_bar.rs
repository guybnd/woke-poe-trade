//! The game's own bars of an item, as its tooltip has them: the one its name stands on, and the line between two sections.
//! `kind`: whose pictures, "rare", "currency", "quest", "relic". Without one, or where the game has no such picture, it's
//! drawn in `edge`, the colour of the item's edge.
use gpui::{AnyElement, Bounds, Pixels, RenderImage, Rgba, Window, canvas, fill, linear_color_stop, linear_gradient, prelude::*, px};
use std::sync::Arc;
use crate::art;

fn picture(poe2: bool, name: String) -> Option<Arc<RenderImage>> { art::image(&format!("item-frame/{}{name}.png", if poe2 { "poe2/" } else { "" })) }
fn soft(ink: Rgba, a: f32) -> Rgba { Rgba { a, ..ink } }

/// Fills its parent, behind the name. `double`: over two lines.
pub fn name_bar(kind: Option<&str>, double: bool, poe2: bool, edge: Rgba) -> AnyElement {
    let of = kind.map(|k| if double { format!("double-{k}") } else { k.into() });
    let bar = ["left", "middle", "right"].map(|side| picture(poe2, format!("header-{}-{side}", of.as_ref()?)));
    canvas(|_, _, _| (), move |b: Bounds<Pixels>, _, w, _| {
        let (x, y, wide, h) = (f32::from(b.origin.x), f32::from(b.origin.y), f32::from(b.size.width), f32::from(b.size.height));
        let [Some(left), Some(middle), Some(right)] = &bar else {
            let (lo, hi, side) = (soft(edge, 0.08), soft(edge, 0.26), wide * 0.22);
            w.paint_quad(fill(art::rect(x, y, side, h), linear_gradient(90., linear_color_stop(lo, 0.), linear_color_stop(hi, 1.))));
            w.paint_quad(fill(art::rect(x + side, y, wide - 2. * side, h), hi));
            w.paint_quad(fill(art::rect(x + wide - side, y, side, h), linear_gradient(90., linear_color_stop(hi, 0.), linear_color_stop(lo, 1.))));
            return w.paint_quad(fill(art::rect(x, y + h - 1., wide, 1.), soft(edge, 0.7)));
        };
        let scaled = |img: &RenderImage| { let s = img.size(0); s.width.0 as f32 * h / s.height.0 as f32 };
        let (l, m, r) = (scaled(left), scaled(middle), scaled(right));
        art::tile(w, middle, b, (m, h), ((wide - m) / 2., 0.));
        art::whole(w, right, art::rect(x + wide - r, y, r, h));
        art::whole(w, left, art::rect(x, y, l, h));
    }).absolute().top_0().left_0().size_full().into_any_element()
}
/// At the top of its parent, a section.
pub fn section_line(kind: Option<&str>, poe2: bool, edge: Rgba) -> AnyElement {
    let line = kind.and_then(|k| picture(poe2, format!("separator-{k}")));
    canvas(|_, _, _| (), move |b: Bounds<Pixels>, _, w, _| match &line {
        Some(img) => {
            let (s, most) = (img.size(0), f32::from(b.size.width));
            let wide = (8. * s.width.0 as f32 / s.height.0 as f32).min(most);
            art::whole(w, img, art::rect(f32::from(b.center().x) - wide / 2., f32::from(b.origin.y), wide, 8.));
        }
        None => fading(w, b, 0.8, soft(edge, 0.6)),
    }).absolute().top_0().left_0().w_full().h(px(8.)).into_any_element()
}
/// A 1px line at the top of `b`, `part` of its width, solid only in the middle.
pub fn fading(w: &mut Window, b: Bounds<Pixels>, part: f32, color: Rgba) {
    let (half, none) = (f32::from(b.size.width) * part / 2., soft(color, 0.));
    let (x, y) = (f32::from(b.center().x), f32::from(b.origin.y));
    w.paint_quad(fill(art::rect(x - half, y, half, 1.), linear_gradient(90., linear_color_stop(none, 0.), linear_color_stop(color, 1.))));
    w.paint_quad(fill(art::rect(x, y, half, 1.), linear_gradient(90., linear_color_stop(color, 0.), linear_color_stop(none, 1.))));
}
