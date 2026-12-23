//! What a click does to an open price check: tick, exclude, split a total, take
//! a mod off, pick a roll. Nothing here draws or searches.
//!
//! [`Panel`] is one open preset for the length of a call. What has to be
//! remembered between clicks (what a split or an exclude puts back) is in
//! [`Edits`], one for each check, kept by row id.

mod all;
pub mod base;
mod exclude;
pub mod menu;
pub mod number;
mod pseudo;
pub mod rarity;
mod remove;
pub mod rolls;
pub mod runes;
pub mod scope;
mod split;
pub mod tiers;
pub mod worth;

pub use all::AllState;
pub use exclude::{can_exclude, fractured_copy, fractured_only_ids, is_fractured_only};
pub use menu::{Action, Entry, MenuItem};
pub use split::{HybridPart, bound_at, sole_mod, tier_bound};
pub use tiers::Tiers;

use crate::Error;
use crate::filters::stat_filters::Env;
use crate::filters::types::*;
use crate::look::order::Shown;
use crate::look::tiles::pick_fixed;
use crate::tables::Tables;
use std::collections::{HashMap, HashSet};
use woke_core::GameData;
use woke_core::parser::item::{ItemRarity, ParsedItem};

/// How far around a roll a new row searches, in % (today's searchStatRange).
const SEARCH_RANGE: f64 = 10.0;

type Bounds = (Option<f64>, Option<f64>);

/// What the clicks so far have to put back, for one check.
#[derive(Debug, Clone)]
pub struct Edits {
    /// The first row id not in use.
    next: u32,
    /// In the order they were opened.
    splits: Vec<(RowId, split::Split)>,
    children: HashSet<RowId>,
    hybrids: HashMap<RowId, HybridPart>,
    /// What an excluded row searched: its boxes, and whether it was off.
    before_exclude: HashMap<RowId, (Bounds, bool)>,
    before_fractured: HashMap<RowId, Vec<String>>,
    /// The fractured row behind each total "Change to pseudo" made.
    as_pseudo: HashMap<RowId, StatFilter>,
    removed: remove::Removed,
    /// The ticks the box last cleared, by preset.
    cleared: HashMap<&'static str, Vec<RowId>>,
    cleared_lookup: bool,
    /// Tiles in the order they were clicked.
    picked: Vec<RowId>,
    base: HashMap<&'static str, base::BaseState>,
    white: HashMap<&'static str, rarity::White>,
}

impl Edits {
    pub fn new(presets: &Presets) -> Edits {
        let ids = presets.presets.iter().flat_map(|p| rows(&p.stats)).map(|f| f.id.0);
        Edits {
            next: ids.max().map_or(0, |id| id + 1),
            splits: Vec::new(),
            children: HashSet::new(),
            hybrids: HashMap::new(),
            before_exclude: HashMap::new(),
            before_fractured: HashMap::new(),
            as_pseudo: HashMap::new(),
            removed: remove::Removed::default(),
            cleared: HashMap::new(),
            cleared_lookup: false,
            picked: Vec::new(),
            base: HashMap::new(),
            white: HashMap::new(),
        }
    }
    /// For `look::order::layout`.
    pub fn shown(&self, hidden_too: bool) -> Shown {
        Shown { hidden_too, children: self.children.clone(), picked: self.picked.clone() }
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
fn place(stats: &[FilterOrGroup], id: RowId) -> Option<usize> {
    stats.iter().position(|s| matches!(s, FilterOrGroup::Row(r) if r.id == id))
}

/// PoE 2's Mageblood lookup and an item picker each count as one more row: the
/// switch of each one the search has.
fn lookups(filters: &mut ItemFilters) -> impl Iterator<Item = &mut bool> {
    let picker = filters.picker.as_mut().filter(|p| !p.picks.is_empty());
    filters.mageblood.as_mut().map(|m| &mut m.disabled).into_iter().chain(picker.map(|p| &mut p.disabled))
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

    /// Before another preset opens: its splits are folded, so coming back finds
    /// it as it was.
    pub fn leave(&mut self) {
        while let Some((id, open)) = self.edits.splits.pop() {
            self.fold(&open);
            if let Some(total) = self.row_mut(id) { total.disabled = open.was_disabled }
        }
        self.edits.children.clear();
        self.edits.hybrids.clear();
    }

    pub fn row(&self, id: RowId) -> Option<&StatFilter> {
        lone(self.stats).find(|r| r.id == id)
    }
    pub fn row_mut(&mut self, id: RowId) -> Option<&mut StatFilter> {
        lone_mut(self.stats).find(|r| r.id == id)
    }

    /// Runs what makes rows, giving them ids of their own.
    fn make<T>(&mut self, f: impl FnOnce(&Env) -> T) -> T {
        let env = Env::new(self.data, self.tables, self.item, self.edits.next);
        let made = f(&env);
        self.edits.next = env.next_id();
        made
    }
    /// For looking only: ids given here are not kept.
    fn env(&self) -> Env<'_> {
        Env::new(self.data, self.tables, self.item, self.edits.next)
    }
    fn percent(&self) -> f64 {
        if self.item.rarity == Some(ItemRarity::Normal) { 100.0 } else { SEARCH_RANGE }
    }

    pub fn tick(&mut self, id: RowId) {
        if let Some(r) = self.row_mut(id) { r.disabled = !r.disabled }
    }

    /// Ticks this row and unticks every other, the lookups and the added mods too.
    pub fn search_only(&mut self, id: RowId) {
        for s in self.stats.iter_mut() {
            let on = matches!(s, FilterOrGroup::Row(r) if r.id == id);
            s.head_mut().disabled = !on;
        }
        lookups(self.filters).for_each(|off| *off = true);
        self.filters.added_mods.iter_mut().for_each(|m| m.disabled = true);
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

    /// A click on a row's tick box or its words. On a struck row it puts the mod back.
    pub fn click(&mut self, id: RowId, keys: Keys) {
        if self.key_click(id, keys) { return }
        if self.row(id).is_some_and(|r| r.removed_mod) { self.restore_mod(id) } else { self.tick(id) }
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

    /// A click on a header tile.
    pub fn click_tile(&mut self, id: RowId) {
        let Some(r) = self.row_mut(id) else { return };
        let picking = r.disabled;
        if picking { pick_fixed(r) }
        r.disabled = !r.disabled;
        if picking {
            self.edits.picked.retain(|p| *p != id);
            self.edits.picked.push(id);
        }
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

    /// Whether a sweep down the tick boxes takes this row along.
    pub fn can_sweep(&self, id: RowId) -> bool {
        self.hybrid_part(id).is_none() && !self.is_split(id) && !self.is_child(id)
    }

    /// Does a menu line's work. `Ok(false)`: nothing to do (a split whose mods
    /// are all listed already).
    pub fn run(&mut self, id: RowId, action: &Action) -> Result<bool, Error> {
        match *action {
            Action::SearchOnly => self.search_only(id),
            Action::FracturedOnly(on) => self.set_fractured_only(id, on),
            Action::FracturedBehind => return self.fractured_behind_split(id),
            Action::ToPseudo => return self.change_to_pseudo(id),
            Action::BackToFractured => self.back_to_fractured(id),
            Action::Remove => self.remove_mod(id),
            Action::Restore => self.restore_mod(id),
            Action::Exclude => self.toggle_exclude(id),
            Action::SearchMod => self.search_mod(id)?,
            Action::Split => return self.toggle_split(id),
            Action::Bound(v) => if let Some(r) = self.row_mut(id) { menu::set_bound(r, v) },
            Action::ClearRange => {
                if let Some(roll) = self.row_mut(id).and_then(|r| r.roll.as_mut()) { (roll.min, roll.max) = (None, None) }
            }
            // The window's own: another menu, the clipboard.
            Action::AllTiers | Action::Copy(_) | Action::PriceAs(_) => {}
        }
        Ok(true)
    }
}
