//! Uniques whose price depends on a roll hidden until identified, so poe.ninja's
//! one price for them misleads. PoE 1's come from Path of Building's data
//! (scripts/gen-variable-uniques.mjs), with the base trade searches need beside
//! the name; empty where the unique comes on several.

pub const POE1: [(&str, &str); 68] = [
    ("Atziri's Splendour", "Sacrificial Garb"),
    ("Aul's Uprising", "Onyx Amulet"),
    ("Beauty", "Vaal Aspect"),
    ("Bitterbind Point", "Titanium Spirit Shield"),
    ("Bound By Destiny", "Prismatic Jewel"),
    ("Brutal Restraint", "Timeless Jewel"),
    ("Bubonic Trail", "Murder Boots"),
    ("Cinderswallow Urn", "Silver Flask"),
    ("Circle of Ambition", "Prismatic Ring"),
    ("Circle of Anguish", "Ruby Ring"),
    ("Circle of Fear", "Sapphire Ring"),
    ("Circle of Guilt", "Iron Ring"),
    ("Circle of Nostalgia", "Amethyst Ring"),
    ("Circle of Regret", "Topaz Ring"),
    ("Command of the Pit", "Riveted Gloves"),
    ("Dissolution of the Flesh", "Crimson Jewel"),
    ("Doedre's Tongue", "Lapis Amulet"),
    ("Doryani's Invitation", "Heavy Belt"),
    ("Elegant Hubris", "Timeless Jewel"),
    ("Eyes of the Greatwolf", "Greatwolf Talisman"),
    ("Femurs of the Saints", "Primordial Staff"),
    ("Forbidden Flame", "Crimson Jewel"),
    ("Forbidden Flesh", "Cobalt Jewel"),
    ("Forbidden Shako", "Great Crown"),
    ("Glimpse of Chaos", "Vaal Mask"),
    ("Glorious Vanity", "Timeless Jewel"),
    ("Hale Negator", "Mind Cage"),
    ("Heroic Tragedy", "Timeless Jewel"),
    ("Hyperboreus", "Leather Belt"),
    ("Impossible Escape", "Viridian Jewel"),
    ("Impresence", "Onyx Amulet"),
    ("Legacy of the Rose", "Judgement Staff"),
    ("Lethal Pride", "Timeless Jewel"),
    ("Lightpoacher", "Great Crown"),
    ("Megalomaniac", "Medium Cluster Jewel"),
    ("Melding of the Flesh", "Cobalt Jewel"),
    ("Militant Faith", "Timeless Jewel"),
    ("Pearl of Tsoatha", "Prismatic Ring"),
    ("Ralakesh's Impatience", "Riveted Boots"),
    ("Rational Doctrine", "Cobalt Jewel"),
    ("Replica Dragonfang's Flight", "Onyx Amulet"),
    ("Replica Forbidden Shako", "Great Crown"),
    ("Rotmother's Mutiny", "Pearlescent Amulet"),
    ("Screams of the Desiccated", "Leather Belt"),
    ("Shroud of the Lightless", "Carnal Armour"),
    ("Skin of the Lords", "Simple Robe"),
    ("Spinehail", "Vile Arrow Quiver"),
    ("Split Personality", "Crimson Jewel"),
    ("String of Servitude", "Heavy Belt"),
    ("Sublime Vision", "Prismatic Jewel"),
    ("The Balance of Terror", "Cobalt Jewel"),
    ("The Covetous Dark", "Eye Gouger"),
    ("The Dark Monarch", "Lich's Circlet"),
    ("The Dark Seer", "Shadow Sceptre"),
    ("The Devouring Diadem", "Necromancer Circlet"),
    ("The Light of Meaning", "Prismatic Jewel"),
    ("The Unseen Hue", "Opal Ring"),
    ("Thread of Hope", "Crimson Jewel"),
    ("Tombfist", "Steelscale Gauntlets"),
    ("Triumvirate Authority", "Unset Ring"),
    ("Vessel of Vinktar", "Topaz Flask"),
    ("Vivinsect", "Unset Ring"),
    ("Voices", "Large Cluster Jewel"),
    ("Volkuur's Guidance", "Zealot Gloves"),
    ("Vorana's March", "Runic Sabatons"),
    ("Watcher's Eye", "Prismatic Jewel"),
    ("Yriel's Fostering", "Exquisite Leather"),
    ("Zana's Ingenuity", "Prismatic Ring"),
];

pub const POE2: [&str; 16] = [
    "Against the Darkness",
    "Atziri's Splendour",
    "Cursecarver",
    "Darkness Enthroned",
    "Flesh Crucible",
    "Heroic Tragedy",
    "Loreweave",
    "Mageblood",
    "Mastered Domain",
    "Megalomaniac",
    "Morior Invictus",
    "Pale Sovereign's Demand",
    "Prism of Belief",
    "Split Personality",
    "Undying Hate",
    "Voices",
];

pub fn is_variable(name: &str, poe2: bool) -> bool {
    if poe2 { POE2.contains(&name) } else { POE1.iter().any(|(n, _)| *n == name) }
}

/// A unique poe.ninja gives one price for, though a count it rolls sets its worth:
/// each count has a price of its own on the trade site.
pub struct Counted { pub name: &'static str, pub stat: &'static str, pub counts: &'static [u32], pub of: &'static str }
/// PoE 2's alone: poe.ninja lists PoE 1's by the count already.
const COUNTED: [Counted; 1] = [Counted { name: "Voices", stat: "Allocates # Sinister Jewel sockets", counts: &[2, 3, 4], of: "sockets" }];

/// Its counts: how each reads, "3 sockets", and the name its price is kept by, "Voices, 3 sockets".
pub fn counts(name: &str, poe2: bool) -> Vec<(String, String)> {
    let of = COUNTED.iter().filter(|c| poe2 && c.name == name);
    of.flat_map(|c| c.counts.iter().map(|n| format!("{n} {}", c.of)).map(|l| (l.clone(), format!("{}, {l}", c.name)))).collect()
}
/// What a name `counts` gave stands for.
pub fn count_of(key: &str, poe2: bool) -> Option<(&'static Counted, u32)> {
    let (name, rest) = key.split_once(", ")?;
    let c = COUNTED.iter().find(|c| poe2 && c.name == name)?;
    let n = rest.strip_suffix(c.of)?.trim_end().parse().ok()?;
    c.counts.contains(&n).then_some((c, n))
}
