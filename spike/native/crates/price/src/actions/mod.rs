//! What a click does to an open price check: tick, leave out, pick a roll.
//! Nothing here draws or searches.
//!
//! [`Panel`] is one open preset for the length of a call. What has to be
//! remembered between clicks (what an exclude puts back) is in
//! [`Edits`], one for each check, kept by row id.

mod all;
pub mod base;
pub mod cluster;
mod exclude;
pub mod menu;
pub mod number;
pub mod rarity;
pub mod rolls;
pub mod runes;
pub mod runes_in;
pub mod scope;
pub mod tiers;
mod unfold;
pub mod worth;

pub use all::AllState;
pub use exclude::{Fracture, can_exclude, fractured_copy, fractured_only_ids, is_fractured_only};
pub use menu::{Action, Entry, MenuItem};
pub use tiers::Tiers;
pub(crate) use tiers::{COIN, ranges_in};
pub use unfold::is_total;

use crate::filters::types::*;
use crate::filters::tweaks;
use crate::look::order::{AffixSide, Shown, affix_slots, is_empty_row, side_of};
use crate::look::tiles::{is_header_row, pick_fixed};
use crate::tables::Tables;
use std::collections::HashMap;
use std::sync::Arc;
use woke_core::GameData;
use woke_core::parser::item::ParsedItem;
use woke_core::parser::mods::ParsedModifier;

type Bounds = (Option<f64>, Option<f64>);

/// What the clicks so far have to put back, for one check.
#[derive(Debug, Clone, Default)]
pub struct Edits {
    /// What an excluded row searched: its boxes, and whether it was off.
    before_exclude: HashMap<RowId, (Bounds, bool)>,
    before_fractured: HashMap<RowId, Vec<String>>,
    /// The ticks the box last cleared, by preset.
    cleared: HashMap<&'static str, Vec<RowId>>,
    cleared_lookup: bool,
    /// Tiles in the order they were clicked.
    picked: Vec<RowId>,
    base: HashMap<&'static str, base::BaseState>,
    white: HashMap<&'static str, rarity::White>,
    cluster: HashMap<&'static str, cluster::Own>,
    unfolded: unfold::Unfolded,
}

impl Edits {
    /// For `look::order::layout`.
    pub fn shown(&self, hidden_too: bool, filters: &ItemFilters) -> Shown {
        let lookups = lookups_of(filters).collect();
        Shown { hidden_too, lookups, picker: filters.picker.is_some(), picked: self.picked.clone(), opened: vec![] }
    }
}

/// Every row, a group's own switch and its rows too.
pub fn rows(stats: &[FilterOrGroup]) -> impl Iterator<Item = &StatFilter> {
    stats.iter().flat_map(|s| {
        let inner = match s { FilterOrGroup::Group(g) => &g.stats[..], FilterOrGroup::Row(_) => &[] };
        std::iter::once(s.head()).chain(inner)
    })
}
fn rows_mut(stats: &mut [FilterOrGroup]) -> impl Iterator<Item = &mut StatFilter> {
    stats.iter_mut().flat_map(|s| {
        let (head, inner) = match s {
            FilterOrGroup::Row(r) => (r, &mut [][..]),
            FilterOrGroup::Group(g) => (&mut g.meta, &mut g.stats[..]),
        };
        std::iter::once(head).chain(inner)
    })
}
/// The rows outside groups.
fn lone(stats: &[FilterOrGroup]) -> impl Iterator<Item = &StatFilter> {
    stats.iter().filter_map(|s| match s { FilterOrGroup::Row(r) => Some(r), _ => None })
}
fn lone_mut(stats: &mut [FilterOrGroup]) -> impl Iterator<Item = &mut StatFilter> {
    stats.iter_mut().filter_map(|s| match s { FilterOrGroup::Row(r) => Some(r), _ => None })
}

/// The one mod behind a row, when the row is that mod's alone.
fn sole_mod(f: &StatFilter) -> Option<&Arc<ParsedModifier>> {
    match &f.sources[..] { [s] => Some(&s.modifier), _ => None }
}

/// The switch of PoE 2's Mageblood and of an item picker, for each the search has.
fn lookups(filters: &mut ItemFilters) -> impl Iterator<Item = &mut bool> {
    let picker = filters.picker.as_mut().filter(|p| !p.picks.is_empty());
    filters.mageblood.as_mut().map(|m| &mut m.disabled).into_iter().chain(picker.map(|p| &mut p.disabled))
}

/// For looking only: each legacy of a Mageblood counts as one more row, and so does an item picker. Whether it's on.
fn lookups_of(filters: &ItemFilters) -> impl Iterator<Item = bool> {
    let picker = filters.picker.as_ref().filter(|p| !p.picks.is_empty());
    let legacies = filters.mageblood.iter().flat_map(|m| m.shown().into_iter().map(|id| m.lit().contains(&id)));
    legacies.chain(picker.map(|p| !p.disabled))
}

/// Keys held during a click.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Keys { pub ctrl: bool, pub alt: bool }

/// One open preset, for the length of a click.
pub struct Panel<'a> {
    pub data: &'a GameData,
    pub tables: &'a Tables,
    /// `None` until they're read: the menu opens without tiers.
    pub tiers: Option<&'a Tiers>,
    pub item: &'a ParsedItem,
    pub preset: &'static str,
    pub filters: &'a mut ItemFilters,
    pub stats: &'a mut Vec<FilterOrGroup>,
    pub edits: &'a mut Edits,
}

impl<'a> Panel<'a> {
    pub fn open(
        data: &'a GameData,
        tables: &'a Tables,
        tiers: Option<&'a Tiers>,
        item: &'a ParsedItem,
        preset: &'a mut FilterPreset,
        edits: &'a mut Edits,
    ) -> Panel<'a> {
        Panel { data, tables, tiers, item, preset: preset.id, filters: &mut preset.filters, stats: &mut preset.stats, edits }
    }

    pub fn row(&self, id: RowId) -> Option<&StatFilter> {
        lone(self.stats).find(|r| r.id == id)
    }
    pub fn row_mut(&mut self, id: RowId) -> Option<&mut StatFilter> {
        lone_mut(self.stats).find(|r| r.id == id)
    }

    /// Any row's own box, one inside a group too.
    pub fn tick(&mut self, id: RowId) {
        if let Some(r) = rows_mut(self.stats).find(|r| r.id == id) { r.disabled = !r.disabled }
    }

    /// A click on "3/3" beside Prefixes or Suffixes: searches for copies with an empty one, or no longer.
    pub fn toggle_empty(&mut self, side: AffixSide) {
        // Past any a check gives out, and before an opened total's.
        const FIRST_ID: u32 = 1_900_000;
        if let Some(r) = lone_mut(self.stats).find(|r| is_empty_row(r) && side_of(r) == Some(side)) { r.disabled = !r.disabled; return }
        let Some(slots) = affix_slots(self.data, self.item) else { return };
        let (suffix, open) = match side { AffixSide::Prefix => (false, slots.prefix.open), AffixSide::Suffix => (true, slots.suffix.open), _ => return };
        let mut row = tweaks::empty_affix(self.data.is_poe2(), RowId(FIRST_ID + suffix as u32), suffix, open);
        row.disabled = false;
        self.stats.push(FilterOrGroup::Row(row));
    }

    /// Ticks this row and unticks every other, the lookups and the added mods too.
    pub fn search_only(&mut self, id: RowId) {
        for s in self.stats.iter_mut() {
            let on = matches!(s, FilterOrGroup::Row(r) if r.id == id);
            s.head_mut().disabled = !on;
        }
        // A group's own switch, or a row inside one.
        if let Some(r) = rows_mut(self.stats).find(|r| r.id == id) { r.disabled = false }
        lookups(self.filters).for_each(|off| *off = true);
        self.filters.added_mods.iter_mut().for_each(|m| m.disabled = true);
    }
    /// Only this legacy of a Mageblood.
    pub fn search_only_legacy(&mut self, id: u32) {
        self.stats.iter_mut().for_each(|s| s.head_mut().disabled = true);
        lookups(self.filters).for_each(|off| *off = true);
        self.filters.added_mods.iter_mut().for_each(|m| m.disabled = true);
        if let Some(m) = &mut self.filters.mageblood { m.pick_only(id) }
    }

    /// Ctrl + Click: this row alone. Alt + Click: exclude it. False for a plain
    /// click, or an Alt + Click on a row that can't be excluded.
    fn key_click(&mut self, id: RowId, keys: Keys) -> bool {
        if keys.ctrl {
            self.search_only(id);
            return true;
        }
        let exclude = keys.alt && self.row(id).is_some_and(can_exclude);
        if exclude { self.toggle_exclude(id) }
        exclude
    }

    /// A click on a row's tick box or its words.
    pub fn click(&mut self, id: RowId, keys: Keys) {
        if !self.key_click(id, keys) { self.tick(id) }
    }

    /// A click on a group's row (`at`: its place): opening and closing go with its tick.
    pub fn click_group(&mut self, at: usize) {
        let Some(FilterOrGroup::Group(g)) = self.stats.get_mut(at) else { return };
        if !g.meta.disabled && g.expanded {
            g.expanded = false;
        } else {
            g.meta.disabled = !g.meta.disabled;
            g.expanded |= !g.meta.disabled;
        }
    }

    /// The arrow beside a group's words: opens or closes it, and ticks nothing.
    pub fn fold_group(&mut self, id: RowId) {
        for s in self.stats.iter_mut() {
            if let FilterOrGroup::Group(g) = s && g.meta.id == id { g.expanded = !g.expanded }
        }
    }

    /// A click on a header tile. Ctrl + Click and Alt + Click as on any row.
    pub fn click_tile(&mut self, id: RowId, keys: Keys) {
        let Some(off) = self.row(id).map(|r| r.disabled) else { return };
        if keys.ctrl || (off && !(keys.alt && self.row(id).is_some_and(can_exclude))) {
            if let Some(r) = self.row_mut(id) { pick_fixed(r) }
            self.edits.picked.retain(|p| *p != id);
            self.edits.picked.push(id);
        }
        if !self.key_click(id, keys) { self.tick(id) }
        self.picked_elsewhere(id, off);
    }

    /// A number turned on any other way than its tile (the menu, Alt + Click)
    /// shows its row and searches at least this item's, too.
    fn picked_elsewhere(&mut self, id: RowId, was_off: bool) {
        if let Some(r) = self.row_mut(id).filter(|r| was_off && !r.disabled && is_header_row(r)) { pick_fixed(r) }
    }

    /// A click on a chip (sockets, a rune's line, a granted skill). On an
    /// excluded one it ends the Not.
    pub fn click_chip(&mut self, id: RowId, keys: Keys) {
        let Some(r) = self.row(id) else { return };
        let (not, off, can) = (r.not, r.disabled, can_exclude(r));
        if keys.ctrl {
            if not && off { self.toggle_exclude(id) }
            self.search_only(id);
        } else if not && off {
            // Unticked as a row: no longer a Not.
            self.toggle_exclude(id);
            if keys.alt { self.toggle_exclude(id) } else if let Some(r) = self.row_mut(id) { r.disabled = false }
        } else if not || (keys.alt && can) {
            self.toggle_exclude(id);
            if not && !keys.alt && let Some(r) = self.row_mut(id) { r.disabled = true }
        } else {
            self.tick(id);
        }
    }

    /// The Q tag: switches the item's catalyst quality filter.
    pub fn toggle_catalyst(&mut self) {
        if let Some(q) = lone_mut(self.stats).find(|f| scope::is_catalyst_quality(f)) { q.disabled = !q.disabled }
    }

    /// Does a menu line's work.
    pub fn run(&mut self, id: RowId, action: Action) {
        match action {
            Action::SearchOnly => self.search_only(id),
            Action::Exclude => self.toggle_exclude(id),
            // Of an added mod only.
            Action::MoveTo(_) | Action::NewGroup | Action::Remove => {}
        }
    }
    /// The same from the window's menu, where a number may be a tile.
    pub fn run_from_menu(&mut self, id: RowId, action: Action) {
        let off = self.row(id).is_some_and(|r| r.disabled);
        self.run(id, action);
        self.picked_elsewhere(id, off);
    }
}
