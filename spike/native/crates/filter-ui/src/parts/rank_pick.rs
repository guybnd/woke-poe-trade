//! A base's rank as a chip that opens a menu (RankPick.vue): nothing changes
//! until a rank is picked.
use woke_ui::places::Placed as _;
use super::On;
use super::bits::Spot;
use super::popup::Popups;
use super::score_row::NEG;
use crate::gear::rank_text;
use gpui::{AnyElement, App, Entity, FontWeight, Rgba, SharedString, div, prelude::*, px};
use woke_loot::weight_settings::{Mult, RANKS, Wk, Wk::*, pts};
use woke_loot::weights::score::points_text;
use crate::look::*;
use woke_ui::widgets::tip;

const PLUS: Rgba = c(0x8fd18a);
const MINUS: Rgba = c(0xe08a8a);
pub fn rank_ink(m: &Mult, k: Wk) -> Rgba { if m[k] > 1. { PLUS } else if m[k] < 1. { MINUS } else { DIM } }
pub fn rank_sign(k: Wk) -> char { match k { X1 | X2 => '\u{f3a5}', R1 => '\u{f525}', R2 => '\u{f528}', R3 => '\u{f527}', Rj => '\u{f070}', _ => '\u{f056}' } }

/// `was`: the filter's own rank, where yours is another. None picked: back to it.
pub fn rank_pick(id: impl Into<SharedString>, popups: &Entity<Popups>, name: &str, rank: Wk, was: Option<Wk>, mult: Mult, pick: On<Option<Wk>>, cx: &App) -> AnyElement {
    let id = id.into();
    let own = was.map(|w| format!(" (yours; the filter says {})", w.label())).unwrap_or_default();
    let title = format!("{name}: {}{own}\n[[Click]] to pick a rank", rank.label());
    let (spot, inner, open) = (Spot::default(), popups.clone(), popups.read(cx).is_open(&id));
    let at = spot.clone();
    let popups = popups.clone();
    div().placed(id.clone()).relative().flex().flex_none().items_center().justify_center().gap(px(2.)).min_w(px(28.)).pl(px(4.)).pr(px(3.)).rounded(px(2.)).bg(ca(0, 0.6)).body(XS).line_height(px(13.)).text_color(rank_ink(&mult, rank)).cursor_pointer()
        .border_1().border_color(if open { ACCENT } else { super::bits::NONE }).hover(|s| s.border_color(ACCENT)).when(was.is_some(), |d| d.border_b_2().border_color(ACCENT))
        .child(spot.mark()).child(rank_text(rank)).child(icon('\u{f0d7}', px(9.)).opacity(0.6)).tooltip(tip(title))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            let (inner, pick) = (inner.clone(), pick.clone());
            popups.update(cx, |p, cx| p.toggle(id.clone(), at.under(), cx, move |_, _| {
                let line = |key: usize, sign: char, ink: Rgba, text: &'static str, words: &'static str, points: Option<String>, on: bool, to: Option<Wk>| {
                    let (inner, pick) = (inner.clone(), pick.clone());
                    div().placed(key).flex().items_center().gap(px(6.)).px(px(10.)).py(px(3.)).body(SM).text_color(FG).cursor_pointer().hover(|s| s.bg(PANEL_2)).when(on, |d| d.bg(PANEL_2))
                        .child(div().flex_none().w(px(16.)).flex().justify_center().text_color(ink).child(icon(sign, SM)))
                        .child(div().flex_none().w(px(24.)).text_size(XS).font_weight(FontWeight::SEMIBOLD).text_color(ink).child(text))
                        .child(div().flex_1().truncate().child(words)).child(div().text_size(XS).text_color(DIM).children(points))
                        .child(div().flex_none().w(px(12.)).text_color(GOLD_HI).when(on, |d| d.child(icon('\u{f00c}', XS))))
                        .on_click(move |_, w, cx| { cx.stop_propagation(); inner.update(cx, |p, cx| p.close(cx)); if to != Some(rank) { pick(to, w, cx) } })
                };
                div().w(px(230.)).pb(px(3.)).bg(vertical(c(0x1c1711), c(0x120e0a))).border_1().border_color(FRAME).rounded(px(2.)).shadow(vec![shadow(0., 8., 22., 0., ca(0, 0.7), false)])
                    .child(div().flex().items_center().gap(px(5.)).label(MD).text_color(GOLD).px(px(10.)).py(px(4.)).mb(px(3.)).border_b_1().border_color(LINE).child(icon('\u{f3ed}', XS).opacity(0.8)).child("Base rank"))
                    .children(RANKS.iter().enumerate().map(|(i, k)| line(i, rank_sign(*k), rank_ink(&mult, *k), rank_text(*k), k.label(), Some(points_text(pts(mult[*k]))), *k == rank, Some(*k))))
                    .when_some(was, |d, was| d.child(div().h(px(1.)).mx(px(6.)).my(px(3.)).bg(LINE)).child(line(9, '\u{f0e2}', DIM, rank_text(was), "Filter's rank", None, false, None)))
                    .into_any_element()
            }));
        }).into_any_element()
}
/// The points of a drop, red under zero.
pub fn drop_points(p: f64) -> gpui::Div { div().flex_none().body(XS).text_color(if p < 0. { NEG } else { GOLD_HI }).child(points_text(p)) }
