//! The card of the item under the mouse: where to look it up, a weapon's
//! damage, and what it's worth in dust.
use super::{ItemInfoWindow, PAD};
use crate::feature::Do;
use crate::links::Site;
use crate::press::About;
use gpui::{Context, Div, Stateful, div, prelude::*, px};
use woke_net::js::locale;
use woke_ui::parts::look::*;
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::{button, picture};

impl ItemInfoWindow {
    pub(super) fn card(&self, a: &About, cx: &mut Context<Self>) -> Stateful<Div> {
        let go = |id: &'static str, words: &'static str, what: fn() -> Do, cx: &mut Context<Self>| button(id).flex_auto().px(px(6.)).justify_center().whitespace_nowrap().child(words).on_click(cx.listener(move |this, _, _, _| this.feature.act(what())));
        let line = |id: &'static str, name: &'static str, value: String| div().placed(id).flex().items_center().justify_between().gap(px(16.)).child(div().text_color(DIM).child(name))
            .child(div().flex().items_center().gap(px(5.)).num(MD).children(word(|| value.clone())).child(value).when(id == "dust", |d| d.child(picture("dust.png", 18.))));
        let mut lines = vec![];
        if let Some([phys, elem, both]) = a.dps { for (id, name, v) in [("dps-physical", "Physical DPS", phys), ("dps-elemental", "Elemental DPS", elem), ("dps", "Total DPS", both)] { lines.push(line(id, name, format!("{v}"))) } }
        if let Some(dust) = a.dust { lines.push(line("dust", "Disenchanting", locale(dust))) }
        div().placed("card").flex().flex_col()
            .when(a.unrated, |d| d.child(div().placed("unrated").px(px(PAD)).py(px(6.)).body(SM).text_color(DIM).border_b_1().border_color(LINE).child("Turn on Map mods in Settings to rate this.")))
            .child(div().flex().items_center().gap(px(6.)).px(px(PAD)).py(px(9.))
                .child(go("open-wiki", "Wiki", || Do::Open(Site::Wiki), cx)).child(go("open-poedb", "poedb", || Do::Open(Site::Poedb), cx))
                .when(a.item.can_craft, |d| d.child(go("open-coe", "CoE", || Do::Open(Site::Coe), cx)))
                .child(div().flex_none().w(px(1.)).h(px(16.)).bg(LINE_STRONG))
                .child(go("find-in-stash", "Find in stash", || Do::Similar, cx)))
            .when(!lines.is_empty(), |d| d.child(div().flex().flex_col().gap(px(3.)).px(px(PAD + 6.)).py(px(8.)).border_t_1().border_color(LINE).children(lines)))
    }
}
