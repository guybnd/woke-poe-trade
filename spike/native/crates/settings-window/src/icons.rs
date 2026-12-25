//! The pictures of what is picked by its look.
use gpui::{AnyElement, Bounds, IntoElement, Pixels, Styled, canvas, div, px, size};
use woke_ui::art::{self, Set};

/// A piece of that game's title bar, with its tick.
pub fn theme(poe2: bool) -> AnyElement {
    let set = if poe2 { Set::Poe2 } else { Set::Poe1 };
    canvas(|_, _, _| (), move |b: Bounds<Pixels>, _, window, _| {
        art::title_bar(window, set, b);
        if let Some(tick) = set.get("checkbox-on") {
            let s = size(px(16.), px(16.));
            art::whole(window, &tick, Bounds::new(gpui::point(b.right() - px(18.), b.center().y - px(8.)), s));
        }
    }).w(px(72.)).h(px(24.)).into_any_element()
}
pub fn app(id: &str) -> AnyElement {
    if id.is_empty() { return div().into_any_element() }
    woke_ui::widgets::picture(&format!("app-icons/{id}.png"), 32.)
}
