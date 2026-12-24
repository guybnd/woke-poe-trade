//! What poe.ninja says an item is worth: its mark in the title bar, the small
//! card shown instead of a search, the card held above one, and the stack's value.
use woke_ui::places::Placed as _;
use super::Market;
use super::cards::Special;
use super::chart::Chart;
use super::item_tip::inspect::with_menu;
use gpui::{MouseButton, MouseDownEvent,
    AnyElement, Context, Div, Entity, EventEmitter, Hsla, PathBuilder, Pixels, Point, RenderImage, Rgba, ScrollDelta, ScrollEvent,
    SharedString, Size, Window, canvas, div, linear_color_stop, linear_gradient, point, prelude::*, px, relative,
};
use std::sync::Arc;
use woke_core::parser::item::ItemRarity;
use woke_core::parser::meta::ItemCategory;
use woke_core::{GameData, Namespace, ParsedItem};
use woke_net::prices::book::{Found, graph_history};
use woke_net::prices::card::{data_age, ninja_price, ninja_rates, ninja_total};
use woke_net::prices::history::{ChartRange, History, Point as Reading, series_change};
use woke_net::prices::lookup::{is_instant_kind, is_unid_variable_unique};
use woke_net::prices::trust::{CardChances, Doubt, card_cap, category_of_type, doubt};
use woke_net::prices::unid::{UnidPrices, Worth, identified_spread, range_text, trade_url, unid_read};
use woke_net::prices::units::{PriceUnit, Rates, Show, ago_phrase, display_rounding};
use woke_ui::art;
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{item_picture, picture, tip, key_cap};

pub(crate) const NINJA_BLUE: Rgba = c(0x7fb2e5);
/// theme.css --w-panel-3.
const PANEL_3: Rgba = c(0x29241d);
/// theme.css --w-pc-well in the window.
pub(crate) const CARD_WELL: Rgba = PANEL_SOLID;

/// The item checked and where its prices come from. Every part here takes one.
#[derive(Clone)]
pub struct About {
    pub item: Arc<ParsedItem>,
    pub data: Arc<GameData>,
    pub market: Market,
    /// The league searched in. Another than the price book's has no poe.ninja prices.
    pub league: String,
    pub unit: PriceUnit,
    /// When the league opened: picks the chart's first view and last league's line.
    pub league_start: Option<f64>,
    /// stacked-decks/pl-weights.json, for cards priced over what their drop rate allows.
    pub chances: Option<Arc<CardChances>>,
    /// The player's own saved prices and decks, once read.
    pub own: Arc<super::own::Own>,
}

impl About {
    pub fn poe2(&self) -> bool {
        self.data.is_poe2()
    }
    pub fn name(&self) -> &str {
        &self.item.info.ref_name
    }
    pub fn rates(&self) -> Rates {
        self.market.prices.book().rates(self.unit)
    }
    /// For the item's own price: an Exalted Orb's is never in exalts.
    fn own_rates(&self) -> Rates {
        let r = self.rates();
        if self.name() == "Exalted Orb" { Rates { exalt: None, ..r } } else { r }
    }
    fn stack_rates(&self) -> Rates {
        let r = self.own_rates();
        if self.name() == "Divine Orb" { Rates { divine: None, pick: r.pick, ..r } } else { r }
    }
    /// The price of exactly this item.
    pub fn found(&self) -> Option<Found> {
        let book = self.market.prices.book();
        if book.league != self.league { return None }
        book.for_exact_item(&self.item).filter(|f| f.row.chaos > 0.)
    }
    /// The same, or its base's. A rare has none.
    pub fn near(&self) -> Option<Found> {
        let book = self.market.prices.book();
        if book.league != self.league || self.item.rarity == Some(ItemRarity::Rare) { return None }
        book.for_item(&self.item).filter(|f| f.row.chaos > 0.)
    }
    /// poe.ninja's category of a price.
    pub(crate) fn kind(&self, f: &Found) -> String {
        self.market.prices.book().blocks.iter().find(|b| b.slug == f.slug).map(|b| b.kind.clone()).unwrap_or_default()
    }
    fn doubt(&self, f: &Found) -> Option<Doubt> {
        // No page of its own: a Chaos Orb is 1c by definition.
        if f.slug.is_empty() { return None }
        let usual = self.own.usual(self, f)?;
        let book = self.market.prices.book();
        let kind = self.kind(f);
        if kind == "DivinationCard" {
            let cap = self.chances.as_ref().and_then(|c| card_cap(c.chance(&f.row.name), book.deck_price()));
            if cap.is_some_and(|cap| f.row.chaos > cap) { return Some(Doubt::DropRate) }
        }
        doubt(&f.row, book.feed_days(), &usual, category_of_type(&kind), self.poe2())
    }
    fn doubt_text(&self, d: &Doubt) -> String {
        let (text, rates) = (d.text(&self.rates()), self.own_rates());
        match d {
            // Today's card writes the usual price as it writes the price itself.
            Doubt::Spike { usual } | Doubt::OneDay { usual: Some(usual) } => text.replacen(&self.rates().price(*usual), &ninja_total(*usual, &rates), 1),
            _ => text,
        }
    }
    fn have(&self) -> f64 {
        self.item.stack_size.as_ref().map_or(1., |s| s.value)
    }
    fn updated(&self) -> String {
        ago_phrase(self.market.prices.book().updated_at, self.market.client.now())
    }
    /// The item's own picture.
    pub(crate) fn picture(&self, size: f32) -> AnyElement {
        item_picture(&self.item.info.icon, size)
    }
}

// ---- prices with their coin ----

/// The picture of "c", "div" or "ex". PoE 2 has its own of each.
pub fn coin_file(unit: &str, poe2: bool) -> &'static str {
    let (one, two) = match unit {
        "div" => ("divine.png", "poe2/divine.png"),
        "ex" => ("exa.png", "poe2/exa.png"),
        _ => ("chaos.png", "poe2/chaos.png"),
    };
    if poe2 && art::image(two).is_some() { two } else { one }
}

/// Splits "6.9 div" or "281 per c": a unit counts only after a number or "per".
fn split_price(text: &str) -> Vec<(String, Option<&'static str>)> {
    let s: Vec<char> = text.chars().collect();
    let mut out: Vec<(String, Option<&'static str>)> = vec![];
    let (mut from, mut i) = (0, 0);
    let is = |at: usize, word: &str| word.chars().enumerate().all(|(k, ch)| s.get(at + k) == Some(&ch));
    while i < s.len() {
        let starts = i == 0 || !(s[i - 1].is_alphanumeric() || s[i - 1] == '.');
        let end = if !starts {
            None
        } else if is(i, "per") {
            Some(i + 3)
        } else {
            let digits = if s[i] == '-' { i + 1 } else { i };
            s.get(digits).filter(|ch| ch.is_ascii_digit()).map(|_| {
                (digits..s.len()).find(|k| !(s[*k].is_ascii_digit() || matches!(s[*k], ',' | '.'))).unwrap_or(s.len())
            })
        };
        let unit = end.and_then(|end| {
            let at = if s.get(end).is_some_and(|ch| ch.is_whitespace()) { end + 1 } else { end };
            let unit = ["div", "ex", "c"].into_iter().find(|u| is(at, u))?;
            let after = at + unit.len();
            s.get(after).is_none_or(|ch| !(ch.is_alphanumeric() || *ch == '-')).then_some((end, after, unit))
        });
        match unit {
            Some((end, after, unit)) => {
                let per = is(i, "per");
                out.push((s[from..end].iter().collect::<String>() + if per { " " } else { "" }, Some(unit)));
                (from, i) = (after, after);
            }
            None => i = end.unwrap_or(i + 1).max(i + 1),
        }
    }
    if from < s.len() { out.push((s[from..].iter().collect(), None)) }
    out
}

fn coin(unit: &str, size: f32, poe2: bool) -> Div {
    div().flex_none().ml(px(size * 0.08)).child(picture(coin_file(unit, poe2), size.max(12.)))
}

/// A price on one line, each unit as its coin. `size` is the text's own.
pub fn price_text(text: &str, size: f32, poe2: bool) -> Div {
    let parts = split_price(text).into_iter().map(|(t, unit)| {
        div().flex().flex_none().items_center().child(SharedString::from(t)).children(unit.map(|u| coin(u, size, poe2)))
    });
    div().flex().flex_none().items_center().whitespace_nowrap().text_size(px(size)).children(parts)
}

/// The same for a sentence, which may wrap between words.
fn price_lines(text: &str, size: f32, poe2: bool) -> Div {
    let words = split_price(text).into_iter().flat_map(|(t, unit)| {
        let words: Vec<String> = t.split_inclusive(' ').map(String::from).collect();
        let last = words.len().saturating_sub(1);
        words.into_iter().enumerate().map(move |(i, w)| (w, unit.filter(|_| i == last)))
    });
    div().flex().flex_wrap().items_center().text_size(px(size)).children(words.map(|(w, unit)| {
        div().flex().flex_none().items_center().whitespace_nowrap().child(SharedString::from(w)).children(unit.map(|u| coin(u, size, poe2)))
    }))
}

// ---- small drawings ----

/// A trend line, `height` high and as wide as its box.
pub(crate) fn spark(values: Vec<f64>, height: f32) -> impl IntoElement {
    canvas(|_, _, _| (), move |b, _, w, _| {
        let [first, .., last] = values.as_slice() else { return };
        let colour = if last >= first { UP } else { DOWN };
        let (width, h) = (f32::from(b.size.width), f32::from(b.size.height));
        let (lo, hi) = values.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
        let span = if hi > lo { hi - lo } else { 1. };
        let at: Vec<Point<Pixels>> = values.iter().enumerate().map(|(i, v)| {
            let x = 2. + i as f32 / (values.len() - 1) as f32 * (width - 4.);
            b.origin + point(px(x), px(h - 3. - ((v - lo) / span) as f32 * (h - 6.)))
        }).collect();
        line_and_fill(w, &at, b.origin.y + b.size.height, colour, 0.12, 1.3);
        dot(w, at[at.len() - 1], 1.8, colour);
    }).h(px(height)).w_full()
}

/// A line with the ground under it tinted.
pub(crate) fn line_and_fill(w: &mut Window, at: &[Point<Pixels>], base: Pixels, colour: Rgba, tint: f32, width: f32) {
    let mut fill = PathBuilder::fill();
    fill.move_to(point(at[0].x, base));
    for p in at { fill.line_to(*p) }
    fill.line_to(point(at[at.len() - 1].x, base));
    fill.close();
    if let Ok(p) = fill.build() { w.paint_path(p, Rgba { a: tint, ..colour }) }
    stroke(w, at, width, &[], colour);
}
pub(crate) fn stroke(w: &mut Window, at: &[Point<Pixels>], width: f32, dash: &[f32], colour: impl Into<Hsla>) {
    let Some(first) = at.first() else { return };
    let mut line = PathBuilder::stroke(px(width));
    if !dash.is_empty() {
        let dash: Vec<Pixels> = dash.iter().map(|d| px(*d)).collect();
        line = line.dash_array(&dash);
    }
    line.move_to(*first);
    for p in &at[1..] { line.line_to(*p) }
    let colour: Hsla = colour.into();
    if let Ok(p) = line.build() { w.paint_path(p, colour) }
}
pub(crate) fn dot(w: &mut Window, at: Point<Pixels>, r: f32, colour: impl Into<Hsla>) {
    let colour: Hsla = colour.into();
    let b = gpui::bounds(at - point(px(r), px(r)), gpui::size(px(r * 2.), px(r * 2.)));
    w.paint_quad(gpui::fill(b, colour).corner_radii(px(r)));
}

/// poe.ninja's face.
pub fn ninja_face(size: f32) -> Div {
    let k = size / 32.;
    let shape = move |w: &mut Window, o: Point<Pixels>, colour: Rgba, start: (f32, f32), lines: &[(f32, f32)], curve: Option<((f32, f32), (f32, f32))>| {
        let at = |(x, y): (f32, f32)| o + point(px(x * k), px(y * k));
        let mut p = PathBuilder::fill();
        p.move_to(at(start));
        for l in lines { p.line_to(at(*l)) }
        if let Some((ctrl, to)) = curve { p.curve_to(at(to), at(ctrl)) }
        p.close();
        if let Ok(p) = p.build() { w.paint_path(p, colour) }
    };
    div().size(px(size)).flex_none().relative()
        .child(div().absolute().inset(px(k * 0.5)).rounded_full().bg(c(0x0b0b0b)).border(px((k * 1.).max(0.5))).border_color(c(0x3a3a3a)))
        .child(canvas(|_, _, _| (), move |b, _, w, _| {
            let dark = c(0x0b0b0b);
            shape(w, b.origin, c(0xf2f2f2), (3.5, 12.5), &[(28.5, 9.5), (28.5, 17.5), (3.5, 19.5)], None);
            shape(w, b.origin, dark, (8.5, 14.6), &[(14.2, 13.4), (13.6, 16.6)], Some(((10.4, 17.4), (8.5, 14.6))));
            shape(w, b.origin, dark, (23.8, 12.6), &[(18., 13.2), (18.6, 16.3)], Some(((21.9, 16.4), (23.8, 12.6))));
        }).absolute().size_full())
}

/// "▲12%" in green, "▼3%" in red.
fn change_text(percent: f64, after: &str) -> Div {
    let up = percent >= 0.;
    div().flex_none().text_color(if up { UP } else { DOWN }).child(format!("{}{}%{after}", if up { "▲" } else { "▼" }, percent.abs()))
}

/// A switch between a few views (controls.css .w-seg).
pub(crate) fn segments<T: Copy + PartialEq + 'static>(
    id: &'static str, options: Vec<(T, &'static str)>, on: T, pick: impl Fn(T, &mut Window, &mut gpui::App) + 'static,
) -> Div {
    let pick = std::rc::Rc::new(pick);
    div().flex().flex_none().p(px(1.)).rounded(px(2.)).bg(vertical(c(0x8a6a3a), c(0x4a3418))).shadow(vec![shadow(0., 0., 0., 1., c(0), false)])
        .children(options.into_iter().enumerate().map(|(i, (value, label))| {
            let (picked, pick) = (value == on, pick.clone());
            let glow = |a: f32, b: Rgba, z: Rgba| linear_gradient(90., linear_color_stop(b, a), linear_color_stop(z, a + 0.5));
            div().placed((id, i)).relative().h(look::tall(22.)).px(px(9.)).flex().items_center().label(MD).cursor_pointer()
                .when(i > 0, |d| d.border_l_1().border_color(c(0)))
                .map(|d| if picked {
                    d.bg(vertical(c(0x3a2a16), c(0x241a0e))).text_color(c(0xf2d38c)).child(
                        div().absolute().left(px(2.)).right(px(2.)).bottom_0().h(px(2.)).flex()
                            .child(div().flex_1().h_full().bg(glow(0., ca(0xf2d38c, 0.), c(0xf2d38c))))
                            .child(div().flex_1().h_full().bg(linear_gradient(90., linear_color_stop(c(0xf2d38c), 0.), linear_color_stop(ca(0xf2d38c, 0.), 1.)))))
                } else {
                    d.bg(vertical(c(0x211a12), c(0x16110c))).text_color(c(0xa89878)).hover(|s| s.text_color(c(0xe6d2a8)))
                })
                .child(label).on_click(move |_, w, cx| pick(value, w, cx))
        }))
}

// ---- the mark ----

/// Prices only the app itself knows, which poe.ninja's download doesn't have.
#[derive(Clone, Default)]
pub struct Kept {
    /// The app's own half-hourly prices of the last 24 hours, oldest first.
    pub day: Vec<Reading>,
    /// What this search found each time it ran.
    pub mine: Vec<Reading>,
}

/// poe.ninja's face as a button. Its chart is `chart()`, drawn where the caller puts it.
pub struct NinjaMark {
    about: About,
    chart: Entity<Chart>,
    /// The listings' price in chaos, once a search settled.
    listings: Option<f64>,
    /// The search looks for what poe.ninja prices.
    fits: bool,
}

impl NinjaMark {
    pub fn new(about: About, history: History, kept: Kept, cx: &mut Context<Self>) -> Self {
        let chart = cx.new(|cx| Chart::new(about.clone(), history, kept, cx));
        cx.observe(&chart, |_, _, cx| cx.notify()).detach();
        NinjaMark { about, chart, listings: None, fits: true }
    }
    /// The chart's place: empty while closed.
    pub fn chart(&self) -> Entity<Chart> {
        self.chart.clone()
    }
    /// After each search: its price in chaos, and whether poe.ninja prices the same thing.
    pub fn set_listings(&mut self, fair: Option<f64>, fits: bool, cx: &mut Context<Self>) {
        (self.listings, self.fits) = (fair, fits);
        cx.notify();
    }
    /// This search's own checks changed.
    pub fn set_kept(&mut self, kept: Kept, cx: &mut Context<Self>) {
        self.chart.update(cx, |chart, cx| chart.set_kept(kept, cx));
    }
    pub fn set_unit(&mut self, unit: PriceUnit, cx: &mut Context<Self>) {
        self.about.unit = unit;
        self.chart.update(cx, |chart, cx| chart.set_unit(unit, cx));
        cx.notify();
    }
    /// The price book changed.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.chart.update(cx, |chart, cx| chart.refresh(cx));
        cx.notify();
    }
    pub fn toggle(&mut self, cx: &mut Context<Self>) {
        self.chart.update(cx, |chart, cx| chart.set_open(!chart.is_open(), cx));
        cx.notify();
    }

    fn gap(&self) -> Option<f64> {
        Some(self.listings.filter(|f| *f > 0.)? / self.about.near()?.row.chaos - 1.)
    }
    pub fn is_apart(&self) -> bool {
        self.gap().is_some_and(|g| g.abs() >= 0.25)
    }

    /// Everything about poe.ninja's price, a line each.
    pub fn hover_text(&self, cx: &gpui::App) -> String {
        let chart = self.chart.read(cx);
        let can = chart.ranges();
        let range = [ChartRange::Week, ChartRange::Mine].into_iter().find(|r| can.contains(r)).or(can.first().copied()).unwrap_or(ChartRange::Mine);
        let change = series_change(&chart.series(range)).map(|ch| format!("{} {}%", if ch >= 0. { "up" } else { "down" }, (ch * 100.).round().abs()));
        let click = if chart.is_open() { "Click to close the chart" } else { "Click for the chart" };
        let Some(f) = self.about.near() else {
            let change = change.map(|ch| format!(": {ch} since the first one")).unwrap_or_default();
            return format!("My checks of this search{change}. {click}.");
        };
        let over = match range {
            ChartRange::Week => " in 7 days",
            ChartRange::Day => " in 24 hours",
            ChartRange::Mine => " since your first check",
            _ => "",
        };
        let rates = self.about.rates();
        let price = rates.format(f.row.chaos, Show::Auto, self.about.name() == "Exalted Orb");
        let mut lines = vec!["poe.ninja · typical rolls".into(), format!("{price}{}", change.map(|ch| format!(", {ch}{over}")).unwrap_or_default())];
        if let Some(gap) = self.gap() {
            let pct = (gap * 100.).abs().round();
            lines.push(if pct == 0. {
                "Listings ask about the same".into()
            } else {
                let trust = if self.is_apart() { ": trust the listings for rolls and corruption, poe.ninja for the going rate" } else { "" };
                format!("Listings ask {pct}% {} it{trust}", if gap < 0. { "under" } else { "over" })
            });
        }
        if !self.fits { lines.push("Does not fit this search".into()) }
        if let Some(Doubt::Thin(t)) = self.about.doubt(&f) { lines.push(t.text()) }
        let prices = &self.about.market.prices;
        if let Some(age) = data_age(&rates, prices.book().updated_at, self.about.market.client.now(), prices.is_loading()) { lines.push(age.text) }
        lines.push(click.into());
        lines.join("\n")
    }
}

impl Render for NinjaMark {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mine = self.about.near().is_none();
        if mine && self.chart.read(cx).ranges().is_empty() { return div().into_any_element() }
        let on = self.chart.read(cx).is_open();
        let edge = if self.is_apart() { Rgba { a: 0.7, ..WARN } } else if on { LINE_STRONG } else { ca(0, 0.) };
        div().placed("ninja-mark").size(px(24.)).flex_none().flex().items_center().justify_center().border_1().rounded(px(2.)).cursor_pointer()
            .border_color(edge).when(on, |d| d.bg(PANEL_3)).when(!self.is_apart(), |d| d.hover(|s| s.border_color(LINE_STRONG).bg(PANEL_3)))
            .when(self.is_apart(), |d| d.hover(|s| s.bg(PANEL_3)))
            .when(!self.fits && !mine, |d| d.opacity(0.6))
            .child(if mine { icon('\u{f1da}', px(12.)).text_color(DIM).into_any_element() } else { ninja_face(15.).into_any_element() })
            .tooltip(tip(self.hover_text(cx)))
            .on_click(cx.listener(|this, _, _, cx| this.toggle(cx)))
            .into_any_element()
    }
}

// ---- the instant card ----

pub enum NinjaEvent {
    /// Search the trade site now.
    Search,
    /// Price check what a card's set gives.
    Check(Arc<woke_core::BaseType>),
    /// A right-click on a price.
    UnitMenu(Point<Pixels>),
    /// A right-click on an item's name, or on its price.
    ItemMenu { name: String, at: Point<Pixels>, units: bool },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Span {
    Day,
    ThreeDays,
    Week,
}
impl Span {
    /// As today's app keeps it.
    pub fn word(self) -> &'static str { SPANS.iter().find(|s| s.0 == self).map_or("24h", |s| s.1) }
    pub fn of(word: &str) -> Option<Span> { SPANS.iter().find(|s| s.1 == word).map(|s| s.0) }
}
const SPANS: [(Span, &str); 3] = [(Span::Day, "24h"), (Span::ThreeDays, "3d"), (Span::Week, "7d")];

/// 40% over the app's size, to read at a glance beside a stash cell.
const BIG: f32 = 1.4;
const fn z(v: f32) -> Pixels {
    px(v * BIG)
}

/// What the item is worth, by the mouse, instead of the window and a search.
pub struct InstantCard {
    about: About,
    span: Span,
    /// The app's own prices of the last 24 hours, oldest first.
    day: Vec<f64>,
    wheel: f32,
    special: Special,
    /// The mouse is on "Imbue", and where that is.
    imbue: bool,
    spot: std::rc::Rc<std::cell::Cell<gpui::Bounds<Pixels>>>,
}
impl EventEmitter<NinjaEvent> for InstantCard {}

/// The card's top left: right of the mouse, left of it when there's no room.
/// Room around the card that still counts as on it, but never over the item itself.
pub fn instant_area(mouse: Point<Pixels>, at: Point<Pixels>, card: Size<Pixels>) -> gpui::Bounds<Pixels> {
    let (pad, clear) = (px(24.), px(12.));
    let (mut left, mut right) = (at.x - pad, at.x + card.width + pad);
    if left > mouse.x - pad { left = left.max(mouse.x + clear) } else { right = right.min(mouse.x - clear) }
    gpui::Bounds::from_corners(point(left, at.y - pad), point(right, at.y + card.height + pad))
}
pub fn instant_place(mouse: Point<Pixels>, card: Size<Pixels>, screen: Size<Pixels>) -> Point<Pixels> {
    let right = mouse.x + px(40.);
    let left = if right + card.width <= screen.width { right } else { (mouse.x - px(16.) - card.width).max(px(0.)) };
    point(left, (mouse.y - px(12.)).min(screen.height - card.height).max(px(0.)))
}

/// A line's values, and its change in percent when it covers the whole span.
fn ninja_span(chaos: f64, graph: &[Option<f64>], days: usize) -> (Vec<f64>, Option<f64>) {
    let Some(tail) = graph.len().checked_sub(days + 1).map(|from| &graph[from..]) else { return (vec![], None) };
    let part = |v: Option<f64>| v.map(|v| 1. + v / 100.).filter(|p| *p > 0.);
    let Some(last) = part(tail[tail.len() - 1]) else { return (vec![], None) };
    let line = tail.iter().filter_map(|v| Some(chaos * part(*v)? / last)).collect();
    // All zeros is poe.ninja's "not enough data".
    let flat = graph.iter().all(|v| v.is_none_or(|v| v == 0.));
    (line, part(tail[0]).filter(|_| !flat).map(|first| (last / first - 1.) * 100.))
}

impl InstantCard {
    pub fn set_unit(&mut self, unit: PriceUnit, cx: &mut Context<Self>) {
        self.about.unit = unit;
        cx.notify();
    }
    /// Whether poe.ninja's price alone answers a check of this item.
    pub fn answers(about: &About) -> bool {
        let found = about.found();
        let variant = found.as_ref().and_then(|f| f.row.variant.clone());
        is_instant_kind(&about.item, variant.as_deref(), about.poe2())
            && (found.is_some() || (about.item.info.namespace == Namespace::DivinationCard && about.market.prices.book().updated_at.is_some()))
    }
    /// `span`: the last one picked, on any card. `day`: the app's own prices of the
    /// last 24 hours, if it keeps them (a Chaos Orb's: `invert_saved`).
    pub fn new(about: About, span: Span, day: Vec<f64>) -> Self {
        let special = Special::of(&about, true);
        InstantCard { about, span, day, wheel: 0., special, imbue: false, spot: Default::default() }
    }
    /// Asks for the files this item needs beside its price. The card shows without them until then.
    pub fn load(&self, cx: &mut Context<Self>) {
        let again: fn(&mut Self, &mut Context<Self>) = |this, _| this.special = Special::of(&this.about, true);
        Special::load(&self.about, true, cx, again);
        super::own::Own::load(&self.about, cx, again);
    }
    /// Reads the app's own last 24 hours for the "24h" line. An answer after 0.4 s is
    /// left out, so the line never changes under the eye.
    pub fn read_day(&self, saved: super::saved_day::SavedPrices, cx: &mut Context<Self>) {
        let Some(found) = self.about.found() else { return };
        // A Chaos Orb reads the Divine Orb's prices, turned over.
        let divine = if found.slug.is_empty() { self.about.market.prices.book().divine_orb() } else { None };
        let of = divine.as_ref().unwrap_or(&found);
        if matches!(self.about.kind(of).as_str(), "ClusterJewel" | "BaseType") { return }
        let Some(ask) = super::saved_day::Ask::new(&self.about, of, 7, false) else { return };
        let turned = divine.as_ref().map(|d| d.row.chaos);
        let read = cx.background_spawn(async move { ask.prices(&saved) });
        let late = cx.background_executor().timer(std::time::Duration::from_millis(400));
        cx.spawn(async move |this, cx| {
            let futures::future::Either::Left((Some(line), _)) = futures::future::select(read, late).await else { return };
            let line = match turned { Some(d) => woke_net::prices::card::invert_saved(&line, d).unwrap_or_default(), None => line };
            let _ = this.update(cx, |this, cx| { this.day = line.into_iter().map(|v| v.unwrap_or(0.)).collect(); cx.notify() });
        }).detach();
    }
    /// The price book changed.
    pub fn prices_changed(&mut self, cx: &mut Context<Self>) {
        self.special = Special::of(&self.about, true);
        self.load(cx);
        cx.notify();
    }
    pub fn hover_imbue(&mut self, on: bool, cx: &mut Context<Self>) {
        self.imbue = on;
        cx.notify();
    }
    /// The item's menu, for a right-click on its name or its price.
    fn menu(&self, units: bool, cx: &mut Context<Self>) -> impl Fn(&MouseDownEvent, &mut Window, &mut gpui::App) + 'static {
        let name = self.about.item.info.ref_name.clone();
        cx.listener(move |_, e: &MouseDownEvent, _, cx| { cx.stop_propagation(); cx.emit(NinjaEvent::ItemMenu { name: name.clone(), at: e.position, units }) })
    }
    pub fn span(&self) -> Span {
        self.span
    }
    pub fn set_span(&mut self, span: Span, cx: &mut Context<Self>) {
        self.span = span;
        cx.notify();
    }
    fn wheel(&mut self, e: &ScrollEvent, cx: &mut Context<Self>) {
        // A touchpad's many small moves add up to one step.
        self.wheel += match e.delta {
            ScrollDelta::Lines(p) => p.y * 40.,
            ScrollDelta::Pixels(p) => f32::from(p.y),
        };
        if self.wheel.abs() < 40. { return }
        let at = SPANS.iter().position(|s| s.0 == self.span).unwrap_or(0);
        let next = if self.wheel < 0. { at + 1 } else { at + SPANS.len() - 1 };
        self.wheel = 0.;
        self.set_span(SPANS[next % SPANS.len()].0, cx);
    }

    /// The line, its change, and whether it is the app's own.
    fn trend(&self, f: &Found) -> (Vec<f64>, Option<f64>, bool) {
        let (chaos, graph) = (f.row.chaos, &f.row.graph);
        if self.span == Span::Day && let Some(first) = self.day.first().filter(|v| **v > 0.) {
            let mut line: Vec<f64> = self.day.iter().copied().filter(|v| *v > 0.).collect();
            line.push(chaos);
            return (line, Some((chaos / first - 1.) * 100.), true);
        }
        let days = match self.span {
            Span::Day => 1,
            Span::ThreeDays => 3,
            Span::Week => graph.len().saturating_sub(1).max(1),
        };
        let (line, change) = ninja_span(chaos, graph, days);
        if change.is_none() { (vec![], None, false) } else { (line, change, false) }
    }

    fn head(&self, tint: Rgba, art: Option<&'static str>, cx: &mut Context<Self>) -> Div {
        let soft = |a: f32| Rgba { a, ..tint };
        let head = div().relative().flex().items_center().justify_center().min_h(z(26.)).px(z(26.)).py(z(2.)).label(z(13.)).text_color(tint);
        let head = match art {
            Some(kind) => head.child(canvas(|_, _, _| (), move |b, _, w, _| {
                let get = |side: &str| art::image(&format!("item-frame/header-{kind}-{side}.png"));
                let (Some(left), Some(middle), Some(right)) = (get("left"), get("middle"), get("right")) else { return };
                let (width, h) = (f32::from(b.size.width), f32::from(b.size.height));
                let scaled = |img: &RenderImage| { let s = img.size(0); s.width.0 as f32 * h / s.height.0 as f32 };
                let (lw, mw, rw) = (scaled(&left), scaled(&middle), scaled(&right));
                art::tile(w, &middle, b, (mw, h), ((width - mw) / 2., 0.));
                art::whole(w, &left, gpui::bounds(b.origin, gpui::size(px(lw), px(h))));
                art::whole(w, &right, gpui::bounds(b.origin + point(px(width - rw), px(0.)), gpui::size(px(rw), px(h))));
            }).absolute().inset_0()),
            // A card has no header art in the game: a band of its colour.
            None => head.border_b_1().border_color(soft(0.7)).child(div().absolute().inset_0().flex()
                .child(div().h_full().w(relative(0.22)).bg(linear_gradient(90., linear_color_stop(soft(0.08), 0.), linear_color_stop(soft(0.26), 1.))))
                .child(div().h_full().flex_1().bg(soft(0.26)))
                .child(div().h_full().w(relative(0.22)).bg(linear_gradient(90., linear_color_stop(soft(0.26), 0.), linear_color_stop(soft(0.08), 1.))))),
        };
        head.child(div().placed("instant-name").on_mouse_down(MouseButton::Right, self.menu(false, cx)).tooltip(with_menu(super::by_name::name_tip(&self.about.data, self.about.item.info.ref_name.clone()))).relative().flex().items_center().min_w_0().whitespace_nowrap()
            .child(div().mr(z(4.)).child(self.about.picture(13. * 1.4 * BIG))).child(self.about.name().to_string()))
    }

    fn rates(&self, f: Option<&Found>) -> Div {
        let a = &self.about;
        let poe2 = a.poe2();
        let own = match a.name() {
            "Divine Orb" => Some("div"),
            "Chaos Orb" => Some("c"),
            "Exalted Orb" => Some("ex"),
            _ => None,
        };
        let block = div().flex().flex_col().items_center().px(z(12.)).py(z(5.));
        let Some(f) = f else { return block.child(div().label(z(15.)).text_color(DIM).child("No poe.ninja price yet")) };
        let side = |n: &str, of: &str| {
            let art = if of == "item" { a.picture(19. * 1.3 * BIG) } else { picture(coin_file(of, poe2), 19. * 1.3 * BIG) };
            div().flex().flex_1().items_center().gap(z(4.)).child(n.to_string()).child(art)
        };
        let rows = ninja_rates(f.row.chaos, &a.rates(), own);
        let have = a.have();
        let doubt = a.doubt(f);
        block
            .children(rows.iter().map(|r| div().flex().w_full().items_center().gap(z(10.)).num(z(19.)).line_height(relative(1.5)).text_color(c(0xffffff))
                .child(side(&r.left.n, r.left.of).justify_end())
                .child(div().flex_none().text_size(z(11.5)).text_color(DIM).child("⇄"))
                .child(side(&r.right.n, r.right.of))))
            .when(rows.is_empty(), |d| d.child(div().num(z(19.)).text_color(c(0xffffff)).child("—")))
            .when(have > 1. && a.name() != "Chaos Orb", |d| {
                let total = ninja_total(f.row.chaos * have, &a.stack_rates());
                d.child(div().mt(z(2.)).flex().items_center().label(z(15.)).text_color(DIM).child(format!("Your {have} =\u{a0}"))
                    .child(price_text(&total, 15. * BIG, poe2).text_color(MAGIC)))
            })
            .children(doubt.map(|x| price_lines(&a.doubt_text(&x), 11.5 * BIG, poe2).relative().children(woke_ui::places::word(|| format!("doubt {}", a.doubt_text(&x)))).label(z(11.5)).max_w(z(288.)).justify_center().text_color(WARN)))
    }

    fn graph(&self, f: &Found, cx: &mut Context<Self>) -> AnyElement {
        let has = graph_history(&f.row.graph) > 1 || f.row.graph.iter().flatten().count() > 1 || !self.day.is_empty();
        let (line, change, own) = self.trend(f);
        let long = match self.span { Span::Day => "24 hours", Span::ThreeDays => "3 days", Span::Week => "7 days" };
        let from = if own { "the prices this app saves about every 30 minutes" } else { "poe.ninja's daily prices" };
        let tan = |a: f32| ca(0xaa9e82, a);
        let updated = self.about.updated();
        div().placed("instant-graph").flex_1().min_w_0().flex().flex_col().items_center().gap(z(2.)).px(z(6.)).pt(z(4.)).pb(z(5.))
            .border_1().border_color(tan(0.55)).bg(c(0x060504)).shadow(vec![shadow(0., 6. * BIG, 24. * BIG, 0., ca(0, 0.7), false)])
            .label(z(11.5)).text_color(DIM)
            .when(has, |d| d.tooltip(tip("Scroll or click: 24h, 3 days, 7 days")).on_scroll(cx.listener(|this, e, _, cx| this.wheel(e, cx)))
                .child(div().flex().gap(z(2.)).children(SPANS.into_iter().map(|(span, label)| {
                    div().placed(label).px(z(5.)).border_1().border_color(ca(0, 0.)).text_size(z(11.)).cursor_pointer()
                        .map(|d| if span == self.span { d.text_color(CURRENCY).border_color(tan(0.55)).bg(tan(0.1)) } else { d.hover(|s| s.text_color(FG)) })
                        .child(label).on_click(cx.listener(move |this, _, _, cx| this.set_span(span, cx)))
                }))))
            .map(|d| if line.len() > 1 {
                d.child(div().w_full().h(z(32.)).child(spark(line, 32. * BIG)))
            } else if has {
                d.child(div().py(z(8.)).text_size(z(11.)).child("No change yet"))
            } else { d })
            .children(change.map(|ch| div().placed("instant-change").child(change_text(ch.round(), "")).tooltip(tip(format!("Change over the last {long}, from {from}")))))
            .child(div().placed("instant-badge").text_size(z(11.)).opacity(0.8).map(|d| if self.about.name() == "Chaos Orb" {
                d.tooltip(tip("This is used to provide instant pricing without any delay. Chaos for divines trades in the game's Currency Exchange."))
            } else { d.tooltip(tip("This is used to provide instant pricing without any delay. For live data, press Space")) }).child(if updated.is_empty() { "poe.ninja".into() } else { format!("poe.ninja, {updated}") }))
            .into_any_element()
    }

}

/// A mouse with its left button lit.
fn left_click(width: f32) -> Div {
    div().w(px(width)).h(px(width * 15. / 11.)).flex_none().border(px(width / 9.)).border_color(DIM).rounded(px(width / 2.)).overflow_hidden()
        .child(div().w(relative(0.5)).h(relative(0.42)).bg(DIM).rounded_tl(px(width / 2.)))
}

impl Render for InstantCard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let found = self.about.found();
        let info = &self.about.item.info;
        let (tint, art) = match () {
            _ if self.about.item.category == Some(ItemCategory::DivinationCard) || info.namespace == Namespace::DivinationCard => (DIVINATION, None),
            _ if info.namespace == Namespace::Item => (CURRENCY, Some("currency")),
            _ if self.about.item.category == Some(ItemCategory::Gem) => (GEM, Some("normal")),
            _ => (NORMAL, Some("normal")),
        };
        let edge = Rgba { a: 0.55, ..tint };
        let beast = info.namespace == Namespace::CapturedBeast;
        let ask = beast || found.as_ref().is_none_or(|f| self.about.doubt(f).is_some());
        let spot = self.spot.clone();
        let imbue = self.special.imbue_chip(crate::cards::ZOOM).map(|d| d.child(canvas(move |b, _, _| spot.set(b), |_, _, _, _| ()).absolute().size_full())
            .on_hover(cx.listener(|this, on: &bool, _, cx| this.hover_imbue(*on, cx))).into_any_element());
        let me = cx.entity().downgrade();
        let check: super::cards::Check = std::rc::Rc::new(move |item, at, cx| {
            let e = match at { Some(at) => NinjaEvent::ItemMenu { name: item.ref_name.clone(), at, units: false }, None => NinjaEvent::Check(item.clone()) };
            let _ = me.update(cx, |_, cx| cx.emit(e));
        });
        let b = self.spot.get();
        let open = self.special.imbue_card().filter(|_| self.imbue).map(|body| gpui::deferred(gpui::anchored().position(point(b.origin.x, b.origin.y + b.size.height + px(4.))).snap_to_window_with_margin(px(4.)).child(body)).with_priority(5));
        let card = div().flex().flex_col().min_w(z(240.)).max_w(z(320.)).border_1().border_color(edge).bg(c(0x060504))
            .shadow(vec![shadow(0., 6. * BIG, 24. * BIG, 0., ca(0, 0.7), false)]).text_color(DIM).label(z(11.5)).line_height(relative(1.3))
            .child(self.head(tint, art, cx)).child(self.rates(found.as_ref()).relative().children(woke_ui::places::word(|| found.as_ref().map_or("no price".into(), |f| format!("price {}", f.row.chaos)))).placed("instant-price").on_mouse_down(MouseButton::Right, self.menu(true, cx))).children(self.special.blocks(&self.about, tint, imbue, check))
            .when(ask, |d| d.child(div().placed("instant-live").flex().justify_center().items_center().gap(z(5.)).px(z(8.)).py(z(4.)).border_t_1().border_color(edge)
                .bg(vertical(c(0x2a2117), c(0x1a140e))).text_color(CURRENCY).cursor_pointer().hover(|s| s.bg(vertical(c(0x3a2e20), c(0x241b12))))
                .child("Price check").child(div().ml(z(2.)).child(key_cap("Space").text_size(z(11.)).line_height(z(14.)).px(z(5.))))
                .child(div().text_color(DIM).child("/")).child(left_click(11. * BIG))
                .tooltip(tip("Live offers from the trade site: Space or a click"))
                .on_click(cx.listener(|_, _, _, cx| cx.emit(NinjaEvent::Search)))));
        let graph = found.as_ref().map(|f| self.graph(f, cx));
        div().flex().flex_col().gap(z(6.)).occlude().child(card)
            .child(div().flex().items_start().children(graph)).children(open)
    }
}

// ---- the held search's card, in the window ----

/// poe.ninja's price at the top of the window while the search waits for a click.
pub struct NinjaVerdict {
    about: About,
    /// Unidentified prices of uniques that roll differently.
    unid: Option<Arc<UnidPrices>>,
    /// How many the stack filter holds.
    need: f64,
    /// Searched on the exchange, not the trade site.
    bulk: bool,
}
impl EventEmitter<NinjaEvent> for NinjaVerdict {}

/// The big gold price of a verdict.
pub(crate) fn headline(text: &str, poe2: bool) -> Div {
    price_text(text, 28., poe2).num(px(28.)).line_height(px(32.)).semibold().text_color(ACCENT)
}
/// A verdict's box, across the window's whole width.
pub(crate) fn verdict_box() -> Div {
    div().mx(px(-16.)).mb(px(8.)).px(px(16.)).py(px(10.)).flex().flex_col().gap(px(6.)).border_t_1().border_color(LINE_SOFT).bg(CARD_WELL)
        .text_color(FG).num(MD).relative().child(div().absolute().left_0().right_0().bottom_0().h(px(1.)).bg(LINE))
}

impl NinjaVerdict {
    pub fn new(about: About, unid: Option<Arc<UnidPrices>>, need: f64, bulk: bool) -> Self {
        // The league's start says how long a saved quote counts.
        if let Some(u) = &unid { u.set_league(about.data.clone(), &about.league, about.league_start, Worth::of(&about.rates())) }
        NinjaVerdict { about, unid, need, bulk }
    }
    pub fn set_unit(&mut self, unit: PriceUnit, cx: &mut Context<Self>) {
        self.about.unit = unit;
        cx.notify();
    }
    pub fn set_need(&mut self, need: f64, cx: &mut Context<Self>) {
        self.need = need;
        cx.notify();
    }

    fn button(id: &'static str, text: &'static str) -> gpui::Stateful<Div> {
        woke_ui::widgets::button(id).child(text)
    }

    fn hidden_roll(&self, f: Option<&Found>, unid: &Arc<UnidPrices>, cx: &mut Context<Self>) -> Div {
        let a = &self.about;
        let (name, poe2, rates) = (a.name().to_string(), a.poe2(), a.own_rates());
        let now = a.market.client.now();
        let quote = unid.get(&a.league, &name).and_then(|q| Some((q.chaos?, q.listings, q.ts)));
        let old = quote.is_some_and(|q| now - q.2 > 3_600_000.);
        let own = f.and_then(|f| f.row.variant.clone()).unwrap_or_default();
        let versions: Vec<f64> = a.market.prices.book().variants("UNIQUE", &name).iter()
            .filter(|r| r.variant.as_deref().unwrap_or("") != own).map(|r| r.chaos).collect();
        let spread = identified_spread(&versions);
        let dot = || div().flex_none().child("\u{a0}· ");
        let worth = Worth::of(&a.rates());
        let ask = { let (unid, name, data, league, start) = (unid.clone(), name.clone(), a.data.clone(), a.league.clone(), a.league_start); move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
            unid.set_league(data.clone(), &league, start, worth);
            unid.ask(&name); cx.refresh_windows() } };
        div().flex().flex_col().gap(px(2.)).num(SM)
            .child(match &quote {
                Some((chaos, listed, at)) => div().flex().flex_wrap().items_baseline().gap(px(8.)).child(headline(&ninja_total(*chaos, &rates), poe2))
                    .child(div().text_color(DIM).child(format!("unid on trade · {listed} listed · {}", ago_phrase(Some(*at), now)))),
                None => div().label(px(16.)).child("Depends on the hidden roll"),
            })
            .when(quote.is_none() || old, |d| d.child(div().flex().items_center().gap(px(10.)).text_color(DIM).map(|d| if unid.is_pending(&name) {
                d.child("Checking unid listings…")
            } else if unid.none_listed(&a.league, &name) {
                d.child("Too few unid listings to price")
            } else if worth.divine.is_none() || poe2 && worth.exalt.is_none() {
                d.child("Can be checked once poe.ninja's rates are in")
            } else {
                d.child(Self::button("unid-ask", if quote.is_some() { "Check again" } else { "Check unid price" })
                    .tooltip(tip("One trade search: the middle of the cheapest unidentified instant buyouts. Saved for a week, for every window.")).on_click(ask))
                    .child("1 search")
            })))
            .child(div().flex().flex_wrap().items_center().text_color(DIM)
                .children(f.map(|f| div().flex().items_center().child("poe.ninja\u{a0}")
                    .child(price_text(&ninja_price(f.row.chaos, &rates, false).main, 11.5, poe2).line_through()).child("\u{a0}· not reliable unid")))
                .when(f.is_some(), |d| d.child(dot()))
                .child(match &spread {
                    Some(s) => {
                        let read = unid_read(quote.map_or_else(|| f.map_or(0., |f| f.row.chaos), |q| q.0), s);
                        div().placed("identified").flex().items_center().child("identified\u{a0}").child(price_text(&range_text(s.low, s.high, &rates), 11.5, poe2))
                            .tooltip(tip(read.text())).into_any_element()
                    }
                    None => {
                        let url = trade_url(&a.market.client, &a.data, &a.league, &name, true);
                        div().placed("identified-link").text_color(ACCENT).underline().cursor_pointer().child("identified on trade")
                            .tooltip(tip("Opens the trade site in your browser: identified copies, cheapest first"))
                            .on_click(cx.listener(move |_, _, _, cx| woke_ui::open_link(&url, cx))).into_any_element()
                    }
                }))
    }

    fn price(&self, f: &Found) -> Div {
        let a = &self.about;
        let (poe2, rates) = (a.poe2(), a.own_rates());
        let price = ninja_price(f.row.chaos, &rates, a.name() == "Divine Orb");
        let line: Vec<f64> = f.row.graph.iter().flatten().copied().collect();
        let updated = a.updated();
        let small = |t: &str| price_text(t, 11.5, poe2);
        let total = (self.need > 1.).then(|| ninja_total(f.row.chaos * self.need, &a.stack_rates()));
        let after = total.is_some();
        div().flex().flex_col().gap(px(6.))
            .child(div().flex().items_center().gap(px(8.)).num(SM).line_height(px(16.)).text_color(DIM)
                .child(div().placed("ninja-badge").flex_none().text_size(XS).semibold().line_height(px(14.)).px(px(5.)).border_1().border_color(NINJA_BLUE).rounded(px(2.)).text_color(NINJA_BLUE)
                    .child("POE.NINJA").tooltip(tip("This is used to provide instant pricing without any delay. For live data, press Enter")))
                .child(if updated.is_empty() { "Cached price".into() } else { format!("Cached price, updated {updated}") }).child(div().flex_1())
                .when_some(line.last().copied(), |d, week| d.child(div().w(px(32.)).flex_none().child(spark(line.clone(), 14.))).child(change_text(week.round(), " 7d"))))
            .child(div().flex().flex_wrap().items_baseline().gap_x(px(8.)).child(headline(&price.main, poe2))
                .child(div().flex().items_center().num(SM).text_color(DIM)
                    .when(price.each, |d| d.child("each")).when(price.each && after, |d| d.child("\u{a0}·\u{a0}"))
                    .children(total.map(|t| div().flex().items_center().child(small(&t)).child(format!("\u{a0}for your {}", self.need))))
                    .children(price.sub.map(|s| div().flex().items_center().child("\u{a0}·\u{a0}").child(small(&s))))))
            .children(a.doubt(f).map(|x| price_lines(&a.doubt_text(&x), 11.5, poe2).num(SM).text_color(WARN)))
    }
}

impl Render for NinjaVerdict {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let found = self.about.found();
        let gamble = is_unid_variable_unique(&self.about.item, self.about.poe2());
        let body = match (&self.unid, &found) {
            (Some(unid), _) if gamble => self.hidden_roll(found.as_ref(), &unid.clone(), cx),
            (_, Some(f)) => self.price(f),
            _ => return div().into_any_element(),
        };
        let row = div().flex().items_center().gap(px(10.)).num(SM).text_color(DIM);
        // The price is in doubt: a live search settles it.
        let glow = found.as_ref().and_then(|f| self.about.doubt(f)).is_some_and(|d| !matches!(d, Doubt::Thin(_)));
        verdict_box().id("verdict").on_mouse_down(MouseButton::Right, cx.listener(|_, e: &MouseDownEvent, _, cx| { cx.stop_propagation(); cx.emit(NinjaEvent::UnitMenu(e.position)) })).child(body).child(if self.about.name() == "Chaos Orb" {
            row.child("Chaos for divines trades in the game's Currency Exchange")
        } else {
            row.child(Self::button("live", "Check live offers").bg(BEVEL_PRIMARY).border_color(FRAME_LIT).text_color(GOLD_HI).child(key_cap("Enter"))
                .when(glow, |d| d.shadow(vec![shadow(0., 0., 0., 1., ACCENT, false), shadow(0., 0., 10., 2., Rgba { a: 0.55, ..ACCENT }, false)]))
                .on_click(cx.listener(|_, _, _, cx| cx.emit(NinjaEvent::Search))))
                .child(format!("uses one {} search", if self.bulk { "exchange" } else { "trade" }))
        }).into_any_element()
    }
}

// ---- what the stack is worth ----

/// "You have ×20 → 5.2 div", with a full stack's worth beside it. `have` is the
/// stack filter's number. None without a price.
pub fn stack_value(about: &About, have: f64) -> Option<AnyElement> {
    let f = about.near()?;
    let max = about.item.stack_size.as_ref().and_then(|s| s.max);
    let (rates, poe2) = (about.rates(), about.poe2());
    let price = |n: f64| {
        let (chaos, exalt) = (f.row.chaos * n, rates.small_exalt());
        // A few Exalted Orbs are a part of a chaos: "1/6", not "0".
        let orb = about.name() == "Exalted Orb" && exalt.is_some();
        let (value, unit) = match about.name() {
            "Divine Orb" => exalt.map_or((chaos, "c"), |e| (chaos / e, "ex")),
            _ if orb => (chaos, "c"),
            _ => {
                let v = rates.auto_currency(&[chaos]);
                (v.max, if v.currency == "chaos" { "c" } else { v.currency })
            }
        };
        format!("{} {unit}", display_rounding(value, orb && value < 1.))
    };
    let cell = |label: &'static str, n: f64| div().flex().items_center().gap(px(5.)).num(MD)
        .child(div().label(MD).text_color(DIM).child(label)).child(format!("×{n}"))
        .child(div().text_color(DIM).opacity(0.7).child("→")).child(price_text(&price(n), 13., poe2));
    Some(div().mt(px(8.)).pt(px(6.)).px(px(2.)).border_t_1().border_color(CHIP_LINE).flex().flex_wrap().gap_x(px(16.)).gap_y(px(4.))
        .child(cell("You have", have)).children(max.map(|m| cell("Stack", m))).into_any_element())
}
