//! A pseudo total opened into the mods it adds up, each a row in its own place,
//! and folded again. The site is never asked for a total and its own mods at once.

use super::{Panel, lone, lone_mut, rows};
use crate::filters::stat_filters::{Env, place_on_item, rows_of_lines, same_line, stat_trade_id};
use crate::filters::types::*;
use std::collections::HashSet;
use std::sync::Arc;
use woke_core::parser::modifiers::{ModifierType, StatCalculated, StatSource};

/// Row ids of opened mods start here, past any a check gives out.
const FIRST_ID: u32 = 2_000_000;

/// What is open, for one check.
#[derive(Debug, Clone, Default)]
pub(super) struct Unfolded {
    totals: HashSet<RowId>,
    /// The ticked rows when it was last looked at.
    ticked: HashSet<RowId>,
    given: u32,
}

/// A line the site searches as a pseudo stat, made of one or more of the item's mods.
pub fn is_total(f: &StatFilter) -> bool {
    f.is_kind(ModifierType::Pseudo) && !f.sources.is_empty() && f.sources.iter().all(|s| s.modifier.info.kind != ModifierType::Pseudo)
        && (f.sources.len() > 1 || f.trade_id.iter().any(|id| id.starts_with("pseudo.")))
}

fn is_same_mod(a: &StatSource, b: &StatSource) -> bool {
    Arc::ptr_eq(&a.modifier, &b.modifier) && a.stat.translation.string == b.stat.translation.string
}
fn counts(total: &StatFilter, sources: &[StatSource]) -> bool {
    sources.iter().any(|s| total.sources.iter().any(|t| is_same_mod(s, t)))
}

impl Panel<'_> {
    /// The item's lines behind a total that have no row yet and that the site can search.
    fn missing(&self, total: &StatFilter) -> Vec<StatCalculated> {
        if !is_total(total) { return vec![] }
        self.item.stats_by_type.iter()
            .filter(|c| counts(total, &c.sources) && !stat_trade_id(&c.stat, c.kind, self.item.category.as_ref()).is_empty())
            .filter(|c| !lone(self.stats).any(|f| f.hidden.is_none() && same_line(f, c)))
            .cloned().collect()
    }

    /// Whether this total's mods are open; `None` for a row with nothing to open.
    pub fn unfolded(&self, id: RowId) -> Option<bool> {
        if self.edits.unfolded.totals.contains(&id) { return Some(true) }
        self.row(id).is_some_and(|f| !self.missing(f).is_empty()).then_some(false)
    }

    /// The open totals, each with the rows it opened into. A mod of two of them is under the first.
    pub fn open_totals(&self) -> Vec<(RowId, Vec<RowId>)> {
        let mut had = HashSet::new();
        lone(self.stats).filter(|t| self.edits.unfolded.totals.contains(&t.id))
            .map(|t| (t.id, lone(self.stats).filter(|f| f.opened && counts(t, &f.sources) && had.insert(f.id)).map(|f| f.id).collect())).collect()
    }

    /// Opens a total into its mods, unticked, or folds them. `range`: how far around a roll the search looks, in %.
    pub fn toggle_unfold(&mut self, id: RowId, range: f64) {
        if self.edits.unfolded.totals.contains(&id) { self.fold_total(id) } else { self.unfold_total(id, range) }
    }

    fn unfold_total(&mut self, id: RowId, range: f64) {
        let Some(lines) = self.row(id).map(|f| self.missing(f)) else { return };
        let env = Env::new(self.data, self.tables, self.item, FIRST_ID + self.edits.unfolded.given);
        // A line the data has no wording for can't be a row.
        let Ok(new) = rows_of_lines(&env, lines, range) else { return };
        self.edits.unfolded.given = env.next_id() - FIRST_ID;
        if new.is_empty() { return }
        for f in new {
            let mine = place_on_item(self.item, &f.sources).unwrap_or(usize::MAX);
            let next = self.stats.iter().position(|s| matches!(s, FilterOrGroup::Row(r)
                if r.tag != FilterTag::Property && !r.frac_lead && place_on_item(self.item, &r.sources).is_some_and(|at| at > mine)));
            self.stats.insert(next.unwrap_or(self.stats.len()), FilterOrGroup::Row(f));
        }
        self.edits.unfolded.totals.insert(id);
        self.edits.unfolded.ticked = self.ticked_rows();
    }

    fn fold_total(&mut self, id: RowId) {
        self.edits.unfolded.totals.remove(&id);
        let Some(total) = self.row(id).cloned() else { return };
        let open: Vec<StatFilter> = lone(self.stats).filter(|f| self.edits.unfolded.totals.contains(&f.id)).cloned().collect();
        let mut searched = false;
        self.stats.retain(|s| {
            let FilterOrGroup::Row(f) = s else { return true };
            // One that another open total counts too stays with it.
            let goes = f.opened && counts(&total, &f.sources) && !open.iter().any(|t| counts(t, &f.sources));
            searched |= goes && !f.disabled && !f.not;
            !goes
        });
        // What was searched by its mods is searched by the total again.
        if searched {
            for f in lone_mut(self.stats) {
                if f.id == id { f.disabled = false } else if f.opened && counts(&total, &f.sources) && !f.not { f.disabled = true }
            }
        }
        self.edits.unfolded.ticked = self.ticked_rows();
    }

    fn ticked_rows(&self) -> HashSet<RowId> { rows(self.stats).filter(|f| !f.disabled).map(|f| f.id).collect() }

    /// After any change: a mod just ticked unticks the open totals that count it, and a total just ticked its mods.
    pub fn keep_apart(&mut self) {
        if self.edits.unfolded.totals.is_empty() { return }
        let now = self.ticked_rows();
        let open = &self.edits.unfolded;
        let is_new = |f: &StatFilter| !f.disabled && !f.not && !open.ticked.contains(&f.id);
        let totals: Vec<StatFilter> = lone(self.stats).filter(|f| open.totals.contains(&f.id) && !f.disabled && !f.not).cloned().collect();
        let parts: Vec<StatFilter> = lone(self.stats).filter(|f| f.opened && !f.disabled && !f.not).cloned().collect();
        let mut off: HashSet<RowId> = HashSet::new();
        for t in &totals {
            let mine = parts.iter().filter(|p| counts(t, &p.sources));
            // Both at once, as by a sweep: the total stays.
            if !is_new(t) && mine.clone().any(is_new) { off.insert(t.id); } else { off.extend(mine.map(|p| p.id)) }
        }
        for f in lone_mut(self.stats).filter(|f| off.contains(&f.id)) { f.disabled = true }
        self.edits.unfolded.ticked = now.difference(&off).copied().collect();
    }
}
