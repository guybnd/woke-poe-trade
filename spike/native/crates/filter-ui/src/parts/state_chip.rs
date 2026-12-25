//! A section's or a tier's state: a quiet chip whose menu says what each
//! choice does (StateChip.vue).
use woke_ui::places::Placed as _;
use super::On;
use super::bits::{NONE, Spot};
use super::popup::Popups;
use gpui::{AnyElement, Entity, Rgba, SharedString, div, prelude::*, px, relative};
use woke_loot::cats::Mode;
use crate::look::*;

#[derive(Debug, Clone, Copy)]
pub struct Choice<T: 'static> { pub value: T, pub label: &'static str, pub says: &'static str, pub ink: Rgba, pub sign: char }

/// What a section can do with its items (SECTION_MODES).
pub const MODES: [Choice<Mode>; 3] = [
    Choice { value: Mode::Off, label: "Always hide", says: "Hidden in maps (area level 68+).", ink: DOWN, sign: '\u{f070}' },
    Choice { value: Mode::Auto, label: "By price estimate", says: "Its price × stack picks the step.", ink: GOLD, sign: '\u{f51e}' },
    Choice { value: Mode::Always, label: "Always show", says: "Shows as at least Small, whatever the price.", ink: UP, sign: '\u{f06e}' },
];

/// `now` None: its items differ. `moved`: not on its own default.
pub fn state_chip<T: Copy + PartialEq + 'static>(id: impl Into<SharedString>, title: impl Into<SharedString>, now: Option<T>, choices: &'static [Choice<T>], moved: bool, popups: &Entity<Popups>, set: On<T>) -> AnyElement {
    state_chip_says(id, title, now, choices, vec![], moved, popups, set)
}
/// Its choices say `says`, in order, where their words follow your settings.
pub fn state_chip_says<T: Copy + PartialEq + 'static>(id: impl Into<SharedString>, title: impl Into<SharedString>, now: Option<T>, choices: &'static [Choice<T>], says: Vec<SharedString>, moved: bool, popups: &Entity<Popups>, set: On<T>) -> AnyElement {
    let (id, title): (SharedString, SharedString) = (id.into(), title.into());
    let cur = choices.iter().find(|o| Some(o.value) == now);
    let (word, ink, sign) = cur.map_or(("Mixed", DIM, '\u{f0ec}'), |o| (o.label, o.ink, o.sign));
    let spot = Spot::default();
    let (at, popups, key) = (spot.clone(), popups.clone(), id.clone());
    div().placed(id).relative().flex().flex_none().items_center().gap(px(6.)).h(woke_ui::look::tall(22.)).px(px(7.)).border_1().rounded(px(2.)).cursor_pointer()
        .border_color(if moved { FRAME } else { NONE }).body(SM).text_color(DIM).hover(|s| s.border_color(LINE).bg(PANEL_2).text_color(FG))
        .child(spot.mark()).child(div().w(px(12.)).flex().justify_center().text_color(ink).child(icon(sign, XS)))
        .child(div().label(MD).text_color(GOLD).whitespace_nowrap().child(word)).child(icon('\u{f0d7}', XS).opacity(0.6))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            let (title, set, inner, says) = (title.clone(), set.clone(), popups.clone(), says.clone());
            popups.update(cx, |p, cx| p.toggle(key.clone(), at.under(), cx, move |_, _| {
                let lines = choices.iter().enumerate().map(|(i, o)| {
                    let (set, inner, v, lit) = (set.clone(), inner.clone(), o.value, Some(o.value) == now);
                    div().placed(i).flex().items_start().gap(px(8.)).px(px(10.)).py(px(5.)).cursor_pointer().line_height(relative(1.35)).hover(|s| s.bg(PANEL_2)).when(lit, |d| d.bg(PANEL_2))
                        .child(div().w(px(12.)).pt(px(3.)).flex().justify_center().text_color(o.ink).child(icon(o.sign, XS)))
                        .child(div().flex_1().min_w_0().child(div().label(MD).text_color(if lit { GOLD_HI } else { GOLD }).child(o.label)).children(says.get(i).cloned().or((!o.says.is_empty()).then(|| o.says.into())).map(|t: SharedString| div().text_color(DIM).child(t))))
                        .on_click(move |_, w, cx| { inner.update(cx, |p, cx| p.close(cx)); if !lit { set(v, w, cx) } })
                });
                div().w(px(270.)).bg(BEVEL).border_1().border_color(FRAME).rounded(px(2.)).body(SM).text_color(FG)
                    .shadow(vec![shadow(0., 0., 0., 1., c(0), false), shadow(0., 8., 22., 0., ca(0, 0.7), false)])
                    .child(div().px(px(10.)).py(px(4.)).border_b_1().border_color(LINE).label(MD).text_color(GOLD).child(title.clone()))
                    .children(lines).into_any_element()
            }));
        }).into_any_element()
}
