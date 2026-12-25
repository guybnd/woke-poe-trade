//! The trade sites' short names for currency ("listed for 120 divine").
use woke_base::text::trim;
use woke_core::Game;

/// PoE 1's. The first for a name is the site's own, the others are what people type.
const POE1: [(&str, &str); 32] = [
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
/// trade2's (api/trade2/data/static, "Currency").
const POE2: [(&str, &str); 38] = [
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

fn of(list: &[(&'static str, &'static str)], tag: &str) -> Option<&'static str> { list.iter().find(|t| t.0 == tag).map(|t| t.1) }

/// The full name of a tag; what is no tag comes back as it is. PoE 1's are known in
/// PoE 2 as well: people type them there too.
pub fn name(tag: &str, game: Game) -> String {
    let tag = trim(tag);
    let low = tag.to_lowercase();
    of(&POE1, &low).or_else(|| of(&POE2, &low).filter(|_| game == Game::Poe2)).unwrap_or(tag).into()
}

/// The short unit after a price: "div", "c", "ex" in PoE 2, a short tag, else the name.
pub fn unit(currency: &str, game: Game) -> &str {
    let tag = |list: &[(&'static str, &'static str)]| list.iter().find(|t| t.1 == currency).map(|t| t.0);
    match (currency, game) {
        ("Divine Orb", _) => "div",
        ("Chaos Orb", _) => "c",
        ("Exalted Orb", Game::Poe2) => "ex",
        (_, Game::Poe1) => tag(&POE1).unwrap_or(currency),
        (_, Game::Poe2) => tag(&POE2).filter(|t| !t.contains('-')).unwrap_or(currency),
    }
}
