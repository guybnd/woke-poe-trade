//! The note that the overlay is ready: the app's icon, the key that opens it
//! and the version, on the game's stone. Ported from LoadingAnimation.vue.
use gpui::prelude::FluentBuilder as _;
use gpui::*;
use crate::art;
use crate::theme::*;

pub fn strip(key: &str, icon: &str, version: &str, poe2: bool) -> impl IntoElement {
    let set = crate::look::art(poe2);
    let picture = art::image(&format!("app-icons/{icon}.png")).or_else(|| art::image("app-icons/eternal-orb.png"));
    div().relative().flex().items_center().gap(px(12.)).pt(px(8.)).pb(px(8.)).pl(px(10.)).pr(px(18.)).border_1().border_color(FRAME)
        .shadow(vec![shadow(0., 0., 0., 1., c(0), false), shadow(0., 8., 24., 0., rgba(0x00000099), false)])
        .child(art::floor(set))
        .children(picture.map(|p| img(p).relative().size(px(38.)).flex_none()))
        .child(div().relative().flex().flex_col().whitespace_nowrap().body(px(14.)).line_height(relative(1.3)).text_color(c(0xc8b89a))
            .child(div().label(XL).text_color(GOLD).child("Woke PoE Trade"))
            .child(div().flex().map(|d| if key.is_empty() { d.child("Ready") } else { d.child("Ready ·\u{a0}").child(div().text_color(GOLD_HI).child(key.to_owned())).child("\u{a0}opens the overlay") }))
            .child(div().text_color(DIM).child(format!("v{version}"))))
}
