//! The note that the overlay is ready: the app's icon and the key that opens
//! it, on the game's stone. Ported from LoadingAnimation.vue.
use gpui::prelude::FluentBuilder as _;
use gpui::*;
use woke_ui::art::{self, Set};
use woke_ui::theme::*;

pub fn strip(key: &str, icon: &str, poe2: bool) -> impl IntoElement {
    let set = if poe2 { Set::Poe2 } else { Set::Poe1 };
    let picture = art::image(&format!("app-icons/{icon}.png")).or_else(|| art::image("app-icons/eternal-orb.png"));
    div().relative().flex().items_center().gap(px(12.)).pt(px(8.)).pb(px(8.)).pl(px(10.)).pr(px(18.)).bg(PANEL_SOLID).border_1().border_color(FRAME)
        .shadow(vec![shadow(0., 0., 0., 1., c(0), false), shadow(0., 8., 24., 0., rgba(0x00000099), false)])
        .child(canvas(|_, _, _| (), move |b, _, w, _| if let Some(stone) = set.get("stone") { let s = stone.size(0); art::tile(w, &stone, b, (s.width.0 as f32, s.height.0 as f32), (0., 0.)) }).absolute().top_0().left_0().size_full())
        .children(picture.map(|p| img(p).relative().size(px(38.)).flex_none()))
        .child(div().relative().flex().flex_col().whitespace_nowrap().body(px(14.)).line_height(relative(1.3)).text_color(c(0xc8b89a))
            .child(div().label(XL).text_color(GOLD).child("Woke PoE Trade"))
            .child(div().flex().map(|d| if key.is_empty() { d.child("Ready") } else { d.child("Ready ·\u{a0}").child(div().text_color(GOLD_HI).child(key.to_owned())).child("\u{a0}opens the overlay") }))
            .child(div().text_color(DIM).child("Native test build")))
}
