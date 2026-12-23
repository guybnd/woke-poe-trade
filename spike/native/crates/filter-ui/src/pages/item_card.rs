//! What opens under a clicked row: the item's own step, price, look and lists
//! (CurrencyCard.vue, in-row).
use super::PageCx;
use gpui::{AnyElement, App, Window, div, prelude::*, px};
use woke_loot::Str;
use crate::look::*;

pub fn card(_: &PageCx, name: &Str, _: &mut Window, _: &mut App) -> AnyElement {
    div().ml(px(26.)).mt(px(2.)).mb(px(6.)).px(px(8.)).py(px(6.)).border_l_2().border_color(ACCENT).bg(PANEL_2).num(SM).text_color(DIM)
        .child(format!("{name}: its own card isn't in this version yet. The eye beside its name hides it or keeps it shown.")).into_any_element()
}
