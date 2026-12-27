//! A cluster jewel's title picks its size and type (cluster-type/apply.ts). A
//! pick rewrites the search as another jewel's: base type, enchant, passive
//! count. Notables belong to the old type, so they are unticked. The copied
//! jewel's own size and type put everything back. Nothing here searches.

use super::{Edits, lone, lone_mut};
use crate::filters::cluster_types::TYPES;
use crate::filters::types::*;
use std::collections::HashMap;
use woke_core::data::Namespace;
use woke_core::parser::meta::ItemCategory;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::modifiers::{ModifierType, StatSource};
use woke_core::{GameData, StatOrGroup};

const GRANT: &str = "Added Small Passive Skills grant: ";
const NOTABLE: &str = "1 Added Passive Skill is ";
const PASSIVES: &str = "Adds # Passive Skills";
/// Medium and Large only: a Small jewel never rolls it.
const EFFECT: &str = "Added Small Passive Skills have ";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClusterSize { Small, Medium, Large }
impl ClusterSize {
    pub const ALL: [ClusterSize; 3] = [ClusterSize::Small, ClusterSize::Medium, ClusterSize::Large];
    pub fn name(self) -> &'static str { match self { ClusterSize::Small => "Small", ClusterSize::Medium => "Medium", ClusterSize::Large => "Large" } }
    /// The jewel's base type.
    pub fn base(self) -> &'static str {
        match self { ClusterSize::Small => "Small Cluster Jewel", ClusterSize::Medium => "Medium Cluster Jewel", ClusterSize::Large => "Large Cluster Jewel" }
    }
    /// How many passives a jewel of this size adds.
    fn passives(self) -> Range {
        let (min, max) = match self { ClusterSize::Small => (2., 3.), ClusterSize::Medium => (4., 6.), ClusterSize::Large => (8., 12.) };
        Range { min, max }
    }
    fn types(self) -> &'static [(&'static str, &'static [&'static str])] {
        match self { ClusterSize::Small => &TYPES[..17], ClusterSize::Medium => &TYPES[17..38], ClusterSize::Large => &TYPES[38..] }
    }
    /// The size of a cluster jewel whose title picks the type: any but a unique.
    pub fn of(item: &ParsedItem) -> Option<ClusterSize> {
        if item.category != Some(ItemCategory::ClusterJewel) || item.rarity == Some(ItemRarity::Unique) { return None }
        Self::ALL.into_iter().find(|s| s.base() == item.info.ref_name)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClusterPick {
    pub name: String,
    /// The stat's ref: one line, or two joined by a line break (Axe and Sword...).
    pub stat_ref: String,
    pub trade_id: Vec<String>,
    pub text: String,
}

/// A size's types the trade site has, in the game's order (old attribute ones have no id).
pub fn cluster_types(data: &GameData, size: ClusterSize) -> Vec<ClusterPick> {
    size.types().iter().filter_map(|(name, enchants)| {
        let stat_ref = enchants.iter().map(|e| format!("{GRANT}{e}")).collect::<Vec<_>>().join("\n");
        let Some(StatOrGroup::Stat(stat)) = data.stat_by_ref(&stat_ref) else { return None };
        let trade_id = stat.trade.ids.get("enchant").filter(|i| !i.is_empty())?.to_vec();
        Some(ClusterPick { name: (*name).into(), text: stat.matchers.first().map_or_else(|| stat_ref.clone(), |m| m.string.clone()), stat_ref, trade_id })
    }).collect()
}

/// The ones with every word typed, in any order, case ignored.
pub fn match_types<'l>(list: &'l [ClusterPick], query: &str) -> Vec<&'l ClusterPick> {
    let query = query.to_lowercase();
    let words: Vec<&str> = query.split_whitespace().collect();
    list.iter().filter(|t| {
        let hay = format!("{} {}", t.name, t.text).to_lowercase();
        words.iter().all(|w| hay.contains(w))
    }).collect()
}

/// What the copied jewel's search had, taken before the first pick.
#[derive(Debug, Clone)]
pub struct Own {
    size: ClusterSize,
    /// The size picked last.
    picked: ClusterSize,
    base: (Option<String>, Option<String>),
    relaxed: Option<bool>,
    enchant: Option<Enchant>,
    ticks: HashMap<RowId, bool>,
    spots: HashMap<RowId, Spot>,
    passives: Option<(RowRoll, String)>,
    picker_off: Option<bool>,
}
type Spot = (Option<(u32, Option<Side>)>, Option<(u32, u32)>);
#[derive(Debug, Clone)]
struct Enchant { trade_id: Vec<String>, stat_ref: String, text: String, sources: Vec<StatSource>, disabled: bool }

fn enchant_row(stats: &[FilterOrGroup]) -> Option<&StatFilter> { lone(stats).find(|s| s.stat_ref.starts_with(GRANT)) }

/// The size searched now.
pub fn picked_size(edits: &Edits, preset: &str, own: ClusterSize) -> ClusterSize { edits.cluster.get(preset).map_or(own, |o| o.picked) }

/// The copied jewel's type, from before any pick. One the trade site no longer
/// lists still comes back, so picking it restores the copy.
pub fn own_type(data: &GameData, edits: &Edits, preset: &str, stats: &[FilterOrGroup], size: ClusterSize) -> Option<ClusterPick> {
    let (stat_ref, trade_id, text) = match edits.cluster.get(preset) {
        Some(o) => { let e = o.enchant.as_ref()?; (&e.stat_ref, &e.trade_id, &e.text) }
        None => { let r = enchant_row(stats)?; (&r.stat_ref, &r.trade_id, &r.text) }
    };
    let listed = cluster_types(data, size).into_iter().find(|t| t.stat_ref == *stat_ref);
    Some(listed.unwrap_or_else(|| ClusterPick { name: text.replacen(GRANT, "", 1), stat_ref: stat_ref.clone(), trade_id: trade_id.clone(), text: text.clone() }))
}

/// The searched type's name. Reads nothing: the title is in the window's first drawing.
pub fn type_name(edits: &Edits, preset: &str, stats: &[FilterOrGroup], own: ClusterSize) -> Option<String> {
    let row = enchant_row(stats)?;
    let size = picked_size(edits, preset, own);
    let lines: Vec<&str> = row.stat_ref.split('\n').map(|l| l.strip_prefix(GRANT).unwrap_or(l)).collect();
    let listed = size.types().iter().find(|t| !row.trade_id.is_empty() && *t.1 == lines[..]).map(|t| t.0.to_owned());
    let copied = || match edits.cluster.get(preset) { Some(o) => o.enchant.as_ref().is_some_and(|e| e.stat_ref == row.stat_ref), None => true };
    listed.or_else(|| (size == own && copied()).then(|| row.text.replacen(GRANT, "", 1)))
}

/// The type searched now.
pub fn current_type(data: &GameData, edits: &Edits, preset: &str, stats: &[FilterOrGroup], own: ClusterSize) -> Option<ClusterPick> {
    let row = enchant_row(stats)?;
    let size = picked_size(edits, preset, own);
    cluster_types(data, size).into_iter().find(|t| t.stat_ref == row.stat_ref)
        .or_else(|| own_type(data, edits, preset, stats, own).filter(|t| size == own && t.stat_ref == row.stat_ref))
}

impl super::Panel<'_> {
    /// Sets the search to a cluster jewel of `size` with this type's enchant.
    pub fn pick_cluster(&mut self, own_size: ClusterSize, size: ClusterSize, kind: &ClusterPick) {
        let (stats, filters) = (&mut *self.stats, &mut *self.filters);
        let own = self.edits.cluster.entry(self.preset).or_insert_with(|| Own {
            size: own_size, picked: own_size,
            base: (filters.search_exact.base_type.clone(), filters.search_exact.base_type_trade.clone()),
            relaxed: filters.search_relaxed.as_ref().map(|r| r.disabled),
            enchant: enchant_row(stats).map(|e| Enchant { trade_id: e.trade_id.clone(), stat_ref: e.stat_ref.clone(), text: e.text.clone(), sources: e.sources.clone(), disabled: e.disabled }),
            ticks: lone(stats).map(|s| (s.id, s.disabled)).collect(),
            spots: lone(stats).filter(|s| s.cluster_spot.is_some()).map(|s| (s.id, (s.cluster_spot, s.cluster_ring))).collect(),
            passives: lone(stats).find(|s| s.stat_ref == PASSIVES).and_then(|s| Some((s.roll.clone()?, s.text.clone()))),
            picker_off: filters.picker.as_ref().map(|p| p.disabled),
        });
        own.picked = size;
        let is_own = size == own.size && own.enchant.as_ref().is_some_and(|e| e.stat_ref == kind.stat_ref);

        if size == own.size {
            (filters.search_exact.base_type, filters.search_exact.base_type_trade) = own.base.clone();
        } else {
            let base = self.data.items_by_ref(Namespace::Item, size.base()).and_then(|l| Some(l.first()?.name.clone())).unwrap_or_else(|| size.base().into());
            // The English name when the copy searched in English, else the client's.
            filters.search_exact.base_type_trade = Some(if own.base.1.as_deref() == Some(own.size.base()) { size.base().into() } else { base.clone() });
            filters.search_exact.base_type = Some(base);
        }
        // A picked size is searched as that size, not as any cluster jewel.
        if let Some(r) = &mut filters.search_relaxed { r.disabled = !is_own || own.relaxed == Some(true) }

        if enchant_row(stats).is_none() {
            let mut row = StatFilter::new(vec![], GRANT, "", FilterTag::Type(ModifierType::Enchant));
            row.id = RowId(super::rows(stats).map(|r| r.id.0).max().unwrap_or(0) + 1_000_000);
            stats.insert(0, FilterOrGroup::Row(row));
        }
        if let Some(e) = lone_mut(stats).find(|s| s.stat_ref.starts_with(GRANT)) {
            let to = match own.enchant.clone().filter(|_| is_own) {
                Some(e) => e,
                None => Enchant { trade_id: kind.trade_id.clone(), stat_ref: kind.stat_ref.clone(), text: kind.text.clone(), sources: vec![], disabled: false },
            };
            (e.trade_id, e.stat_ref, e.text, e.sources, e.disabled) = (to.trade_id, to.stat_ref, to.text, to.sources, to.disabled);
        }

        // The copy's ticks back; else no notables (they belong to the old type) and,
        // on a Small jewel, no small passive effect.
        for s in lone_mut(stats).filter(|s| !s.stat_ref.starts_with(GRANT) && s.stat_ref != PASSIVES) {
            // A notable's place is the copied jewel's: shown only while that jewel is searched.
            if let Some(at) = own.spots.get(&s.id) { (s.cluster_spot, s.cluster_ring) = if is_own { *at } else { (None, None) } }
            if is_own {
                if let Some(was) = own.ticks.get(&s.id) { s.disabled = *was }
            } else if s.stat_ref.starts_with(NOTABLE) || (size == ClusterSize::Small && s.stat_ref.starts_with(EFFECT)) {
                s.disabled = true;
            }
        }
        // The notable picker lists the copied type's notables.
        if let Some(p) = filters.picker.as_mut().filter(|p| p.kind == PickerKind::Cluster) { p.disabled = !is_own || own.picker_off == Some(true) }

        // The copy's own count for its size; another size's whole range. Its value
        // stays the copy's, which the results ("Yours") read as the item's own.
        let row = lone_mut(stats).find(|s| s.stat_ref == PASSIVES && s.roll.is_some());
        if let (Some(row), Some((was, text))) = (row, &own.passives) && let Some(roll) = &mut row.roll {
            if size == own.size {
                (roll.min, roll.max, roll.default, roll.bounds) = (was.min, was.max, was.default, was.bounds);
                row.text = text.clone();
            } else {
                let r = size.passives();
                (roll.min, roll.max, roll.default, roll.bounds) = (Some(r.min), Some(r.max), r, Some(r));
                row.text = text.replacen('#', &format!("{}-{}", r.min, r.max), 1);
            }
        }
    }
}
