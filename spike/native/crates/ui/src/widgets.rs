//! Buttons, chips and tooltips as today's controls.css draws them.
use super::places::{Placed as _, spot, word};
use super::art::Set;
use super::theme::*;
use gpui::{Bounds, HitboxBehavior, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, canvas, AnyElement, AnyView, App, Context, Div, ElementId, Render, Rgba, SharedString, Stateful, Window, div, prelude::*, px, relative};

/// A button of a tool's window: the game's own metal plate, lit under the mouse and dark when held,
/// as today's `.w-btn`. All are of one height, and what's next looks like any other.
pub fn button(id: impl Into<ElementId>) -> Stateful<Div> { button_in(crate::look::worn(), id) }
pub fn button_in(set: Set, id: impl Into<ElementId>) -> Stateful<Div> {
    let (end, ink) = if set == Set::Poe2 { (20., c(0xe3cf9e)) } else { (16., c(0xf1c48c)) };
    div().placed(id).relative().flex().flex_none().items_center().justify_center().gap(px(6.)).px(px(end + 4.)).h(crate::look::row_height()).whitespace_nowrap()
        .label(MD).spaced(0.04).text_color(ink).cursor_pointer().hover(|s| s.text_color(c(0xfff3d6))).child(plate(set, end, false))
}
/// One of a few choices, each a plate, the picked one lit (`.w-plates`).
pub fn choice(id: impl Into<ElementId>, lit: bool) -> Stateful<Div> {
    let set = crate::look::worn();
    let end = if set == Set::Poe2 { 20. } else { 16. };
    div().placed(id).relative().flex().flex_none().items_center().justify_center().px(px(end + 2.)).h(crate::look::row_height()).whitespace_nowrap()
        .body(MD).text_color(if lit { c(0xfff3d6) } else { c(0xc9a77a) }).cursor_pointer().hover(|s| s.text_color(c(0xfff3d6))).child(plate(set, end, lit))
}
/// The compact plate that stands in a title bar.
pub fn bar_button(id: impl Into<ElementId>) -> Stateful<Div> {
    let set = crate::look::worn();
    let ink = if set == Set::Poe2 { c(0xe3cf9e) } else { c(0xf1c48c) };
    div().placed(id).relative().flex().flex_none().items_center().justify_center().gap(px(4.)).px(px(11.)).h(crate::look::tall(24.)).whitespace_nowrap()
        .label(SM).spaced(0.04).text_color(ink).cursor_pointer().hover(|s| s.text_color(c(0xfff3d6))).child(plate(set, 10., false))
}
thread_local! { /** The plate that is held down. */ static HELD: std::cell::Cell<Option<Bounds<Pixels>>> = const { std::cell::Cell::new(None) }; }
/// The art behind a button, `end` wide at each side, lit as under the mouse where asked: for one with a size of its own, which is `relative()`.
pub fn plate(set: Set, end: f32, lit: bool) -> impl IntoElement {
    canvas(|b, w, _| w.insert_hitbox(b, HitboxBehavior::Normal), move |b, hit, w, _| {
        let over = hit.is_hovered(w);
        let name = if lit || over && HELD.get() != Some(b) { "button-hover" } else if !over { "button" } else { "button-pressed" };
        if let Some(img) = set.get(name) { crate::art::plate(w, &img, b, if set == Set::Poe2 { 30. } else { 21. }, end) }
        w.on_mouse_event(move |e: &MouseDownEvent, phase, w, _| if phase.capture() {
            if e.button == MouseButton::Left && hit.is_hovered(w) { HELD.set(Some(b)); w.refresh() } else if HELD.get() == Some(b) { HELD.set(None) }
        });
        w.on_mouse_event(|_: &MouseUpEvent, phase, w, _| if phase.capture() && HELD.take().is_some() { w.refresh() });
    }).absolute().inset_0()
}
/// The bronze button of the price check and of an offer's steps, which are no plates today either.
pub fn bevel(id: impl Into<ElementId>) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().justify_center().gap(px(6.)).px(px(8.)).h(crate::look::tall(24.))
        .label(MD).spaced(0.03).text_color(GOLD).bg(BEVEL).border_1().border_color(FRAME).rounded(px(2.)).shadow(bevel_shadow())
        .cursor_pointer().hover(|s| s.border_color(FRAME_HI).text_color(GOLD_HI))
}

/// An item chip of the header: a dark well, gold when its filter is on.
pub fn chip(id: impl Into<ElementId>, on: bool) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().gap(px(4.)).h(crate::look::tall(24.)).px(px(8.))
        .label(MD).bg(c(0x0f0b07)).border_1().rounded(px(2.)).shadow(vec![shadow(0., 1., 2., 0., c(0), true)]).cursor_pointer()
        .map(|d| if on { d.border_color(c(0xc8a25a)).text_color(GOLD_HI) } else { d.border_color(c(0x3a2c18)).text_color(c(0x8f897e)) })
}

/// A gold line that parts groups of mods.
pub fn separator() -> Div {
    div().h(px(1.)).mx(px(30.)).my(px(6.)).bg(GOLD_FADE)
}

/// Text over busy art: the letters with a soft black edge, as CSS text-shadow gives.
pub fn shaded(text: SharedString) -> Div {
    let copy = |x: f32, y: f32, a: f32| div().absolute().left(px(x)).top(px(y)).text_color(ca(0, a)).child(text.clone());
    let ring = |r: f32, a: f32| [(r, 0.), (-r, 0.), (0., r), (0., -r), (r * 0.7, r * 0.7), (-r * 0.7, r * 0.7), (r * 0.7, -r * 0.7), (-r * 0.7, -r * 0.7)].map(|(x, y)| copy(x, y, a));
    div().relative().whitespace_nowrap().children(ring(3., 0.12)).children(ring(2., 0.2)).children(ring(1., 0.45)).child(copy(0., 1., 0.9))
        .child(div().relative().child(text.clone()))
}

/// What stands in for a part whose drawing failed; a report was written then.
pub fn fault(_: &mut Window, _: &mut App) -> AnyElement {
    div().px(px(8.)).py(px(4.)).num(SM).text_color(DOWN).bg(ca(0xe0675a, 0.1)).border_1().border_color(ca(0xe0675a, 0.3)).rounded(px(2.))
        .child("This part couldn't be drawn. The rest still works.").into_any_element()
}

/// The pop-ups' ground and shadow; the frame is `edge` wide.
pub fn sheet(set: Set, edge: f32, z: f32) -> Div {
    div().absolute().inset_0()
        .shadow(vec![shadow(0., 0., 0., 1., c(0), false), shadow(0., 8., 24., 0., ca(0, 0.7), false)])
        .child(canvas(|_, _, _| (), move |b, _, w, _| super::art::sheet(w, set, b, edge, z)).absolute().inset_0())
        .child(div().absolute().inset(px(edge)).shadow(vec![shadow(0., 0., 12. * z, 2. * z, ca(0, 0.45), true)]))
}
/// `menu` in the game's frame for what opens over a window, as today's `data-w-popup`.
pub fn on_sheet(menu: impl IntoElement) -> Div {
    div().relative().occlude().p(px(6.)).child(sheet(crate::look::worn(), 6., 1.)).child(crate::look::dented(menu))
}

/// What only shows something, in the same frame: it takes no clicks of its own.
pub fn framed(card: impl IntoElement) -> Div {
    div().relative().p(px(6.)).child(sheet(crate::look::worn(), 6., 1.)).child(div().relative().child(card))
}

/// A note of what was just done, in the pop-ups' frame, with its `undo_word` and the keys that press it (ToastRow.vue).
/// Never cut short: a long one wraps. It takes no clicks of its own, `occlude` is for whoever shows it.
pub fn note(text: impl Into<SharedString>, undo: Option<Stateful<Div>>) -> Div {
    let (text, keys) = (text.into(), undo.is_some());
    div().relative().flex().items_center().gap(px(8.)).max_w(px(372.)).pl(px(16.)).pr(px(12.)).py(px(11.)).child(sheet(crate::look::worn(), 6., 1.)).body(SM).text_color(FG)
        .child(div().relative().min_w_0().child(text.clone()).children(word(|| text))).children(undo)
        .when(keys, |d| d.child(crate::parts::bits::keys("Ctrl + Z").relative()))
}
pub fn undo_word(id: impl Into<ElementId>) -> Stateful<Div> {
    div().placed(id).relative().flex_none().px(px(4.)).text_color(ACCENT).font_weight(gpui::FontWeight::SEMIBOLD).cursor_pointer().hover(|s| s.underline()).child("Undo")
}

struct Tip(SharedString);
impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let plain = crate::parts::bits::words(&self.0);
        tip_frame().debug_selector(|| "tip".into()).max_w(px(320.)).relative().children(spot(|| "hint")).children(word(|| plain.clone())).children(spot(|| format!("tip {plain}"))).child(crate::parts::help::said(&self.0))
    }
}
pub fn tip_frame() -> Div {
    div().relative().px(px(15.)).py(px(12.)).child(sheet(crate::look::worn(), 6., 1.))
        .num(px(12.)).line_height(relative(1.45)).text_color(FG)
}
/// For `.tooltip(tip("..."))`. `[[Scroll]] to change` draws the mouse or the key, and a line that starts with one is small and dim.
pub fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView {
    let text = text.into();
    move |_, cx| cx.new(|_| Tip(text.clone())).into()
}

/// The card of a help mark, with its bold names, lists and keys (`parts::help`).
pub fn help_tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView { crate::parts::help::card(text, vec![]) }
/// Said while the tooltip of a thing in the game is made that isn't made with `kept::wrap`: it
/// stands beside the mouse and goes along, after `wait` ms.
pub fn beside_the_mouse(wait: u64) {
    gpui::tooltip_is(gpui::TipKind::Item { around: px(0.) });
    gpui::tooltip_waits(std::time::Duration::from_millis(wait));
}

/// A line that ends in "…" where it doesn't fit. As any such text it then shows whole on hover, unless what it stands in has a tooltip.
pub fn whole(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Stateful<Div> {
    let text = text.into();
    div().id(id).min_w_0().truncate().child(text.clone()).children(word(|| text.clone()))
}
/// A text that was cut off, whole.
pub(crate) fn whole_tip(text: SharedString, _: &mut Window, cx: &mut App) -> AnyView { cx.new(|_| Tip(text)).into() }

/// What the mouse does with a thing, said under its name: a small mouse with
/// the part that does it lit, and a word (mouse-glyph.ts).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act { Click, Right, Wheel, Twice, Drag }
impl Act {
    /// "click:Open|right:Menu", as the page writes them.
    pub fn read(all: &str) -> Vec<(Act, SharedString)> {
        all.split('|').filter_map(|one| {
            let (act, word) = one.split_once(':').unwrap_or((one, ""));
            let act = match act.trim() { "click" => Act::Click, "right" => Act::Right, "wheel" => Act::Wheel, "dbl" => Act::Twice, "drag" => Act::Drag, _ => return None };
            Some((act, word.trim().to_string().into()))
        }).collect()
    }
    /// The one a text names between `[[` and `]]`.
    pub fn named(key: &str) -> Option<Act> {
        Some(match key { "Click" => Act::Click, "Right-click" => Act::Right, "Scroll" | "Wheel" => Act::Wheel, "Double-click" => Act::Twice, "Drag" => Act::Drag, _ => return None })
    }
    pub fn sign(self) -> Div {
        let mouse = |lit: Div| div().relative().flex_none().w(px(9.)).h(px(12.)).rounded(px(4.)).border_1().border_color(Rgba { a: 0.75, ..DIM }).child(lit.absolute().bg(ACCENT));
        let left = || mouse(div().left_0().top_0().w(px(3.5)).h(px(5.)).rounded_tl(px(3.)));
        match self {
            Act::Click => left(),
            Act::Twice => div().flex().gap(px(1.)).child(left()).child(left()),
            Act::Right => mouse(div().right_0().top_0().w(px(3.5)).h(px(5.)).rounded_tr(px(3.))),
            Act::Wheel => mouse(div().left(px(2.5)).top(px(1.5)).w(px(2.)).h(px(3.)).rounded(px(1.))),
            Act::Drag => icon('\u{f0b2}', px(11.)).text_color(ACCENT),
        }
    }
}
struct Acts { text: SharedString, acts: Vec<(Act, SharedString)>, keys: Option<SharedString> }
impl Render for Acts {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        tip_frame().max_w(px(300.)).relative().children(spot(|| "hint")).children(word(|| crate::parts::bits::words(&self.text))).children(spot(|| format!("tip {}", crate::parts::bits::words(&self.text)))).child(crate::parts::help::said(&self.text)).children((!self.acts.is_empty()).then(|| div().flex().flex_wrap().gap_x(px(10.)).gap_y(px(4.)).mt(px(4.)).text_size(XS).text_color(DIM)
            .children(self.acts.iter().map(|(act, word)| div().flex().items_center().gap(px(4.)).whitespace_nowrap().child(act.sign()).child(word.clone())))))
            .children(self.keys.as_ref().map(|k| div().flex().gap(px(3.)).mt(px(5.)).children(k.split(" + ").map(|k| div().num(XS).line_height(px(14.)).px(px(5.)).border_1().border_b_2().border_color(LINE_STRONG).rounded(px(2.)).child(k.to_string())))))
    }
}
pub fn tip_acts(text: impl Into<SharedString>, acts: Vec<(Act, SharedString)>, keys: Option<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView {
    let text = text.into();
    move |_, cx| cx.new(|_| Acts { text: text.clone(), acts: acts.clone(), keys: keys.clone() }).into()
}

/// An item's picture: the game's own (`/images/…`) or from its site, empty until it's in.
/// Square even so: gpui gives a picture its own shape, and in a plain box that
/// beats the height, so a dagger hung out of its tile.
pub fn item_picture(icon: &str, size: f32) -> AnyElement {
    if let Some(own) = icon.strip_prefix("/images/") { return picture(own, size) }
    let url: SharedString = icon.to_owned().into();
    let source = gpui::ImageSource::Custom(std::sync::Arc::new(move |w: &mut Window, cx: &mut App| super::art::web(&url, w, cx).map(Ok)));
    gpui::img(source).size(px(size)).aspect_square().object_fit(gpui::ObjectFit::Contain).flex_none().into_any_element()
}
/// The same, with something to show when the picture can't be had.
pub fn picture_or(icon: &str, size: f32, instead: impl Fn() -> AnyElement + 'static) -> AnyElement {
    if let Some(own) = icon.strip_prefix("/images/") { return if super::art::image(own).is_some() { picture(own, size) } else { instead() } }
    let url: SharedString = icon.to_owned().into();
    let source = gpui::ImageSource::Custom(std::sync::Arc::new(move |w: &mut Window, cx: &mut App| {
        if super::art::web_failed(&url, w, cx) { return Some(Err(gpui::ImageCacheError::Asset("no picture".into()))) }
        super::art::web(&url, w, cx).map(Ok)
    }));
    gpui::img(source).size(px(size)).aspect_square().object_fit(gpui::ObjectFit::Contain).flex_none().with_fallback(instead).into_any_element()
}
/// The same with a small dim sign until the picture is in, and for good when it can't be had (WIcon's fallback).
pub fn picture_or_sign(icon_: Option<&str>, size: f32, sign: char) -> AnyElement {
    let instead = move || div().flex_none().size(px(size)).flex().items_center().justify_center().text_color(crate::parts::look::DIM).child(icon(sign, px(size * 0.7))).into_any_element();
    let Some(at) = icon_ else { return instead() };
    if at.starts_with("/images/") { return picture_or(at, size, instead) }
    let url: SharedString = at.to_owned().into();
    let source = gpui::ImageSource::Custom(std::sync::Arc::new(move |w: &mut Window, cx: &mut App| {
        if super::art::web_failed(&url, w, cx) { return Some(Err(gpui::ImageCacheError::Asset("no picture".into()))) }
        super::art::web(&url, w, cx).map(Ok)
    }));
    gpui::img(source).size(px(size)).aspect_square().object_fit(gpui::ObjectFit::Contain).flex_none().with_fallback(instead).with_loading(instead).into_any_element()
}
/// The picture itself, once it's in: what a cursor is made of.
pub fn pixels(icon: &str, w: &mut Window, cx: &mut App) -> Option<std::sync::Arc<gpui::RenderImage>> {
    match icon.strip_prefix("/images/") { Some(own) => super::art::image(own), None => super::art::web(icon, w, cx) }
}
pub fn picture(path: &str, size: f32) -> AnyElement {
    match super::art::image(path) {
        Some(img) => gpui::img(img).size(px(size)).aspect_square().flex_none().into_any_element(),
        None => div().size(px(size)).flex_none().into_any_element(),
    }
}

/// The same for what is switched off: grey, and faint.
pub fn grey_picture(path: &str, size: f32) -> AnyElement {
    match super::art::image(path) {
        Some(img) => gpui::img(img).grayscale(true).size(px(size)).aspect_square().flex_none().opacity(0.45).into_any_element(),
        None => div().size(px(size)).flex_none().into_any_element(),
    }
}

/// A key, as it's named on the keyboard.
/// "Wheel", with the mouse it's on.
pub fn wheel_cap() -> Div { key_cap("").flex().items_center().gap(px(4.)).child(Act::Wheel.sign()).child("Wheel") }
pub fn key_cap(key: impl Into<SharedString>) -> Div {
    div().flex_none().num(XS).line_height(px(14.)).px(px(5.)).border_1().border_b_2().border_color(CHIP_LINE).bg(CHIP_GROUND).rounded(px(2.)).text_color(FG).child(key.into())
}
