//! The box over the list that ticks and unticks every row.

use super::{Panel, lookups, lookups_of};
use crate::filters::types::*;
use crate::look::order::{is_empty_row, is_header_box};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllState { None, Mixed, All }

fn is_row(s: &FilterOrGroup, test: fn(&StatFilter) -> bool) -> bool {
    matches!(s, FilterOrGroup::Row(r) if test(r))
}
fn ticked(s: &FilterOrGroup) -> bool {
    !s.head().disabled && !s.head().out
}

impl Panel<'_> {
    pub fn all_state(&mut self) -> AllState {
        let (mut on, mut all) = (false, true);
        for is_on in lookups_of(self.filters) {
            on |= is_on;
            all &= is_on;
        }
        on |= self.stats.iter().any(|s| ticked(s) && !is_row(s, is_header_box));
        // Judged on the rows on show: a hidden constant roll doesn't make it "some".
        all &= self.stats.iter()
            .filter(|s| !(is_row(s, is_empty_row) && !ticked(s)) && !is_row(s, is_header_box))
            .filter(|s| s.head().hidden.is_none() && !s.head().out)
            .all(ticked);
        match (on, all) {
            (false, _) => AllState::None,
            (true, true) => AllState::All,
            (true, false) => AllState::Mixed,
        }
    }

    /// Clears every tick, or brings back the ones it cleared.
    pub fn toggle_all(&mut self) {
        if self.clear_all() { return }
        let saved = self.edits.cleared.remove(self.preset);
        if self.edits.cleared_lookup || saved.is_none() {
            lookups(self.filters).for_each(|off| *off = false);
        }
        // Not cleared by the box: all the belt has, like the other rows on show.
        if !self.edits.cleared_lookup && saved.is_none() && let Some(m) = &mut self.filters.mageblood { m.pick_own() }
        self.edits.cleared_lookup = false;
        // Nothing cleared by the box: the rows on show, never a mod already in a total.
        let back: Vec<RowId> = self.stats.iter()
            .filter(|s| match &saved {
                Some(saved) => saved.contains(&s.head().id),
                None => s.head().hidden.is_none() && !s.head().out && !is_row(s, |r| r.in_total || is_empty_row(r) || is_header_box(r)),
            })
            .map(|s| s.head().id)
            .collect();
        self.stats.iter_mut().map(FilterOrGroup::head_mut).filter(|h| back.contains(&h.id)).for_each(|h| h.disabled = false);
    }
    /// Clears every tick, for `toggle_all` to bring back. False: there was none.
    pub fn clear_all(&mut self) -> bool {
        let on: Vec<RowId> =
            self.stats.iter().filter(|s| ticked(s) && !is_row(s, is_header_box)).map(|s| s.head().id).collect();
        let lookup_on = lookups_of(self.filters).any(|on| on);
        if on.is_empty() && !lookup_on { return false }
        self.stats.iter_mut().map(FilterOrGroup::head_mut).filter(|h| on.contains(&h.id)).for_each(|h| h.disabled = true);
        lookups(self.filters).for_each(|off| *off = true);
        self.edits.cleared.insert(self.preset, on);
        self.edits.cleared_lookup = lookup_on;
        true
    }
    /// Every row on show, whatever the box cleared before.
    pub fn tick_every(&mut self) {
        self.clear_all();
        self.edits.cleared.remove(self.preset);
        self.edits.cleared_lookup = false;
        self.toggle_all();
    }
    /// The box has something to bring back.
    pub fn has_cleared(&self) -> bool { self.edits.cleared.contains_key(self.preset) }

    /// The ticks of another check of this item, on the rows here: which are to be on.
    pub fn ticks_like(&self, other: &FilterPreset) -> Vec<RowId> {
        let key = |f: &StatFilter| (f.tag, f.stat_ref.clone());
        let mut on: HashMap<_, Vec<bool>> = HashMap::new();
        for s in &other.stats { on.entry(key(s.head())).or_default().push(ticked(s)) }
        // Two with the same words go in the item's order.
        on.values_mut().for_each(|v| v.reverse());
        self.stats.iter().filter(|s| !is_row(s, is_header_box)).filter_map(|s| {
            let tick = on.get_mut(&key(s.head())).and_then(Vec::pop) == Some(true);
            (tick && !s.head().not).then(|| s.head().id)
        }).collect()
    }
    /// The least and the most of a new check, on the rows here that are as another check had them. Those set by hand stay.
    pub fn numbers_like(&mut self, was: &FilterPreset, new: &FilterPreset) {
        for row in self.stats.iter_mut().filter_map(|s| match s { FilterOrGroup::Row(r) => Some(r), _ => None }) {
            let of = |p: &FilterPreset| p.stats.iter().map(FilterOrGroup::head).find(|f| f.tag == row.tag && f.stat_ref == row.stat_ref).and_then(|f| f.roll.as_ref()).map(|r| (r.min, r.max));
            let (Some(from), Some(to)) = (of(was), of(new)) else { continue };
            // A mod left out has none now: those it gets back.
            if row.not { if let Some((kept, _)) = self.edits.before_exclude.get_mut(&row.id).filter(|k| k.0 == from) { *kept = to } }
            else if let Some(r) = row.roll.as_mut().filter(|r| (r.min, r.max) == from) { (r.min, r.max) = to }
        }
    }
    /// Only these on. Their numbers stay as they are.
    pub fn tick_only(&mut self, on: &[RowId]) {
        if self.edits.cleared.remove(self.preset).is_some() && std::mem::take(&mut self.edits.cleared_lookup) { lookups(self.filters).for_each(|off| *off = false) }
        for s in self.stats.iter_mut().filter(|s| !is_row(s, is_header_box)) {
            let to = !on.contains(&s.head().id);
            s.head_mut().disabled = to;
        }
    }
    /// Those on now, as `ticks_like` gives them.
    pub fn ticks_now(&self) -> Vec<RowId> { self.stats.iter().filter(|s| ticked(s) && !is_row(s, is_header_box)).map(|s| s.head().id).collect() }
}
