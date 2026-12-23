//! What the Loot pages and their sections are called, and the picture of each
//! (currency-categories, section-icons.ts, LootTab.vue).
use woke_loot::cats::{Cat, Kind};

/// A section: its name, and the item whose picture it wears.
pub struct Section { pub cat: Cat, pub name: &'static str, pub art: &'static str }
const fn s(cat: Cat, name: &'static str, art: &'static str) -> Section { Section { cat, name, art } }

pub const CURRENCY: [Section; 19] = [
    s(Cat::Orbs, "Orbs", "Divine Orb"),
    s(Cat::Influence, "Influence and Eldritch", "Awakener's Orb"),
    s(Cat::Catalysts, "Catalysts", "Prismatic Catalyst"),
    s(Cat::Atlas, "Atlas and Maven", "Chaotic Astrolabe"),
    s(Cat::Expedition, "Expedition", "Exotic Coinage"),
    s(Cat::Tainted, "Tainted", "Tainted Chaos Orb"),
    s(Cat::Essences, "Essences", "Deafening Essence of Greed"),
    s(Cat::Fossils, "Fossils and resonators", "Fractured Fossil"),
    s(Cat::Oils, "Oils", "Golden Oil"),
    s(Cat::Delirium, "Delirium orbs", "Fine Delirium Orb"),
    s(Cat::Omens, "Omens", "Omen of Fortune"),
    s(Cat::Tattoos, "Tattoos", "Journey Tattoo of the Body"),
    s(Cat::Ducats, "Ducats", "Kishara's Ducat"),
    s(Cat::Threads, "Threads", "Breach Thread"),
    s(Cat::Splinters, "Splinters", "Timeless Maraketh Splinter"),
    s(Cat::Harvest, "Lifeforce", "Sacred Crystallised Lifeforce"),
    s(Cat::Embers, "Allflame Embers", "Allflame Ember of Kulemak"),
    s(Cat::Runegrafts, "Runegrafts", "Runegraft of Bellows"),
    s(Cat::Other, "Other", "Scrying Orb"),
];
pub const CURRENCY2: [Section; 18] = [
    s(Cat::Orbs2, "Orbs", "Divine Orb"),
    s(Cat::Essences2, "Essences", "Greater Essence of Haste"),
    s(Cat::Omens2, "Omens", "Omen of Light"),
    s(Cat::Runes2, "Runes", "Greater Rune of Leadership"),
    s(Cat::Cores2, "Soul cores", "Soul Core of Tacati"),
    s(Cat::Idols2, "Idols", "Bear Idol"),
    s(Cat::Augments2, "Other augments", "Ire of Aldur"),
    s(Cat::Legacy2, "Legacy runes (crafted, never drop)", "Legacy of Ashrend"),
    s(Cat::Catalysts2, "Catalysts", "Flesh Catalyst"),
    s(Cat::Emotions2, "Liquid emotions", "Diluted Liquid Ire"),
    s(Cat::Splinters2, "Splinters", "Breach Splinter"),
    s(Cat::Abyss2, "Abyssal bones", "Ancient Collarbone"),
    s(Cat::Wombgifts2, "Wombgifts", "Lavish Wombgift"),
    s(Cat::Exped2, "Expedition", "Exotic Coinage"),
    s(Cat::Verisium2, "Verisium", "Verisium"),
    s(Cat::Forge2, "Forgemarks and Bloodmarks", "Sanguar Thread"),
    s(Cat::Alloys2, "Alloys, flux and infusers", "Runic Alloy"),
    s(Cat::Currother2, "Other", "Albino Rhoa Feather"),
];

/// A priced page's sections, in their order. None: its page isn't built yet.
pub fn sections(kind: Kind, poe2: bool) -> Option<&'static [Section]> {
    match (kind, poe2) { (Kind::Currency, false) => Some(&CURRENCY), (Kind::Currency, true) => Some(&CURRENCY2), _ => None }
}
/// A page's name in the middle of a sentence.
pub fn page_name(kind: Kind) -> &'static str {
    match kind { Kind::Currency => "Currency", Kind::Gold => "Gold", Kind::Fragments => "Fragments", Kind::Cards => "Divination cards", Kind::Uniques => "Uniques", Kind::Gems => "Gems", Kind::Maps => "Maps", Kind::Jewels => "Jewels", Kind::League => "League items", Kind::Special => "Chancing bases", Kind::Flasks => "Flasks" }
}

const ESSENCES: [&str; 8] = ["Deafening", "Shrieking", "Screaming", "Wailing", "Weeping", "Muttering", "Whispering", "Special"];
/// The folds inside a section, in their order; empty for most.
pub fn groups(cat: Cat) -> &'static [&'static str] {
    match cat { Cat::Essences => &ESSENCES, _ => &[] }
}
pub fn group_of(name: &str, cat: Cat) -> &'static str {
    if cat != Cat::Essences { return "" }
    ESSENCES[..7].iter().find(|t| name.strip_prefix(**t).is_some_and(|r| r.starts_with(" Essence of "))).unwrap_or(&"Special")
}
/// The item that stands for a section; its own key until its page names it.
pub fn art(cat: Cat) -> &'static str { CURRENCY.iter().chain(&CURRENCY2).find(|s| s.cat == cat).map_or(cat.as_str(), |s| s.art) }
/// Only ever crafted: never on the ground.
pub fn crafted(cat: Cat) -> bool { matches!(cat, Cat::Legacy2 | Cat::Uniqcraft2) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pages_hold_their_own_sections() {
        assert!(CURRENCY.iter().chain(&CURRENCY2).all(|s| s.cat.kind() == Kind::Currency));
        assert_eq!(group_of("Deafening Essence of Greed", Cat::Essences), "Deafening");
        assert_eq!(group_of("Essence of Horror", Cat::Essences), "Special");
        assert_eq!(group_of("Chaos Orb", Cat::Orbs), "");
    }
}
