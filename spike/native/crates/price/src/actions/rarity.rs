//! The rarity chip: any non-unique, white, magic or rare. On a magic or rare
//! item, Normal prices its base as a white: the Base step with the rarity on
//! Normal. Stepping on puts the item's own ticks back, unless they changed.

use super::{Panel, base, lone, rows_mut};
use crate::filters::types::*;
use std::collections::HashSet;
use std::sync::Arc;
use woke_core::parser::item::ItemRarity;
use woke_core::parser::meta::ItemCategory;
use woke_core::parser::mods::Generation;
use woke_core::parser::modifiers::ModifierType;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step { Any, Normal, Magic, Rare }

impl Step {
    pub fn label(self) -> &'static str {
        match self { Step::Any => "Any", Step::Normal => "Normal", Step::Magic => "Magic", Step::Rare => "Rare" }
    }
    fn value(self) -> &'static str {
        match self { Step::Any => "nonunique", Step::Normal => "normal", Step::Magic => "magic", Step::Rare => "rare" }
    }
    fn what(self) -> &'static str {
        match self {
            Step::Any => "any non-unique item", Step::Normal => "white (normal) items only",
            Step::Magic => "magic items only", Step::Rare => "rare items only",
        }
    }
    /// What the search sends: a filter that's off is any non-unique.
    pub fn of(r: &RarityFilter) -> Step {
        match r.value.as_str() { _ if r.disabled => Step::Any, "normal" => Step::Normal, "magic" => Step::Magic, "rare" => Step::Rare, _ => Step::Any }
    }
}

/// Flasks, charms, relics and tinctures are never rare.
pub fn steps(category: Option<&ItemCategory>) -> &'static [Step] {
    use ItemCategory::*;
    if matches!(category, Some(Flask | Tincture | Voidstone | SanctumRelic | Charm)) { &[Step::Any, Step::Normal, Step::Magic] }
    else { &[Step::Any, Step::Normal, Step::Magic, Step::Rare] }
}
fn next(from: Step, all: &[Step]) -> Step {
    all.iter().position(|s| *s == from).map_or(all[0], |i| all[(i + 1) % all.len()])
}

/// Why this step finds little or nothing with the rows ticked now.
pub fn clash(step: Step, stats: &[FilterOrGroup]) -> Option<String> {
    let on = || lone(stats).filter(|f| !f.disabled && !f.not && f.hidden.is_none());
    match step {
        Step::Magic => {
            // Totals of several mods can't be told apart; a hybrid's two rows are one mod.
            let (mut prefixes, mut suffixes) = (HashSet::new(), HashSet::new());
            for f in on() {
                let [s] = &f.sources[..] else { continue };
                match s.modifier.info.generation {
                    Some(Generation::Prefix) => { prefixes.insert(Arc::as_ptr(&s.modifier)); }
                    Some(Generation::Suffix) => { suffixes.insert(Arc::as_ptr(&s.modifier)); }
                    _ => {}
                }
            }
            let over: Vec<String> = [(prefixes.len(), "prefixes"), (suffixes.len(), "suffixes")].into_iter().filter(|(n, _)| *n > 1).map(|(n, w)| format!("{n} {w}")).collect();
            (!over.is_empty()).then(|| format!("Magic items have one prefix and one suffix, but {} are ticked, so few or no magic items will match.", over.join(" and ")))
        }
        Step::Normal => {
            // Fractured whites exist.
            let n = on().filter(|f| !is_fractured(f, false)).filter(|f| f.sources.first().is_some_and(|s| matches!(s.modifier.info.generation, Some(Generation::Prefix | Generation::Suffix)))).count();
            (n > 0).then(|| format!("White items have no prefixes or suffixes, but {n} {} ticked, so no white item will match.", if n == 1 { "mod is" } else { "mods are" }))
        }
        _ => None,
    }
}
fn is_fractured(f: &StatFilter, whole: bool) -> bool {
    let is = |s: &woke_core::parser::modifiers::StatSource| s.modifier.info.kind == ModifierType::Fractured;
    f.frac_lead || if whole { !f.sources.is_empty() && f.sources.iter().all(is) } else { f.sources.iter().any(is) }
}

/// The chip's tooltip. `base`: poe.ninja prices this gear by its base.
pub fn title(step: Step, category: Option<&ItemCategory>, rarity: Option<ItemRarity>, base: bool, poe2: bool, clash: Option<&str>) -> String {
    let words = if base {
        format!("Any, Normal ({}), Magic ({}), Rare",
            if rarity == Some(ItemRarity::Normal) { "white bases" } else { "this base as a white: mods off, item level and influence on" },
            if poe2 { "bases to craft" } else { "bases to craft or recombine" })
    } else {
        steps(category).iter().map(|s| s.label()).collect::<Vec<_>>().join(", ")
    };
    let text = format!("Rarity filter: searching {}. Click to change: {words}.", step.what());
    match clash { Some(c) => format!("{c} {text}"), None => text }
}

/// What a white search put aside.
#[derive(Debug, Clone)]
pub struct White { before: Option<base::Kept>, after: base::Kept, fractured: Option<bool>, rows: Vec<(RowId, bool)> }

impl Panel<'_> {
    /// `base`: identified gear the Base button prices. A jewel only loses its
    /// fractured mod: the Base step would drop its enchant.
    pub fn step_rarity(&mut self, base: bool) {
        let Some(r) = &self.filters.rarity else { return };
        let from = Step::of(r);
        let to = next(from, steps(self.item.category.as_ref()));
        let mut held = self.edits.white.remove(self.preset);
        if to == Step::Normal && self.item.rarity != Some(ItemRarity::Normal) {
            let before = base.then(|| base::keep(self.filters, self.stats));
            if base { base::apply(self.item, self.filters, self.stats) }
            // A white item has no fractured mod.
            let mut rows = vec![];
            for f in rows_mut(self.stats).filter(|f| is_fractured(f, true)) {
                rows.push((f.id, f.disabled));
                f.disabled = true;
            }
            let fractured = self.filters.fractured.take();
            self.set_rarity(to);
            let after = base::keep(self.filters, self.stats);
            // Held from an earlier lap: the item's own ticks, never a stripped copy.
            let white = match held.take() { Some(h) => White { after, ..h }, None => White { before, after, fractured, rows } };
            self.edits.white.insert(self.preset, white);
            return;
        }
        if let Some(h) = held && from == Step::Normal {
            if base::same(&h.after, self.filters, self.stats) {
                match h.before {
                    Some(b) => base::restore(b, self.filters, self.stats),
                    None => for f in rows_mut(self.stats) {
                        if let Some((_, off)) = h.rows.iter().find(|r| r.0 == f.id) { f.disabled = *off }
                    },
                }
            }
            if h.fractured.is_some() { self.filters.fractured = h.fractured }
        }
        self.set_rarity(to);
    }
    fn set_rarity(&mut self, to: Step) {
        if let Some(r) = &mut self.filters.rarity { (r.value, r.disabled) = (to.value().into(), false) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flask_skips_rare() {
        let flask = steps(Some(&ItemCategory::Flask));
        assert_eq!(next(Step::Magic, flask), Step::Any);
        assert_eq!(next(Step::Magic, steps(Some(&ItemCategory::Ring))), Step::Rare);
        assert_eq!(next(Step::Rare, flask), Step::Any);
    }
    #[test]
    fn titles_say_the_steps() {
        assert_eq!(title(Step::Any, Some(&ItemCategory::Charm), None, false, false, None), "Rarity filter: searching any non-unique item. Click to change: Any, Normal, Magic.");
        assert!(title(Step::Normal, None, Some(ItemRarity::Rare), true, true, Some("No.")).starts_with("No. Rarity filter: searching white (normal) items only. Click to change: Any, Normal (this base as a white"));
    }
}
