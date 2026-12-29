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

pub const POE2: [&str; 19] = [
    "Against the Darkness",
    "Atziri's Splendour",
    "Controlled Metamorphosis",
    "Cursecarver",
    "Darkness Enthroned",
    "Flesh Crucible",
    "From Nothing",
    "Heart of the Well",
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

/// A version of a unique that has a price of its own on the trade site, and none on poe.ninja.
pub struct Version { /** How its row reads. */ pub label: &'static str, /** The line that tells it. */ pub stat: &'static str, /** What that line rolled. */ pub rolled: Option<u32> }
const fn sockets(label: &'static str, n: u32) -> Version { Version { label, stat: "Allocates # Sinister Jewel sockets", rolled: Some(n) } }
const fn class(label: &'static str, stat: &'static str) -> Version { Version { label, stat, rolled: None } }
/// PoE 2's alone: poe.ninja lists PoE 1's by version already. Few enough to look up each;
/// the others get their unidentified price.
const VERSIONS: [(&str, &str, &[Version]); 2] = [
    ("Split Personality", "By class", &[
        class("Mercenary", "Can Allocate Passive Skills from the Mercenary's starting point"),
        class("Ranger", "Can Allocate Passive Skills from the Ranger's starting point"),
        class("Shadow", "Can Allocate Passive Skills from the Shadow's starting point"),
        class("Sorceress", "Can Allocate Passive Skills from the Sorceress's starting point"),
        class("Templar", "Can Allocate Passive Skills from the Templar's starting point"),
        class("Warrior", "Can Allocate Passive Skills from the Warrior's starting point"),
    ]),
    ("Voices", "By sockets", &[sockets("2 sockets", 2), sockets("3 sockets", 3), sockets("4 sockets", 4)]),
];
fn versions_of(name: &str, poe2: bool) -> &'static [Version] { VERSIONS.iter().find(|v| poe2 && v.0 == name).map_or(&[], |v| v.2) }
/// What tells its versions apart: "By sockets".
pub fn versions_by(name: &str) -> &'static str { VERSIONS.iter().find(|v| v.0 == name).map_or("", |v| v.1) }

/// Its versions: how each reads, "3 sockets", and the name its price is kept by, "Voices, 3 sockets".
pub fn versions(name: &str, poe2: bool) -> Vec<(String, String)> {
    versions_of(name, poe2).iter().map(|v| (v.label.into(), format!("{name}, {}", v.label))).collect()
}
/// The unique and the version of it that a name `versions` gave stands for.
pub fn version(key: &str, poe2: bool) -> Option<(&str, &'static Version)> {
    let (name, label) = key.split_once(", ")?;
    Some((name, versions_of(name, poe2).iter().find(|v| v.label == label)?))
}
