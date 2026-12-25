//! One mark on the Gear page (ScoreRow.vue): its icon, its name, a bar from
//! zero, its points to click and type, and a pin on hover.
use woke_ui::places::Placed as _;
use super::On;
use super::bits::NONE;
use super::item::picture;
use super::number::points;
use super::on;
use crate::model::Filter;
use gpui::{AnyElement, App, Entity, Rgba, SharedString, Window, div, linear_color_stop, linear_gradient, prelude::*, px, relative};
use crate::look::*;
use woke_ui::widgets::{item_picture, tip};

pub const NEG: Rgba = c(0xe09080);
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RowDo { Set(f64), Clear, Pin, Toggle, ClearHand }
#[derive(Clone)]
pub struct ScoreRow {
    pub key: SharedString,
    pub label: SharedString,
    /// What stands in the row where the label is long.
    pub short: Option<SharedString>,
    pub pts: f64,
    pub sign: char,
    pub ink: Rgba,
    /// An item's name or "/images/…"; the sign stands in without one.
    pub art: Option<&'static str>,
    pub moved: bool,
    pub pinnable: bool,
    pub pinned: bool,
    pub title: Option<SharedString>,
    pub off: bool,
    /// Off drops its rules; else it counts as nothing.
    pub mark: bool,
    /// An emptied box takes the step before.
    pub clearable: bool,
    /// The step it was given by hand, which decides instead of its points.
    pub hand: Option<&'static str>,
}

pub fn score_row(filter: &Entity<Filter>, r: ScoreRow, act: On<RowDo>, window: &mut Window, cx: &mut App) -> AnyElement {
    let hover: SharedString = format!("score-{}", r.key).into();
    let pts = r.pts.round() + 0.;
    let off_title = if r.off { format!("{}: off. It counts as nothing{}. Click to turn it on.", r.label, if r.mark { " and has no rules" } else { "" }) } else { format!("{}: click to turn it off", r.label) };
    let face = match r.art {
        Some(a) if !r.off && a.starts_with('/') => item_picture(a, 14.),
        Some(a) if !r.off && filter.read(cx).icon(a).is_some() => picture(filter.read(cx), a, 14.),
        _ => icon(if r.off { '\u{f070}' } else { r.sign }, XS).text_color(if r.off { FAINT } else { r.ink }).into_any_element(),
    };
    // Its icon turns into a tick box under the mouse, in the same place.
    let toggle = { let act = act.clone(); div().placed("toggle").relative().flex_none().size(px(14.)).flex().items_center().justify_center().cursor_pointer().tooltip(tip(off_title))
        .child(div().group_hover(hover.clone(), |s| s.opacity(0.)).child(face))
        .child(div().absolute().size_full().flex().items_center().justify_center().opacity(0.).group_hover(hover.clone(), |s| s.opacity(1.)).text_color(ACCENT).child(icon(if r.off { '\u{f0c8}' } else { '\u{f14a}' }, XS)))
        .on_click(move |_, w, cx| act(RowDo::Toggle, w, cx)) };
    let long = (pts.abs() / 60. * 50.).min(50.) as f32 / 100.;
    let across = |a: u32, b: u32| linear_gradient(90., linear_color_stop(c(a), 0.), linear_color_stop(c(b), 1.));
    let bar = div().relative().flex_none().w(px(52.)).h(px(5.)).rounded(px(1.)).bg(ca(0, 0.35))
        .child(div().absolute().left(relative(0.5)).top(px(-2.)).bottom(px(-2.)).w(px(1.)).bg(LINE))
        .when(!r.off && pts > 0., |d| d.child(div().absolute().top_0().bottom_0().left(relative(0.5)).w(relative(long)).bg(across(0x4a7a3a, 0x8ac070))))
        .when(!r.off && pts < 0., |d| d.child(div().absolute().top_0().bottom_0().right(relative(0.5)).w(relative(long)).bg(across(0xd07060, 0x7a3a2a))));
    let number = if r.off { div().text_color(FAINT).child("off").into_any_element() } else {
        let act = act.clone();
        points(format!("pts-{}", r.key), pts, on(move |n: Option<f64>, w, cx| match n { Some(n) => act(RowDo::Set(n), w, cx), None if r.clearable => act(RowDo::Clear, w, cx), None => {} }), window, cx)
    };
    let act_hand = act.clone();
    let pin = (r.pinnable && !r.off).then(|| {
        let low = r.label.to_lowercase();
        div().placed("pin").cursor_pointer().text_color(if r.pinned { ACCENT } else { NONE }).when(!r.pinned, |d| d.group_hover(hover.clone(), |s| s.text_color(FAINT))).hover(|s| s.text_color(FG)).child(icon('\u{f08d}', XS))
            .tooltip(tip(if r.pinned { format!("Always shown (at least Small): {}. Click to let the score decide.", r.label) } else { format!("Always show {low}, whatever its score") }))
            .on_click(move |_, w, cx| act(RowDo::Pin, w, cx))
    });
    let title = r.title.clone().or_else(|| r.short.as_ref().map(|_| r.label.clone()));
    div().placed(SharedString::from(format!("row-{}", r.key))).group(hover).flex().flex_none().items_center().gap(px(6.)).px(px(8.)).h(woke_ui::look::tall(19.)).body(XS).hover(|s| s.bg(PANEL)).when(r.off, |d| d.opacity(0.5))
        .child(toggle)
        .child(div().placed("name").flex_1().min_w_0().truncate().text_color(FG).when(r.off, |d| d.line_through()).child(r.short.unwrap_or(r.label)).when_some(title, |d, t| d.tooltip(tip(t))))
        .map(|d| match r.hand.filter(|_| !r.off) {
            Some(step) => d.child(div().flex().flex_none().items_center().gap(px(4.)).whitespace_nowrap().text_color(GOLD_HI).child(format!("By hand: {step}"))
                .child(div().placed("hand").text_color(FAINT).cursor_pointer().hover(|s| s.text_color(FG)).child(icon('\u{f00d}', px(9.))).tooltip(tip("Set by hand. Click to go back to its points")).on_click(move |_, w, cx| act_hand(RowDo::ClearHand, w, cx)))),
            None => d.child(bar)
                .child(div().flex().flex_none().justify_end().w(px(34.)).text_color(if pts < 0. { NEG } else if pts == 0. { FAINT } else { GOLD_HI }).when(r.moved, |d| d.semibold()).child(number)),
        })
        .child(div().flex_none().w(px(12.)).children(pin))
        .into_any_element()
}
