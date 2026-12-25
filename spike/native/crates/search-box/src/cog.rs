//! "What search shows": each group of results open, folded or off.
use crate::draw::*;
use crate::{Event, SearchBox};
use gpui::{AnyElement, Context, Window, div, prelude::*, px};
use serde_json::Value;
use std::rc::Rc;
use woke_search::groups::{self, Mode, with_mode};
use woke_ui::look::tall;
use woke_ui::parts::bits::ghost;
use woke_ui::parts::choose::segmented_signs;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::scrollbar::scrollbar;
use woke_ui::widgets::button;

const HINT: &str = "Open shows every result. Folded shows the top 3, then \"+N more\". Off leaves the group out, and the list end says so. Prices and answers always show in full, and a chip above the results shows its groups in full.";
const MODES: [(Mode, &str, char, gpui::Rgba, &str); 3] = [(Mode::Open, "Open", '\u{f03a}', GOLD_HI, "Every result"), (Mode::Folded, "Folded", '\u{f066}', GOLD_HI, "The top 3, then \"+N more\""), (Mode::Off, "Off", '\u{f070}', DOWN, "Left out; the list end says so")];

impl SearchBox {
    fn keep_groups(&self, change: impl Fn(&Value) -> Value + 'static, cx: &mut Context<Self>) {
        cx.emit(Event::Keep(Rc::new(move |entry| { let now = change(&entry["groups"]); entry["groups"] = now })));
    }
    pub(crate) fn draw_cog(&mut self, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let all = groups::all(self.model.poe2);
        let changed = all.iter().any(|(id, _)| self.model.picks[*id].is_string());
        let me = cx.entity();
        let rows = all.iter().map(|(id, says)| {
            let (id, me) = (*id, me.clone());
            let set = on(move |m: Mode, _: &mut Window, cx: &mut gpui::App| me.update(cx, |b, cx| b.keep_groups(move |g| with_mode(g, id, m), cx)));
            div().flex().flex_none().items_center().justify_between().gap(px(8.)).min_h(tall(30.)).border_b_1().border_color(LINE_SOFT)
                .child(div().flex().flex_1().min_w_0().items_baseline().gap(px(8.)).child(div().min_w_0().truncate().child(id)).when(!says.is_empty(), |d| d.child(div().min_w_0().truncate().body(SM).text_color(FAINT).child(*says))))
                .child(segmented_signs(id, self.model.mode(id), &MODES, set))
        });
        let top = div().flex().flex_none().items_center().gap(px(8.)).child(caps("What search shows").flex_1().text_color(ACCENT))
            .child(ghost("reset").when(!changed, |d| d.opacity(0.45).cursor_default()).child("Reset").on_click(cx.listener(move |b, _, _, cx| {
                let poe2 = b.model.poe2;
                // The other game's own groups stay as they are.
                b.keep_groups(move |g| Value::Object(g.as_object().cloned().unwrap_or_default().into_iter().filter(|(k, _)| !groups::all(poe2).iter().any(|(id, _)| id == k)).collect()), cx)
            })))
            .child(button("done").child("Done").on_click(cx.listener(|b, _, _, cx| b.set_cog(false, cx))));
        div().relative().flex().flex_col().flex_1().min_h_0()
            .child(div().id("cog").flex().flex_col().flex_1().min_h_0().gap(px(2.)).px(PAD).py(px(8.)).body(MD).overflow_y_scroll().track_scroll(&self.cog_list)
                .child(top).child(note(HINT).flex_none().mt(px(2.)).mb(px(8.))).children(rows))
            .child(scrollbar("cog-bar", &self.cog_list, w, cx)).into_any_element()
    }
}
