//! A row as a tooltip line: its colour, icon, section and tier.
use crate::filters::types::{FilterTag, Origin, StatFilter};
use woke_core::parser::modifiers::{ModifierMechanic as M, ModifierType as T};
use woke_core::parser::mods::Eldritch;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { Local, Pseudo, Enchant, Implicit, Explicit, Crafted, Fractured, Scourge, Foulborn, Vestigial, Desecrated, Cultivated }

pub const VAAL_ORB: &str = "Vaal Orb";
pub const CULTIVATION_ORB: &str = "Vaal Cultivation Orb";
/// Which of the two gave a line, whose picture stands beside it.
pub fn orb_of(kind: Kind, vaal: bool) -> Option<&'static str> {
    if vaal { Some(VAAL_ORB) } else { (kind == Kind::Cultivated).then_some(CULTIVATION_ORB) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Section { Property, Enchant, Implicit, Explicit }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Look {
    pub kind: Kind,
    /// Shown on hover.
    pub label: String,
    /// A picture before the text, from the app's images folder.
    pub icon: Option<&'static str>,
    /// A Vaal Orb gave it: its picture stands before the text.
    pub corrupted: bool,
}

fn icon(tag: FilterTag) -> Option<(&'static str, &'static str)> {
    let FilterTag::Mechanic(m) = tag else { return None };
    Some(match m {
        M::Shaper => ("influence-Shaper.png", "Shaper"),
        M::Elder => ("influence-Elder.png", "Elder"),
        M::Crusader => ("influence-Crusader.png", "Crusader"),
        M::Hunter => ("influence-Hunter.png", "Hunter"),
        M::Redeemer => ("influence-Redeemer.png", "Redeemer"),
        M::Warlord => ("influence-Warlord.png", "Warlord"),
        M::Delve => ("delve.png", "Delve"),
        M::Unveiled => ("veiled.png", "Veiled"),
        M::Incursion => ("incursion.png", "Incursion"),
        M::Infamous => ("mercenary.png", "Mercenary"),
        M::Essence => ("essence.png", "Essence"),
        _ => return None,
    })
}

fn has_source(f: &StatFilter, kind: T) -> bool {
    f.sources.iter().any(|s| s.modifier.info.kind == kind)
}

fn only_mechanic(f: &StatFilter) -> Option<M> {
    let [s] = &f.sources[..] else { return None };
    s.modifier.info.mechanic
}
/// A line a Vaal Orb gave: PoE 1's corruption implicits, PoE 2's enchantments.
pub fn from_vaal(f: &StatFilter) -> bool { f.origin.is_none() && only_mechanic(f) == Some(M::Corruption) }

pub fn look(f: &StatFilter) -> Look {
    let mut out = base_look(f);
    if let Some(tip) = f.tip.as_ref().filter(|t| !t.is_empty()) {
        out.label = tip.clone();
    }
    out
}

fn base_look(f: &StatFilter) -> Look {
    let is = |kind, label: &str| Look { kind, label: label.into(), icon: None, corrupted: false };
    if let Some(origin) = f.origin {
        let fractured = f.sources.len() == 1 && has_source(f, T::Fractured);
        return match origin {
            Origin::Rune => is(Kind::Enchant, "Rune or soul core modifier"),
            Origin::Desecrated if fractured => is(Kind::Fractured, "Fractured desecrated modifier"),
            Origin::Crafted if fractured => is(Kind::Fractured, "Fractured crafted modifier"),
            Origin::Desecrated => is(Kind::Desecrated, "Desecrated modifier"),
            Origin::Crafted => is(Kind::Crafted, "Crafted modifier"),
        };
    }
    if let Some((file, name)) = icon(f.tag) {
        return Look { icon: Some(file), ..is(Kind::Explicit, &format!("{name} modifier")) };
    }
    match f.tag {
        FilterTag::Property => is(Kind::Local, "Property"),
        // One mod's total looks like that mod.
        FilterTag::Type(T::Pseudo) if f.sources.len() > 1 => is(Kind::Pseudo, "Pseudo total"),
        FilterTag::Type(T::Pseudo) => match f.sources.first().map(|s| s.modifier.info.kind) {
            Some(T::Fractured) => is(Kind::Fractured, "Total, from a fractured modifier"),
            Some(T::Crafted) => is(Kind::Crafted, "Total, from a crafted modifier"),
            Some(T::Implicit) => Look { corrupted: from_vaal(f), ..is(Kind::Implicit, "Total, from an implicit") },
            Some(T::Enchant) => Look { corrupted: from_vaal(f), ..is(Kind::Enchant, "Total, from an enchantment") },
            _ => is(Kind::Explicit, "Total, from one modifier"),
        },
        FilterTag::Type(T::Enchant) if from_vaal(f) => Look { corrupted: true, ..is(Kind::Enchant, "Corruption enchantment") },
        FilterTag::Type(T::Enchant) => is(Kind::Enchant, "Enchant"),
        FilterTag::Type(T::Crafted) => is(Kind::Crafted, "Crafted modifier"),
        FilterTag::Type(T::Fractured) => is(Kind::Fractured, "Fractured modifier"),
        FilterTag::Type(T::Scourge) => is(Kind::Scourge, "Scourge modifier"),
        FilterTag::Type(T::Implicit) => is(Kind::Implicit, "Implicit"),
        FilterTag::Mechanic(M::Foulborn) => is(Kind::Foulborn, "Foulborn modifier"),
        FilterTag::Mechanic(M::Vestigial) => is(Kind::Vestigial, "Vestigial implicit"),
        FilterTag::Mechanic(M::Corruption) => Look { corrupted: true, ..is(Kind::Implicit, "Corruption implicit") },
        FilterTag::Mechanic(M::Synthesised) => is(Kind::Implicit, "Synthesised implicit"),
        FilterTag::Mechanic(M::Eldritch) => is(Kind::Implicit, "Eldritch implicit"),
        _ if has_source(f, T::Fractured) => is(Kind::Fractured, "Fractured modifier"),
        _ if has_source(f, T::Crafted) => is(Kind::Crafted, "Crafted modifier"),
        _ if only_mechanic(f) == Some(M::Cultivated) => is(Kind::Cultivated, "Vaal unique modifier"),
        _ => is(Kind::Explicit, "Explicit modifier"),
    }
}

pub fn section(f: &StatFilter) -> Section {
    match f.tag {
        FilterTag::Property => Section::Property,
        FilterTag::Type(T::Enchant) => Section::Enchant,
        FilterTag::Type(T::Implicit)
        | FilterTag::Mechanic(M::Corruption | M::Synthesised | M::Eldritch | M::Vestigial) => Section::Implicit,
        _ => Section::Explicit,
    }
}

/// "T2", a total's "T1/3", or a rank ("R3") where the mod has that instead; empty with neither.
pub fn tier(f: &StatFilter) -> String {
    if f.sources.is_empty() || f.tag == FilterTag::Property {
        return String::new();
    }
    let mut marks = Vec::new();
    for s in &f.sources {
        let info = &s.modifier.info;
        marks.push(match (info.tier, info.rank) {
            (Some(t), _) => ('T', t),
            (None, Some(r)) => ('R', r),
            _ => return String::new(),
        });
    }
    // Past three mods the best tier and a plus, so the column stays narrow.
    if marks.len() > 3 {
        let best = marks.iter().filter(|m| m.0 == 'T').map(|m| m.1).fold(f64::INFINITY, f64::min);
        return if best.is_finite() { format!("T{best}+") } else { format!("{}{}+", marks[0].0, marks[0].1) };
    }
    if marks.iter().all(|m| m.0 == 'T') {
        format!("T{}", marks.iter().map(|m| m.1.to_string()).collect::<Vec<_>>().join("/"))
    } else {
        marks.iter().map(|m| format!("{}{}", m.0, m.1)).collect::<Vec<_>>().join("/")
    }
}

/// "×3" on a total whose mods have no tiers to show.
pub fn mod_count(f: &StatFilter) -> String {
    let total = f.tag == FilterTag::Type(T::Pseudo) || f.in_total;
    if total && f.sources.len() > 1 { format!("\u{d7}{}", f.sources.len()) } else { String::new() }
}

/// Every mod behind the line is tier 1: gold.
pub fn is_top_tier(tier: &str) -> bool {
    tier.strip_prefix('T').is_some_and(|t| t.split('/').all(|n| n == "1"))
}

#[derive(Debug, Clone, PartialEq)]
pub struct EldritchMark { pub source: Eldritch, /** 1 Lesser to 6 Perfect. */ pub rank: u32, pub label: String }

pub fn eldritch_mark(f: &StatFilter) -> Option<EldritchMark> {
    let [s] = &f.sources[..] else { return None };
    let (source, rank) = (s.modifier.info.eldritch?, s.modifier.info.rank? as u32);
    let altar = if source == Eldritch::Exarch { "Searing Exarch" } else { "Eater of Worlds" };
    let tiers = ["Lesser", "Greater", "Grand", "Exceptional", "Exquisite", "Perfect"];
    let name = tiers.get((rank as usize).wrapping_sub(1)).map_or(format!("Rank {rank}"), |t| t.to_string());
    Some(EldritchMark { source, rank, label: format!("{name} {altar} implicit") })
}
