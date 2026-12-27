//! A base's extra score (ExtraScore.vue): 5 points a click, or click the
//! number and type.
use woke_ui::places::Placed as _;
use super::number::points_for;
use super::{On, on};
use crate::look::*;
use gpui::{AnyElement, App, Rgba, SharedString, Window, div, prelude::*, px};
use woke_ui::widgets::tip;

pub const UP: Rgba = c(0x8fd18a);
pub const DOWN: Rgba = c(0xe08a8a);
pub fn extra_ink(p: f64) -> Rgba { if p > 0. { UP } else if p < 0. { DOWN } else { DIM } }
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Extra { Set(f64), Step(f64) }

/// None: what it covers have different ones.
pub fn extra_score(id: &'static str, v: Option<f64>, title: impl Into<SharedString> + 'static, act: On<Extra>, window: &mut Window, cx: &mut App) -> AnyElement {
    let button = |sign: &'static str, by: f64, says: &'static str| {
        let act = act.clone();
        div().placed(says).flex().flex_none().items_center().justify_center().w(px(20.)).h(woke_ui::look::tall(22.)).border_1().border_color(LINE).rounded(px(2.)).bg(PANEL_2).text_color(GOLD_HI).cursor_pointer().hover(|s| s.border_color(ACCENT)).child(sign).tooltip(tip(says))
            .on_click(move |_, w, cx| { cx.stop_propagation(); act(Extra::Step(by), w, cx) })
    };
    let set = { let act = act.clone(); on(move |n: Option<f64>, w: &mut Window, cx: &mut App| act(Extra::Set(n.unwrap_or(0.)), w, cx)) };
    let number = points_for(format!("{id}-number"), v, set, window, cx);
    div().placed(id).flex().flex_none().items_center().gap(px(4.)).body(SM).text_color(extra_ink(v.unwrap_or(0.)))
        .child(button("\u{2212}", -5., "5 less")).child(div().placed("points").tooltip(tip(title)).child(number)).child(button("+", 5., "5 more")).into_any_element()
}
