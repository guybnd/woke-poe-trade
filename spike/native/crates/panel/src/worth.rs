//! How much of a rare's price each mod carries: poeprices.info's answer, the
//! tag on each row, and what "By value" says it goes by.
use super::Panel;
use gpui::{AnyElement, Context, SharedString, div, prelude::*, px};
use std::collections::HashMap;
use std::sync::Arc;
use woke_core::ParsedItem;
use woke_core::js::round;
use woke_core::parser::item::ItemRarity;
use woke_core::parser::meta::ItemCategory;
use woke_net::js;
use woke_net::prices::book::Query;
use woke_net::prices::poeprices::RarePrice;
use woke_net::prices::units::{PriceUnit, Rates, format_amount, worth_a_divine};
use woke_net::table::headline;
use woke_net::table::insight::Insight;
use woke_price::StatFilter;
use woke_price::actions::worth::{DEFAULT_SEED, ModWorth, WorthBand, WorthInput, estimate};
use woke_ui::theme::*;
use woke_ui::widgets::tip;

#[derive(Default)]
enum Guess {
    #[default]
    None,
    Loading,
    In(RarePrice),
}

#[derive(Default)]
pub(crate) struct Worth {
    /// The item poeprices.info was asked about: once each.
    asked: Option<Arc<ParsedItem>>,
    guess: Guess,
    /// What the listings say, once they're all in.
    found: Option<Insight>,
    pub mods: Vec<ModWorth>,
    tags: HashMap<String, Tag>,
    /// "By value"'s hover.
    pub help: SharedString,
}
#[derive(Clone)]
struct Tag { text: SharedString, band: WorthBand, help: SharedString }

/// "~24c", "~1.2 div", "31%" or "~0".
fn tag_text(w: &ModWorth, rates: &Rates) -> String {
    if w.band() == WorthBand::Nothing { return "~0".into() }
    let Some(chaos) = w.chaos else { return format!("{}%", round(w.share * 100.)) };
    if let Some(d) = rates.divine.filter(|d| *d > 0.) && (rates.pick == PriceUnit::Divine || worth_a_divine(chaos, d)) {
        return format!("~{} div", format_amount(chaos / d));
    }
    let n = rates.to_small(chaos);
    format!("~{}{}", if n >= 10. { js::num(round(n)) } else { js::to_fixed(n, 1) }, rates.small_suffix())
}
fn tag_help(w: &ModWorth) -> String {
    let what = match w.band() {
        WorthBand::Carry => "Carries the price: By value keeps its min close to this roll",
        WorthBand::Nothing => "Adds nothing: By value unticks it",
        WorthBand::Adds => "Adds some value: By value sets its min to the bottom of its tier",
    };
    format!("About {}% of the price, {}.\n{what}.", round(w.share * 100.), w.source.label())
}
fn by_value_help(mods: &[ModWorth], loading: bool) -> String {
    let mut from: Vec<&str> = Vec::new();
    for w in mods { if !from.contains(&w.source.label()) { from.push(w.source.label()) } }
    let from = if !from.is_empty() { from.join(", ") } else if loading { "asking poeprices\u{2026}".into() } else { "rough guess".into() };
    format!("Tight on mods that carry the price, loose on the rest, worthless ones unticked. Worth: {from}.")
}

impl Panel {
    /// "By value" and the tags are for PoE 1's rares.
    pub(crate) fn has_worth(&self) -> bool { !self.data.is_poe2() && self.item.rarity == Some(ItemRarity::Rare) }

    /// Asks poeprices.info about a rare as soon as it opens: free, and no trade search.
    pub(crate) fn ask_worth(&mut self, cx: &mut Context<Self>) {
        use ItemCategory::*;
        if self.worth.asked.as_ref().is_some_and(|i| Arc::ptr_eq(i, &self.item)) { return }
        self.worth = Worth::default();
        let it = &self.item;
        let never = matches!(it.category, Some(Map | CapturedBeast | HeistContract | HeistBlueprint | Chart | Invitation));
        if !self.has_worth() || it.is_unidentified || never || it.info.ref_name == "Expedition Logbook" { return }
        let Some(market) = &self.market else { return };
        // Empty in a private or Ruthless league, which poeprices.info doesn't know.
        let book = market.prices.book();
        if book.league.is_empty() { return }
        let exalted = book.find(&Query::item("Exalted Orb")).map(|f| f.row.chaos);
        let job = market.client.poeprices(it.raw_text.clone(), book.league.clone(), exalted, self.rates());
        let item = it.clone();
        (self.worth.asked, self.worth.guess) = (Some(item.clone()), Guess::Loading);
        cx.spawn(async move |this, cx| {
            let answer = job.await;
            let _ = this.update(cx, |this, cx| {
                if !this.worth.asked.as_ref().is_some_and(|i| Arc::ptr_eq(i, &item)) { return }
                this.worth.guess = answer.map_or(Guess::None, Guess::In);
                this.weigh();
                cx.notify();
            });
        }).detach();
    }

    /// The listings' price changed, or went.
    pub(crate) fn tell_worth(&mut self, found: Option<Insight>) {
        if !self.has_worth() || (found.is_none() && self.worth.found.is_none()) { return }
        self.worth.found = found;
        self.weigh();
    }

    /// Works each mod's worth out again.
    pub(crate) fn weigh(&mut self) {
        if !self.has_worth() { return }
        let rates = self.rates();
        let guess = match &self.worth.guess { Guess::In(p) => Some(p), _ => None };
        // poeprices.info answered for the price book's league.
        let league = self.market.as_ref().map(|m| m.prices.book().league.clone());
        let same = league.as_deref() == Some(self.preset().filters.trade.league.as_str());
        let explanation = guess.filter(|_| same).map(|p| p.explanation.clone()).unwrap_or_default();
        let fair = headline::rare(self.worth.found.as_ref(), guess, rates.divine);
        let mods = self.beside_strips(|p| estimate(p.stats(), &WorthInput { measured: vec![], explanation, seed: &DEFAULT_SEED, fair }));
        let w = &mut self.worth;
        w.help = by_value_help(&mods, matches!(w.guess, Guess::Loading)).into();
        w.tags = mods.iter().map(|m| (m.stat_ref.clone(), Tag { text: tag_text(m, &rates).into(), band: m.band(), help: tag_help(m).into() })).collect();
        w.mods = mods;
    }

    /// A row's tag; on a rare without one, its room, so the boxes don't move when it comes.
    pub(crate) fn worth_tag(&self, f: &StatFilter) -> Option<AnyElement> {
        if self.item.rarity != Some(ItemRarity::Rare) { return None }
        let Some(t) = self.worth.tags.get(&f.stat_ref) else { return Some(div().flex_none().w(px(40.)).into_any_element()) };
        Some(div().id(("worth", f.id.0 as usize)).flex_none().min_w(px(40.)).px(px(5.)).rounded(px(2.)).num(XS).line_height(px(16.)).text_center().whitespace_nowrap()
            .map(|d| match t.band {
                WorthBand::Carry => d.bg(ACCENT_SOFT).text_color(ACCENT),
                WorthBand::Adds => d.bg(c(0x29241d)).text_color(FG),
                WorthBand::Nothing => d.text_color(FAINT),
            }).tooltip(tip(t.help.clone())).child(t.text.clone()).into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_price::actions::worth::WorthSource;

    fn worth(share: f64, chaos: Option<f64>, source: WorthSource) -> ModWorth { ModWorth { stat_ref: "x".into(), share, chaos, source } }

    #[test]
    fn tags() {
        let rates = Rates { divine: Some(200.), ..Default::default() };
        let text = |share, chaos| tag_text(&worth(share, chaos, WorthSource::PoePrices), &rates);
        assert_eq!(text(0.314, None), "31%");
        assert_eq!(text(0.3, Some(24.4)), "~24c");
        assert_eq!(text(0.3, Some(5.)), "~5.0c");
        assert_eq!(text(0.3, Some(300.)), "~1.5 div");
        assert_eq!(text(0.04, Some(300.)), "~0");
        // A guess never says a mod is worth nothing.
        assert_eq!(tag_text(&worth(0.04, None, WorthSource::Guess), &rates), "4%");
        assert_eq!(tag_help(&worth(0.3, None, WorthSource::PoePrices)), "About 30% of the price, from poeprices.info.\nCarries the price: By value keeps its min close to this roll.");
    }

    #[test]
    fn where_it_comes_from() {
        assert!(by_value_help(&[], true).ends_with("Worth: asking poeprices\u{2026}."));
        assert!(by_value_help(&[], false).ends_with("Worth: rough guess."));
        let two = [worth(0.3, None, WorthSource::PoePrices), worth(0.3, None, WorthSource::Guess), worth(0.1, None, WorthSource::Guess)];
        assert!(by_value_help(&two, false).ends_with("Worth: from poeprices.info, rough guess from the mod and its roll."));
    }
}
