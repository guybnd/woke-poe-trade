//! Splitting a total into the mods behind it, and searching a whole hybrid mod
//! (TypeScript's stat-actions.ts and pseudo-split.ts).

use super::{Panel, fractured_only_ids, lone, place};
use crate::Error;
use crate::filters::pseudo::cluster;
use crate::filters::stat_filters::{Env, row_of};
use crate::filters::types::*;
use std::sync::Arc;
use woke_core::js;
use woke_core::parser::item::ItemRarity;
use woke_core::parser::modifiers::{ModifierType, StatCalculated, StatRoll, StatSource};
use woke_core::parser::mods::{ParsedModifier, apply_incr};

#[derive(Debug, Clone)]
pub struct Split {
    children: Vec<RowId>,
    /// The total's own tick, put back when folding.
    pub(super) was_disabled: bool,
    moved: Vec<Moved>,
}
/// A hybrid's other line, moved under its row.
#[derive(Debug, Clone)]
struct Moved {
    row: RowId,
    /// The row it followed; `None`: it was first.
    after: Option<RowId>,
    index: usize,
}

/// A line boxed with the rest of its hybrid mod after a split.
#[derive(Debug, Clone)]
pub struct HybridPart { pub modifier: Arc<ParsedModifier>, pub first: bool, pub last: bool }

/// The one mod behind a row, when the row is that mod's alone.
pub fn sole_mod(f: &StatFilter) -> Option<&Arc<ParsedModifier>> {
    match &f.sources[..] { [s] => Some(&s.modifier), _ => None }
}
pub fn is_hybrid(m: &ParsedModifier) -> bool {
    m.stats.len() >= 2
}
fn is_sole(f: &StatFilter, m: &Arc<ParsedModifier>) -> bool {
    sole_mod(f).is_some_and(|own| Arc::ptr_eq(own, m))
}

/// The mod's roll as the item has it, catalyst and all.
fn scaled_roll(s: &StatSource) -> Option<StatRoll> {
    let scaled = apply_incr(&s.modifier.info, &s.stat);
    let roll = scaled.as_ref().unwrap_or(&s.stat).roll.as_ref()?;
    Some(StatRoll { value: roll.value, min: roll.min, max: roll.max })
}
fn alone(s: &StatSource) -> StatSource {
    StatSource { contributes: scaled_roll(s), ..s.clone() }
}
/// A fractured mod searches any copy, as the total did. So does a crafted one:
/// a crafted-only search misses the same mod rolled.
fn searched_kind(s: &StatSource, any_copy: &[ModifierType]) -> ModifierType {
    let kind = s.modifier.info.kind;
    if any_copy.contains(&kind) && s.stat.stat.trade.ids.has("explicit") { ModifierType::Explicit } else { kind }
}

/// One row per mod behind a total. Mods of the same kind and stat share one,
/// summed; a mod with a row of its own already gets none.
fn by_stat(env: &Env, total: &StatFilter, stats: &[FilterOrGroup], percent: f64) -> Result<Vec<StatFilter>, Error> {
    use ModifierType::*;
    struct Group { kind: ModifierType, ref_: String, fractured: bool, sources: Vec<StatSource> }
    let mut groups: Vec<Group> = Vec::new();
    for s in &total.sources {
        let kind = searched_kind(s, &[Fractured, Crafted]);
        let ref_ = &s.stat.stat.ref_;
        if lone(stats).any(|r| r.hidden.is_none() && r.is_kind(kind) && r.stat_ref == *ref_) { continue }
        // A fractured mod keeps a row of its own, for "Fractured only".
        let fractured = s.modifier.info.kind == Fractured;
        match groups.iter_mut().find(|g| g.kind == kind && g.ref_ == *ref_ && g.fractured == fractured) {
            Some(g) => g.sources.push(alone(s)),
            None => groups.push(Group { kind, ref_: ref_.to_string(), fractured, sources: vec![alone(s)] }),
        }
    }
    groups.into_iter().map(|g| {
        let stat = g.sources[0].stat.stat.clone();
        let crafted = g.sources.iter().any(|s| s.modifier.info.kind == Crafted);
        let mut row = row_of(env, &StatCalculated { stat: stat.clone(), kind: g.kind, sources: g.sources }, percent)?;
        // Items can have a crafted mod's stat crafted too: search either.
        if crafted && !row.is_kind(Crafted) {
            for id in stat.trade.ids.get("crafted").unwrap_or_default() {
                if !row.trade_id.contains(id) { row.trade_id.push(id.clone()) }
            }
        }
        row.disabled = false;
        Ok(row)
    }).collect()
}

/// One row per mod behind a local line two or more mods add up to.
fn by_mod(env: &Env, line: &StatFilter, percent: f64) -> Result<Vec<StatFilter>, Error> {
    line.sources.iter().map(|s| {
        let kind = searched_kind(s, &[ModifierType::Fractured]);
        let mut row = row_of(env, &StatCalculated { stat: s.stat.stat.clone(), kind, sources: vec![alone(s)] }, percent)?;
        row.disabled = line.disabled;
        row.hidden = None;
        row.in_total = true;
        Ok(row)
    }).collect()
}

/// What one unit of the row's one mod counts for in the row: a total can count
/// its mod more than once (all resistances count three times).
pub(super) fn share_scale(f: &StatFilter) -> f64 {
    let Some(source) = f.sources.first() else { return 1.0 };
    match (source.contributes, scaled_roll(source)) {
        (Some(share), Some(own)) if own.max != 0.0 => share.max / own.max,
        (Some(share), Some(own)) if own.min != 0.0 => share.min / own.min,
        _ => 1.0,
    }
}

/// A tier's bound in the row's units, rounded so every copy at the tier clears
/// it: its worst roll, the max where lower is better.
pub fn bound_at(f: &StatFilter, min: f64, max: f64) -> f64 {
    let (lower, dp) = f.roll.as_ref().map_or((false, false), |r| (r.better == Some(-1), r.dp));
    let bound = js::round(if lower { max } else { min } * share_scale(f) * 1e6) / 1e6;
    if dp { bound } else if lower { bound.ceil() } else { bound.floor() }
}

/// The worst roll of the row's one tiered mod. Uncatalysed, so copies without
/// catalyst quality clear it too.
pub fn tier_bound(f: &StatFilter) -> Option<f64> {
    let roll = f.roll.as_ref()?;
    // A property row (Attacks per Second) is the item's number, not its mod's.
    if f.tag == FilterTag::Property || roll.is_negated || roll.better.unwrap_or(0) == 0 { return None }
    let [source] = &f.sources[..] else { return None };
    source.modifier.info.tier?;
    let tier = source.stat.roll.as_ref()?;
    Some(bound_at(f, tier.min, tier.max))
}

impl Panel<'_> {
    pub fn is_child(&self, id: RowId) -> bool {
        self.edits.children.contains(&id)
    }
    pub fn is_split(&self, id: RowId) -> bool {
        self.edits.splits.iter().any(|s| s.0 == id)
    }
    pub fn hybrid_part(&self, id: RowId) -> Option<&HybridPart> {
        self.edits.hybrids.get(&id)
    }

    pub fn can_split(&self, f: &StatFilter) -> bool {
        if self.is_split(f.id) { return true }
        if self.is_child(f.id) { return false }
        // A local line two mods add up to (120% and 42% increased Energy Shield).
        (f.in_total && f.sources.len() >= 2)
            || (f.is_kind(ModifierType::Pseudo) && f.option.is_none() && match &f.sources[..] {
                [] => false,
                // A cluster jewel's resistance row folds its one line away too, and a
                // fractured mod's split is where its "Fractured only" lives.
                [s] => cluster::is_resistance_total(f) || s.modifier.info.kind == ModifierType::Fractured,
                _ => true,
            })
    }

    /// Takes a split's rows out and puts a hybrid's moved lines back.
    pub(super) fn fold(&mut self, open: &Split) {
        for id in &open.children {
            if let Some(at) = place(self.stats, *id) { self.stats.remove(at); }
            self.edits.hybrids.remove(id);
        }
        let mut back = Vec::new();
        for m in &open.moved {
            self.edits.hybrids.remove(&m.row);
            let row = match place(self.stats, m.row) {
                Some(at) => self.stats.remove(at),
                // Changed to its total since: today's app lists the row again beside it.
                None => match self.edits.as_pseudo.values().find(|r| r.id == m.row) {
                    Some(row) => FilterOrGroup::Row(row.clone()),
                    None => continue,
                },
            };
            back.push((m, row));
        }
        // Last first, so lines that followed the same row keep their order.
        back.sort_by_key(|(m, _)| std::cmp::Reverse(m.index));
        for (m, row) in back {
            let to = m.after.map_or(0, |after| place(self.stats, after).map_or(m.index.min(self.stats.len()), |at| at + 1));
            self.stats.insert(to, row);
        }
    }

    /// Splits a total, or folds it again. `Ok(false)`: its mods are already
    /// listed on their own.
    pub fn toggle_split(&mut self, id: RowId) -> Result<bool, Error> {
        if let Some(at) = self.edits.splits.iter().position(|s| s.0 == id) {
            let (_, open) = self.edits.splits.remove(at);
            self.fold(&open);
            if let Some(f) = self.row_mut(id) { f.disabled = open.was_disabled }
            return Ok(true);
        }
        let Some(start) = place(self.stats, id) else { return Ok(false) };
        let (total, percent) = (self.stats[start].head().clone(), self.percent());
        let stats = std::mem::take(self.stats);
        let made = self.make(|env| if total.in_total { by_mod(env, &total, percent) } else { by_stat(env, &total, &stats, percent) });
        *self.stats = stats;
        let made = made?;
        if made.is_empty() { return Ok(false) }
        let was: Vec<Option<RowId>> =
            self.stats.iter().map(|s| match s { FilterOrGroup::Row(r) => Some(r.id), _ => None }).collect();
        let children: Vec<RowId> = made.iter().map(|r| r.id).collect();
        self.edits.children.extend(&children);
        self.stats.splice(start + 1..start + 1, made.into_iter().map(FilterOrGroup::Row));
        let moved = if total.in_total { self.gather_hybrids(&children, &was) } else { Vec::new() };
        self.edits.splits.push((id, Split { children, was_disabled: total.disabled, moved }));
        if let Some(f) = self.row_mut(id) { f.disabled = true }
        Ok(true)
    }

    /// A hybrid mod's new row takes its mod's other lines under it, boxed together.
    fn gather_hybrids(&mut self, children: &[RowId], was: &[Option<RowId>]) -> Vec<Moved> {
        let mut plan: Vec<(RowId, Arc<ParsedModifier>, Vec<RowId>)> = Vec::new();
        for id in children {
            let Some(own) = self.row(*id).and_then(sole_mod).filter(|m| is_hybrid(m)).cloned() else { continue };
            let others: Vec<RowId> = lone(self.stats)
                .filter(|r| is_sole(r, &own) && !self.is_child(r.id) && self.hybrid_part(r.id).is_none())
                .map(|r| r.id)
                .collect();
            if !others.is_empty() { plan.push((*id, own, others)) }
        }
        let moving: Vec<RowId> = plan.iter().flat_map(|p| p.2.clone()).collect();
        let mut moved = Vec::new();
        for &row in &moving {
            let Some(index) = was.iter().position(|w| *w == Some(row)) else { continue };
            // The nearest row above it that stays put.
            let after = was[..index].iter().rev().find(|w| !w.is_some_and(|id| moving.contains(&id)));
            moved.push(Moved { row, after: after.copied().flatten(), index });
        }
        for (child, modifier, others) in plan {
            let mut boxed = vec![child];
            for row in others {
                let Some(from) = place(self.stats, row) else { continue };
                let line = self.stats.remove(from);
                let Some(at) = place(self.stats, child) else { continue };
                self.stats.insert(at + boxed.len(), line);
                boxed.push(row);
            }
            for (k, id) in boxed.iter().enumerate() {
                let part = HybridPart { modifier: modifier.clone(), first: k == 0, last: k + 1 == boxed.len() };
                self.edits.hybrids.insert(*id, part);
            }
        }
        moved
    }

    /// Ticks every line of the row's one mod at its tier's worst roll.
    pub fn search_mod(&mut self, id: RowId) -> Result<(), Error> {
        let Some(own) = self.row(id).and_then(sole_mod).cloned() else { return Ok(()) };
        // Its share of a line it adds up to with another mod comes out first.
        let shared: Vec<RowId> = lone(self.stats)
            .filter(|s| s.in_total && s.sources.iter().any(|src| Arc::ptr_eq(&src.modifier, &own)))
            .map(|s| s.id)
            .collect();
        for id in shared {
            if !self.is_split(id) && self.row(id).is_some_and(|s| self.can_split(s)) { self.toggle_split(id)?; }
        }
        let lines: Vec<RowId> =
            lone(self.stats).filter(|r| r.tag != FilterTag::Property && is_sole(r, &own)).map(|r| r.id).collect();
        lines.into_iter().for_each(|id| self.pick_at_tier(id));
        Ok(())
    }

    fn pick_at_tier(&mut self, id: RowId) {
        // An excluded line is searched as having the mod again.
        if self.row(id).is_some_and(|f| f.not) { self.include(id) }
        let Some(f) = self.row_mut(id) else { return };
        f.disabled = false;
        let bound = tier_bound(f);
        if let Some(r) = &mut f.roll {
            let bound = Some(bound.unwrap_or(r.value));
            (r.min, r.max) = if r.better == Some(-1) { (None, bound) } else { (bound, None) };
        }
    }

    /// A one-mod total whose mod has a fractured copy to search.
    pub(super) fn has_fractured_behind(&self, f: &StatFilter) -> bool {
        let [s] = &f.sources[..] else { return false };
        f.is_kind(ModifierType::Pseudo)
            && !self.is_child(f.id)
            && !self.is_split(f.id)
            && matches!(s.modifier.info.kind, ModifierType::Explicit | ModifierType::Fractured)
            && self.item.rarity != Some(ItemRarity::Unique)
            && s.stat.stat.trade.ids.has("fractured")
    }

    /// A total can't search a fractured copy: lists its mod and switches that row.
    pub(super) fn fractured_behind_split(&mut self, id: RowId) -> Result<bool, Error> {
        let done = self.toggle_split(id)?;
        let open = self.edits.splits.iter().find(|s| s.0 == id).map(|s| s.1.children.clone());
        for child in open.unwrap_or_default() {
            if self.row(child).is_some_and(|f| fractured_only_ids(f, self.item).is_some()) { self.set_fractured_only(child, true) }
        }
        Ok(done)
    }
}
