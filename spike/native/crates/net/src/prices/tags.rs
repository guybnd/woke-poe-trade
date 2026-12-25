//! The trade sites' tags for the orbs a price can be in, and uniques a name
//! alone doesn't price.
use std::sync::LazyLock;

/// PoE 1's trade tags, by orb. The first for a name is the site's own, the others are what people type.
pub const POE1_TAGS: [(&str, &str); 32] = [
    ("chaos", "Chaos Orb"),
    ("divine", "Divine Orb"),
    ("exalted", "Exalted Orb"),
    ("exa", "Exalted Orb"),
    ("mirror", "Mirror of Kalandra"),
    ("mirror-shard", "Mirror Shard"),
    ("alch", "Orb of Alchemy"),
    ("alt", "Orb of Alteration"),
    ("fusing", "Orb of Fusing"),
    ("chrome", "Chromatic Orb"),
    ("jewellers", "Jeweller's Orb"),
    ("jew", "Jeweller's Orb"),
    ("chance", "Orb of Chance"),
    ("scour", "Orb of Scouring"),
    ("regal", "Regal Orb"),
    ("vaal", "Vaal Orb"),
    ("gcp", "Gemcutter's Prism"),
    ("regret", "Orb of Regret"),
    ("blessed", "Blessed Orb"),
    ("annul", "Orb of Annulment"),
    ("ancient-orb", "Ancient Orb"),
    ("ancient", "Ancient Orb"),
    ("orb-of-binding", "Orb of Binding"),
    ("orb-of-horizons", "Orb of Horizons"),
    ("harbingers-orb", "Harbinger's Orb"),
    ("awakened-sextant", "Awakened Sextant"),
    ("wisdom", "Scroll of Wisdom"),
    ("portal", "Portal Scroll"),
    ("transmute", "Orb of Transmutation"),
    ("aug", "Orb of Augmentation"),
    ("stacked-deck", "Stacked Deck"),
    ("veiled-chaos-orb", "Veiled Chaos Orb"),
];
/// Those of them that poe.ninja prices, beside chaos and divine.
pub static NINJA_CURRENCY: LazyLock<Vec<(&str, &str)>> = LazyLock::new(|| ["exalted", "alch", "fusing", "chrome", "gcp", "vaal", "regal", "annul", "mirror"].into_iter().filter_map(|t| Some((t, orb(&POE1_TAGS, t)?))).collect());
/// The orb a tag of these is for.
pub fn orb(tags: &[(&'static str, &'static str)], tag: &str) -> Option<&'static str> { tags.iter().find(|t| t.0 == tag).map(|t| t.1) }
/// PoE 2's trade tags, by orb.
pub const POE2_TAGS: [(&str, &str); 38] = [
    ("wisdom", "Scroll of Wisdom"),
    ("transmute", "Orb of Transmutation"),
    ("greater-orb-of-transmutation", "Greater Orb of Transmutation"),
    ("perfect-orb-of-transmutation", "Perfect Orb of Transmutation"),
    ("aug", "Orb of Augmentation"),
    ("greater-orb-of-augmentation", "Greater Orb of Augmentation"),
    ("perfect-orb-of-augmentation", "Perfect Orb of Augmentation"),
    ("chance", "Orb of Chance"),
    ("alch", "Orb of Alchemy"),
    ("chaos", "Chaos Orb"),
    ("greater-chaos-orb", "Greater Chaos Orb"),
    ("perfect-chaos-orb", "Perfect Chaos Orb"),
    ("vaal", "Vaal Orb"),
    ("regal", "Regal Orb"),
    ("greater-regal-orb", "Greater Regal Orb"),
    ("perfect-regal-orb", "Perfect Regal Orb"),
    ("exalted", "Exalted Orb"),
    ("greater-exalted-orb", "Greater Exalted Orb"),
    ("perfect-exalted-orb", "Perfect Exalted Orb"),
    ("divine", "Divine Orb"),
    ("annul", "Orb of Annulment"),
    ("artificers", "Artificer's Orb"),
    ("fracturing-orb", "Fracturing Orb"),
    ("mirror", "Mirror of Kalandra"),
    ("hinekoras-lock", "Hinekora's Lock"),
    ("cryptic-key", "Cryptic Key"),
    ("lesser-jewellers-orb", "Lesser Jeweller's Orb"),
    ("greater-jewellers-orb", "Greater Jeweller's Orb"),
    ("perfect-jewellers-orb", "Perfect Jeweller's Orb"),
    ("scrap", "Armourer's Scrap"),
    ("whetstone", "Blacksmith's Whetstone"),
    ("etcher", "Arcanist's Etcher"),
    ("bauble", "Glassblower's Bauble"),
    ("gcp", "Gemcutter's Prism"),
    ("transmutation-shard", "Transmutation Shard"),
    ("chance-shard", "Chance Shard"),
    ("regal-shard", "Regal Shard"),
    ("artificers-shard", "Artificer's Shard"),
];

/// Uniques of one name whose rolls or mods set the price (ROLLED_UNIQUES in net-worth/pending.ts).
pub const ROLLED_UNIQUES: [&str; 32] = [
    "Watcher's Eye", "Glorious Vanity", "Lethal Pride", "Brutal Restraint", "Militant Faith", "Elegant Hubris", "Forbidden Flame", "Forbidden Flesh",
    "Impossible Escape", "Thread of Hope", "Megalomaniac", "Voices", "Split Personality", "Unnatural Instinct", "Sublime Vision", "Grand Spectrum",
    "Precursor's Emblem", "Bottled Faith", "Dying Sun", "Ventor's Gamble", "Aul's Uprising", "Darkness Enthroned", "Ashes of the Stars", "Nimis", "The Squire",
    "Kalandra's Touch", "Replica Dragonfang's Flight", "Dragonfang's Flight", "Inspired Learning", "Small Cluster Jewel", "Medium Cluster Jewel", "Large Cluster Jewel",
];
