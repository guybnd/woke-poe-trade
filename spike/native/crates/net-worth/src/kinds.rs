//! Uniques poe.ninja prices by one of their mods, and PoE 1's Wombgifts by
//! their level: each kind is its own thing in your stash. Ported from
//! shared/unique-mod-variant.ts and shared/price-row.ts.
use crate::item::Item;
use woke_net::prices::lookup::{FORBIDDEN_JEWELS, GRAND_SPECTRUM, MAGEBLOOD, SCREAMS, flasks_variant, forbidden_query, grand_spectrum_kind, shrine_belt_query, wombgift_level};

pub const WOMBGIFTS: [&str; 4] = ["Mysterious Wombgift", "Lavish Wombgift", "Provisioning Wombgift", "Ancient Wombgift"];
/// What poe.ninja lists them at.
pub const LEVELS: [f64; 4] = [40., 68., 75., 84.];

/// Without "Foulborn ".
pub fn plain(name: &str) -> &str { name.strip_prefix("Foulborn ").unwrap_or(name) }
/// Every row of it names the mod: unread, it has no price.
pub fn only_by_mod(name: &str) -> bool { name == MAGEBLOOD || name == GRAND_SPECTRUM }

/// "5 Flasks", "Endurance": the start of its row's variant.
pub fn mod_variant(unique: &str, lines: &[&str]) -> Option<String> {
    match unique {
        MAGEBLOOD => lines.iter().find_map(|l| {
            let rest = l.strip_prefix("Leftmost ")?;
            let end = rest.find(|c: char| !c.is_ascii_digit()).filter(|n| *n > 0)?;
            let after = rest[end..].strip_prefix(" Magic Utility Flask")?;
            after.strip_prefix('s').unwrap_or(after).starts_with(" constantly appl").then(|| rest[..end].parse().ok())?
        }).map(flasks_variant),
        GRAND_SPECTRUM => grand_spectrum_kind(lines).map(String::from),
        _ => None,
    }
}
/// The level poe.ninja lists a PoE 1 Wombgift at.
pub fn gift_level(i: &Item, poe2: bool) -> Option<String> { if poe2 { None } else { wombgift_level(&i.type_line, i.ilvl.filter(|l| *l != 0.)?) } }

/// Which kind it is ("5 Flasks", "Unnatural Strength", "Level 75+").
pub fn of(i: &Item, poe2: bool) -> Option<String> {
    if !i.is_unique() { return gift_level(i, poe2).map(|l| format!("Level {l}+")) }
    if i.mods.is_empty() { return None }
    let (name, lines) = (plain(i.unique_name()), i.lines());
    mod_variant(name, &lines).or_else(|| Some(forbidden_query(name, &lines)?.name)).or_else(|| shrine_belt_query(name, &lines)?.variant)
}

/// The key of one of these without its kind: how reads before 23 December 2026
/// kept every kind, and how one whose mod is unread still is. None: the key of anything else.
pub fn kindless(key: &str) -> Option<&str> {
    let (head, tail) = key.split_once('|').map_or((key, None), |(h, t)| (h, Some(t)));
    if tail == Some("") { return None }
    let base = |n: &str| plain(head).strip_prefix(n).and_then(|r| r.strip_prefix(' ')).is_some_and(|b| !b.is_empty());
    (is_wombgift(head) || [MAGEBLOOD, GRAND_SPECTRUM, SCREAMS].into_iter().chain(FORBIDDEN_JEWELS).any(base)).then_some(head)
}
pub fn is_wombgift(key: &str) -> bool { WOMBGIFTS.contains(&key) }
/// "Mageblood (5 Flasks)" as the unique's own name.
pub fn without(label: &str) -> &str {
    let Some((name, _)) = label.split_once(" (").filter(|(_, k)| k.len() > 1 && k.ends_with(')')) else { return label };
    let known = is_wombgift(name) || [MAGEBLOOD, GRAND_SPECTRUM, SCREAMS].into_iter().chain(FORBIDDEN_JEWELS).any(|n| plain(name) == n);
    if known { name } else { label }
}
