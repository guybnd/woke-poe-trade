//! The Scrying window: the maps by what a scry of each adds, and the one picked with
//! its cards and what its orb costs. It draws the feature's `State` and asks it for
//! changes; of its own it has how far each side is scrolled.
use crate::KIND;
use crate::feature::{Do, Scrying, State, first};
use crate::scry::{Card, Row, Sort, cards_label, label, maps, steps};
use gpui::{AnyElement, Context, Div, ElementId, EventEmitter, FocusHandle, Focusable, IntoElement, Pixels, Render, Rgba, ScrollHandle, SharedString, Stateful, Window, div, prelude::*, px};
use serde_json::Value;
use std::sync::Arc;
use woke_feature::Handle;
use woke_net::js;
use woke_ui::look::{art, tall, wide};
use woke_ui::parts::bits::{ghost, info};
use woke_ui::parts::choose::{choose, drop_chip, segmented};
use woke_ui::parts::popup::{Entry, item as row};
use woke_ui::parts::item::{self, Named, names};
use woke_ui::parts::look::*;
use woke_ui::parts::price::window_price;
use woke_ui::parts::reach::ByKey as _;
use woke_ui::parts::states::{Tone, banner, chip, chip_button, list_row, skeleton};
use woke_ui::parts::{group, on};
use woke_ui::places::Placed as _;
use woke_ui::widgets::{button, picture, tip};
use woke_window::{Age, At, Body, Head, Say, Spec, Tall, follow};

/// The game's map: its data has no picture of each.
const MAP: &str = "maps/normal.png";
const ORB: &str = "Scrying Orb";
const ORB_ART: &str = "https://web.poecdn.com/gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvU2NyeWluZ09yYiIsInciOjEsImgiOjEsInNjYWxlIjoxfV0/045d452175/ScryingOrb.png";
/// What stands for a card with no picture.
const CARD: char = '\u{f24d}';
const PAD: Pixels = px(12.);
const COLS: [f32; 3] = [80., 80., 70.];
const VALUE_HELP: &str = "One of the map's own cards on average: each card's price by its share of drops.\n- Shares: the Prohibited Library's card weights.";
const GAIN_HELP: &str = "What a scry adds per map, compared to your map's own cards.\n- Cards per map × how much more each card is worth.\n- Scrying works on non-unique maps with bonus objectives.";

pub struct ScryingWindow {
    of: Handle<Scrying>,
    at: At,
    focus: FocusHandle,
    /// As last drawn.
    now: Arc<State>,
    in_sight: bool,
    /// The map that was open then.
    last: String,
    /// Of the maps, and of the open one's cards.
    scroll: [ScrollHandle; 2],
    /// Opened at this map before it had an entry in the settings to keep that in.
    to: Option<String>,
}
impl EventEmitter<Say> for ScryingWindow {}
impl Focusable for ScryingWindow { fn focus_handle(&self, _: &gpui::App) -> FocusHandle { self.focus.clone() } }

impl Body for ScryingWindow {
    const KIND: &'static str = KIND;
    const SETTINGS: bool = false;
    fn spec(_: bool) -> Spec { Spec { title: "Scrying", picture: Some(ORB_ART), width: 960., tall: Tall::Px(628.), least: (640., 300.) } }
    fn first(_: bool) -> Value { first() }
    fn head(&mut self, _: &mut Window, _: &mut Context<Self>) -> Head {
        let Some(s) = self.of.state() else { return Head::default() };
        Head { title: s.title.clone().map(Into::into), updated: s.prices_at.map(|at| (at as i64, Age { fresh: 40, old: 180 })), hotkey: s.hotkey.clone(), ..Head::default() }
    }
    fn go(&mut self, to: &Value, _: &mut Window, cx: &mut Context<Self>) {
        // A map picked in the search.
        if let Some(map) = to["saved"].as_str() { self.to = Some(map.into()); cx.notify() }
    }
    fn shown(&mut self, on: bool, _: &mut Context<Self>) { self.in_sight = on; self.of.act(Do::Open(on)) }
}

impl ScryingWindow {
    pub fn new(of: Handle<Scrying>, at: At, _: &mut Window, cx: &mut Context<Self>) -> Self {
        follow(&of, cx);
        ScryingWindow { of, at, focus: cx.focus_handle(), now: Arc::default(), in_sight: false, last: String::new(), scroll: Default::default(), to: None }
    }
    /// A price, or a dash that says there is none.
    fn money(&self, id: impl Into<ElementId>, chaos: Option<f64>, size: Pixels) -> Stateful<Div> {
        let d = div().placed(id).flex().flex_none().num(size);
        match chaos {
            Some(c) => d.child(window_price(&self.now.rates.price(c), size.into(), false)),
            None => d.text_color(FAINT).child("\u{2014}").tooltip(tip("No poe.ninja price yet")),
        }
    }
    /// The map you run has cards, and none of them has a price.
    fn unpriced(&self) -> Option<SharedString> {
        let from = self.now.from.as_deref().filter(|_| self.now.baseline.is_none())?;
        Some(format!("None of {}'s own cards has a price: it counts as 0, so every gain reads high", label(from)).into())
    }

    // ---- over the list ----

    fn tools(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let s = &self.now;
        let (sort, per_map) = (self.of.clone(), self.of.clone());
        let busy = !s.asked.is_empty();
        let now = s.per_map;
        let cards = drop_chip("cards", None, cards_label(now), &self.at.popups, move || std::iter::once(Entry::Head("Cards per map".into())).chain(steps(now).into_iter().map(|n| {
            let (set, lit) = (per_map.clone(), n == now);
            row(cards_label(n), on(move |(), _, _| if !lit { set.act(Do::PerMap(n)) })).checked(lit).into()
        })).collect()).min_h(woke_ui::look::row_height()).tooltip(tip("Cards per map"));
        div().flex().flex_none().flex_wrap().items_center().gap(px(6.)).p(px(8.))
            .child(segmented("sort", s.sort, &[(Sort::Gain, "Gain / map", None, GOLD_HI), (Sort::Payback, "Pays back", None, GOLD_HI)], on(move |v, _, _| sort.act(Do::Sort(v)))).min_h(woke_ui::look::row_height()))
            .child(cards)
            .child(chip_button("price-orbs", busy).min_h(woke_ui::look::row_height()).child(icon(if busy { '\u{f110}' } else { '\u{f002}' }, XS)).child("Price orbs")
                .tooltip(tip("Look up the Scrying Orb of the top maps poe.ninja has no price for on trade. One search every 10 seconds, kept for an hour."))
                .on_click(cx.listener(|this, _, _, cx| if this.now.trades && this.now.ready {
                    match this.now.to_price(woke_base::time::now_ms() as f64) { Ok(all) => this.of.act(Do::Price(all)), Err(why) => cx.emit(Say::Note(why.into(), None)) }
                })))
    }

    // ---- the maps ----

    /// What every gain is against: it stays over the list.
    fn yours(&self) -> impl IntoElement + use<> {
        let s = &self.now;
        let me = self.of.clone();
        let all = std::iter::once((None, "Not set".into())).chain(s.all.iter().map(|m| (Some(m.clone()), label(m).to_string().into()))).collect();
        div().placed("yours").relative().flex().flex_none().items_center().gap(px(6.)).py(px(6.)).pl(PAD).pr(px(6.)).border_b_1().border_color(LINE)
            .child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(LINE_STRONG))
            .child(picture(MAP, 16.)).child(div().flex_none().body(SM).text_color(DIM).child("Your map"))
            .child(choose("from", &s.from, all, &self.at.popups, on(move |m, _, _| me.act(Do::From(m)))).flex_1().min_w_0().tooltip(tip("The map you run and scry. Its own cards are what a scry replaces.")))
            .child(match self.unpriced() {
                Some(why) => div().placed("unpriced").flex_none().text_color(WARN).child(icon('\u{f071}', SM)).tooltip(tip(why)),
                None if s.prices_at.is_none() => self.money("baseline", None, SM),
                None => self.money("baseline", s.baseline, SM).text_color(DIM).tooltip(tip("Your map's own cards per run: every gain is over this")),
            })
    }
    fn list(&self) -> impl IntoElement + use<> {
        let s = self.now.clone();
        let rows = div().placed("maps").flex().flex_col().flex_1().min_h_0().pb(px(8.)).overflow_y_scroll().track_scroll(&self.scroll[0]);
        let rows = if !s.ready || s.prices_at.is_none() { rows.child(skeleton("waits", 9)) } else {
            let r = &s.ranked;
            let set = art(false);
            rows.when(r.good.is_empty(), |d| d.child(div().px(PAD).py(px(4.)).body(SM).text_color(FAINT).child("No map beats yours at these prices.")))
                .children([("Worth scrying", &r.good), ("Not worth it", &r.losing), ("No card prices", &r.no_data)].into_iter().filter(|g| !g.1.is_empty()).flat_map(|(words, all)| {
                    let head = group(words, set).child(div().relative().flex_none().num(SM).text_color(DIM).child(all.len().to_string())).into_any_element();
                    std::iter::once(head).chain(all.iter().map(|i| self.map(&s.rows[*i], s.open == Some(*i), words != "Worth scrying").into_any_element())).collect::<Vec<_>>()
                }))
        };
        div().flex().flex_col().flex_none().w(wide(256.)).border_r_1().border_color(LINE).when(s.ready, |d| d.child(self.yours())).child(div().relative().flex().flex_col().flex_1().min_h_0().child(rows))
    }
    fn map(&self, r: &Row, lit: bool, dim: bool) -> impl IntoElement + use<> {
        let line = div().flex().flex_1().min_w_0().items_center().gap(px(8.)).child(picture(MAP, 16.))
            .child(names(div().id("name"), Named::new(r.map.clone()), &self.at.popups, Vec::new).min_w_0().truncate().when(dim, |d| d.text_color(DIM)).child(label(&r.map).to_string()))
            .child(div().flex_none().num(SM).text_color(FAINT).child(format!("T{}", r.tier))).child(div().flex_1())
            .children(r.gain.map(|g| self.money("gain", Some(g), MD).text_color(sign_of(g))));
        let small = || div().flex().min_w_0().items_center().gap(px(4.));
        let pays = r.pays_back().map(|p| small().id("payback").flex_none().child(item::art(&Named::new(ORB), 14., '\u{f06e}')).child(p)
            .tooltip(tip(if r.payback.is_none() { "The orb never pays back" } else { "Maps until the orb pays back" })));
        let top = r.top().map(|c| names(small().id("top"), card(c), &self.at.popups, Vec::new).child(item::art(&card(c), 14., CARD)).child(div().min_w_0().truncate().child(c.name.clone())).child(div().flex_none().num(SM).text_color(FAINT).child(format!("1 in {}", js::locale(c.one_in)))));
        let under = (pays.is_some() || top.is_some()).then(|| div().flex().items_center().gap(px(8.)).min_w_0().children(pays).children(top).into_any_element());
        let (me, map) = (self.of.clone(), r.map.clone());
        list_row(SharedString::from(format!("map-{}", r.map)), lit, line, under, vec![], move |_, _| me.act(Do::Pick(map.clone())))
    }

    // ---- the one that is open ----

    fn detail(&self, r: &Row) -> impl IntoElement + use<> {
        let named = Named::new(r.map.clone());
        let head = |i: usize, words: &'static str| col(COLS[i]).child(words);
        let act = |make: fn(String) -> Do| { let (me, map) = (self.of.clone(), r.map.clone()); move |_: &gpui::ClickEvent, _: &mut Window, _: &mut gpui::App| me.act(make(map.clone())) };
        let listings = r.orb.map(|o| o.listings).filter(|n| *n > 0.);
        let rows = r.cards.iter().map(|c| {
            let name = div().flex().flex_1().min_w_0().items_center().gap(px(4.)).child(item::art(&card(c), 16., CARD)).child(div().min_w_0().truncate().child(c.name.clone()));
            names(div().placed(SharedString::from(format!("card-{}", c.name))).flex().flex_none().items_center().gap(px(8.)).min_h(woke_ui::look::row_height()).px(PAD).border_b_1().border_color(ROW_FADE).body(MD), card(c), &self.at.popups, Vec::new)
                .child(name).child(col(COLS[0]).num(MD).text_color(DIM).child(format!("1 in {}", js::locale(c.one_in))))
                .child(col(COLS[1]).child(self.money("price", c.price, MD))).child(col(COLS[2]).child(self.money("adds", c.adds, MD)))
        });
        div().placed("detail").relative().flex().flex_col().flex_1().min_w_0().min_h_0().child(div().placed(SharedString::from(format!("detail-{}", r.map))).flex().flex_col().flex_1().min_h_0().overflow_y_scroll().track_scroll(&self.scroll[1])
            .child(div().flex().flex_none().items_center().gap(px(8.)).px(PAD).pt(px(10.)).pb(px(6.)).child(picture(MAP, 28.))
                .child(names(div().id("name"), named, &self.at.popups, Vec::new).flex_1().min_w_0().truncate().label(XL).child(label(&r.map).to_string())).child(chip(false).child(format!("T{}", r.tier))))
            .child(self.hero(r, act))
            .child(div().flex().flex_none().flex_wrap().items_center().gap(px(8.)).px(PAD).pb(px(8.))
                .child(button("buy").when(!self.now.trades, |d| d.opacity(0.5).cursor_default()).reach().child(icon('\u{f35d}', XS)).child("Buy orb").when(self.now.trades, |d| d.on_click(act(Do::Buy))))
                .children(listings.map(|n| div().placed("on-trade").body(SM).text_color(FAINT).child(format!("{} on trade", js::locale(n))))))
            .child(div().flex().flex_none().items_center().gap(px(8.)).min_h(tall(24.)).px(PAD).border_b_1().border_color(LINE_SOFT).label(MD).text_color(GOLD).child(div().flex_1().child("Card")).child(head(0, "Chance")).child(head(1, "Price")).child(head(2, "Adds")))
            .children(rows))
    }
    fn hero<C: Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static>(&self, r: &Row, act: impl Fn(fn(String) -> Do) -> C) -> Div {
        let cell = |name: &'static str, help: Option<&'static str>, value: AnyElement| div().flex().flex_col().flex_1().min_w_0()
            .child(div().flex().items_center().gap(px(4.)).label(MD).text_color(FAINT).child(name).children(help.map(|h| info(name, h)))).child(div().flex().items_center().min_h(tall(28.)).num(XL).child(value));
        let quiet = |id: &'static str, words: &'static str| div().placed(id).body(SM).text_color(FAINT).child(words).into_any_element();
        let orb = match r.orb {
            _ if self.now.asked.contains(&r.map) => div().placed("orb-asked").text_color(DIM).child(icon('\u{f110}', MD)).into_any_element(),
            Some(o) => div().placed("orb").flex().items_center().gap(px(4.)).child(window_price(&self.now.rates.price(o.chaos), XL.into(), false)).when(o.ninja, |d| d.child(div().body(SM).text_color(FAINT).child("poe.ninja")))
                .tooltip(tip(if o.ninja { "poe.ninja's price for this map's Scrying Orb" } else { "From trade listings" })).into_any_element(),
            None if self.now.none_listed.contains(&r.map) => quiet("orb-none", "none listed"),
            None => ghost("orb-price").child(icon('\u{f002}', XS)).child("Price").tooltip(tip("Look up this map's Scrying Orb on trade")).on_click(act(Do::PriceOne)).into_any_element(),
        };
        let pays = match (r.payback, r.orb) {
            (Some(n), _) => div().placed("pays").child(maps(n)).into_any_element(),
            (None, Some(_)) => quiet("pays", "never"),
            _ => quiet("pays", "·"),
        };
        let high = self.unpriced().map(|why| chip(false).id("high").text_color(WARN).border_color(WARN.alpha(0.45)).child(icon('\u{f071}', XS)).child("high").tooltip(tip(why)));
        let gain = div().flex().items_center().gap(px(6.)).text_color(sign_of(r.gain.unwrap_or(0.))).child(self.money("gain", r.gain, XL)).children(high);
        div().flex().flex_none().gap(px(10.)).px(PAD).pb(px(8.))
            .child(cell("Card value", Some(VALUE_HELP), self.money("value", r.value, XL).into_any_element())).child(cell("Gain / map", Some(GAIN_HELP), gain.into_any_element()))
            .child(cell("Orb", None, orb)).child(cell("Pays back", None, pays))
    }
}
fn sign_of(gain: f64) -> Rgba { if gain > 0. { UP } else { DOWN } }
fn card(c: &Card) -> Named { Named::new(c.name.clone()).kind(Some("DivinationCard")) }
fn col(width: f32) -> Div { div().flex().flex_none().items_center().justify_end().w(wide(width)) }

impl Render for ScryingWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div().track_focus(&self.focus).flex().flex_col().flex_1().min_h_0();
        let Some(s) = self.of.state() else { return root };
        // The feature was made anew after a fault, and thinks it's shut.
        if self.in_sight && !s.looked_at { self.of.act(Do::Open(true)) }
        if s.kept && let Some(map) = self.to.take() { self.of.act(Do::Pick(map)) }
        self.now = s.clone();
        let open = s.open.and_then(|i| s.rows.get(i));
        // Another map starts at its top.
        if let Some(r) = open.filter(|r| r.map != self.last) { self.last = r.map.clone(); self.scroll[1].set_offset(Default::default()) }
        root.child(self.tools(cx)).when(s.prices_at.is_none(), |d| d.child(banner(Tone::Info, "Waiting for poe.ninja prices.", vec![])))
            .child(div().flex().flex_1().min_h_0().border_t_1().border_color(LINE).child(self.list()).children(open.map(|r| self.detail(r))))
    }
}
