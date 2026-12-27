//! The pictures of what is picked by its look.
use gpui::{prelude::*, AnyElement, Bounds, IntoElement, Pixels, Styled, canvas, div, px, size};
use woke_ui::art::{self, Set};

/// A piece of that game's title bar, with its tick.
pub fn theme(poe2: bool) -> AnyElement {
    let set = if poe2 { Set::Poe2 } else { Set::Poe1 };
    let inside = canvas(|_, _, _| (), move |b: Bounds<Pixels>, _, window, _| {
        // Its own bar and coin.
        if let Some(bar) = set.get("titlebar-middle") { let s = bar.size(0); let wide = s.width.0 as f32 * f32::from(b.size.height) / s.height.0 as f32; art::tile(window, &bar, b, (wide, f32::from(b.size.height)), ((f32::from(b.size.width) - wide) / 2., 0.)) }
        if let Some(tick) = set.get("checkbox-on") {
            let s = size(px(16.), px(16.));
            art::whole(window, &tick, Bounds::new(gpui::point(b.right() - px(18.), b.center().y - px(8.)), s));
        }
    }).size_full().into_any_element();
    div().flex_none().w(px(34.)).h(px(22.)).border_1().border_color(woke_ui::theme::LINE_STRONG).rounded(px(2.)).child(inside).into_any_element()
}
pub fn app(id: &str) -> AnyElement {
    if id.is_empty() { return div().into_any_element() }
    woke_ui::widgets::picture(&format!("app-icons/{id}.png"), 32.)
}
