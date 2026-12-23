//! "Exclude it" and "Fractured only" (TypeScript's pseudo-split.ts, second half).

use super::Panel;
use crate::filters::types::*;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::modifiers::ModifierType;

/// PoE 2's rune and soul core lines too: "Not" on the trade site's Augment line.
pub fn can_exclude(f: &StatFilter) -> bool {
    use ModifierType::*;
    f.is_kind(Explicit) || f.is_kind(Fractured) || f.is_kind(Crafted) || f.origin == Some(Origin::Rune)
}

/// An explicit row (a mechanic's explicit tag too) of one mod, not excluded.
fn one_explicit(f: &StatFilter) -> bool {
    let tag = f.tag.as_str();
    (tag == "explicit" || tag.starts_with("explicit-")) && !f.not && f.sources.len() == 1
}

/// The ids of the fractured copy of the row's mod, when the row can switch to them.
pub fn fractured_only_ids<'f>(f: &'f StatFilter, item: &ParsedItem) -> Option<&'f [String]> {
    if !one_explicit(f) || item.rarity == Some(ItemRarity::Unique) { return None }
    f.sources[0].stat.stat.trade.ids.get("fractured")
}

/// The same for a mod that is fractured on this item: its row has the switch as a chip.
pub fn fractured_copy(f: &StatFilter) -> Option<&[String]> {
    if !one_explicit(f) || f.sources[0].modifier.info.kind != ModifierType::Fractured { return None }
    f.sources[0].stat.stat.trade.ids.get("fractured")
}

pub fn is_fractured_only(f: &StatFilter, item: &ParsedItem) -> bool {
    fractured_only_ids(f, item).is_some_and(|ids| ids == f.trade_id)
}

impl Panel<'_> {
    pub fn set_fractured_only(&mut self, id: RowId, on: bool) {
        let Some(f) = self.row(id) else { return };
        let Some(ids) = fractured_only_ids(f, self.item).map(<[String]>::to_vec) else { return };
        if on == is_fractured_only(f, self.item) { return }
        let explicit = f.sources[0].stat.stat.trade.ids.get("explicit").map(<[String]>::to_vec);
        let before = self.edits.before_fractured.remove(&id);
        let Some(f) = self.row_mut(id) else { return };
        if on {
            let was = std::mem::replace(&mut f.trade_id, ids);
            f.disabled = false;
            self.edits.before_fractured.insert(id, was);
        } else if let Some(ids) = before.or(explicit) {
            f.trade_id = ids;
        }
    }

    /// Excludes the row, or includes it again.
    pub fn toggle_exclude(&mut self, id: RowId) {
        let Some(f) = self.row(id).filter(|f| can_exclude(f)) else { return };
        if f.not { return self.include(id) }
        // "Items without it" means any copy, not just a fractured one.
        self.set_fractured_only(id, false);
        let Some(f) = self.row_mut(id) else { return };
        let was = (f.roll.as_ref().map_or((None, None), |r| (r.min, r.max)), f.disabled);
        // Without a range: "items without the mod", not "without a good roll of it".
        if let Some(r) = &mut f.roll { (r.min, r.max) = (None, None) }
        f.not = true;
        f.disabled = false;
        self.edits.before_exclude.insert(id, was);
    }

    pub(super) fn include(&mut self, id: RowId) {
        let was = self.edits.before_exclude.remove(&id);
        let Some(f) = self.row_mut(id) else { return };
        f.not = false;
        if let Some((bounds, disabled)) = was {
            if let Some(r) = &mut f.roll { (r.min, r.max) = bounds }
            f.disabled = disabled;
        }
    }
}
