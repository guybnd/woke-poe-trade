//! Your play sessions, the one going on first. A click shows one on top.
use super::night_card::{all, earned, parts};
use super::words;
use super::{PAD, SessionsWindow};
use gpui::{AnyElement, App, Context, IntoElement, Window, div, prelude::*, px};
use woke_ui::look::tall;
use woke_ui::parts::look::*;
use woke_ui::parts::on;
use woke_ui::parts::price::window_price;
use woke_ui::parts::states::{empty_with, sign};
use woke_ui::parts::strip::thin;
use woke_ui::places::word;
use woke_ui::parts::table::Rows;

impl SessionsWindow {
    pub(super) fn play_sessions(&mut self, w: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let s = self.now.clone();
        let ids: Vec<(String, bool)> = all(&s).map(|(n, live)| (n.id.clone(), live)).collect();
        if ids.is_empty() {
            if !s.nights_error.is_empty() { return div().into_any_element() }
            return empty_with(Some(sign('\u{f186}')), "No sessions yet. One is read from the game's log, from your first map until it goes quiet for 15 minutes.", vec![]).into_any_element()
        }
        let (me, picked, money) = (cx.entity().downgrade(), self.night.clone(), self.money());
        let open = {
            let ids = ids.clone();
            on(move |i: usize, _: &mut Window, cx: &mut App| if let Some((id, live)) = ids.get(i).cloned() {
                // A map picked in the one before isn't in this one's strip.
                let _ = me.update(cx, |this, cx| { (this.night, this.map) = ((!live).then_some(id), None); cx.notify() });
            })
        };
        let rows = Rows::new(ids.len(), move |line, _, _| {
            let Some((n, live)) = all(&s).nth(line.i) else { return div().into_any_element() };
            let lit = picked.as_ref().map_or(live, |p| *p == n.id);
            let parts = parts(&s, n).into_iter().map(|p| woke_ui::parts::strip::Part { tip: Default::default(), opens: false, ..p }).collect();
            line.row().when(lit, |d| d.bg(PANEL_2)).child(div().flex().flex_col().w_full().min_w_0().gap(px(4.))
                .child(div().flex().items_center().gap(px(10.)).min_w_0().child(div().flex_1().min_w_0().truncate().body(MD).children(word(|| format!("{}, {}", words::night_title(n, live), words::maps(n.maps.len())))).child(words::night_title(n, live)))
                    .child(div().num(SM).text_color(DIM).child(format!("{} · {}", words::duration(n.played_ms() as f64), words::maps(n.maps.len()))))
                    .children(earned(&s, n, live).map(|e| div().text_color(if e.chaos >= 0. { UP } else { DOWN }).child(window_price(&money.night(e.chaos, n.divine), SM.into(), s.poe2)))))
                .child(thin("thin", parts))).into_any_element()
        }).tall(|_| tall(20.) + px(24.)).open(open);
        div().flex().flex_col().flex_1().min_h_0().pt(PAD / 3.).child(self.nights.rows("nights", &[], rows, w, cx)).into_any_element()
    }
}
