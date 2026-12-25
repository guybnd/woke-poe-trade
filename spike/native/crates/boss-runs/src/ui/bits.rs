//! Small things this window draws in several places.
use super::{BossRunsWindow, words};
use crate::feature::Shop;
use gpui::{AnyElement, App, Context, Div, ElementId, Entity, Pixels, Rgba, SharedString, Stateful, Subscription, Window, canvas, div, prelude::*, px};
use woke_net::prices::list::Item;
use woke_net::prices::units::Rates;
use woke_ui::art::{self, Set};
use woke_ui::look::{tall, wide};
use woke_ui::parts::item::Named;
use woke_ui::parts::look::*;
use woke_ui::parts::picker::{Found, picker};
use woke_ui::parts::popup::Popups;
use woke_ui::parts::price::price_text;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::{on, states};
use woke_ui::places::Placed as _;
use woke_ui::text_input::{Field, FieldEvent};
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
pub fn chip(id: impl Into<ElementId>, on: bool, clicks: bool) -> Stateful<Div> { if clicks { states::chip_button(id, on) } else { states::chip(on).placed(id) } }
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

/// Finds an item among poe.ninja's by its name, for the shared `picker`.
pub struct Finder { pub field: Entity<Field>, found: Vec<Found>, _heard: Subscription }
const SHOWN: usize = 8;
impl Finder {
    pub fn new(hint: &'static str, of: fn(&mut BossRunsWindow) -> &mut Finder, w: &mut Window, cx: &mut Context<BossRunsWindow>) -> Finder {
        let field = cx.new(|cx| Field::new(hint, w, cx));
        let _heard = cx.subscribe(&field, move |this, field, e, cx| if matches!(e, FieldEvent::Changed) {
            let typed = field.read(cx).text().to_string();
            let found = match &this.now.shop { Some(Shop::One(p)) => p.search(&typed, SHOWN).into_iter().map(|r| seen(r, &this.now.rates)).collect(), _ => vec![] };
            of(this).found = found;
            cx.notify();
        });
        Finder { field, found: vec![], _heard }
    }
    /// True: something was typed, and is gone.
    pub fn clear(&mut self, cx: &mut App) -> bool {
        self.found.clear();
        self.field.update(cx, |f, cx| { let any = !f.text().is_empty(); if any { f.set("", cx) } any })
    }
    /// The box. `pick` gets the item's name and version.
    pub fn show(&self, id: &'static str, of: fn(&mut BossRunsWindow) -> &mut Finder, pick: fn(&mut BossRunsWindow, String, Option<String>, &mut Context<BossRunsWindow>), popups: &Entity<Popups>, w: &mut Window, cx: &mut Context<BossRunsWindow>) -> AnyElement {
        let me = cx.entity().downgrade();
        let take = on(move |i: usize, _: &mut Window, cx: &mut App| { let _ = me.update(cx, |this, cx| {
            let Some(it) = of(this).found.get(i).map(|f| f.of.clone()) else { return };
            of(this).clear(cx);
            pick(this, it.name.to_string(), it.variant.map(|v| v.to_string()), cx);
        }); });
        picker(id, &self.field, 0., self.found.clone(), false, popups, take, w, cx)
    }
}
fn seen(r: &Item, rates: &Rates) -> Found {
    Found { of: Named::new(r.name.to_string()).kind(Some(r.kind.to_string())).variant((!r.variant.is_empty()).then(|| r.variant.to_string())), price: Some(words::cost(rates, r.chaos).into()) }
}
