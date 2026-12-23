//! "Change to pseudo": a lone fractured mod as the total it would make alone.

use super::{Panel, lone, place};
use crate::Error;
use crate::filters::pseudo::totals;
use crate::filters::stat_filters::{Ctx, Env};
use crate::filters::types::*;
use woke_core::parser::modifiers::{ModifierType, StatCalculated};

/// The total the row's mod makes alone, unless the list has it already.
fn total_of(env: &Env, f: &StatFilter, stats: &[FilterOrGroup], percent: f64) -> Result<Option<StatFilter>, Error> {
    if f.not || f.is_kind(ModifierType::Pseudo) { return Ok(None) }
    let [source] = &f.sources[..] else { return Ok(None) };
    if source.modifier.info.kind != ModifierType::Fractured { return Ok(None) }
    let line = StatCalculated { stat: source.stat.stat.clone(), kind: ModifierType::Fractured, sources: f.sources.clone() };
    let mut ctx = Ctx::new(env, percent, vec![line]);
    totals::add_totals(&mut ctx)?;
    ctx.filters.retain(|p| p.is_kind(ModifierType::Pseudo) && p.roll.is_some());
    let at = ctx.filters.iter().position(|p| p.hidden.is_none()).unwrap_or(0);
    let Some(mut total) = ctx.filters.into_iter().nth(at) else { return Ok(None) };
    if lone(stats).any(|s| s.stat_ref == total.stat_ref) { return Ok(None) }
    total.hidden = None;
    total.disabled = f.disabled;
    Ok(Some(total))
}

impl Panel<'_> {
    pub(super) fn was_fractured(&self, id: RowId) -> bool {
        self.edits.as_pseudo.contains_key(&id)
    }
    pub(super) fn can_be_pseudo(&self, f: &StatFilter) -> bool {
        f.swap_pick.is_none() && matches!(total_of(&self.env(), f, self.stats, self.percent()), Ok(Some(_)))
    }

    pub fn change_to_pseudo(&mut self, id: RowId) -> Result<bool, Error> {
        let Some(at) = place(self.stats, id) else { return Ok(false) };
        let (row, percent) = (self.stats[at].head().clone(), self.percent());
        let stats = std::mem::take(self.stats);
        let total = self.make(|env| total_of(env, &row, &stats, percent));
        *self.stats = stats;
        let Some(total) = total? else { return Ok(false) };
        self.edits.as_pseudo.insert(total.id, row);
        self.stats[at] = FilterOrGroup::Row(total);
        Ok(true)
    }

    /// The fractured row again, with the total's tick.
    pub fn back_to_fractured(&mut self, id: RowId) {
        let Some(at) = place(self.stats, id) else { return };
        let Some(mut row) = self.edits.as_pseudo.remove(&id) else { return };
        row.disabled = self.stats[at].head().disabled;
        self.stats[at] = FilterOrGroup::Row(row);
    }
}
