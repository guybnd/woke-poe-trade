//! Times and short names as the card and the timer write them.
use crate::route::Kind;

/// "1:12:04", "14:31".
pub fn clock(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    let (h, m, s) = (s / 3600, s % 3600 / 60, s % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}
/// "+1:05" behind, "−0:42" ahead.
pub fn delta(ms: i64) -> String { format!("{}{}", if ms < 0 { "−" } else { "+" }, clock(ms.abs())) }
/// "42m", "3h 05m".
pub fn duration(ms: i64) -> String {
    let m = (ms.max(0) + 30_000) / 60_000;
    if m < 60 { format!("{m}m") } else { format!("{}h {:02}m", m / 60, m % 60) }
}
/// "+3", "−2", "±0".
pub fn gap(n: i64) -> String { format!("{}{}", match n { 1.. => "+", 0 => "±", _ => "−" }, n.abs()) }

/// The sign before each kind of route word, in the word's own colour. Zones, towns and plain text stay bare.
pub fn kind_icon(k: Kind) -> Option<&'static str> {
    Some(match k {
        Kind::Kill => "fas fa-skull",
        Kind::Waypoint => "fas fa-dharmachakra",
        Kind::Portal => "fas fa-dot-circle",
        Kind::Trial => "fas fa-star",
        Kind::Quest => "fas fa-scroll",
        Kind::Item => "fas fa-key",
        Kind::Craft => "fas fa-hammer",
        _ => return None,
    })
}

const SHORT: [(&str, &str); 27] = [
    ("Damage over Time", "DoT"), ("Accuracy", "Acc"), ("Ailment, Stun and Curse", "Ailment"), ("Attributes", "Attr"), ("All Attributes", "Attr"),
    ("All Resistances", "All res"), ("Double Resistances", "Dbl res"), ("Elemental Resistances", "Ele res"), ("Attack, Cast", "Speed"), ("Attack and Cast", "Speed"),
    ("Elemental Damage with Attacks", "Ele atk"), ("Life and Mana Regeneration", "Regen"), ("Life and Mana", "Life"), ("Mana Regen", "Mana regen"),
    ("Movement Speed", "MS"), ("Flask Duration", "Flask"), ("Physical Damage", "Phys"), ("Lightning Damage", "Light"), ("Spell Damage", "Spell"),
    ("Traps and Mines", "Traps"), ("Vaal Skill", "Vaal"), ("Socket Colours", "Colours"), ("Socket Links", "Links"), ("Socket Numbers", "Sockets"),
    ("Trigger a Socketed Spell", "Trigger"), ("Minions", "Minion"), ("Defences", "Def"),
];
/// "Damage over Time - Rank 1" is "DoT 1".
fn short_recipe(name: &str) -> String {
    let (base, rank) = name.rsplit_once(" - Rank ").filter(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).map_or((name, None), |(b, n)| (b, Some(n)));
    let short = SHORT.iter().find(|(long, _)| base.starts_with(long)).map(|s| s.1).or_else(|| {
        // "Fire Damage" is "Fire".
        base.split_once(" Damage").map(|s| s.0).filter(|w| !w.is_empty() && w.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
    }).unwrap_or(base);
    rank.map_or_else(|| short.into(), |r| format!("{short} {r}"))
}
/// "DoT 1 · Fire 2": the chip's words, after a hammer.
pub fn craft_names(recipes: &[String]) -> String { recipes.iter().map(|r| short_recipe(r)).collect::<Vec<_>>().join(" · ") }
/// Its full names, for the hover.
pub fn craft_title(recipes: &[String]) -> String { recipes.iter().map(|r| format!("Crafting recipe: {r}")).collect::<Vec<_>>().join("\n") }
/// For plain text: "⚒ DoT 1".
pub fn craft_chip(recipes: &[String]) -> String { if recipes.is_empty() { String::new() } else { format!("⚒ {}", craft_names(recipes)) } }
