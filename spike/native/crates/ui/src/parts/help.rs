//! The "?" of a window: its keys, boxed, and what each does (WInfo.vue).
use super::bits::keys;
use super::look::*;
use crate::places::{Placed as _, spot, word};
use crate::widgets::tip_frame;
use gpui::{Context, ElementId, Render, SharedString, Stateful, Window, div, prelude::*, px};

struct Card { lead: SharedString, rows: Vec<(SharedString, SharedString)> }
impl Render for Card {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        tip_frame().max_w(px(380.)).relative().children(spot(|| "hint")).children(word(|| self.lead.clone())).child(self.lead.clone()).child(div().flex().flex_col().gap(px(3.)).mt(px(5.)).children(self.rows.iter().map(|(k, says)| {
            div().flex().items_center().gap(px(8.)).child(div().w(px(112.)).flex_none().flex().justify_end().child(keys(k))).child(div().min_w_0().text_color(DIM).child(says.clone()))
        })))
    }
}
/// `rows`: keys as the settings write them ("Ctrl + Z"), and what they do.
pub fn help(id: impl Into<ElementId>, lead: impl Into<SharedString>, rows: Vec<(&'static str, &'static str)>) -> Stateful<gpui::Div> {
    let (lead, rows): (SharedString, Vec<(SharedString, SharedString)>) = (lead.into(), rows.into_iter().map(|(k, s)| (k.into(), s.into())).collect());
    div().placed(id).flex_none().size(crate::look::tall(15.)).rounded_full().border_1().border_color(LINE_STRONG).flex().items_center().justify_center().num(XS).text_color(DIM).hover(|s| s.text_color(ACCENT).border_color(ACCENT)).child("?")
        .tooltip(move |_, cx| cx.new(|_| Card { lead: lead.clone(), rows: rows.clone() }).into())
}
