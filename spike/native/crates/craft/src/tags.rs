//! The game's own tags of a modifier ("Resistance", "Energy Shield"), as a price check asks the lists for one.
use crate::catalysts::Types;
use crate::harvest::Counts;
use crate::pool::CraftMod;

/// Whether a modifier has it: by the mod files, and what those don't tell by its words.
pub fn has(tag: &str, text: &str, m: Option<&CraftMod>, counts: &Counts, types: &Types) -> bool {
    let own = tag.to_lowercase();
    if let Some(m) = m && counts.knows(&own.replace(' ', "_")) { return counts.is(m, &own.replace(' ', "_")) }
    let text = text.to_lowercase();
    let is = |word: &str| m.map_or_else(|| text.contains(&word.to_lowercase()), |m| types.of(m, word));
    const DEFENCES: &str = "Armour, Evasion and Energy Shield";
    match tag {
        "Life" | "Mana" | "Attribute" | "Fire" | "Cold" | "Lightning" | "Chaos" | "Physical" | "Attack" | "Caster" | "Speed" | "Minion" => is(tag),
        "Defences" => m.map_or_else(|| ["armour", "evasion", "energy shield"].iter().any(|w| text.contains(w)), |m| types.of(m, DEFENCES)),
        "Elemental" => ["Fire", "Cold", "Lightning"].into_iter().any(is) || text.contains("elemental"),
        "Ailment" => ["ailment", "ignite", "shock", "chill", "freeze", "bleed", "poison"].iter().any(|w| text.contains(w)),
        _ => text.contains(&own),
    }
}
