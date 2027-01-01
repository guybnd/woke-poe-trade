//! A search's filters written down, to be put on the same item again another day.
use super::types::*;
use serde::{Deserialize, Serialize};
use woke_core::parser::item::ParsedItem;

/// Row ids of mods that had been opened out of a total: past any a check gives out, short of the ones it gives later.
const OPENED_ID: u32 = 1_800_000;

/// One of a check's searches as it was sent. The item's own mods behind its rows aren't kept: `put` finds them again.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kept { id: String, filters: ItemFilters, stats: Vec<FilterOrGroup> }

impl Kept {
    pub fn of(p: &FilterPreset) -> Kept {
        // Which totals are open isn't kept: a mod that was searched by itself is a row like any other.
        let mut stats: Vec<FilterOrGroup> = p.stats.iter().filter(|s| s.is_sent() || s.head().out).cloned().collect();
        for (i, row) in stats.iter_mut().map(FilterOrGroup::head_mut).filter(|r| r.opened).enumerate() {
            (row.opened, row.id) = (false, RowId(OPENED_ID + i as u32));
        }
        Kept { id: p.id.into(), filters: p.filters.clone(), stats }
    }
    /// On a new check of its item, in place of that search's own start. False: the item has no such search any more.
    pub fn put(&self, item: &ParsedItem, presets: &mut Presets) -> bool {
        let Some(at) = presets.presets.iter().position(|p| p.id == self.id) else { return false };
        let fresh: Vec<StatFilter> = std::iter::once(&presets.presets[at]).chain(&presets.presets).flat_map(|p| &p.stats).flat_map(|s| std::iter::once(s.head()).chain(s.rows())).cloned().collect();
        let mut stats = self.stats.clone();
        for row in stats.iter_mut().flat_map(|s| match s {
            FilterOrGroup::Row(r) => vec![r],
            FilterOrGroup::Group(g) => std::iter::once(&mut g.meta).chain(&mut g.stats).collect(),
        }) {
            let same = |r: &&StatFilter| r.stat_ref == row.stat_ref && r.tag == row.tag;
            match fresh.iter().find(|r| same(r) && r.text == row.text).or_else(|| fresh.iter().find(same)) {
                Some(r) => (row.sources, row.hidden, row.families) = (r.sources.clone(), r.hidden, r.families.clone()),
                None => if let Some(s) = item.stats_by_type.iter().find(|s| s.stat.ref_ == row.stat_ref && row.is_kind(s.kind)) { row.sources = s.sources.clone() },
            }
        }
        let p = &mut presets.presets[at];
        // One kept before its box had the line gets it, off.
        let three = p.filters.picker.as_ref().and_then(|p| p.three).map(|_| false);
        (p.filters, p.stats) = (self.filters.clone(), stats);
        if let Some(k) = &mut p.filters.picker { k.three = k.three.or(three) }
        presets.active = p.id;
        true
    }
    pub fn id(&self) -> &str { &self.id }
}
