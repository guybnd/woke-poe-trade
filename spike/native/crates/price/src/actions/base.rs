//! "Base": price the item as its base. Ticks the exact base, item level,
//! influence and quality over 20, and only the mods that come with the base.
//! A second click puts the ticks back.

use super::{Panel, rows, rows_mut};
use crate::filters::types::*;
use woke_core::js;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::modifiers::{ModifierMechanic, ModifierType};

/// Exceptional and up; lower eldritch tiers are cheap to reroll.
const ELDRITCH_KEEP_RANK: f64 = 4.0;
const ITEM_LEVEL_CAP: f64 = 86.0;

/// Each row's tick and boxes.
type Marks = Vec<(RowId, bool, Option<f64>, Option<f64>)>;

#[derive(Debug, Clone)]
pub struct BaseState { before: (ItemFilters, Marks), after: (ItemFilters, Marks) }

fn marks(stats: &[FilterOrGroup]) -> Marks {
    let box_of = |f: &StatFilter| f.roll.as_ref().map_or((None, None), |r| (r.min, r.max));
    rows(stats).map(|f| (f.id, f.disabled, box_of(f).0, box_of(f).1)).collect()
}

/// Part of the base: it stays ticked.
pub fn keep_on_base(f: &StatFilter, item: &ParsedItem) -> bool {
    // Totals like Armour bake in quality and the base roll; hidden rows can't be seen.
    if f.not || f.hidden.is_some() || f.tag == FilterTag::Property { return false }
    // Every part must come with the base, not an implicit plus a crafted mod.
    f.frac_lead || (!f.sources.is_empty() && f.sources.iter().all(|s| {
        let i = &s.modifier.info;
        i.kind == ModifierType::Fractured
            || i.mechanic == Some(ModifierMechanic::Synthesised)
            || (i.eldritch.is_some() && i.rank.unwrap_or(0.0) >= ELDRITCH_KEEP_RANK)
            || (item.is_corrupted && i.mechanic == Some(ModifierMechanic::Corruption))
    }))
}

fn apply(item: &ParsedItem, filters: &mut ItemFilters, stats: &mut [FilterOrGroup]) {
    // The exact base, not "any gloves".
    if let Some(r) = &mut filters.search_relaxed { r.disabled = true }
    if let (Some(f), Some(level)) = (&mut filters.item_level, js::truthy(item.item_level)) {
        f.value = level.min(ITEM_LEVEL_CAP);
        f.disabled = false;
    }
    if let Some(f) = &mut filters.required_level { f.disabled = true }
    filters.influences.iter_mut().for_each(|i| i.disabled = false);
    if let Some(f) = &mut filters.quality {
        let over = item.quality.filter(|q| *q > 20.0);
        if let Some(q) = over { f.value = q }
        f.disabled = over.is_none();
    }
    // A junk rare sells as its base: any rarity. A white base keeps to whites.
    if let Some(r) = &mut filters.rarity {
        r.value = if item.rarity == Some(ItemRarity::Normal) { "normal" } else { "nonunique" }.into();
        r.disabled = false;
    }
    if let Some(f) = &mut filters.linked_sockets { f.disabled = item.sockets.as_ref().and_then(|s| s.linked).is_none_or(|n| n < 6) }
    if let Some(f) = &mut filters.white_sockets { f.disabled = true }
    filters.socket_colours.iter_mut().flatten().for_each(|c| c.disabled = true);
    filters.added_mods.iter_mut().for_each(|m| m.disabled = true);
    for s in stats {
        match s {
            FilterOrGroup::Group(g) => g.untick(),
            FilterOrGroup::Row(f) => f.disabled = !keep_on_base(f, item),
        }
    }
}

impl Panel<'_> {
    /// False again once an edit undid what the step changed.
    pub fn is_base_on(&self) -> bool {
        self.edits.base.get(self.preset).is_some_and(|b| {
            // How to trade isn't part of it.
            let now = ItemFilters { trade: b.after.0.trade.clone(), ..self.filters.clone() };
            now == b.after.0 && marks(self.stats) == b.after.1
        })
    }

    pub fn toggle_base(&mut self) {
        if self.is_base_on() && let Some(state) = self.edits.base.remove(self.preset) {
            let (filters, marks) = state.before;
            *self.filters = ItemFilters { trade: self.filters.trade.clone(), ..filters };
            for (f, (_, disabled, min, max)) in rows_mut(self.stats).zip(marks) {
                f.disabled = disabled;
                if let Some(r) = &mut f.roll { (r.min, r.max) = (min, max) }
            }
            return;
        }
        let before = (self.filters.clone(), marks(self.stats));
        apply(self.item, self.filters, self.stats);
        let after = (self.filters.clone(), marks(self.stats));
        self.edits.base.insert(self.preset, BaseState { before, after });
    }
}
