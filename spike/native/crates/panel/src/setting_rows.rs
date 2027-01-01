//! The gear's rows, the same in each of its tabs: a symbol, a short name, and the choice at the right edge.
//! What explains one waits for the mouse.
use super::tooltip::Marked as _;
use gpui::{AnyElement, Div, SharedString, Stateful, div, prelude::*, px};
use woke_ui::theme::*;
use woke_ui::widgets::{picture, tip};

/// What stands before a name: a sign in quiet gold, or a picture.
pub(crate) enum Sign { Of(char), Art(AnyElement) }
impl Sign {
    /// One of the symbols that stats have all over the app.
    pub fn stat(name: &str) -> Sign { Sign::Art(picture(&format!("tag-icons/stats/{name}.png"), 17.)) }
    pub fn drawn(self) -> Div {
        let at = div().flex().flex_none().items_center().justify_center().w(px(17.));
        match self { Sign::Of(c) => at.text_color(c_quiet()).child(icon(c, px(12.))), Sign::Art(el) => at.child(el) }
    }
}
fn c_quiet() -> gpui::Rgba { c(0xb08d4c) }

/// A setting: `what` is its control. `help` only says what its name and its choices don't.
pub(crate) fn setting(id: &str, sign: Sign, name: impl Into<SharedString>, help: &'static str, what: impl IntoElement) -> Stateful<Div> {
    div().marked(SharedString::from(format!("row-{id}"))).flex().items_center().gap(px(7.)).min_h(px(28.)).text_color(FG).hover(|s| s.text_color(GOLD_HI))
        .child(sign.drawn()).child(div().flex_1().min_w_0().child(name.into())).child(div().flex_none().text_color(FG).child(what))
        .when(!help.is_empty(), |d| d.tooltip(tip(help)))
}
/// The frame of a few choices beside each other, each a `part`.
pub(crate) fn parts(all: impl IntoIterator<Item = Stateful<Div>>) -> Div { div().flex().flex_none().h(px(22.)).border_1().border_color(LINE_STRONG).children(all.into_iter().enumerate().map(|(i, p)| p.when(i == 0, |d| d.border_l_0()))) }
/// Between two groups of them.
pub(crate) fn line() -> Div { div().my(px(4.)).border_t_1().border_color(LINE) }
