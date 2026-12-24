//! Buttons, chips and tooltips as today's controls.css draws them.
use super::theme::*;
use gpui::{AnyElement, AnyView, App, Context, Div, ElementId, Render, SharedString, Stateful, Window, div, prelude::*, px, relative};

pub fn button(id: impl Into<ElementId>) -> Stateful<Div> {
    div().id(id).flex().flex_none().items_center().justify_center().gap(px(6.)).px(px(8.)).h(crate::look::tall(24.))
        .label(MD).text_color(GOLD).bg(BEVEL).border_1().border_color(FRAME).rounded(px(2.)).shadow(bevel_shadow())
        .cursor_pointer().hover(|s| s.border_color(FRAME_HI).text_color(GOLD_HI))
}

/// An item chip of the header: a dark well, gold when its filter is on.
pub fn chip(id: impl Into<ElementId>, on: bool) -> Stateful<Div> {
    div().id(id).flex().flex_none().items_center().gap(px(4.)).h(crate::look::tall(24.)).px(px(8.))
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

struct Tip(SharedString);
impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        tip_frame().max_w(px(320.)).child(self.0.clone())
    }
}
pub fn tip_frame() -> Div {
    div().px(px(9.)).py(px(6.)).bg(TIP_BG).border_1().border_color(FRAME).rounded(px(2.))
        .shadow(vec![shadow(0., 0., 0., 1., c(0), false), shadow(0., 10., 30., 0., ca(0, 0.6), false)])
        .num(px(12.)).line_height(relative(1.45)).text_color(FG)
}
/// For `.tooltip(tip("..."))`.
pub fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView {
    let text = text.into();
    move |_, cx| cx.new(|_| Tip(text.clone())).into()
}

/// An item's picture: the game's own (`/images/…`) or from its site, empty until it's in.
pub fn item_picture(icon: &str, size: f32) -> AnyElement {
    if let Some(own) = icon.strip_prefix("/images/") { return picture(own, size) }
    let url: SharedString = icon.to_owned().into();
    let source = gpui::ImageSource::Custom(std::sync::Arc::new(move |w: &mut Window, cx: &mut App| super::art::web(&url, w, cx).map(Ok)));
    gpui::img(source).size(px(size)).object_fit(gpui::ObjectFit::Contain).flex_none().into_any_element()
}
/// The same, with something to show when the picture can't be had.
pub fn picture_or(icon: &str, size: f32, instead: impl Fn() -> AnyElement + 'static) -> AnyElement {
    if let Some(own) = icon.strip_prefix("/images/") { return if super::art::image(own).is_some() { picture(own, size) } else { instead() } }
    let url: SharedString = icon.to_owned().into();
    let source = gpui::ImageSource::Custom(std::sync::Arc::new(move |w: &mut Window, cx: &mut App| {
        if super::art::web_failed(&url, w, cx) { return Some(Err(gpui::ImageCacheError::Asset("no picture".into()))) }
        super::art::web(&url, w, cx).map(Ok)
    }));
    gpui::img(source).size(px(size)).object_fit(gpui::ObjectFit::Contain).flex_none().with_fallback(instead).into_any_element()
}
pub fn picture(path: &str, size: f32) -> AnyElement {
    match super::art::image(path) {
        Some(img) => gpui::img(img).w(px(size)).h(px(size)).flex_none().into_any_element(),
        None => div().size(px(size)).flex_none().into_any_element(),
    }
}

/// A key, as it's named on the keyboard.
pub fn key_cap(key: &'static str) -> Div {
    div().flex_none().num(XS).line_height(px(14.)).px(px(5.)).border_1().border_b_2().border_color(LINE_STRONG).rounded(px(2.)).text_color(FG).child(key)
}
