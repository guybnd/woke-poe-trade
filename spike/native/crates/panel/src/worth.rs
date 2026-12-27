//! How much of a rare's price each mod carries, a rough guess from the mod and
//! its roll: the tag on each row, and what "By value" goes by.
use woke_ui::places::Placed as _;
use super::Panel;
use gpui::{AnyElement, SharedString, div, prelude::*, px};
use std::collections::HashMap;
use woke_core::js::round;
use woke_core::parser::item::ItemRarity;
use woke_net::js;
use woke_net::prices::units::{PriceUnit, Rates, format_amount, worth_a_divine};
use woke_net::table::headline;
use woke_net::table::insight::Insight;
use woke_price::StatFilter;
use woke_price::filters::wanted;
use woke_price::tables::WantedMods;
use woke_price::actions::worth::{DEFAULT_SEED, ModWorth, WorthBand, estimate};
use woke_ui::theme::*;
use woke_ui::widgets::tip;

/// "By value"'s hover.
pub(crate) const BY_VALUE: &str = "Tight on mods that carry the price, loose on the rest: a rough guess from each mod and its roll. Runs the search.";

/// PoE 2's.
pub(crate) const BY_WANTED: &str = "Tight on the good mods this kind of gear is bought for, loose on the rest. Runs the search.";

#[derive(Default)]
pub(crate) struct Worth {
    /// What the listings say, once they're all in.
    found: Option<Insight>,
    pub mods: Vec<ModWorth>,
    tags: HashMap<String, Tag>,
}
#[derive(Clone)]
struct Tag { text: SharedString, band: WorthBand, help: SharedString }

/// "~24c", "~1.2 div" or "31%".
fn tag_text(w: &ModWorth, rates: &Rates) -> String {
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
        WorthBand::Adds => "Adds some value: By value sets its min to the bottom of its tier",
    };
    format!("About {}% of the price, a rough guess from the mod and its roll.\n{what}.", round(w.share * 100.))
}

impl Panel {
    /// The tags, and what "By value" goes by, on PoE 1's rares.
    pub(crate) fn has_worth(&self) -> bool { !self.data.is_poe2() && self.item.rarity == Some(ItemRarity::Rare) }

    /// What "By value" goes by on PoE 2's rares: which mods its gear is bought for. No tags, as
    /// nothing says what one is worth beside another. None for jewels and the like.
    pub(crate) fn wanted_mods(&self) -> Option<&WantedMods> {
        (self.data.is_poe2() && self.item.rarity == Some(ItemRarity::Rare)).then(|| wanted::list_of(&self.kit.tables, &self.item)).flatten()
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
        let fair = self.worth.found.as_ref().and_then(headline::rare);
        let mods = self.beside_strips(|p| estimate(p.stats(), &DEFAULT_SEED, fair));
        let w = &mut self.worth;
        w.tags = mods.iter().map(|m| (m.stat_ref.clone(), Tag { text: tag_text(m, &rates).into(), band: m.band(), help: tag_help(m).into() })).collect();
        w.mods = mods;
    }

    /// A row's tag; on a rare without one, its room, so the boxes don't move when it comes.
    pub(crate) fn worth_tag(&self, f: &StatFilter) -> Option<AnyElement> {
        // What it has none of is worth nothing to it.
        let lacks = |f: &StatFilter| woke_price::look::order::is_empty_row(f) && f.roll.as_ref().is_some_and(|r| r.value == 0.);
        if !self.has_worth() || lacks(f) { return None }
        let Some(t) = self.worth.tags.get(&f.stat_ref) else { return Some(div().flex_none().w(px(40.)).into_any_element()) };
        Some(div().placed(("worth", f.id.0 as usize)).flex_none().min_w(px(40.)).px(px(5.)).rounded(px(2.)).num(XS).line_height(px(16.)).text_center().whitespace_nowrap()
            .map(|d| match t.band {
                WorthBand::Carry => d.bg(ACCENT_SOFT).text_color(ACCENT),
                WorthBand::Adds => d.bg(c(0x29241d)).text_color(FG),
            }).tooltip(tip(t.help.clone())).child(t.text.clone()).into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags() {
        let rates = Rates { divine: Some(200.), ..Default::default() };
        let worth = |share, chaos| ModWorth { stat_ref: "x".into(), share, chaos };
        let text = |share, chaos| tag_text(&worth(share, chaos), &rates);
        assert_eq!(text(0.314, None), "31%");
        assert_eq!(text(0.3, Some(24.4)), "~24c");
        assert_eq!(text(0.04, Some(5.)), "~5.0c");
        assert_eq!(text(0.3, Some(300.)), "~1.5 div");
        assert!(tag_help(&worth(0.3, None)).starts_with("About 30% of the price, a rough guess"));
    }
}
