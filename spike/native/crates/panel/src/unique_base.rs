//! A unique that comes on more than one base ("Viper Cap", "Runemastered Viper Cap"): its base is a word that opens
//! the others, and picking one searches the unique on that base instead of the copied one.
use super::Panel;
use super::chips::coined;
use super::tooltip::{Marked as _, Pop};
use gpui::{AnyElement, Context, Stateful, Div, div, prelude::*, px};
use std::sync::Arc;
use woke_core::data::{BaseType, Namespace};
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::modifiers::ModifierType;
use woke_net::prices::book::Query;
use woke_price::look::order::is_socket_box;
use woke_price::*;
use woke_ui::theme::*;
use woke_ui::widgets::tip;

/// The copied item, set aside while another base is searched, and the rows that went off for it, by search.
#[derive(Clone)]
pub(crate) struct Swapped { own: Arc<ParsedItem>, off: Vec<(usize, RowId)> }

fn is_runic(name: &str) -> bool { name.starts_with("Runemastered ") || name.starts_with("Runeforged ") }
/// Each base has mods of its own, not only numbers: a roll of the copied one is on no other.
fn has_own_mods(unique: &str, poe2: bool) -> bool { !poe2 || unique == "Grand Spectrum" }

impl Panel {
    /// The copied item's own base.
    fn copied_base(&self) -> Option<&Arc<BaseType>> { self.swapped.as_ref().map_or(&self.item, |s| &s.own).unique_base.as_ref() }
    /// The bases to pick from, the plain ones first. None: there is only one.
    pub(crate) fn unique_bases(&self) -> Option<Vec<Arc<BaseType>>> {
        let it = &self.item;
        if it.rarity != Some(ItemRarity::Unique) || it.info.namespace != Namespace::Unique { return None }
        let own = self.copied_base()?;
        let mut out: Vec<Arc<BaseType>> = vec![];
        for u in self.data.items_by_ref(Namespace::Unique, &it.info.ref_name)? {
            let Some(base) = u.unique.as_ref().and_then(|u| self.data.items_by_ref(Namespace::Item, &u.base)?.first().cloned()) else { continue };
            if !out.iter().any(|b| b.ref_name == base.ref_name) { out.push(base) }
        }
        if !out.iter().any(|b| b.ref_name == own.ref_name) { out.push(own.clone()) }
        out.sort_by_key(|b| is_runic(&b.ref_name));
        (out.len() > 1).then_some(out)
    }
    /// Searches the unique on this base. Picking never searches by itself, as with a tablet's type.
    pub(crate) fn pick_unique_base(&mut self, base: &Arc<BaseType>, cx: &mut Context<Self>) {
        if self.item.unique_base.as_ref().is_some_and(|b| b.ref_name == base.ref_name) { return }
        // As it was copied first, then what the other base changes.
        let was = self.swapped.take();
        let own = was.as_ref().map_or_else(|| self.item.clone(), |s| s.own.clone());
        for (p, row) in was.map(|s| s.off).unwrap_or_default() {
            if let Some(s) = self.presets.presets.get_mut(p).and_then(|p| p.stats.iter_mut().find(|s| s.head().id == row)) { set_off(s, false) }
        }
        let Some(from) = own.unique_base.clone() else { return };
        let back = from.ref_name == base.ref_name;
        for p in &mut self.presets.presets {
            let f = &mut p.filters.search_exact;
            if f.name.is_some() { f.base_type_trade = Some(base.ref_name.clone()) }
        }
        if back { self.item = own } else {
            let all = has_own_mods(&own.info.ref_name, self.data.is_poe2());
            let implicits = super::item_tip::implicits_of(&from.ref_name) != super::item_tip::implicits_of(&base.ref_name);
            // The base's own numbers and lines are other ones there: asked for, they would find nothing.
            let differs = |f: &StatFilter| all || (f.tag == FilterTag::Property && !is_socket_box(f)) || (implicits && f.is_kind(ModifierType::Implicit));
            let mut off = vec![];
            for (i, p) in self.presets.presets.iter_mut().enumerate() {
                for s in &mut p.stats {
                    if !s.head().disabled && differs(s.head()) { off.push((i, s.head().id)); set_off(s, true) }
                }
            }
            let info = self.data.items_by_ref(Namespace::Unique, &own.info.ref_name).into_iter().flatten().find(|u| u.unique.as_ref().is_some_and(|u| u.base == base.ref_name)).unwrap_or_else(|| own.info.clone());
            self.item = Arc::new(ParsedItem { info, unique_base: Some(base.clone()), ..(*own).clone() });
            self.swapped = Some(Swapped { own, off });
        }
        self.changed(cx);
        self.priced_anew(cx);
    }
    /// The same check on another base: its prices are other ones, and Reprice still knows its listing.
    pub(crate) fn priced_anew(&mut self, cx: &mut Context<Self>) {
        let reprice = self.listed.reprice.clone();
        self.renew_prices(cx);
        self.set_reprice(reprice);
    }
    /// The word or chip with the base searched, which opens the others.
    pub(crate) fn opens_bases(&self, d: Stateful<Div>, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.unique_bases()?;
        let base = self.base_name("")?;
        let help = if self.swapped.is_some() { "The base searched, not your copy's. Press to pick another." } else { "The base searched. Press to pick another." };
        Some(self.opens(Pop::Bases, d.gap(px(5.)).child(base).child(icon('\u{f078}', px(8.)).text_color(c(0xa0978a))).tooltip(tip(help)), cx))
    }
    pub(crate) fn bases_pop(&self, cx: &mut Context<Self>) -> AnyElement {
        let now = self.item.unique_base.as_ref().map(|b| b.ref_name.clone());
        // By the copied text: a past search opens on the base it was made with, and one made by name has no base of yours.
        let yours = |b: &BaseType| self.item.raw_text.split("--------").next().is_some_and(|top| top.lines().any(|l| l.trim() == b.name));
        let league = &self.preset().filters.trade.league;
        let book = self.market.as_ref().map(|m| m.prices.book()).filter(|b| b.league == *league);
        let (rates, poe2, name) = (self.rates(), self.data.is_poe2(), self.item.info.ref_name.clone());
        div().p(px(4.)).flex().flex_col().children(self.unique_bases().unwrap_or_default().into_iter().enumerate().map(|(i, b)| {
            let price = book.as_ref().and_then(|k| k.find(&Query::new("UNIQUE", &name, Some(&b.ref_name)))).map(|f| f.row.chaos);
            self.names_item(div().marked(("unique-base", i)), b.ref_name.clone()).flex().items_center().gap(px(8.)).px(px(8.)).py(px(3.)).label(px(14.)).line_height(px(18.)).cursor_pointer().hover(|h| h.bg(ACCENT_SOFT))
                .when(now.as_ref() == Some(&b.ref_name), |d| d.bg(ca(0xd4a64a, 0.18)))
                .child(div().flex_1().min_w_0().child(b.name.clone()))
                .when(yours(&b), |d| d.child(div().flex_none().label(SM).text_color(ACCENT).child("yours")))
                .children(price.map(|p| div().marked(("unique-base-price", i)).flex_none().tooltip(tip("On poe.ninja")).child(coined(&rates, p, 12., 15., poe2))))
                .on_click(cx.listener(move |this, _, w, cx| { this.shut_pop(w, cx); this.pick_unique_base(&b, cx) }))
        })).into_any_element()
    }
}

fn set_off(s: &mut FilterOrGroup, off: bool) {
    match s { FilterOrGroup::Row(f) => f.disabled = off, FilterOrGroup::Group(g) => g.meta.disabled = off }
}
