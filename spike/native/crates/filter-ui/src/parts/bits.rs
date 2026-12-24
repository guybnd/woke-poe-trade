//! Small things: colours, switches, icon buttons, hints, measured text.
use woke_ui::places::Placed as _;
use super::On;
use super::reach::ByKey;
use gpui::{AnyElement, App, Bounds, Div, ElementId, Font, FontWeight, Pixels, Point, Rgba, SharedString, Stateful, TextRun, Window, canvas, div, font, point, prelude::*, px};
use std::cell::Cell;
use std::rc::Rc;
use woke_loot::style::Colour;
use crate::look::*;
use woke_ui::widgets::tip;

/// Today's --w-panel-2, --w-panel and the gold of a card's name.
pub const NAME: Rgba = c(0xe2d3ad);
pub const NONE: Rgba = Rgba { r: 0., g: 0., b: 0., a: 0. };

/// Each step's bar colour (LOOT_STEP_CSS).
pub const STEP_CSS: [Rgba; 6] = [c(0x3b372f), c(0x6d6250), c(0xa08d5e), c(0xcdb27a), c(0xffe196), c(0xff4040)];

pub const COLOURS: [(&str, Rgba); 11] = [
    ("Red", c(0xe0453a)), ("Green", c(0x4bc35b)), ("Blue", c(0x4a7fe0)), ("Brown", c(0x9a6a3a)), ("White", c(0xf0f0f0)), ("Yellow", c(0xf0d64a)),
    ("Cyan", c(0x4ad8e0)), ("Grey", c(0x9a9a9a)), ("Orange", c(0xf08a2a)), ("Pink", c(0xf07ac8)), ("Purple", c(0xa45ae0)),
];
pub const SHAPES: [(&str, &str); 12] = [
    ("Circle", "●"), ("Diamond", "◆"), ("Hexagon", "⬢"), ("Square", "■"), ("Star", "★"), ("Triangle", "▲"),
    ("Cross", "✚"), ("Moon", "☾"), ("Raindrop", "⬮"), ("Kite", "⬥"), ("Pentagon", "⬟"), ("UpsideDownHouse", "⌂"),
];
pub fn game_colour(name: &str) -> Rgba { COLOURS.iter().find(|x| x.0 == name).map_or(c(0x999999), |x| x.1) }
pub fn glyph(shape: &str) -> &'static str { SHAPES.iter().find(|x| x.0 == shape).map_or("●", |x| x.1) }
pub fn css(v: &Colour) -> Rgba {
    let at = |i: usize, or: f64| (v.values().get(i).copied().unwrap_or(or) / 255.) as f32;
    Rgba { r: at(0, 0.), g: at(1, 0.), b: at(2, 0.), a: at(3, 255.) }
}

/// Words only: bold marks and key marks left out.
pub fn words(text: &str) -> String { text.replace("**", "").replace("[[", "").replace("]]", "").replace("\n- ", "\n• ") }
/// A key of a shortcut as it's printed on the keyboard (key-label.ts).
fn key_label(key: &str) -> &str {
    match key {
        "BracketLeft" => "[", "BracketRight" => "]", "Backquote" => "`", "Minus" => "-", "Equal" => "=", "Backslash" => "\\", "Semicolon" => ";", "Quote" => "'", "Comma" => ",", "Period" => ".", "Slash" => "/",
        "Up" | "ArrowUp" => "↑", "Down" | "ArrowDown" => "↓", "Left" | "ArrowLeft" => "←", "Right" | "ArrowRight" => "→",
        k => k,
    }
}
/// Key caps: "Alt + BracketLeft" as Alt [.
pub fn keys(all: &str) -> Div {
    div().flex().flex_none().items_center().gap(px(3.)).children(all.split('+').map(str::trim).filter(|k| !k.is_empty()).map(|k| div().px(px(5.)).border_1().border_b_2().border_color(LINE_STRONG).rounded(px(2.)).num(XS).line_height(px(14.)).text_color(FG).child(key_label(k).to_string())))
}
/// The round "i" with its words on hover.
pub fn info(id: impl Into<ElementId>, text: &str) -> Stateful<Div> {
    div().placed(id).flex_none().size(px(14.)).rounded_full().border_1().border_color(LINE_STRONG).flex().items_center().justify_center()
        .num(px(10.)).text_color(DIM).child("i").tooltip(tip(words(text)))
}
/// A bare icon to click (w-icon-btn).
pub fn icon_button(id: impl Into<ElementId>, sign: char, title: impl Into<SharedString>) -> Stateful<Div> {
    let title: SharedString = title.into();
    div().placed(id).flex_none().size(px(20.)).flex().items_center().justify_center().rounded(px(2.)).text_color(DIM).cursor_pointer().reach()
        .hover(|s| s.text_color(FG).bg(PANEL_2)).tooltip(tip(title)).child(icon(sign, XS))
}
/// A small flat button (WButton ghost, sm).
pub fn ghost(id: impl Into<ElementId>) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().gap(px(5.)).h(woke_ui::look::tall(22.)).px(px(7.)).rounded(px(2.)).border_1().border_color(NONE)
        .label(SM).text_color(GOLD).cursor_pointer().reach().hover(|s| s.border_color(FRAME).text_color(GOLD_HI))
}
/// The square switch of the step popover, 22 by 12.
pub fn switch(id: impl Into<ElementId>, is_on: bool) -> Stateful<Div> {
    div().placed(id).relative().flex_none().w(px(22.)).h(px(12.)).rounded(px(2.)).border_1().bg(c(0)).cursor_pointer()
        .border_color(if is_on { ACCENT } else { LINE })
        .child(div().absolute().top(px(1.)).left(px(if is_on { 11. } else { 1. })).size(px(8.)).bg(if is_on { GOLD_HI } else { c(0x555555) }))
}
/// A switch and its words.
pub fn toggle(id: impl Into<ElementId>, is_on: bool, words: impl Into<SharedString>, set: On<bool>) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().gap(px(6.)).label(MD).text_color(if is_on { FG } else { DIM }).cursor_pointer().reach()
        .on_click(move |_, w, cx| set(!is_on, w, cx)).child(switch("switch", is_on)).child(words.into())
}
/// A chip that holds a control (StepPopover's .chip).
pub fn control(id: impl Into<ElementId>) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().gap(px(5.)).px(px(7.)).py(px(2.)).border_1().border_color(LINE).bg(c(0x0f0c09)).rounded(px(2.)).num(XS).text_color(FG)
}
/// A line that says a list is empty (WEmpty).
pub fn empty(text: impl Into<SharedString>) -> Div {
    div().flex().flex_1().items_center().justify_center().p(px(24.)).body(MD).text_color(DIM).text_center().child(div().max_w(px(420.)).child(text.into()))
}

/// How wide a text is in one of the app's fonts.
pub fn text_width(text: &str, family: &'static str, size: f32, window: &Window) -> f32 {
    let run = TextRun { len: text.len(), font: Font { weight: FontWeight::NORMAL, ..font(family) }, color: FG.into(), background_color: None, underline: None, strikethrough: None };
    window.text_system().shape_line(SharedString::from(text.to_string()), px(size), &[run], None).width.into()
}

/// Where an element was drawn, for what opens under it: put `mark()` in it.
#[derive(Clone, Default)]
pub struct Spot(Rc<Cell<Bounds<Pixels>>>);
impl Spot {
    pub fn mark(&self) -> impl IntoElement {
        let s = self.0.clone();
        canvas(move |b, _, _| s.set(b), |_, _, _, _| ()).absolute().top_0().left_0().size_full()
    }
    pub fn get(&self) -> Bounds<Pixels> { self.0.get() }
    pub fn under(&self) -> Point<Pixels> { let b = self.0.get(); point(b.left(), b.bottom() + px(3.)) }
}
/// An element's width as last drawn; it draws again when that changes.
pub fn measured(id: impl Into<ElementId>, first: f32, window: &mut Window, cx: &mut App) -> (f32, AnyElement) {
    let state = window.use_keyed_state(id, cx, |_, _| first);
    let now = *state.read(cx);
    let el = canvas(move |b, _, cx| {
        let w = f32::from(b.size.width);
        if (w - now).abs() > 0.5 && w > 0. { cx.defer(move |cx| state.update(cx, |s, cx| { *s = w; cx.notify() })) }
    }, |_, _, _, _| ()).absolute().top_0().left_0().w_full().h(px(1.));
    (now, el.into_any_element())
}
