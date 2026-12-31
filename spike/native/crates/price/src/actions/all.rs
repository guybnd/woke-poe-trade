//! The box over the list that ticks and unticks every row.

use super::{Panel, lookups, lookups_of};
use crate::filters::types::*;
use crate::look::order::{is_empty_row, is_header_box};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllState { None, Mixed, All }

fn is_row(s: &FilterOrGroup, test: fn(&StatFilter) -> bool) -> bool {
    matches!(s, FilterOrGroup::Row(r) if test(r))
}
fn ticked(s: &FilterOrGroup) -> bool {
    !s.head().disabled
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
            .filter(|s| s.head().hidden.is_none())
            .all(ticked);
        match (on, all) {
            (false, _) => AllState::None,
            (true, true) => AllState::All,
            (true, false) => AllState::Mixed,
        }
    }

    /// Clears every tick, or brings back the ones it cleared.
    pub fn toggle_all(&mut self) {
        let on: Vec<RowId> =
            self.stats.iter().filter(|s| ticked(s) && !is_row(s, is_header_box)).map(|s| s.head().id).collect();
        let lookup_on = lookups_of(self.filters).any(|on| on);
        if !on.is_empty() || lookup_on {
            self.stats.iter_mut().map(FilterOrGroup::head_mut).filter(|h| on.contains(&h.id)).for_each(|h| h.disabled = true);
            lookups(self.filters).for_each(|off| *off = true);
            self.edits.cleared.insert(self.preset, on);
            self.edits.cleared_lookup = lookup_on;
            return;
        }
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
                None => s.head().hidden.is_none() && !is_row(s, |r| r.in_total || is_empty_row(r) || is_header_box(r)),
            })
            .map(|s| s.head().id)
            .collect();
        self.stats.iter_mut().map(FilterOrGroup::head_mut).filter(|h| back.contains(&h.id)).for_each(|h| h.disabled = false);
    }
}
