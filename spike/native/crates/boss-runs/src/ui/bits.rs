//! Small things this window draws in several places. Chips, group heads and the
//! item picker go when crates/ui has them for everybody.
use super::words;
use crate::prices::{Poe1, chaos_of};
use gpui::{AnyElement, App, Context, Div, ElementId, Entity, EventEmitter, KeyDownEvent, Pixels, Rgba, SharedString, Stateful, Subscription, Window, canvas, div, prelude::*, px};
use std::sync::Arc;
use woke_net::prices::list::Item;
use woke_net::prices::units::Rates;
use woke_ui::art::{self, Set};
use woke_ui::look::{tall, wide};
use woke_ui::parts::bits::Spot;
use woke_ui::parts::item::{Named, tipped};
use woke_ui::parts::look::*;
use woke_ui::parts::popup::Popups;
use woke_ui::parts::price::price_text;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent, well};
use woke_ui::widgets::tip;

/// Between a window's edge and what is in it.
pub const PAD: Pixels = px(12.);

/// How a window shows its prices.
#[derive(Clone, Copy)]
pub struct Money { pub rates: Rates, pub poe2: bool }
impl Money {
    /// A price, or a dash that says there is none.
    pub fn show(self, id: impl Into<ElementId>, chaos: Option<f64>, size: Pixels) -> Stateful<Div> {
        let d = div().placed(id).flex().flex_none().num(size);
        match chaos {
            Some(c) => d.child(price_text(&words::cost(&self.rates, c), size.into(), self.poe2)),
            None => d.text_color(FAINT).child("\u{2014}").tooltip(tip("No poe.ninja price yet")),
        }
    }
}
pub fn sign_of(v: f64) -> Rgba { if v >= 0. { UP } else { DOWN } }

/// A tag, or with `clicks` a switch.
pub fn chip(id: impl Into<ElementId>, on: bool, clicks: bool) -> Stateful<Div> {
    div().placed(id).flex().flex_none().items_center().gap(px(4.)).px(px(7.)).py(px(1.)).label(MD).line_height(tall(16.)).whitespace_nowrap().rounded(px(2.)).border_1()
        .map(|d| if on { d.border_color(FRAME_HI).bg(CHIP_ON).text_color(GOLD_HI) } else { d.border_color(CHIP_LINE).bg(CHIP_GROUND).text_color(DIM) })
        .when(clicks, |d| d.cursor_pointer().reach().hover(|s| s.border_color(FRAME_HI).text_color(GOLD_HI)))
}
/// The carved bar over a group of rows.
pub fn group(words: &'static str, set: Set) -> Div {
    div().relative().flex_none().flex().items_center().min_h(tall(26.)).mt(px(6.)).mb(px(4.)).px(px(32.)).label(MD).text_color(c(0xe3c48d))
        .child(canvas(|_, _, _| (), move |b, _, w, _| if let Some(img) = set.get("category") { art::plate(w, &img, b, 24., 20.) }).absolute().inset_0())
        .child(div().relative().child(words))
}
/// The words over a number or a box.
pub fn caps(text: impl Into<SharedString>) -> Div { div().label(MD).text_color(FAINT).child(text.into()) }
pub fn boxed() -> Div { div().flex().flex_none().flex_col().gap(px(6.)).px(px(10.)).py(px(8.)).bg(PANEL_2).border_1().border_color(LINE).rounded(px(3.)) }
pub fn row() -> Div { div().flex().flex_none().items_center().gap(px(8.)).min_h(woke_ui::look::row_height()).px(PAD).border_b_1().border_color(ROW_FADE).body(MD) }
/// Over the columns.
pub fn head() -> Div { div().flex().flex_none().items_center().gap(px(8.)).min_h(tall(24.)).px(PAD).border_b_1().border_color(LINE_SOFT).label(MD).text_color(GOLD) }
pub fn col(width: f32) -> Div { div().flex().flex_none().items_center().justify_end().w(wide(width)) }
pub fn strong(id: impl Into<ElementId>) -> Stateful<Div> { woke_ui::widgets::button(id).reach().bg(BEVEL_PRIMARY).border_color(FRAME_HI).text_color(GOLD_HI) }
/// A page on the web.
pub fn link(id: impl Into<ElementId>, url: &str) -> Stateful<Div> {
    let url = url.to_string();
    div().placed(id).flex().flex_none().items_center().gap(px(4.)).text_color(ACCENT).cursor_pointer().reach().hover(|s| s.underline()).child("Open source").child(icon('\u{f35d}', px(9.)))
        .on_click(move |_, _, cx| woke_ui::open_link(&url, cx))
}

/// One was picked: its name and version.
pub struct Picked(pub String, pub Option<String>);
/// A box that finds an item among poe.ninja's: arrows move, Enter picks.
pub struct Picker { field: Entity<Field>, popups: Entity<Popups>, prices: Option<(Arc<Poe1>, Rates)>, lit: usize, spot: Spot, _heard: Subscription }
impl EventEmitter<Picked> for Picker {}
const SHOWN: usize = 8;
const LIST: &str = "picker-list";
impl Picker {
    pub fn new(hint: &'static str, popups: Entity<Popups>, w: &mut Window, cx: &mut Context<Self>) -> Picker {
        let field = cx.new(|cx| Field::new(hint, w, cx));
        let _heard = cx.subscribe(&field, |this: &mut Picker, _, e: &FieldEvent, cx| match e {
            FieldEvent::Changed => { this.lit = 0; this.list(cx) }
            FieldEvent::Submit => this.pick(this.lit, cx),
            FieldEvent::Focus | FieldEvent::Blur | FieldEvent::Step(_) => {}
        });
        Picker { field, popups, prices: None, lit: 0, spot: Spot::default(), _heard }
    }
    pub fn know(&mut self, prices: Option<(Arc<Poe1>, Rates)>) { self.prices = prices }
    /// True: something was typed, and is gone.
    pub fn clear(&mut self, cx: &mut Context<Self>) -> bool {
        self.popups.update(cx, |p, cx| if p.is_open(LIST) { p.close(cx) });
        self.field.update(cx, |f, cx| { let any = !f.text().is_empty(); if any { f.set("", cx) } any })
    }
    fn found(&self, cx: &App) -> Vec<&Item> { self.prices.as_ref().map_or(vec![], |(p, _)| p.search(self.field.read(cx).text(), SHOWN)) }
    fn pick(&mut self, at: usize, cx: &mut Context<Self>) {
        let Some(row) = self.found(cx).get(at).copied() else { return };
        let picked = Picked(row.name.to_string(), version(row));
        self.clear(cx);
        cx.emit(picked);
    }
    fn list(&mut self, cx: &mut Context<Self>) {
        let any = !self.found(cx).is_empty();
        let (me, at) = (cx.entity(), self.spot.under());
        self.popups.update(cx, |p, cx| if any { p.show(LIST, at, cx, move |_, cx| suggestions(&me, cx)) } else if p.is_open(LIST) { p.close(cx) });
    }
    fn key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) {
        let n = self.found(cx).len();
        if n == 0 { return }
        match e.keystroke.key.as_str() { "down" => self.lit = (self.lit + 1) % n, "up" => self.lit = (self.lit + n - 1) % n, _ => return }
        cx.stop_propagation();
        self.popups.update(cx, |_, cx| cx.notify());
    }
}
fn version(r: &Item) -> Option<String> { (!r.variant.is_empty()).then(|| r.variant.to_string()) }
fn suggestions(me: &Entity<Picker>, cx: &mut App) -> AnyElement {
    let this = me.read(cx);
    let Some((_, rates)) = &this.prices else { return div().into_any_element() };
    let rows = this.found(cx).into_iter().enumerate().map(|(i, r)| {
        let (over, picks) = (me.clone(), me.clone());
        let named = Named::new(r.name.to_string()).kind(Some(r.kind.to_string())).variant(version(r));
        let version = named.variant.clone();
        tipped(div().placed(("pick", i)), named).flex().items_center().gap(px(8.)).min_h(woke_ui::look::row_height()).px(px(8.)).body(MD).cursor_pointer().when(i == this.lit, |d| d.bg(ACCENT_SOFT))
            .child(div().flex().flex_1().min_w_0().gap(px(5.)).child(div().truncate().child(r.name.to_string())).children(version.map(|v| div().flex_none().text_color(DIM).child(v))))
            .child(div().num(MD).child(price_text(&words::cost(rates, chaos_of(r)), MD.into(), false)))
            .on_hover(move |on, _, cx| if *on { over.update(cx, |p, cx| if p.lit != i { p.lit = i; p.popups.update(cx, |_, cx| cx.notify()) }) })
            .on_click(move |_, _, cx| picks.update(cx, |p, cx| p.pick(i, cx)))
    });
    div().w(this.spot.get().size.width.max(px(260.))).flex().flex_col().py(px(4.)).bg(ca(0x0a0806, 0.98)).border_1().border_color(LINE_STRONG).rounded(px(4.)).text_color(FG).children(rows.collect::<Vec<_>>()).into_any_element()
}
impl Render for Picker {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.field.read(cx).is_focused(w);
        well(focused).relative().w_full().flex().items_center().gap(px(6.)).h(tall(24.)).px(px(7.)).on_key_down(cx.listener(|this, e, _, cx| this.key(e, cx)))
            .child(self.spot.mark()).child(icon('\u{2b}', XS).text_color(FAINT)).child(div().flex_1().min_w_0().child(self.field.clone()))
    }
}
