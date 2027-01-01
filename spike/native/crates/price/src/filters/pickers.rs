//! Item pickers: items whose worth is in which of a short, known list they
//! rolled get a picker in place of those rows (TypeScript's pickers.ts).
//!
//! A pick is a key: the trade filters it searches, "<id>" or "<id>#<option>",
//! joined with "+" for a mod with several lines.

use super::types::*;
use woke_core::data::Stat;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::modifiers::{ModifierMechanic, ModifierType};
use woke_core::parser::mods::ParsedModifier;
use woke_core::parser::stats::ParsedStat;

pub(super) const SPLIT_REFS: [&str; 9] = [
    "+# to Strength", "+# to Dexterity", "+# to Intelligence", "+# to maximum Life", "+# to maximum Mana",
    "+# to maximum Energy Shield", "+# to Accuracy Rating", "+# to Armour", "+# to Evasion Rating",
];
pub(super) const PRISM_REF: &str = "# to Level of all # Skills";

/// The text between two parts of the line, when there is some.
pub(super) fn between<'t>(text: &'t str, start: &str, end: &str) -> Option<&'t str> {
    text.strip_prefix(start)?.strip_suffix(end).filter(|t| !t.is_empty())
}
pub(super) fn is_ring(ref_: &str) -> bool {
    between(ref_, "Only affects Passives in ", " Ring").is_some()
}
pub(super) fn is_keystone(ref_: &str) -> bool {
    let rest = ["Passives in Radius of ", "Passive Skills in Radius of "].iter().find_map(|p| ref_.strip_prefix(p));
    rest.and_then(|r| r.find(" can be Allocated\nwithout being connected to your tree")).is_some_and(|at| at > 0)
}
pub(super) fn is_affinity(ref_: &str) -> bool {
    ["Lesser", "Moderate", "Greater"].iter().any(|t| between(ref_, &format!("Grants {t} "), " Affinity").is_some())
}
fn is_forbidden(ref_: &str) -> bool {
    ["Flame", "Flesh"].iter().any(|n| {
        between(ref_, "Allocates ", &format!(" if you have the matching modifier on Forbidden {n}")).is_some()
    })
}
pub(super) fn is_start(ref_: &str) -> bool {
    between(ref_, "Can Allocate Passive Skills from the ", "'s starting point").is_some()
}

impl PickerKind {
    /// The most picks at once.
    pub fn max(self) -> usize {
        match self {
            PickerKind::Megalo | PickerKind::Cluster => 12,
            PickerKind::Pale => 3,
            PickerKind::Grip | PickerKind::Lich | PickerKind::Cane => 4,
            PickerKind::Split => 2,
            _ => 1,
        }
    }
    /// At least N of the picks, not all of them.
    pub fn counts(self) -> bool {
        self == PickerKind::Cluster
    }
    /// "2 of these 3" can be asked: several picks, each of one line. The count would take each line of a whole mod for a pick.
    pub fn takes_count(self) -> bool {
        self.max() > 1 && !self.is_mods()
    }
    /// Copies come with two or three of them: the trade site's count that tells these apart.
    pub fn three_id(self, poe2: bool) -> Option<&'static str> {
        match self {
            PickerKind::Pale => Some("pseudo.pseudo_number_of_affix_mods"),
            // Its notables are enchants there.
            PickerKind::Megalo if poe2 => Some("pseudo.pseudo_number_of_enchant_mods"),
            _ => None,
        }
    }
    /// Its picks are whole mods of the game's, drawn as the item's other mods are.
    pub fn is_mods(self) -> bool {
        matches!(self, PickerKind::Grip | PickerKind::Lich | PickerKind::Cane)
    }
    /// The lines the picker stands in for. `rolled`: not one of the unique's fixed lines.
    fn takes(self, ref_: &str, rolled: bool) -> bool {
        match self {
            PickerKind::Ring => is_ring(ref_),
            PickerKind::Radius => ref_ == "Upgrades Radius to #",
            PickerKind::Keystone => is_keystone(ref_),
            PickerKind::Forbidden => is_forbidden(ref_),
            PickerKind::Megalo => ref_.starts_with("1 Added Passive Skill is ") || ref_ == "Allocates #",
            // The jewel's own notables stay rows; the box offers the others.
            PickerKind::Cluster => false,
            PickerKind::Pale => is_affinity(ref_),
            PickerKind::Grip | PickerKind::Lich | PickerKind::Cane => rolled,
            PickerKind::Prism => ref_ == PRISM_REF,
            PickerKind::Auls => ref_.ends_with(" has no Reservation"),
            PickerKind::Split => SPLIT_REFS.contains(&ref_) || is_start(ref_),
            PickerKind::Imbued => ref_.starts_with("Supported by Level 1 "),
        }
    }
}

pub fn picker_of(item: &ParsedItem, poe2: bool) -> Option<PickerKind> {
    let has = |test: fn(&str) -> bool| item.stats_by_type.iter().any(|c| test(&c.stat.ref_));
    if has(is_ring) {
        return Some(PickerKind::Ring);
    }
    if poe2 && has(|r| r == "Upgrades Radius to #") {
        return Some(PickerKind::Radius);
    }
    if has(is_keystone) {
        return Some(PickerKind::Keystone);
    }
    let kind = match (item.info.ref_name.as_str(), poe2) {
        ("Forbidden Flame" | "Forbidden Flesh", false) => PickerKind::Forbidden,
        ("Megalomaniac", _) => PickerKind::Megalo,
        ("Large Cluster Jewel" | "Medium Cluster Jewel", false) if item.rarity != Some(ItemRarity::Unique) => {
            PickerKind::Cluster
        }
        ("Pale Sovereign's Demand", true) => PickerKind::Pale,
        ("Grip of Kulemak", true) => PickerKind::Grip,
        ("The Unborn Lich", true) => PickerKind::Lich,
        ("Cane of Kulemak", false) => PickerKind::Cane,
        ("Prism of Belief", true) => PickerKind::Prism,
        ("Aul's Uprising", false) => PickerKind::Auls,
        ("Split Personality", _) => PickerKind::Split,
        _ if !poe2 && item.imbued_gem => PickerKind::Imbued,
        _ => return None,
    };
    Some(kind)
}

/// The id a stat is searched by.
pub(super) fn stat_id(kind: PickerKind, stat: &Stat) -> Option<&str> {
    let ids = ["explicit", "enchant", "imbued", "pseudo", "implicit", "skill"];
    let id = ids.iter().find_map(|k| stat.trade.ids.get(k)?.first())?;
    // PoE 2 lists a Megalomaniac's notables as enchants, not explicits.
    Some(match id.as_str() {
        "explicit.stat_2954116742" if kind == PickerKind::Megalo => "enchant.stat_2954116742",
        // Armour, Evasion Rating and Critical Hit Chance have a local id first, which is only
        // on armour and weapons themselves. The Grip is a ring: its lines are the global ones.
        "explicit.stat_1062208444" if kind == PickerKind::Grip => "explicit.stat_2866361420",
        "explicit.stat_124859000" if kind == PickerKind::Grip => "explicit.stat_2106365538",
        "explicit.stat_2375316951" if kind == PickerKind::Grip => "explicit.stat_587431675",
        id => id,
    })
}

/// A stat line's trade filter, with the option its line names.
pub(super) fn stat_key(kind: PickerKind, stat: &Stat, option: Option<f64>) -> Option<String> {
    let id = stat_id(kind, stat)?;
    Some(match option.filter(|_| stat.trade.option == Some(true)) {
        Some(option) => format!("{id}#{option}"),
        None => id.to_owned(),
    })
}

/// "<id>#<option>+<id>": each filter's id and option.
pub fn key_filters(key: &str) -> Vec<(String, Option<f64>)> {
    let part = |part: &str| match part.rsplit_once('#') {
        Some((id, option)) if !id.is_empty() => (id.to_owned(), Some(woke_core::js::number(option))),
        _ => (part.to_owned(), None),
    };
    key.split('+').filter(|p| !p.is_empty()).map(part).collect()
}

/// Not one of a unique's fixed lines; without a list of those, a prefix or suffix.
fn is_rolled(item: &ParsedItem, ref_: &str, affix: bool) -> bool {
    match item.info.unique.as_ref().and_then(|u| u.fixed_stats.as_ref()) {
        Some(fixed) => !fixed.iter().any(|f| f == ref_),
        None => affix,
    }
}

/// What the item itself rolled for a pick: each line's trade id and number. None for a mod it doesn't have.
pub fn own_rolls(item: &ParsedItem, kind: PickerKind, key: &str) -> Vec<(String, f64)> {
    let read = |m: &std::sync::Arc<woke_core::parser::mods::ParsedModifier>| {
        let mut all: Vec<(String, f64)> = m.stats.iter().filter_map(|s| Some((stat_id(kind, &s.stat)?.to_owned(), s.roll.as_ref()?.value))).collect();
        all.sort_by(|a, b| a.0.cmp(&b.0));
        let wanted: Vec<String> = key_filters(key).into_iter().map(|(id, _)| id).collect();
        (!all.is_empty() && all.iter().all(|(id, _)| wanted.contains(id))).then_some(all)
    };
    item.new_mods.iter().filter(|m| m.info.kind != ModifierType::Implicit).find_map(read).unwrap_or_default()
}

/// Whether the picker stands in for a line of one of the item's mods.
fn takes_line(item: &ParsedItem, kind: PickerKind, m: &ParsedModifier, s: &ParsedStat) -> bool {
    let affix = m.info.generation.is_some() || m.info.mechanic == Some(ModifierMechanic::Unveiled);
    m.info.kind != ModifierType::Implicit && kind.takes(&s.stat.ref_, is_rolled(item, &s.stat.ref_, affix))
}
/// The pick one of the item's mods is.
fn own_pick(item: &ParsedItem, kind: PickerKind, m: &ParsedModifier) -> Option<String> {
    let mine = m.stats.iter().filter(|s| takes_line(item, kind, m, s));
    let mut keys: Vec<String> = mine
        .filter_map(|s| stat_key(kind, &s.stat, s.translation.value.or(s.roll.as_ref().map(|r| r.value))))
        .collect();
    keys.sort();
    Some(keys.join("+")).filter(|k| !k.is_empty())
}
/// The pick a line of the item says, where the picker stands in for it.
pub fn pick_of_line(item: &ParsedItem, kind: PickerKind, m: &ParsedModifier, s: &ParsedStat) -> Option<String> {
    if takes_line(item, kind, m, s) { own_pick(item, kind, m) } else { None }
}

/// The item's own picks: one per mod the picker stands in for.
fn item_picks(item: &ParsedItem, kind: PickerKind) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for key in item.new_mods.iter().filter_map(|m| own_pick(item, kind, m)) {
        if !out.contains(&key) {
            out.push(key);
        }
    }
    out.truncate(kind.max());
    out
}

fn open_picker(item: &ParsedItem, kind: PickerKind, poe2: bool) -> PickerFilter {
    let picks = item_picks(item, kind);
    let (megalo, own) = (kind == PickerKind::Megalo, picks.len().clamp(2, 3) as u32);
    // "+3 to Level of all Shadow Extraction Skills": at least that level.
    let prism_level = || {
        let mut stats = item.new_mods.iter().flat_map(|m| &m.stats);
        stats.find(|s| s.stat.ref_ == PRISM_REF)?.roll.as_ref().map(|r| r.value)
    };
    // One with three costs several times one with two, and hardly any other has the same three:
    // it starts as any with three, its own there to select.
    let three = kind == PickerKind::Pale && picks.len() == 3;
    PickerFilter {
        kind,
        three: kind.three_id(poe2).map(|_| three),
        off: if three { picks.clone() } else { Vec::new() },
        must: if megalo { picks.clone() } else { Vec::new() },
        picks,
        // A PoE 2 Megalomaniac can come with only two notables: more to pick from don't ask for a third.
        need: if kind.counts() { Some(1) } else { (megalo && poe2).then_some(own) },
        num: (kind == PickerKind::Prism).then(|| (prism_level(), None)),
        class: None,
        ranges: Vec::new(),
        disabled: false,
    }
}

/// The picker takes its rows' place.
pub fn use_picker(item: &ParsedItem, filters: &mut ItemFilters, stats: &mut Vec<FilterOrGroup>, poe2: bool) {
    let Some(kind) = picker_of(item, poe2) else { return };
    filters.picker = Some(open_picker(item, kind, poe2));
    stats.retain(|s| {
        let FilterOrGroup::Row(row) = s else { return true };
        let stays = row.tag == FilterTag::Property
            || row.is_kind(ModifierType::Pseudo)
            || row.is_kind(ModifierType::Implicit);
        let affix = matches!(row.tag, FilterTag::Variant | FilterTag::Mechanic(ModifierMechanic::Unveiled));
        stays || !kind.takes(&row.stat_ref, is_rolled(item, &row.stat_ref, affix))
    });
}
