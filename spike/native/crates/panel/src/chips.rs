//! The quiet facts of the header: dust, High roll, Base price. Worked out when the check opens or changes.
use woke_base::lock;
use woke_ui::places::Placed as _;
use super::Panel;
use super::cards::Special;
use super::gem_versions::Gem;
use super::ninja::coin_file;
use gpui::{AnyElement, Bounds, Context, Div, Pixels, Rgba, SharedString, Stateful, anchored, canvas, deferred, div, point, prelude::*, px};
use std::cell::Cell;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Mutex;
use woke_core::parser::item::ItemRarity;
use woke_net::js;
use woke_net::prices::book::Query;
use woke_net::prices::lookup::{is_valuable_base, query_for};
use woke_net::prices::units::{Rates, display_rounding, group_amount};
use woke_price::actions::scope::{self, HighRoll};
use woke_ui::look;
use woke_ui::theme::*;
use woke_ui::widgets::{picture, tip};

struct Base { price: String, coin: &'static str, title: SharedString }
struct Dust { per_chaos: f64, good: bool, title: SharedString }

/// What the header's chips say.
#[derive(Default)]
pub(crate) struct Extras {
    high: Option<HighRoll>,
    base: Option<Base>,
    dust: Option<Dust>,
    pub gem: Option<Gem>,
    pub special: Special,
    /// The art of each rune line's chip.
    pub rune_art: HashMap<woke_price::RowId, String>,
    /// The runes that give a line on this gear.
    pub rune_names: HashMap<woke_price::RowId, Vec<String>>,
    /// Both are there, if only to say that no rune is known for a line.
    pub runes_read: bool,
    /// The left out chip whose runes are shown, and where it stands.
    pub runes_open: Option<(woke_price::RowId, Rc<Cell<Bounds<Pixels>>>)>,
    pub runes_shut: Option<gpui::Task<()>>,
    pub strips: super::strips::Strips,
    /// The chip whose card is open, and where each chip was drawn.
    pub hover: Option<&'static str>,
    pub spots: HashMap<&'static str, Rc<Cell<Bounds<Pixels>>>>,
}

// ---- small parts every strip uses ----

/// A price in the player's unit with its coin, as today's WPrice.
pub(crate) fn coined(rates: &Rates, chaos: f64, text: f32, coin: f32, poe2: bool) -> Div {
    let price = rates.price(chaos);
    let (n, unit) = price.rsplit_once(' ').unwrap_or((&price, "c"));
    div().flex().flex_none().items_center().gap(px(if coin < 15. { 2. } else { 3. })).num(px(text)).whitespace_nowrap()
        .child(group_amount(n)).child(picture(coin_file(unit, poe2), coin))
}
/// The same for a price poe.ninja may not have.
pub(crate) fn coined_or_none(rates: &Rates, chaos: Option<f64>, text: f32, coin: f32, poe2: bool) -> Div {
    chaos.map_or_else(|| div().num(px(text)).text_color(FAINT).child("—"), |c| coined(rates, c, text, coin, poe2))
}
pub(crate) fn signed(rates: &Rates, n: f64) -> String {
    woke_net::prices::gems::signed(n, |v| rates.price(v))
}
/// Green over 0, red under.
pub(crate) fn tone(n: f64) -> Rgba {
    if n > 0. { UP } else if n < 0. { DOWN } else { FAINT }
}
pub(crate) fn pill(id: &'static str) -> Stateful<Div> { pill_at(id, 1.) }
/// In the window a pill is Inter; the instant card draws it `zoom` times as big, in the card's own small caps.
pub(crate) fn pill_at(id: &'static str, zoom: f32) -> Stateful<Div> {
    let z = |v: f32| px(v * zoom);
    div().placed(id).flex().flex_none().items_center().gap(z(4.)).h(z(20.)).px(z(8.)).rounded(z(10.)).border_1().border_color(LINE_STRONG)
        .map(|d| if zoom > 1. { d.label(z(11.5)) } else { d.num(SM) }).line_height(z(18.)).whitespace_nowrap().text_color(FG)
}
pub(crate) fn alpha(a: f32, colour: Rgba) -> Rgba { Rgba { a, ..colour } }

/// A hover card's box.
pub(crate) fn card(width: f32) -> Div {
    div().w(px(width)).px(px(12.)).py(px(8.)).flex().flex_col().gap(px(6.)).bg(woke_ui::theme::POPUP).border_1().border_color(LINE_STRONG).rounded(px(2.))
        .shadow(vec![shadow(0., 0., 0., 1., c(0), false), shadow(0., 12., 30., 0., ca(0, 0.7), false)]).num(SM).text_color(FG)
}

impl Panel {
    /// Marks where a chip was drawn, so its card can open under it.
    pub(crate) fn spot(&self, id: &'static str) -> impl IntoElement + use<> {
        let at = self.extras.spots.get(id).cloned().unwrap_or_default();
        canvas(move |b, _, _| at.set(b), |_, _, _, _| ()).absolute().size_full()
    }
    pub(crate) fn hover_on(&mut self, id: &'static str, on: bool, cx: &mut Context<Self>) {
        if on { self.extras.hover = Some(id) } else if self.extras.hover == Some(id) { self.extras.hover = None }
        cx.notify();
    }
    /// The open chip's card, over the window.
    pub(crate) fn hover_card(&self) -> Option<AnyElement> {
        let id = self.extras.hover?;
        let body = match id { "vaal" => self.vaal_card(), "imbue" => self.extras.special.imbue_card(), _ => None }?;
        let b = self.extras.spots.get(id)?.get();
        Some(deferred(anchored().position(point(b.origin.x, b.origin.y + b.size.height + px(4.))).snap_to_window_with_margin(px(4.)).child(body)).with_priority(5).into_any_element())
    }

    /// The rows changed: only what they alone decide.
    pub(crate) fn reroll(&mut self) {
        let on = !self.data.is_poe2() && self.item.rarity == Some(ItemRarity::Unique);
        self.extras.high = if on { scope::high_roll(self.stats(), &self.item) } else { None };
        self.weigh();
    }
    /// The price book, the unit or your own searches changed.
    pub(crate) fn reprice(&mut self) {
        for id in ["vaal", "imbue"] { self.extras.spots.entry(id).or_default(); }
        self.extras.base = self.base_price();
        self.extras.dust = self.dust_verdict();
        self.price_gem();
        self.price_special();
        self.price_strips();
        self.price_oils();
        self.weigh();
    }
    pub(crate) fn price_special(&mut self) {
        self.extras.special = self.parts.as_ref().map(|p| Special::of(&p.about, false)).unwrap_or_default();
    }
    /// Asks for the files and prices only this kind of item needs.
    pub(crate) fn load_chips(&mut self, cx: &mut Context<Self>) {
        if let Some(p) = &self.parts {
            Special::load(&p.about, false, cx, |this: &mut Panel, _| this.price_special());
            super::own::Own::load(&p.about, cx, |this: &mut Panel, cx| {
                this.price_special();
                if let Some(p) = &this.parts { p.verdict.update(cx, |_, cx| cx.notify()); p.mark.update(cx, |_, cx| cx.notify()) }
            });
        }
        self.load_strips(cx);
        self.load_rune_art(cx);
    }
    /// poe.ninja's row for the item, when the book is of the league searched.
    fn own_query(&self) -> Option<Query> {
        let book = self.market.as_ref()?.prices.book();
        if book.updated_at.is_none() || book.league != self.preset().filters.trade.league { return None }
        query_for(&self.item, self.data.is_poe2())
    }

    // poe.ninja prices plain bases only: no fractured, synthesised or corrupted copies.
    fn base_price(&self) -> Option<Base> {
        let it = &self.item;
        if self.data.is_poe2() || it.rarity == Some(ItemRarity::Unique) || !is_valuable_base(it) || it.is_unidentified || it.is_fractured || it.is_synthesised || it.is_corrupted {
            return None;
        }
        let q = self.own_query()?;
        let found = self.market.as_ref()?.prices.book().find(&q)?;
        let v = self.rates().auto_currency(&[found.row.chaos]);
        let one = |n| display_rounding(n, false);
        let variant = q.variant.unwrap_or_default();
        let mut parts = variant.split(", ").filter(|p| !p.is_empty());
        let what: Vec<String> = std::iter::once(it.info.ref_name.clone()).chain(parts.next().map(|l| format!("item level {l}"))).chain(parts.next().map(String::from)).collect();
        Some(Base {
            price: if v.min == v.max { one(v.min) } else { format!("{} ~ {}", one(v.min), one(v.max)) },
            coin: match v.currency { "div" => "div", "ex" => "ex", _ => "c" },
            title: format!("poe.ninja price of the base: {}. Click to search listings by base.", what.join(", ")).into(),
        })
    }
    fn dust_verdict(&self) -> Option<Dust> {
        let (true, line) = self.kit.player().disenchant else { return None };
        let dust = self.item.dust_equivalent.filter(|d| *d > 0.)?;
        let chaos = self.market.as_ref()?.prices.book().find(&self.own_query()?)?.row.chaos;
        if chaos <= 0. { return None }
        let (per_chaos, good) = (dust / chaos, dust / chaos >= line);
        let (amount, line, price) = (js::locale(js::round(per_chaos)), js::locale(line), format!("{} chaos on poe.ninja", js::num(chaos)));
        let title = if good {
            format!("Its dust is worth more than its price ({price}): {amount} dust per chaos, at or above your line of {line}.")
        } else {
            format!("{amount} dust per chaos at {price}, under your line of {line}: selling it is better.")
        };
        Some(Dust { per_chaos, good, title: title.into() })
    }

    // ---- drawn ----

    /// At the right end of the switches' line.
    pub(crate) fn header_facts(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let x = &self.extras;
        let mut out: Vec<AnyElement> = vec![];
        if let Some(dust) = self.item.dust_equivalent.filter(|d| *d > 0.) {
            let n = js::locale(dust);
            out.push(div().placed("dust").flex().flex_none().items_center().gap(px(2.)).px(px(8.)).num(MD).text_color(DIM).whitespace_nowrap()
                .child(picture("dust.png", 20.)).child(n.clone()).tooltip(tip(format!("Disenchanting: {n} Kalguuran dust"))).into_any_element());
        }
        if let Some(d) = &x.dust {
            let amount = js::locale(js::round(d.per_chaos));
            out.push(pill("dust-verdict").map(|p| if d.good {
                p.text_color(UP).bg(alpha(0.12, UP)).child(picture("dust.png", 14.)).child(format!("Disenchant · {amount} dust/c"))
            } else { p.text_color(DIM).child(format!("{amount} dust/c")) }).tooltip(tip(d.title.clone())).into_any_element());
        }
        out.extend(x.special.deck_chip(1.).map(|d| d.into_any_element()));
        out.extend(self.vaal_chip(cx));
        out.extend(x.special.imbue_chip(1.).map(|d| d.child(self.spot("imbue")).on_hover(cx.listener(|this, on: &bool, _, cx| this.hover_on("imbue", *on, cx))).into_any_element()));
        if let Some(h) = &x.high {
            out.push(pill("high-roll").text_color(GOLD_HI).border_color(GOLD_HI).bg(ACCENT_SOFT).cursor_pointer().hover(|s| s.bg(alpha(0.18, GOLD_HI)))
                .child(format!("High roll {}%", h.pct))
                .tooltip(tip(format!("This copy's lines average {}% up their ranges. poe.ninja prices an average copy.\nClick to search trade for rolls like these.", h.pct)))
                .on_click(cx.listener(|this, _, _, cx| this.search_high_roll(cx))).into_any_element());
        }
        if let Some(b) = &x.base {
            out.push(div().placed("base-price").flex().flex_none().items_center().gap(px(4.)).h(look::tall(24.)).px(px(6.)).border_1().border_color(LINE_SOFT).rounded(px(2.))
                .num(px(12.)).whitespace_nowrap().cursor_pointer().hover(|s| s.border_color(LINE).bg(c(0x29241d)))
                .when(self.facts.base, |d| d.border_color(GOLD_HI).bg(ACCENT_SOFT))
                .child(div().text_color(DIM).child("Base")).child(div().text_size(MD).semibold().child(b.price.clone())).child(picture(coin_file(b.coin, false), 14.))
                .tooltip(tip(b.title.clone())).on_click(cx.listener(|this, _, _, cx| this.price_as_base(cx))).into_any_element());
        }
        out
    }
    /// The base's price is on the panel, a button that prices the item as its base.
    pub(crate) fn has_base_price(&self) -> bool { self.extras.base.is_some() }
    pub(crate) fn search_high_roll(&mut self, cx: &mut Context<Self>) {
        let Some(high) = self.extras.high.clone() else { return };
        scope::search_high(&mut self.preset_mut().stats, &high);
        self.changed(cx);
        self.search(false, false, cx);
    }
}

const CHART: &str = "ninja-chart-open";
/// Which strips are folded, kept. Each starts open.
pub(crate) struct Folds { file: PathBuf, shut: Mutex<BTreeSet<String>> }
impl Folds {
    pub fn open(kept: &Path) -> Folds {
        let file = kept.join("folded.json");
        let shut = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Folds { file, shut: Mutex::new(shut) }
    }
    pub fn is_open(&self, id: &str) -> bool { !lock(&self.shut).contains(id) }
    /// poe.ninja's chart, open before a search. It starts shut, so here its name is there while it's open.
    pub fn chart(&self) -> bool { !self.is_open(CHART) }
    pub fn keep_chart(&self, open: bool) { if self.chart() != open { self.toggle(CHART) } }
    pub fn toggle(&self, id: &str) {
        let mut shut = lock(&self.shut);
        if !shut.remove(id) { shut.insert(id.into()); }
        let _ = serde_json::to_vec(&*shut).map(|b| woke_base::file::cache(&self.file, &b));
    }
}

impl Panel {
    /// For drawing off screen: `high`, `gem=21/20c` (`gem=V20/20` for the
    /// Vaal form), `fold=gem-versions`, `hover=vaal`, `tier=2` (a Viscera's), `temple`.
    pub(crate) fn chip_step(&mut self, what: &str, text: &str, cx: &mut Context<Self>) -> bool {
        match what {
            "high" => self.search_high_roll(cx),
            "gem" => self.search_gem(text, cx),
            "fold" => { self.kit.folds.toggle(text); cx.notify() }
            "tier" => if let Ok(i) = text.parse() { self.price_version(i, cx) },
            "temple" => self.tick_my_temple(cx),
            "hover" => if let Some(id) = self.extras.spots.keys().copied().find(|id| *id == text) { self.hover_on(id, true, cx) },
            _ => return false,
        }
        true
    }
}
