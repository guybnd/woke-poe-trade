//! A section's header row: fold arrow, picture, name, what it shows, its state.
use woke_ui::parts::moves::Folds as _;
use woke_ui::places::Placed as _;
use super::On;
use super::reach::ByKey;
use super::bits::{NAME, STEP_CSS};
use gpui::{AnyElement, Div, SharedString, Stateful, div, pattern_slash, prelude::*, px, relative};
use woke_loot::currency::STEP_NAMES;
use crate::look::*;
use woke_ui::widgets::tip;

/// A box for a section: its header, then its rows when open.
pub fn card() -> Div { div().flex().flex_col().flex_none().max_w(px(960.)).border_1().border_color(LINE).rounded(px(2.)) }
/// The header: click to fold. Put the columns in as children; `col` sizes them.
pub fn header(id: impl Into<SharedString>, open: bool, fold: On<()>) -> Stateful<Div> {
    div().placed(id.into()).folds(open).flex().items_center().gap(px(10.)).px(px(8.)).py(px(4.)).min_h(px(32.)).cursor_pointer().reach().hover(|s| s.bg(ca(0xffffff, 0.02)))
        .on_click(move |_, w, cx| fold((), w, cx))
        .child(div().flex_none().w(px(10.)).text_color(DIM).child(icon(if open { '\u{f078}' } else { '\u{f054}' }, px(9.))))
}
pub fn name(text: &'static str, custom: usize) -> Div {
    div().flex().items_center().gap(px(6.)).body(SM).text_color(NAME).child(div().min_w_0().truncate().child(text))
        .when(custom > 0, |d| d.child(div().flex_none().text_size(XS).text_color(ACCENT).child(format!("{custom} custom"))))
}
/// Room for "132 of 132", also with a big "Text size".
pub fn count_w() -> gpui::Pixels { px(67.).max(woke_ui::look::tall(56.)) }
/// "12 of 40".
pub fn count(shown: usize, all: usize) -> Stateful<Div> {
    div().placed("count").flex().flex_none().gap(px(3.)).w(count_w()).body(XS).text_color(DIM).child(div().bold().text_color(FG).child(shown.to_string())).child(format!("of {all}"))
        .tooltip(tip(format!("{shown} of {all} items can show")))
}
/// How many items are on each step, loudest first.
pub fn bar(steps: &[usize; 6]) -> AnyElement {
    let all: usize = steps.iter().sum::<usize>().max(1);
    let words = (0..6).rev().filter(|s| steps[*s] > 0).map(|s| format!("{}: {}", STEP_NAMES[s], steps[s])).collect::<Vec<_>>().join(", ");
    div().placed("bar").flex().flex_1().min_w(px(40.)).h(px(10.)).rounded(px(2.)).overflow_hidden().tooltip(tip(words))
        .children((0..6).rev().filter(|s| steps[*s] > 0).map(|s| {
            let d = div().h_full().w(relative(steps[s] as f32 / all as f32));
            if s == 0 { d.relative().bg(c(0x2a261e)).child(div().absolute().size_full().bg(pattern_slash(c(0x3a352b), 3., 4.))) } else { d.bg(STEP_CSS[s]) }
        })).into_any_element()
}
