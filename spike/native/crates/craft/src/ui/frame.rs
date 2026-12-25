//! The game's own bars of an item: the one its name stands on, and the line between two sections.
use gpui::{AnyElement, Bounds, Pixels, Rgba, Window, canvas, div, fill, linear_color_stop, linear_gradient, prelude::*, px};
use crate::item::Rarity;
use woke_ui::art;
use woke_ui::parts::look::*;

/// An item's colours: its name's, and its edge's.
pub fn inks(r: Rarity) -> (Rgba, Rgba) { match r { Rarity::Normal => (NORMAL, NORMAL), Rarity::Magic => (MAGIC, MAGIC), Rarity::Rare => (RARE, RARE), Rarity::Unique => (UNIQUE, UNIQUE) } }
fn part(poe2: bool, name: String) -> Option<std::sync::Arc<gpui::RenderImage>> { art::image(&format!("item-frame/{}{name}.png", if poe2 { "poe2/" } else { "" })) }

/// Behind the name. `double`: over two lines.
pub fn header(r: Rarity, double: bool, poe2: bool) -> AnyElement {
    let kind = if double { "double-" } else { "" };
    let bar = ["left", "middle", "right"].map(|side| part(poe2, format!("header-{kind}{}-{side}", r.word())));
    let ink = inks(r).1;
    canvas(|_, _, _| (), move |b: Bounds<Pixels>, _, w, _| {
        let (x, y, wide, h) = (f32::from(b.origin.x), f32::from(b.origin.y), f32::from(b.size.width), f32::from(b.size.height));
        let [Some(left), Some(middle), Some(right)] = &bar else {
            w.paint_quad(fill(b, Rgba { a: 0.2, ..ink }));
            return w.paint_quad(fill(art::rect(x, y + h - 1., wide, 1.), Rgba { a: 0.7, ..ink }));
        };
        let scaled = |img: &gpui::RenderImage| { let s = img.size(0); s.width.0 as f32 * h / s.height.0 as f32 };
        let m = scaled(middle);
        art::tile(w, middle, b, (m, h), ((wide - m) / 2., 0.));
        art::whole(w, right, art::rect(x + wide - scaled(right), y, scaled(right), h));
        art::whole(w, left, art::rect(x, y, scaled(left), h));
    }).absolute().top_0().left_0().size_full().into_any_element()
}
/// At the top of a section: the game's line, or one that fades out at both ends.
pub fn separator(r: Rarity, poe2: bool) -> AnyElement {
    let (line, ink) = (part(poe2, format!("separator-{}", r.word())), Rgba { a: 0.5, ..inks(r).1 });
    canvas(|_, _, _| (), move |b: Bounds<Pixels>, _, w: &mut Window, _| {
        let (mid, y, wide) = (f32::from(b.center().x), f32::from(b.origin.y), f32::from(b.size.width));
        match &line {
            Some(img) => { let s = img.size(0); let long = (8. * s.width.0 as f32 / s.height.0 as f32).min(wide); art::whole(w, img, art::rect(mid - long / 2., y, long, 8.)) }
            None => { let (half, none) = (wide * 0.4, Rgba { a: 0., ..ink });
                w.paint_quad(fill(art::rect(mid - half, y, half, 1.), linear_gradient(90., linear_color_stop(none, 0.), linear_color_stop(ink, 1.))));
                w.paint_quad(fill(art::rect(mid, y, half, 1.), linear_gradient(90., linear_color_stop(ink, 0.), linear_color_stop(none, 1.)))) }
        }
    }).absolute().top_0().left_0().w_full().h(px(8.)).into_any_element()
}
/// A section of the item, under that line but for the first.
pub fn section(first: bool, r: Rarity, poe2: bool) -> gpui::Div { div().relative().flex().flex_none().flex_col().items_center().gap(px(2.)).px(px(8.)).pt(px(if first { 5. } else { 10. })).pb(px(5.)).when(!first, |d| d.child(separator(r, poe2))) }
