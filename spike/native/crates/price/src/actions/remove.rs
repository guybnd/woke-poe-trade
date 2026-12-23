//! "Remove from item": search as if a mod weren't there. Its row is struck
//! through and off, and its side's open-affix row asks for one more open slot.

use super::{Panel, lone, lone_mut, place};
use crate::filters::tweaks::empty_affix_row;
use crate::filters::types::*;
use crate::look::order::{AffixSide, affix_slots, is_empty_row, removed_mods, side_of, sole_affix_mod};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use woke_core::js;
use woke_core::parser::modifiers::ModifierType;

#[derive(Debug, Clone, Default)]
pub struct Removed {
    /// Whether each row was off before its mod was removed.
    was_off: HashMap<RowId, bool>,
    /// The open-affix rows made here.
    made: HashSet<RowId>,
    /// What an open-affix row asked for before a mod was removed: how many (0
    /// for off), and how many the item has.
    before: HashMap<RowId, (f64, f64)>,
}

impl Panel<'_> {
    /// The side a row's mod takes a slot on, if it can be removed: one prefix or
    /// suffix mod, on a rare that can still change.
    pub fn removable_side(&self, f: &StatFilter) -> Option<AffixSide> {
        if is_empty_row(f) || self.item.is_corrupted || self.item.is_mirrored { return None }
        affix_slots(self.data, self.item)?;
        // PoE 1's crafted mod already counts as an open slot ("Empty or Crafted").
        let crafted = sole_affix_mod(f)?.info.kind == ModifierType::Crafted;
        side_of(f).filter(|side| !(crafted && !self.data.is_poe2()) && *side != AffixSide::Both)
    }

    /// Every row that reads only this row's mod: a hybrid's rows go and come together.
    fn rows_of_mod(&self, f: &StatFilter) -> Vec<RowId> {
        let Some(own) = sole_affix_mod(f) else { return vec![f.id] };
        lone(self.stats).filter(|s| sole_affix_mod(s).is_some_and(|m| Arc::ptr_eq(m, own))).map(|s| s.id).collect()
    }

    pub fn remove_mod(&mut self, id: RowId) {
        let Some(f) = self.row(id) else { return };
        let Some(side) = self.removable_side(f).filter(|_| !f.removed_mod) else { return };
        let rows = self.rows_of_mod(f);
        for row in lone_mut(self.stats).filter(|r| rows.contains(&r.id)) {
            row.removed_mod = true;
            self.edits.removed.was_off.insert(row.id, row.disabled);
            row.disabled = true;
        }
        self.sync_open(side);
    }

    pub fn restore_mod(&mut self, id: RowId) {
        let Some(f) = self.row(id).filter(|f| f.removed_mod) else { return };
        let (rows, side) = (self.rows_of_mod(f), side_of(f));
        for row in lone_mut(self.stats).filter(|r| r.removed_mod && rows.contains(&r.id)) {
            row.removed_mod = false;
            row.disabled = self.edits.removed.was_off.get(&row.id).copied().unwrap_or(false);
        }
        if let Some(side) = side.filter(|s| *s != AffixSide::Both) { self.sync_open(side) }
    }

    /// The side's open-affix row asks for the slots the removed mods leave, on
    /// top of what it asked for.
    fn sync_open(&mut self, side: AffixSide) {
        let gone = removed_mods(self.stats, side) as f64;
        let found = lone(self.stats).find(|f| is_empty_row(f) && side_of(f) == Some(side)).map(|f| f.id);
        let id = match found {
            Some(id) => id,
            None if gone == 0.0 => return,
            None => {
                let suffix = side == AffixSide::Suffix;
                let open = affix_slots(self.data, self.item).map_or(0, |s| if suffix { s.suffix.open } else { s.prefix.open });
                let row = self.make(|env| empty_affix_row(env, suffix, open));
                let id = row.id;
                self.edits.removed.made.insert(id);
                self.edits.removed.before.insert(id, (0.0, open as f64));
                let last = self.stats.iter().rposition(|s| matches!(s, FilterOrGroup::Row(f) if side_of(f) == Some(side)));
                self.stats.insert(last.map_or(0, |at| at + 1), FilterOrGroup::Row(row));
                id
            }
        };
        let Some(row) = lone_mut(self.stats).find(|r| r.id == id) else { return };
        let off = row.disabled;
        let Some(roll) = &mut row.roll else { return };
        let asked = if off { 0.0 } else { js::truthy(roll.min).unwrap_or(1.0) };
        let was = *self.edits.removed.before.entry(id).or_insert((asked, roll.default.max));
        let count = was.0 + gone;
        roll.default.max = was.1 + gone;
        let ask = if count > 0.0 { count } else { 1.0 };
        (roll.value, roll.min) = (ask, Some(ask));
        row.disabled = count <= 0.0;
        if count > 0.0 { return }
        self.edits.removed.before.remove(&id);
        if self.edits.removed.made.remove(&id) && let Some(at) = place(self.stats, id) { self.stats.remove(at); }
    }
}
