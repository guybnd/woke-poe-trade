//! The list under the tiles: which rows show, in what order, under which headings.
use super::kind::{Section, section};
use super::tiles::{self, Tiles};
use crate::filters::types::{Fold, FilterOrGroup, FilterTag, RowId, StatFilter};
use std::collections::HashSet;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::meta::ItemCategory as C;
use woke_core::parser::modifiers::ModifierType as T;
use woke_core::parser::mods::Generation;
use woke_core::GameData;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AffixSide { Prefix, Suffix, Both }

impl AffixSide {
    pub fn label(self) -> &'static str {
        match self { Self::Prefix => "Prefixes", Self::Suffix => "Suffixes", Self::Both => "Prefix and suffix" }
    }
}

fn first_id(f: &StatFilter) -> &str {
    f.trade_id.first().map_or("", String::as_str)
}
pub(crate) fn is_random(kind: T) -> bool {
    matches!(kind, T::Explicit | T::Fractured | T::Veiled | T::Crafted)
}

/// The open-affix search row ("1 Empty Suffix").
pub fn is_empty_row(f: &StatFilter) -> bool {
    first_id(f) == "item.has_empty_modifier"
}
/// PoE 2's sockets row: the Sockets box beside the item level stands for it.
pub fn is_socket_box(f: &StatFilter) -> bool {
    first_id(f) == "item.rune_sockets"
}

/// A PoE 2 tablet's uses left: a box too.
pub fn is_uses_box(f: &StatFilter) -> bool {
    f.roll.is_some() && (f.stat_ref.ends_with("\n# uses remaining") || f.stat_ref.ends_with("\n# use remaining"))
}
/// A row a header box stands for: not in the list of mods.
pub fn is_header_box(f: &StatFilter) -> bool {
    is_socket_box(f) || is_uses_box(f)
}

/// The side of the item mods a row reads; `None` for one with no prefix or suffix behind it.
pub fn side_of(f: &StatFilter) -> Option<AffixSide> {
    if is_empty_row(f) {
        return match f.option {
            Some(1.) => Some(AffixSide::Prefix),
            Some(2.) => Some(AffixSide::Suffix),
            _ => None,
        };
    }
    if f.tag == FilterTag::Property || first_id(f).starts_with("item.") { return None }
    let has = |g| f.sources.iter().any(|s| is_random(s.modifier.info.kind) && s.modifier.info.generation == Some(g));
    match (has(Generation::Prefix), has(Generation::Suffix)) {
        (true, true) => Some(AffixSide::Both),
        (true, false) => Some(AffixSide::Prefix),
        (false, true) => Some(AffixSide::Suffix),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SideSlots { pub used: usize, pub max: usize, /** Open to search for. */ pub open: usize }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AffixSlots { pub prefix: SideSlots, pub suffix: SideSlots }

/// A rare's prefix and suffix slots; `None` when the item has no sides to count
/// or a mod's side can't be told.
pub fn affix_slots(data: &GameData, item: &ParsedItem) -> Option<AffixSlots> {
    if item.rarity != Some(ItemRarity::Rare) { return None }
    if matches!(
        item.category,
        Some(C::Map | C::ClusterJewel | C::HeistBlueprint | C::HeistContract | C::ExpeditionLogbook | C::Invitation
            | C::Sentinel | C::Chart | C::Idol | C::Graft | C::Viscera | C::MercenaryWarrant | C::MemoryLine
            | C::SanctumRelic | C::Voidstone)
    ) { return None }
    let mods: Vec<_> = item.new_mods.iter().map(|m| &m.info).filter(|i| is_random(i.kind)).collect();
    if mods.iter().any(|i| i.generation.is_none()) { return None }
    // "TowerAugment" is PoE 2's own name for a tablet.
    let two = item.category.as_ref().is_some_and(|c| matches!(c, C::Jewel | C::AbyssJewel) || c.as_str() == "TowerAugment");
    let max = if two { 2 } else { 3 };
    let slots = |side| {
        let used = mods.iter().filter(|i| i.generation == Some(side)).count();
        let crafted = if data.is_poe2() { 0 } else { mods.iter().filter(|i| i.generation == Some(side) && i.kind == T::Crafted).count() };
        // A corrupted item can hold more than it rolls with: 3/3, never 3/2.
        SideSlots { used, max: max.max(used), open: (max + crafted).saturating_sub(used) }
    };
    Some(AffixSlots { prefix: slots(Generation::Prefix), suffix: slots(Generation::Suffix) })
}

/// Shown as a chip beside the tiles instead of a row.
pub fn is_chip(f: &StatFilter) -> bool {
    matches!(f.fold, Some(Fold::Rune | Fold::Skill)) || matches!(first_id(f), "item.rune_sockets" | "item.gem_sockets")
}

#[derive(Debug, Clone, PartialEq)]
pub enum Line {
    /// The gold line between properties, enchants, implicits and the rest.
    Separator,
    Heading {
        side: AffixSide,
        slots: Option<SideSlots>,
        /// The side's open-affix row, which the heading's chip ticks (its place in the preset's rows).
        empty: Option<usize>,
    },
    /// A row by its place in the preset's rows; `faded` for one kept out of the way.
    Row { at: usize, faded: bool },
}

#[derive(Debug, Clone, Default)]
pub struct Layout {
    pub tiles: Option<Tiles>,
    /// Rows shown as chips.
    pub chips: Vec<usize>,
    pub lines: Vec<Line>,
    /// The rows among them that lie under the total they belong to.
    pub nested: HashSet<usize>,
    /// "+N hidden".
    pub hidden: usize,
    /// "Mods N of M".
    pub ticked: usize,
    pub counted: usize,
}

/// What the panel knows about its rows that the rows don't say.
#[derive(Debug, Clone, Default)]
pub struct Shown {
    pub hidden_too: bool,
    /// Whether each lookup (Mageblood, an item picker) is on: they count as rows.
    pub lookups: Vec<bool>,
    /// The item has a picker: with no other row it counts as one, picks or not.
    pub picker: bool,
    /// Tiles in the order they were clicked.
    pub picked: Vec<RowId>,
    /// Totals that are open, each with the rows of its mods.
    pub opened: Vec<(RowId, Vec<RowId>)>,
}

/// A mod, not one of the item's own numbers, a rune or a granted skill.
fn is_mod(s: &FilterOrGroup) -> bool {
    match s { FilterOrGroup::Row(f) => f.fold.is_none() && f.tag != FilterTag::Property, _ => true }
}
fn is_ticked(s: &FilterOrGroup) -> bool {
    !s.head().disabled
}

pub fn layout(data: &GameData, item: &ParsedItem, stats: &[FilterOrGroup], shown: &Shown) -> Layout {
    let tiles = tiles::build(data, item, stats);
    let picks: HashSet<usize> = tiles.iter().flat_map(Tiles::cells).filter_map(|c| c.row).collect();
    let owned = |i: usize, f: &StatFilter| picks.contains(&i) && tiles::is_header_row(f);
    let at_top = |i: usize| matches!(&stats[i], FilterOrGroup::Row(f) if owned(i, f) || is_chip(f));
    // A ticked one is searched, so it stays in sight.
    let kept_away = |i: usize| !is_ticked(&stats[i]) && match &stats[i] {
        FilterOrGroup::Row(f) => !owned(i, f) && f.hidden.is_some(),
        FilterOrGroup::Group(g) => g.meta.hidden.is_some(),
    };
    let listed: Vec<usize> = (0..stats.len())
        .filter(|&i| !matches!(&stats[i], FilterOrGroup::Row(f) if (is_empty_row(f) && f.disabled) || is_header_box(f) || f.room_strip))
        .collect();
    let counted: Vec<usize> = listed.iter().copied()
        .filter(|&i| (shown.hidden_too || !kept_away(i)) && (is_ticked(&stats[i]) || !at_top(i)))
        .collect();

    // In a tooltip's order.
    let mut rows: Vec<(usize, Section)> = listed.iter().copied()
        .filter(|&i| shown.hidden_too || !kept_away(i))
        .map(|i| (i, section(stats[i].head())))
        .collect();
    rows.retain(|&(i, _)| is_ticked(&stats[i]) || !at_top(i));
    let turn = |i: usize| match &stats[i] {
        FilterOrGroup::Row(f) if owned(i, f) => shown.picked.iter().position(|p| *p == f.id).map_or(0, |n| n + 1),
        _ => 0,
    };
    rows.sort_by_key(|&(i, s)| (!at_top(i), s, turn(i), i));

    // An open total has its mods right under it, whatever their own places would be.
    let at = |id: &RowId| rows.iter().map(|r| r.0).find(|&i| stats[i].head().id == *id);
    let under: Vec<(usize, Vec<usize>)> = shown.opened.iter().filter_map(|(total, mods)| Some((at(total)?, mods.iter().filter_map(at).collect()))).collect();
    let nested: HashSet<usize> = under.iter().flat_map(|u| &u.1).copied().collect();
    rows.retain(|r| !nested.contains(&r.0));

    let slots = affix_slots(data, item);
    let side = |i: usize| match &stats[i] { FilterOrGroup::Row(f) => side_of(f), _ => None };
    if slots.is_some() { rows = by_side(rows, |&(i, _)| side(i), |&(i, _)| matches!(&stats[i], FilterOrGroup::Row(f) if is_empty_row(f))) }

    let mut lines = match slots {
        None => plain_lines(&rows, |i| kept_away(i)),
        Some(slots) => headed_lines(&rows, side, |i| kept_away(i), |i| is_mod(&stats[i]), |side| {
            let empty = stats.iter().position(|s| matches!(s, FilterOrGroup::Row(f) if is_empty_row(f) && side_of(f) == Some(side)));
            let slots = match side { AffixSide::Prefix => Some(slots.prefix), AffixSide::Suffix => Some(slots.suffix), _ => None };
            Line::Heading { side, slots, empty }
        }),
    };
    for (total, mods) in under {
        let Some(k) = lines.iter().position(|l| matches!(l, Line::Row { at, .. } if *at == total)) else { continue };
        lines.splice(k + 1..k + 1, mods.into_iter().map(|at| Line::Row { at, faded: kept_away(at) }));
    }
    Layout {
        nested,
        chips: listed.iter().copied().filter(|&i| matches!(&stats[i], FilterOrGroup::Row(f) if is_chip(f))).collect(),
        hidden: listed.iter().filter(|&&i| kept_away(i)).count(),
        ticked: counted.iter().filter(|&&i| is_ticked(&stats[i])).count() + shown.lookups.iter().filter(|on| **on).count(),
        counted: match counted.len() + shown.lookups.len() { 0 => shown.picker as usize, n => n },
        tiles,
        lines,
    }
}

/// The side rows together, where the first of them was: prefixes, suffixes, then
/// both, each side's open-affix row last.
fn by_side<R: Copy>(rows: Vec<R>, side: impl Fn(&R) -> Option<AffixSide>, empty: impl Fn(&R) -> bool) -> Vec<R> {
    let Some(at) = rows.iter().position(|r| side(r).is_some()) else { return rows };
    let mut sided: Vec<R> = rows.iter().copied().filter(|r| side(r).is_some()).collect();
    sided.sort_by_key(|r| (side(r), empty(r)));
    let mut out: Vec<R> = rows.into_iter().filter(|r| side(r).is_none()).collect();
    out.splice(at..at, sided);
    out
}

/// Whether a separator goes above each row.
fn breaks(rows: &[(usize, Section)]) -> impl Fn(usize) -> bool + '_ {
    |k| k > 0 && rows[k].1 != rows[k - 1].1
}

fn plain_lines(rows: &[(usize, Section)], faded: impl Fn(usize) -> bool) -> Vec<Line> {
    let new_section = breaks(rows);
    let mut out = Vec::new();
    for (k, &(at, _)) in rows.iter().enumerate() {
        if new_section(k) { out.push(Line::Separator) }
        out.push(Line::Row { at, faded: faded(at) });
    }
    out
}

/// Prefixes and Suffixes always get a heading, "both" only with rows. A heading goes
/// before its first row, or where its rows would be when it has none.
fn headed_lines(
    rows: &[(usize, Section)],
    side: impl Fn(usize) -> Option<AffixSide>,
    faded: impl Fn(usize) -> bool,
    is_mod: impl Fn(usize) -> bool,
    heading: impl Fn(AffixSide) -> Line,
) -> Vec<Line> {
    const SIDES: [AffixSide; 3] = [AffixSide::Prefix, AffixSide::Suffix, AffixSide::Both];
    let new_section = breaks(rows);
    let mut out: Vec<Line> = Vec::new();
    // Headings placed so far.
    let mut done = 0;
    let mut head_up_to = |out: &mut Vec<Line>, last: usize, separator: bool| {
        for r in done..=last {
            if r != last && SIDES[r] == AffixSide::Both { continue }
            // Only the first of headings in a row takes the line above it.
            if separator && !matches!(out.last(), Some(Line::Heading { .. })) { out.push(Line::Separator) }
            out.push(heading(SIDES[r]));
        }
        done = done.max(last + 1);
        done
    };
    let mut placed = 0;
    let mut current: Option<usize> = None;
    for (k, &(at, _)) in rows.iter().enumerate() {
        let rank = side(at).map(|s| s as usize);
        match rank {
            Some(r) if rank != current => { placed = head_up_to(&mut out, r, new_section(k)); current = rank }
            None if current.is_some() && placed < 2 => placed = head_up_to(&mut out, 1, new_section(k)),
            _ => {}
        }
        if new_section(k) && !matches!(out.last(), Some(Line::Heading { .. })) { out.push(Line::Separator) }
        out.push(Line::Row { at, faded: faded(at) });
    }
    if placed < 2 {
        // After the last mod, before the item's own numbers and runes.
        let mods = out.iter().rposition(|l| match l { Line::Row { at, .. } => is_mod(*at), Line::Heading { .. } => true, _ => false });
        let tail = out.split_off(mods.map_or(0, |m| m + 1));
        head_up_to(&mut out, 1, false);
        out.extend(tail);
    }
    out
}
