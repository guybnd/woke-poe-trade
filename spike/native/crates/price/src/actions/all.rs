//! The box over the list that ticks and unticks every row.

use super::{Panel, lookups};
use crate::filters::types::*;
use crate::look::order::{is_empty_row, is_socket_box};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllState { None, Mixed, All }

fn is_row(s: &FilterOrGroup, test: fn(&StatFilter) -> bool) -> bool {
    matches!(s, FilterOrGroup::Row(r) if test(r))
}
fn ticked(s: &FilterOrGroup) -> bool {
    !s.head().disabled
}

impl Panel<'_> {
    /// A split total stays off while its mods are listed.
    fn is_split_total(&self, s: &FilterOrGroup) -> bool {
        matches!(s, FilterOrGroup::Row(r) if self.is_split(r.id))
    }

    pub fn all_state(&mut self) -> AllState {
        let (mut on, mut all) = (false, true);
        for off in lookups(self.filters) {
            on |= !*off;
            all &= !*off;
        }
        on |= self.stats.iter().any(|s| ticked(s) && !is_row(s, is_socket_box));
        // Judged on the rows on show: a hidden constant roll doesn't make it "some".
        all &= self.stats.iter()
            .filter(|s| !(is_row(s, is_empty_row) && !ticked(s)) && !is_row(s, is_socket_box))
            .filter(|s| s.head().hidden.is_none() && !self.is_split_total(s))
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
            self.stats.iter().filter(|s| ticked(s) && !is_row(s, is_socket_box)).map(|s| s.head().id).collect();
        let lookup_on = lookups(self.filters).any(|off| !*off);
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
        self.edits.cleared_lookup = false;
        // Nothing cleared by the box: the rows on show, never a mod already in a total.
        let back: Vec<RowId> = self.stats.iter()
            .filter(|s| match &saved {
                Some(saved) => saved.contains(&s.head().id),
                None => s.head().hidden.is_none() && !is_row(s, |r| r.in_total || is_empty_row(r) || is_socket_box(r)),
            })
            .filter(|s| !self.is_split_total(s))
            .map(|s| s.head().id)
            .collect();
        self.stats.iter_mut().map(FilterOrGroup::head_mut).filter(|h| back.contains(&h.id)).for_each(|h| h.disabled = false);
    }
}
