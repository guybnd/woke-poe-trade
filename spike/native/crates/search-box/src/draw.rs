//! Small pieces the box is drawn from.
use gpui::{AnyElement, ClickEvent, Div, Entity, Pixels, Point, Rgba, SharedString, Stateful, Window, div, prelude::*, px, relative};
use woke_net::prices::units::Rates;
use woke_search_rows::{OwnTip, Tip};
use woke_ui::look::{row_height, tall};
use woke_ui::parts::item::{Named, names};
use woke_ui::parts::look::*;
use woke_ui::parts::popup::Popups;
use woke_ui::parts::price::price_text;
use woke_ui::places::{Placed as _, word};
use woke_ui::widgets::{button, tip, tip_frame};

/// The padding at the box's sides, and what its small, middle and big pictures measure.
pub const PAD: Pixels = px(12.);
pub const SMALL: f32 = 16.;
pub const MIDDLE: f32 = 20.;
pub const BIG: f32 = 24.;

/// How prices are written here.
#[derive(Clone, Copy)]
pub struct Money { pub rates: Rates, pub poe2: bool }
impl Money {
    /// `each`: one item's price, which under 1c reads "1 div / 12,000".
    pub fn text(&self, chaos: f64, each: bool) -> String { if each { self.rates.unit_price(chaos) } else { self.rates.price(chaos) } }
    pub fn price(&self, chaos: Option<f64>, each: bool) -> Div {
        let d = div().flex().flex_none().items_center().num(MD);
        match chaos { Some(c) => d.child(price_text(&self.text(c, each), f32::from(MD), self.poe2)), None => d.text_color(FAINT).child("—") }
    }
    /// "50 to 2,247", or the one price of both ends.
    pub fn range(&self, low: f64, high: f64, each: bool) -> Div {
        let d = div().flex().flex_none().items_center().gap(px(4.)).num(MD);
        if low == high { return d.child(self.price(Some(high), each)) }
        // Both ends in the same words.
        let each = each && high < 1.;
        d.child(self.price(Some(low), each)).child("to").child(self.price(Some(high), each))
    }
}
/// The mark of a thin market after its price, with why on hover.
pub fn thin(id: impl Into<SharedString>, says: &str) -> AnyElement { div().placed(id.into()).flex_none().ml(px(3.)).num(MD).bold().text_color(WARN).cursor(woke_ui::cursors::HELP).child("!").tooltip(tip(says.to_string())).into_any_element() }

/// A heading's words.
pub fn caps(text: impl Into<SharedString>) -> Div {
    let text: SharedString = text.into();
    div().relative().label(MD).text_color(DIM).children(word(|| text.clone())).child(text)
}
/// A heading with a line under it, and what stands beside it.
pub fn head(text: impl Into<SharedString>) -> Div { div().flex().flex_none().items_center().gap(px(8.)).min_h(tall(24.)).border_b_1().border_color(LINE).child(caps(text).flex_none()) }
/// Small dim words.
pub fn note(text: impl Into<SharedString>) -> Div { div().body(SM).text_color(DIM).child(text.into()) }
/// A line of a table.
pub fn row() -> Div { div().flex().flex_none().items_center().gap(px(6.)).min_h(row_height()).border_b_1().border_color(LINE_SOFT) }
/// The part of a line that takes what room there is.
pub fn wide() -> Div { div().flex_1().min_w_0() }
/// A cell `n` wide, its words at the right.
pub fn cell(n: f32) -> Div { div().flex().flex_none().items_center().justify_end().w(woke_ui::look::wide(n)) }

/// poe.ninja's word for a thing gives its colour.
pub fn ink(kind: &str) -> Rgba { if kind.starts_with("Unique") { UNIQUE } else if kind.contains("Gem") { GEM } else if kind == "DivinationCard" { DIVINATION } else { CURRENCY } }

/// The brighter button, for what Enter does. Its ground is the plate alone: one behind it stuck out under PoE 2's.
pub fn primary(id: &'static str) -> Stateful<Div> { button(id).text_color(GOLD_HI) }

/// A tip's item, for its tooltip and its picture.
pub fn item_of(t: &Tip) -> Named { Named::new(t.name.clone()).kind(t.kind.clone()).variant(t.variant.clone()).prices(t.prices.iter().copied()) }
/// The item a card or one of its lines is about: its tooltip, and its menu.
pub fn about(d: Stateful<Div>, t: &Tip, popups: &Entity<Popups>) -> Stateful<Div> {
    if let Some(it) = &t.whole {
        let of = woke_ui::parts::item::Whole { named: item_of(t), text: it.text.clone().into(), item: it.item.clone() };
        return if it.text.is_empty() { woke_ui::parts::item::whole_tip(d, of) } else { woke_ui::parts::item::whole(d, of, popups, Vec::new) }
    }
    match &t.own {
        Some(own) => { let (name, own) = (t.name.clone(), own.clone()); d.tooltip(move |_, cx| { woke_ui::widgets::beside_the_mouse(60); cx.new(|_| Words { name: name.clone(), own: own.clone() }).into() }) }
        None => names(d, item_of(t), popups, Vec::new),
    }
}
/// A tooltip of its own words: a quest item's, a map's cards.
struct Words { name: String, own: OwnTip }
impl Render for Words {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        own_words(&self.name, &self.own)
    }
}
/// The same, for one drawn in place.
pub fn own_words(name: &str, own: &OwnTip) -> Div {
    let name: SharedString = name.to_string().into();
    let line = |l: &String| div().max_w_full().children(word(|| l.clone())).relative().child(l.clone());
    tip_frame().max_w(px(380.)).flex().flex_col().items_center().text_center()
        .child(div().relative().label(LG).text_color(if own.quest { QUEST } else { FG }).children(word(|| name.clone())).child(name.clone()))
        .children(own.base.as_ref().map(|b| div().text_color(DIM).child(b.clone())))
        .children(own.art.as_ref().map(|a| div().my(px(6.)).child(woke_ui::widgets::item_picture(a, 64.))))
        .children(own.sections.iter().map(|s| div().w_full().mt(px(5.)).pt(px(5.)).border_t_1().border_color(LINE).flex().flex_col().items_center().children(s.iter().map(line))))
}
/// Where a click was, in the game window's own pixels.
pub fn clicked(e: &ClickEvent, w: &Window) -> Point<Pixels> { e.position() * w.zoom() }
/// A row's picked look: gold ground and a bar at its left.
pub fn lit(d: Stateful<Div>, on: bool) -> Stateful<Div> {
    if on { d.bg(ACCENT_SOFT).child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(ACCENT)) } else { d.hover(|s| s.bg(PANEL_2)) }
}
/// How wide it is with all the room it wants.
pub fn natural(e: impl IntoElement, w: &mut Window, cx: &mut gpui::App) -> f32 { f32::from(e.into_any_element().layout_as_root(gpui::AvailableSpace::min_size().map(|_| gpui::AvailableSpace::MaxContent), w, cx).width) }
/// A line of a mod in its colour, its keywords explained on hover. `lit`: the one searched for.
pub fn mod_line(id: impl Into<gpui::ElementId>, text: &str, ink: Rgba, lit: bool, poe2: bool) -> Div {
    let text = woke_net::related::unique::plain_line(text);
    div().relative().body(MD).line_height(relative(1.35)).text_color(ink).when(lit, |d| d.bg(PANEL_2).pl(px(6.)).child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(ACCENT))).children(word(|| text.clone())).child(woke_panel::item_tip::explained(id, text, poe2))
}

/// One the game has something of exactly this name.
pub fn is_item(name: &str) -> bool { use woke_ui::parts::item::{Is, is}; [Is::Unique, Is::Gem, Is::Card, Is::Item].into_iter().any(|k| is(k, name)) }
/// A row's or a title's own item, as its tooltip and menu want it.
pub fn named_of(e: &woke_search::found::Entry) -> Option<Tip> {
    use woke_search::found::{Act, What};
    match &e.what {
        What::Price(p) => Some(Tip { name: p.name.to_string(), kind: Some(p.kind.to_string()), variant: (p.prices.len() == 1 && !p.prices[0].variant.is_empty()).then(|| p.prices[0].variant.to_string()), prices: p.prices.iter().map(|x| x.chaos).collect(), ..Tip::default() }),
        What::Item(t) => Some(Tip::of(&*t.ref_name)),
        What::Card(c) if c.not_item.is_some() => None,
        What::Card(c) => c.tip.clone().or_else(|| Some(c.title.as_ref().unwrap_or(&c.name)).filter(|n| is_item(n)).map(Tip::of)),
        What::Do(d) if matches!(d.act, Act::Again(_)) && is_item(&e.name) => Some(Tip::of(&e.name)),
        What::Do(_) => None,
    }
}
/// Its picture, or the sign its row has, as big as `size` or in a box so big.
pub fn picture_of(e: &woke_search::found::Entry, size: f32) -> AnyElement {
    use woke_search::found::What;
    use woke_ui::parts::item::art;
    match &e.what {
        What::Price(p) => art(&Named::new(p.name.to_string()).kind(Some(p.kind.to_string())), size, '\u{f128}'),
        What::Item(t) => art(&Named::new(t.ref_name.to_string()), size, '\u{f128}'),
        What::Card(c) => sign_or_picture(&c.icon, size),
        What::Do(d) => sign_or_picture(&d.icon, size),
    }
}
fn sign_or_picture(icon: &str, size: f32) -> AnyElement {
    if icon.starts_with('/') || icon.starts_with("http") { return woke_ui::widgets::item_picture(icon, size) }
    div().flex().flex_none().items_center().justify_center().size(px(size)).child(woke_ui::signs::sign(icon, MD, FG)).into_any_element()
}
/// A row or title about an item gets its tooltip and menu; one about none stays as it is.
pub fn maybe_about(d: Stateful<Div>, t: Option<&Tip>, popups: &Entity<Popups>) -> Stateful<Div> { match t { Some(t) => about(d, t, popups), None => d } }
