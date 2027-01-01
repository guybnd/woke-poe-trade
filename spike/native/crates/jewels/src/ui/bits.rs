//! What the tabs are drawn with: a tag's picture, its chip, tick boxes, boxes for a number, and the bar at the foot.
use woke_ui::steps::{Stepped, Steps};
use super::U;
use crate::tags::look_of;
use gpui::{AnyElement, App, Bounds, ClickEvent, Div, ElementId, Entity, Hsla, Pixels, Rgba, SharedString, Stateful, TextAlign, Window, div, prelude::*, px};
use serde_json::Value;
use std::rc::Rc;
use woke_panel::save_box::bookmark;
use woke_ui::look::tall;
use woke_ui::parts::bits::icon_button;
use woke_ui::parts::choose::number_field;
use woke_ui::parts::look::*;
use woke_ui::parts::price::coin_file;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::search::search;
use woke_ui::parts::states::chip_button;
use woke_ui::parts::{On, on};
use woke_ui::places::{Placed as _, word};
use woke_ui::text_input::{Field, well};
use woke_ui::widgets::{button, picture, tip};

pub const NONE: Rgba = ca(0, 0.);
/// A mod's line, as the game has it.
pub const MOD: Rgba = MAGIC;
pub fn grow() -> Div { div().flex_1() }
pub fn small(text: impl Into<SharedString>) -> Div { div().body(SM).text_color(DIM).child(text.into()) }
pub fn primary(id: impl Into<ElementId>) -> Stateful<Div> { button(id).reach().bg(BEVEL_PRIMARY).border_color(FRAME_LIT).text_color(GOLD_HI) }
/// A head over a part of a tab, on a line.
pub fn head() -> Div { div().flex().flex_none().items_center().gap(px(6.)).min_h(tall(25.)).pb(px(2.)).body(SM).border_b_1().border_color(LINE) }

/// A tag's passive, round like a point of the tree; a plain node for one that has none.
pub fn tag_icon(name: &str, size: f32, poe2: bool) -> AnyElement {
    let art = look_of(name).picture(poe2).and_then(|p| woke_ui::art::image(p.strip_prefix("/images/")?));
    let rim = if poe2 { c(0x77705f) } else { c(0x8a6d3e) };
    let size = tall(size);
    div().flex().flex_none().items_center().justify_center().size(size + px(2.)).rounded_full().border_1().border_color(rim)
        .map(|d| match art { Some(a) => d.child(gpui::img(a).size(size).aspect_square().rounded_full()), None => d.bg(c(0x282219)) }).into_any_element()
}
#[derive(Clone, Copy, Default)]
pub struct Tagged { pub lit: bool, /** The build has it by itself. */ pub found: bool, /** Its main skill has. */ pub main: bool, pub count: Option<usize> }
pub use woke_base::text::game_caps as tag_name;
pub fn tag_chip(id: impl Into<ElementId>, name: &'static str, t: Tagged, poe2: bool) -> Stateful<Div> {
    chip_button(id, t.lit).relative().child(div().opacity(if t.lit { 1. } else { 0.45 }).child(tag_icon(name, 13., poe2))).child(tag_name(name))
        .when(t.found, |d| d.child(div().text_color(GOLD_HI).child("•"))).when(t.main, |d| d.child(icon('\u{f521}', px(8.)).text_color(GOLD_HI)))
        .children(t.count.map(|n| div().num(XS).text_color(DIM).child(n.to_string())))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Box { Off, On, /** Some of what is under it. */ Some, Must }
/// The square tick box; gold when on, with a lock when it must be.
pub fn tick(state: Box) -> Div {
    let sign = match state { Box::Must => Some('\u{f023}'), Box::Some => Some('\u{f068}'), _ => None };
    div().flex().flex_none().items_center().justify_center().size(tall(13.)).rounded(px(2.)).border_1()
        .map(|d| match state { Box::Off => d.border_color(CHIP_LINE).bg(CHIP_GROUND), Box::Some => d.border_color(GOLD_HI).bg(Rgba { a: 0.55, ..GOLD_HI }), _ => d.border_color(GOLD_HI).bg(GOLD_HI) })
        .children(sign.map(|s| icon(s, px(7.)).text_color(PANEL_SOLID)))
}
pub fn tick_button(id: impl Into<ElementId>, state: Box, title: impl Into<SharedString> + 'static) -> Stateful<Div> { tick(state).placed(id).cursor_pointer().reach().hover(|s| s.border_color(GOLD_HI)).tooltip(tip(title)) }

/// A search box, by a name.
pub fn finder(id: &'static str, field: &Entity<Field>, width: f32, w: &Window, cx: &App) -> Stateful<Div> { div().placed(id).flex_none().child(search(field, width, w, cx)) }
/// A number in a box of the bar, with its sign before it.
#[allow(clippy::too_many_arguments)]
pub fn number(id: &'static str, sign: AnyElement, v: impl Into<Stepped>, none: impl Into<SharedString>, title: &'static str, set: On<Option<f64>>, w: &mut Window, cx: &mut App) -> Stateful<Div> {
    let (field, focused) = number_field(id, v, none, set, w, cx);
    field.update(cx, |f, _| f.set_align(TextAlign::Left));
    well(focused).placed(SharedString::from(format!("{id}-box"))).flex().flex_none().items_center().gap(px(4.)).h(tall(24.)).px(px(5.)).child(sign).child(div().w(px(46.)).child(field)).tooltip(tip(title))
}
/// A number in a row: bare until it's wanted. `width` with its edges.
pub fn bare_number(id: impl Into<SharedString>, v: impl Into<Stepped>, width: f32, ink: impl Into<Hsla>, set: On<Option<f64>>, w: &mut Window, cx: &mut App) -> Stateful<Div> {
    let id: SharedString = id.into();
    let (field, focused) = number_field(id.clone(), v, "", set, w, cx);
    field.update(cx, |f, _| { f.set_colour(ink); f.set_align(TextAlign::Right) });
    div().placed(SharedString::from(format!("{id}-box"))).flex_none().w(woke_ui::look::wide(width)).h(tall(20.)).flex().items_center().px(px(3.)).border_1().rounded(px(2.))
        .map(|d| if focused { d.border_color(LINE_STRONG).bg(WELL) } else { d.border_color(NONE).hover(|s| s.border_color(LINE_STRONG).bg(WELL)) })
        .num(MD).on_click(|_, _, cx| cx.stop_propagation()).child(div().flex_1().min_w_0().child(field))
}

/// A number in a well of its own. `none`: what an empty one shows.
pub fn boxed_number(id: impl Into<SharedString>, v: impl Into<Stepped>, none: impl Into<SharedString>, width: f32, set: On<Option<f64>>, w: &mut Window, cx: &mut App) -> Stateful<Div> {
    let id: SharedString = id.into();
    let (field, focused) = number_field(id.clone(), v, none, set, w, cx);
    field.update(cx, |f, _| f.set_align(TextAlign::Right));
    well(focused).placed(SharedString::from(format!("{id}-box"))).flex().flex_none().items_center().w(woke_ui::look::wide(width)).h(tall(20.)).px(px(4.)).num(MD).child(div().flex_1().min_w_0().child(field))
}

/// The search, or why there is none; with it what to say when something is left out of it.
pub type Ask = Rc<dyn Fn() -> Result<(Value, Option<String>), &'static str>>;
/// The bar at the foot of every tab: its own switches, the rule in a few words with the whole of it on
/// hover, the highest price, then Clear, Save and Search.
pub struct Foot {
    pub own: Vec<AnyElement>,
    /// Musts, and the rest: "1 of 6".
    pub rule: Option<(usize, String)>,
    pub tip: String,
    pub max_div: Option<f64>,
    pub set_max: On<Option<f64>>,
    pub can: bool,
    pub clear: On<()>,
    pub ask: Ask,
    pub title: Rc<dyn Fn() -> String>,
    pub warn: Option<String>,
}
pub fn max_box(id: &'static str, v: Option<f64>, set: On<Option<f64>>, u: &U, w: &mut Window, cx: &mut App) -> Stateful<Div> {
    number(id, picture(coin_file("div", u.s.poe2), 16.), Steps::from(0.).by(0.5).at(v), "any", "Highest price, in divines. Empty: any price.", on(move |v: Option<f64>, w: &mut Window, cx: &mut App| set(v.filter(|v| *v > 0.), w, cx)), w, cx)
}
pub fn clear_button(can: bool, clear: On<()>) -> Stateful<Div> {
    icon_button("clear-picks", '\u{f12d}', "Clear the picks").text_color(GOLD).map(|d| if can { d.on_click(move |_, w, cx| clear((), w, cx)) } else { d.opacity(0.4).cursor_default() })
}
/// `can`: there is something to search for.
pub fn search_button(can: bool, u: &U, ask: Ask) -> Stateful<Div> {
    let u = u.clone();
    primary("search").min_w(px(70.)).map(|d| if can { d.on_click(move |_: &ClickEvent, _, cx| u.search(&ask, cx)) } else { d.opacity(0.5).cursor_default() }).children(word(|| "Search")).child("Search")
}
/// The rule in a few words, with the whole of it on hover. `must`: how many there have to be.
pub fn rule_chip((must, text): (usize, String), whole: String) -> Stateful<Div> {
    let (first, rest) = text.split_once(' ').map_or((text.clone(), String::new()), |(a, b)| (a.into(), format!(" {b}")));
    div().placed("rule").flex().flex_none().items_center().gap(px(4.)).h(tall(24.)).px(px(7.)).border_1().border_color(LINE_STRONG).rounded(px(2.)).num(SM).text_color(FG).whitespace_nowrap().children(word(|| text.clone()))
        .when(must > 0, |d| d.child(div().flex().items_center().gap(px(3.)).text_color(GOLD_HI).child(icon('\u{f023}', px(9.))).child(must.to_string())).when(!text.is_empty(), |d| d.child(div().text_color(DIM).child("+"))))
        .when(!text.is_empty(), |d| d.child(div().flex().child(div().bold().text_color(GOLD_HI).child(first)).child(SharedString::from(rest.replace(' ', "\u{a0}"))))).tooltip(tip(whole))
}
pub fn foot(f: Foot, u: &U, w: &mut Window, cx: &mut App) -> AnyElement {
    let rule = f.rule.map(|r| rule_chip(r, f.tip));
    let save = save_mark(u, f.can, &f.ask, f.title, cx);
    div().flex().flex_none().flex_col().gap(px(4.)).child(bar_of(f.own).children(rule).child(max_box("max-div", f.max_div, f.set_max, u, w, cx)).child(grow()).child(clear_button(f.can, f.clear)).children(save).child(search_button(f.can, u, f.ask)))
        .children(f.warn.map(|t| div().placed("foot-warn").flex().items_center().gap(px(5.)).body(SM).text_color(BAD_FG).child(icon('\u{f06a}', SM)).child(t))).into_any_element()
}
/// The bookmark that saves the search, when there is one to save.
pub fn save_mark(u: &U, can: bool, ask: &Ask, title: Rc<dyn Fn() -> String>, cx: &App) -> Option<AnyElement> {
    let saved = u.saving.as_ref().filter(|_| can)?.read(cx).is_saved();
    let (u, ask) = (u.clone(), ask.clone());
    Some(bookmark(24., saved, move |at: Bounds<Pixels>, w, cx| u.save(at, &ask, &*title, w, cx)))
}
/// The bar itself, with a tab's own switches.
pub fn bar_of(own: Vec<AnyElement>) -> Stateful<Div> { div().placed("foot").flex().flex_none().flex_wrap().items_center().gap(px(6.)).pt(px(6.)).border_t_1().border_color(LINE).children(own) }

impl U {
    fn link(&self, ask: &Ask, cx: &mut App) -> Option<String> {
        let got = if self.s.league.is_none() { Err("Pick a league in the settings first") } else { ask().and_then(|(q, said)| Ok((crate::feature::link(&*self.out, &self.s, q).ok_or("The trade site isn't ready yet. Try again in a moment.")?, said))) };
        match got { Ok((l, said)) => { if let Some(s) = said { self.note(s, cx) } Some(l) } Err(e) => { self.note(e, cx); None } }
    }
    pub fn search(&self, ask: &Ask, cx: &mut App) { if let Some(l) = self.link(ask, cx) { woke_ui::open_link(&l, cx) } }
    fn save(&self, at: Bounds<Pixels>, ask: &Ask, title: &dyn Fn() -> String, w: &mut Window, cx: &mut App) {
        let (Some(s), Some(data)) = (&self.saving, &self.data) else { return };
        if let Some(l) = self.link(ask, cx) { s.update(cx, |s, cx| s.open(at, l, title(), data.clone(), w, cx)) }
    }
    pub fn note(&self, text: impl Into<SharedString>, cx: &mut App) {
        (self.says)(text.into(), cx)
    }
}
