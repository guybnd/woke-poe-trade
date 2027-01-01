//! Small things: colours, switches, icon buttons, hints, measured text.
use crate::places::Placed as _;
use super::On;
use super::reach::ByKey;
use gpui::{AnyElement, App, Bounds, Div, ElementId, Font, FontFeatures, FontWeight, HitboxBehavior, MouseMoveEvent, Pixels, Point, Rgba, SharedString, Stateful, TextRun, Window, canvas, div, fill, font, point, prelude::*, px};
use std::cell::Cell;
use std::rc::Rc;
use super::look::*;
use crate::widgets::{Act, tip};

/// Today's --w-panel-2, --w-panel and the gold of a card's name.
pub const NAME: Rgba = c(0xe2d3ad);
pub const NONE: Rgba = Rgba { r: 0., g: 0., b: 0., a: 0. };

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
/// One cap. What the mouse does has the mouse drawn before its word.
pub fn key(k: &str) -> Div {
    let cap = div().px(px(5.)).border_1().border_b_2().border_color(CHIP_LINE).bg(CHIP_GROUND).rounded(px(2.)).num(XS).line_height(px(14.)).text_color(FG);
    match Act::named(k) { Some(act) => cap.flex().items_center().gap(px(4.)).child(act.sign()).child(k.to_string()), None => cap.child(key_label(k).to_string()) }
}
/// Key caps: "Alt + BracketLeft" as Alt [.
pub fn keys(all: &str) -> Div {
    div().flex().flex_none().items_center().gap(px(3.)).children(all.split('+').map(str::trim).filter(|k| !k.is_empty()).map(key))
}
/// One of the game's coins, a little brighter under the mouse.
pub fn coin_of(art: &'static str, size: f32) -> Div {
    let set = crate::look::worn();
    div().flex_none().size(crate::look::tall(size)).child(canvas(|b, w, _| w.insert_hitbox(b, HitboxBehavior::Normal), move |b, hit, w, _| {
        if let Some(img) = set.get(art) { crate::art::whole(w, &img, b) }
        let over = hit.is_hovered(w);
        if over { w.paint_quad(fill(b.inset(b.size.width * 0.12), Rgba { a: 0.12, ..c(0xffe2a0) }).corner_radii(b.size.width)) }
        w.on_mouse_event(move |_: &MouseMoveEvent, phase, w, _| if phase.capture() && hit.is_hovered(w) != over { w.refresh() });
    }).size_full())
}
/// The game's coin with an X that closes a window, lit under the mouse.
pub fn close_coin(set: crate::art::Set) -> Div {
    div().flex_none().size(px(22.)).child(canvas(|b, w, _| w.insert_hitbox(b, HitboxBehavior::Normal), move |b, hit, w, _| {
        let over = hit.is_hovered(w);
        if let Some(img) = set.get(if over { "close-hover" } else { "close" }) { crate::art::whole(w, &img, b) }
        w.on_mouse_event(move |_: &MouseMoveEvent, phase, w, _| if phase.capture() && hit.is_hovered(w) != over { w.refresh() });
    }).size_full())
}
/// The round "i" with its words on hover.
pub fn info(id: impl Into<ElementId>, text: &str) -> Stateful<Div> {
    coin_of("info", 24.).placed(id).cursor(crate::cursors::HELP).tooltip_show_delay(std::time::Duration::ZERO).tooltip(crate::widgets::help_tip(text.to_string()))
}
/// A small "?" after a number, with how it came about on hover: the help format, as `info`.
pub fn ask(id: impl Into<ElementId>, text: impl Into<SharedString> + 'static) -> Stateful<Div> {
    div().placed(id).flex_none().size(crate::look::tall(14.)).flex().items_center().justify_center().rounded_full().border_1().border_color(LINE_STRONG).text_size(px(9.)).line_height(gpui::relative(1.)).text_color(DIM)
        .cursor(crate::cursors::HELP).hover(|s| s.text_color(FG).border_color(GOLD)).child("?").tooltip_show_delay(std::time::Duration::ZERO).tooltip(crate::widgets::help_tip(text))
}
/// A tooltip in two parts: a bold line with small words under it, then after a line `title` over each of `lines`, its name bold.
pub fn parted_tip(head: String, foot: String, title: &'static str, lines: Vec<(String, String)>) -> impl Fn(&mut Window, &mut App) -> gpui::AnyView + 'static {
    move |_, cx| cx.new(|_| Parted { head: head.clone().into(), foot: foot.clone().into(), title, lines: lines.clone() }).into()
}
struct Parted { head: SharedString, foot: SharedString, title: &'static str, lines: Vec<(String, String)> }
impl gpui::Render for Parted {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        let said = std::iter::once(self.head.to_string()).chain(self.lines.iter().map(|(n, t)| format!("{n}: {t}"))).collect::<Vec<_>>().join(" / ");
        crate::widgets::tip_frame().debug_selector(|| "tip".into()).max_w(px(320.)).relative().children(crate::places::spot(|| "hint")).children(crate::places::word(|| said))
            .child(div().font_weight(FontWeight::SEMIBOLD).child(self.head.clone())).when(!self.foot.is_empty(), |d| d.child(div().mt(px(2.)).text_color(DIM).child(self.foot.clone())))
            .when(!self.lines.is_empty(), |d| d.child(div().mt(px(8.)).pt(px(6.)).border_t_1().border_color(LINE_STRONG).label(MD).text_color(GOLD).child(self.title))
                .children(self.lines.iter().map(|(name, text)| div().mt(px(4.)).text_color(DIM).child(gpui::StyledText::new(format!("{name}: {text}")).with_highlights([(0..name.len() + 1, gpui::HighlightStyle { font_weight: Some(FontWeight::SEMIBOLD), color: Some(FG.into()), ..Default::default() })])))))
    }
}
/// A bare icon to click (w-icon-btn).
pub fn icon_button(id: impl Into<ElementId>, sign: char, title: impl Into<SharedString>) -> Stateful<Div> {
    let title: SharedString = title.into();
    bare_icon(id, sign).tooltip(tip(title))
}
/// The same with no words of its own yet: they get the key that does it too (`tip_acts`).
pub fn bare_icon(id: impl Into<ElementId>, sign: char) -> Stateful<Div> {
    div().placed(id).flex_none().size(px(20.)).flex().items_center().justify_center().rounded(px(2.)).text_color(DIM).cursor_pointer().reach()
        .hover(|s| s.text_color(FG).bg(PANEL_2)).child(icon(sign, XS))
}
/// A small flat button (WButton ghost, sm).
pub fn ghost(id: impl Into<ElementId>) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().gap(px(5.)).h(crate::look::tall(22.)).px(px(7.)).rounded(px(2.)).border_1().border_color(NONE)
        .label(MD).spaced(0.03).text_color(c(0xab774c)).cursor_pointer().reach().hover(|s| s.text_color(c(0xfff3d6)))
}
/// The square switch of the step popover, 22 by 12.
pub fn switch(id: impl Into<ElementId>, is_on: bool) -> Stateful<Div> {
    div().placed(id).relative().flex_none().w(px(22.)).h(px(12.)).rounded(px(2.)).border_1().bg(c(0)).cursor_pointer()
        .border_color(if is_on { ACCENT } else { LINE })
        .child(div().absolute().top(px(1.)).left(px(if is_on { 11. } else { 1. })).size(px(8.)).bg(if is_on { GOLD_HI } else { c(0x555555) }))
}
/// On or off, as the game's options have it: a coin, ticked when on (WToggle).
pub fn check(id: impl Into<ElementId>, is_on: bool) -> Stateful<Div> {
    coin_of(if is_on { "checkbox-on" } else { "checkbox-off" }, 28.).placed(id).cursor_pointer()
}
/// The loot filter's: a coin that slides, with its state written beside it (data-w-switches).
pub fn slide(id: impl Into<ElementId>, is_on: bool) -> Stateful<Div> {
    let (high, coin) = (crate::look::tall(20.), coin_of(if is_on { "checkbox-on" } else { "checkbox-off" }, 18.));
    let word = div().flex_1().flex().justify_center().label(px(10.)).spaced(0.06).line_height(px(12.)).text_color(if is_on { GOLD_HI } else { FAINT }).child(if is_on { "On" } else { "Off" });
    div().placed(id).flex().flex_none().items_center().w(crate::look::tall(46.)).h(high).border_1().border_color(if is_on { FRAME_LIT } else { FRAME }).rounded(px(2.)).bg(WELL)
        .shadow(vec![shadow(0., 0., 0., 1., c(0), false), shadow(0., 1., 4., 0., c(0), true)]).cursor_pointer().hover(|s| s.border_color(FRAME_HI))
        .map(|d| if is_on { d.child(word).child(coin) } else { d.child(coin).child(word) })
}
/// A switch and its words.
pub fn toggle(id: impl Into<ElementId>, is_on: bool, words: impl Into<SharedString>, set: On<bool>) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().gap(px(8.)).body(MD).text_color(FG).cursor_pointer().reach()
        .on_click(move |_, w, cx| set(!is_on, w, cx)).child(check("switch", is_on)).child(words.into())
}
/// A chip that holds a control (StepPopover's .chip).
pub fn control(id: impl Into<ElementId>) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().gap(px(5.)).px(px(7.)).py(px(2.)).border_1().border_color(LINE).bg(c(0x0f0c09)).rounded(px(2.)).num(XS).text_color(FG)
}
/// A line that says a list is empty (WEmpty).
pub fn empty(text: impl Into<SharedString>) -> Div {
    div().flex().flex_1().items_center().justify_center().p(px(24.)).body(MD).text_color(DIM).text_center().child(div().max_w(px(420.)).child(text.into()))
}

/// Words with a dotted line under them: they can be clicked or say more (text-decoration: underline dotted).
pub fn dotted(words: impl Into<SharedString>) -> Div {
    div().relative().child(words.into()).child(canvas(|_, _, _| (), |b, _, w, _| {
        let style = w.text_style();
        let size = f32::from(style.font_size.to_pixels(w.rem_size()));
        // Three under the letters' foot.
        let y = px((f32::from(b.center().y) + size * 0.36 + 3.).min(f32::from(b.bottom())).floor());
        let mut x = b.left().floor();
        while x < b.right() { w.paint_quad(fill(Bounds::new(point(x, y), gpui::size(px(1.), px(1.))), style.color)); x += px(2.) }
    }).absolute().top_0().left_0().size_full())
}

/// How wide a text is in one of the app's fonts.
pub fn text_width(text: &str, family: &'static str, size: f32, window: &Window) -> f32 { spaced_width(text, family, 0., size, window) }
/// The same with its letters `spaced`.
pub fn spaced_width(text: &str, family: &'static str, em: f32, size: f32, window: &Window) -> f32 {
    let features = if em == 0. { Default::default() } else { FontFeatures::default().with_letter_spacing(em) };
    let run = TextRun { len: text.len(), font: Font { weight: FontWeight::NORMAL, features, ..font(family) }, color: FG.into(), background_color: None, underline: None, strikethrough: None };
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
