//! What the Loot pages and their sections are called, and the picture of each
//! (currency-categories, section-icons.ts, LootTab.vue).
use woke_loot::cats::{Cat, Kind};

/// A section: its name, the item a sample label names, and the picture it wears:
/// an item, a file under public/ or one icon.
pub struct Section { pub cat: Cat, pub name: &'static str, pub art: &'static str, pub icon: &'static str }
const fn s(cat: Cat, name: &'static str, art: &'static str) -> Section { Section { cat, name, art, icon: art } }
const fn w(cat: Cat, name: &'static str, art: &'static str, icon: &'static str) -> Section { Section { cat, name, art, icon } }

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
pub const GOLD: [Section; 1] = [w(Cat::Gold, "Gold", "Gold", "/images/gold.png")];
pub const FRAGMENTS: [Section; 7] = [
    s(Cat::Invites, "Invitations and writs", "The Maven's Writ"),
    s(Cat::Uber, "Uber boss fragments", "Cosmic Fragment"),
    s(Cat::Shaper, "Shaper and Elder", "Fragment of Knowledge"),
    s(Cat::Crests, "Conqueror crests", "Baran's Crest"),
    s(Cat::Emblems, "Legion emblems", "Timeless Karui Emblem"),
    s(Cat::Lab, "Labyrinth offerings", "Offering to the Goddess"),
    s(Cat::Fragother, "Other fragments", "Simulacrum"),
];
pub const FRAGMENTS2: [Section; 3] = [
    s(Cat::Frag2, "Fragments", "Breachstone"),
    s(Cat::Tablets2, "Precursor tablets", "Irradiated Tablet"),
    s(Cat::Keys2, "Reliquary keys and sagas", "Twilight Reliquary Key"),
];
pub const CARDS: [Section; 6] = [
    w(Cat::Cardcur, "Currency rewards", "House of Mirrors", "Mirror of Kalandra"),
    w(Cat::Carduniq, "Unique rewards", "The Doctor", "Headhunter"),
    w(Cat::Cardgem, "Gem rewards", "The Dragon's Heart", "Empower Support"),
    w(Cat::Cardgear, "Gear rewards", "Emperor of Purity", "Holy Chainmail"),
    w(Cat::Cardmap, "Map rewards", "Boundless Realms", "Nightmare Map"),
    w(Cat::Cardother, "Other rewards", "The Nurse", "Scroll of Wisdom"),
];
pub const UNIQUES: [Section; 12] = [
    w(Cat::Uniqchase, "Chase uniques", "Leather Belt", "Headhunter"),
    w(Cat::Uniqplain, "Uniques", "Sadist Garb", "Kaom's Heart"),
    w(Cat::Uniqvar, "High variance", "Small Cluster Jewel", "Megalomaniac"),
    w(Cat::Uniqearly, "Early league", "Bone Helmet", "Goldrim"),
    w(Cat::Uniqboss, "Boss and special drops", "Cabalist Regalia", "Voidforge"),
    w(Cat::Uniqbossmix, "Boss drops, also world drops", "Agate Amulet", "Yoke of Suffering"),
    w(Cat::Uniqfoul, "Foulborn", "Paua Amulet", "Foulborn Regal Orb"),
    w(Cat::Uniqspec, "Special rolls", "Simple Robe", "Impossible Escape"),
    w(Cat::Uniqrep, "Replicas", "Leather Belt", "Replica Farrul's Fur"),
    w(Cat::Uniqlinks, "6-links", "Vaal Regalia", "Tabula Rasa"),
    w(Cat::Uniqcraft2, "Runeforged (crafted, never drop)", "Runeforged Fur Plate", "Blackbraid"),
    s(Cat::Uniqtablet2, "Unique tablets", "Irradiated Tablet"),
];
pub const GEMS: [Section; 6] = [
    s(Cat::Gemexc, "Exceptional", "Enlighten Support"),
    s(Cat::Gemawk, "Awakened", "Awakened Multistrike Support"),
    s(Cat::Gemtrans, "Transfigured", "Ice Nova of Frostbolts"),
    w(Cat::Gemvaal, "Vaal gems", "Vaal Grace", "/images/vaal-grace.png"),
    s(Cat::Gemsup, "Supports", "Multistrike Support"),
    w(Cat::Gemskill, "Skill gems", "Arc", "Fireball"),
];
pub const GEMS2: [Section; 4] = [
    s(Cat::Gemskill2, "Uncut skill gems", "Uncut Skill Gem"),
    s(Cat::Gemspirit2, "Uncut spirit gems", "Uncut Spirit Gem"),
    s(Cat::Gemsup2, "Uncut support gems", "Uncut Support Gem"),
    s(Cat::Gemlineage2, "Lineage supports", "Uul-Netol's Embrace"),
];
pub const MAPS: [Section; 9] = [
    s(Cat::Mapnormal, "Normal maps", "Map"),
    s(Cat::Mapend, "Endgame maps", "Nightmare Map"),
    s(Cat::Mapguard, "Guardian and Citadel maps", "Shaper Guardian Map"),
    w(Cat::Maporig, "Originator maps", "Map", "Originator's Exalted Orb"),
    w(Cat::Mapmods, "Content mods", "Map", "Abyss Scarab"),
    w(Cat::Mapcorr, "Corrupted", "Map", "Vaal Orb"),
    s(Cat::Mapblight, "Blighted maps", "Blighted Map"),
    s(Cat::Mapravaged, "Blight-ravaged maps", "Blight-ravaged Map"),
    w(Cat::Mapuniq, "Unique maps", "Acton's Nightmare", "The Coward's Trial"),
];
pub const JEWELS: [Section; 3] = [
    s(Cat::Jewabyss, "Abyss jewels", "Murderous Eye Jewel"),
    s(Cat::Jewplain, "Jewels", "Cobalt Jewel"),
    s(Cat::Jewclus, "Cluster jewels", "Large Cluster Jewel"),
];
pub const JEWELS2: [Section; 1] = [s(Cat::Jewels2, "Jewels", "Sapphire")];
pub const LEAGUE: [Section; 12] = [
    s(Cat::Lgexped, "Expedition logbooks", "Expedition Logbook"),
    s(Cat::Lgheist, "Heist contracts and blueprints", "Blueprint: Bunker"),
    s(Cat::Lgchron, "Chronicles of Atzoatl", "Chronicle of Atzoatl"),
    w(Cat::Lgviscera, "Viscera", "Maven's Orrery", "\u{f5d7}"),
    s(Cat::Lgkeys, "Reliquary keys", "Ancient Reliquary Key"),
    s(Cat::Lgult, "Inscribed Ultimatums", "Inscribed Ultimatum"),
    s(Cat::Lgsanctum, "Sanctum research", "Forbidden Tome"),
    s(Cat::Lgcharts, "Charts", "Coral Reef Chart"),
    s(Cat::Lgmerc, "Mercenary warrants", "Mercenary Warrant"),
    s(Cat::Lgheistgear, "Heist gear", "Whisper-woven Cloak"),
    s(Cat::Lgcorpse, "Corpses", "Perfect Forest Tiger"),
    s(Cat::Lgwomb, "Wombgifts", "Ancient Wombgift"),
];
pub const LEAGUE2: [Section; 2] = [s(Cat::Relics2, "Sanctum relics", "Urn Relic"), s(Cat::Logbook2, "Expedition logbooks", "Expedition Logbook")];

/// What stands for a section until its picture is in (section-icons.ts).
pub fn stand_in(cat: Cat) -> char {
    match cat {
        Cat::Orbs2 => '\u{f51e}', Cat::Essences2 => '\u{f0c3}', Cat::Omens2 => '\u{f06e}', Cat::Exped2 => '\u{f13d}', Cat::Jewels2 => '\u{f111}', Cat::Relics2 | Cat::Logbook2 => '\u{f02d}',
        Cat::Runes2 | Cat::Cores2 | Cat::Idols2 | Cat::Augments2 | Cat::Legacy2 | Cat::Verisium2 | Cat::Gemskill2 | Cat::Gemspirit2 | Cat::Gemsup2 | Cat::Gemlineage2 => '\u{f3a5}',
        Cat::Forge2 | Cat::Alloys2 | Cat::Uniqcraft2 => '\u{f6e3}', Cat::Catalysts2 => '\u{f492}', Cat::Emotions2 => '\u{f043}', Cat::Splinters2 | Cat::Frag2 => '\u{f12e}',
        Cat::Abyss2 => '\u{f5d7}', Cat::Wombgifts2 => '\u{f7fb}', Cat::Currother2 => '\u{f52d}', Cat::Tablets2 | Cat::Uniqtablet2 => '\u{f3fa}', Cat::Keys2 => '\u{f084}',
        _ => '\u{f466}',
    }
}
/// A priced page's sections, in their order. None: its page isn't built yet.
pub fn sections(kind: Kind, poe2: bool) -> Option<&'static [Section]> {
    Some(match (kind, poe2) {
        (Kind::Currency, false) => &CURRENCY,
        (Kind::Currency, true) => &CURRENCY2,
        (Kind::Gold, _) => &GOLD,
        (Kind::Fragments, false) => &FRAGMENTS,
        (Kind::Fragments, true) => &FRAGMENTS2,
        (Kind::Cards, false) => &CARDS,
        (Kind::Uniques, _) => &UNIQUES,
        (Kind::Gems, false) => &GEMS,
        (Kind::Gems, true) => &GEMS2,
        (Kind::Maps, false) => &MAPS,
        (Kind::Jewels, false) => &JEWELS,
        (Kind::Jewels, true) => &JEWELS2,
        (Kind::League, false) => &LEAGUE,
        (Kind::League, true) => &LEAGUE2,
        _ => return None,
    })
}
/// Sections whose colours a step is shown in too, the page's own first.
pub fn samples(kind: Kind, poe2: bool) -> &'static [Cat] {
    use Cat::*;
    match (kind, poe2) {
        (Kind::Gold, _) => &[Gold],
        (Kind::Maps, _) => &[Mapblight, Mapravaged],
        (Kind::Jewels, false) => &[Jewabyss, Jewplain],
        (Kind::Jewels, true) => &[Jewels2],
        (Kind::League, false) => &[Lgexped, Lgheist, Lgviscera],
        (Kind::League, true) => &[Relics2, Logbook2],
        (Kind::Special, _) => &[Sgveil, Sgmods, Sginfl],
        (Kind::Flasks, _) => &[Flasklife],
        (Kind::Gems, false) => &[Gemexc, Gemawk, Gemtrans, Gemsup, Gemskill],
        (Kind::Gems, true) => &[Gemskill2, Gemspirit2, Gemsup2, Gemlineage2],
        (Kind::Uniques, _) => &[Uniqplain, Uniqvar, Uniqearly, Uniqboss, Uniqfoul],
        (Kind::Cards, _) => &[Cardcur, Carduniq, Cardgem, Cardgear, Cardmap],
        (Kind::Fragments, false) => &[Invites, Uber, Shaper, Crests, Emblems],
        (Kind::Fragments, true) => &[Frag2, Tablets2, Keys2],
        (Kind::Currency, false) => &[Orbs, Essences, Oils, Fossils, Catalysts],
        (Kind::Currency, true) => &[Orbs2, Essences2, Omens2, Catalysts2],
    }
}
/// A page's name on its own page (PAGE_LABEL_FULL).
pub fn page_name(kind: Kind) -> &'static str {
    match kind { Kind::Maps => "Special maps", Kind::Flasks => "Life and mana flasks", Kind::Special => "Special gear", k => short_name(k) }
}
/// The same on an item's rule path (PAGE_LABEL).
pub fn short_name(kind: Kind) -> &'static str {
    match kind { Kind::Currency => "Currency", Kind::Gold => "Gold", Kind::Fragments => "Fragments", Kind::Cards => "Divination cards", Kind::Uniques => "Uniques", Kind::Gems => "Gems", Kind::Maps => "Maps", Kind::Jewels => "Jewels", Kind::League => "League items", Kind::Special => "Special gear", Kind::Flasks => "Flasks" }
}

const ESSENCES: [&str; 8] = ["Deafening", "Shrieking", "Screaming", "Wailing", "Weeping", "Muttering", "Whispering", "Special"];
/// A gem's level and quality; the corrupted ones first.
const BANDS: [&str; 11] = [
    "Corrupted · 21/23", "Corrupted · 21/20", "Corrupted · 20/23", "Corrupted · 20/20", "Corrupted · 20/0", "Corrupted · 1/20", "Corrupted · 1/0+",
    "20/20", "20/0", "1/20", "1/0+",
];
const VAAL_BANDS: [&str; 7] = ["21/23", "21/20", "20/23", "20/20", "20/0", "1/20", "1/0+"];
const CLUSTERS: [&str; 4] = ["Any size", "Large Cluster Jewel", "Medium Cluster Jewel", "Small Cluster Jewel"];
/// The folds inside a section, in their order; empty for most.
pub fn groups(cat: Cat) -> &'static [&'static str] {
    match cat { Cat::Essences => &ESSENCES, Cat::Gemtrans | Cat::Gemsup | Cat::Gemskill => &BANDS, Cat::Gemvaal => &VAAL_BANDS, Cat::Jewclus => &CLUSTERS, _ => &[] }
}
pub fn group_of(name: &str, cat: Cat) -> &'static str {
    match cat {
        Cat::Essences => ESSENCES[..7].iter().find(|t| name.strip_prefix(**t).is_some_and(|r| r.starts_with(" Essence of "))).unwrap_or(&"Special"),
        Cat::Jewclus => CLUSTERS[1..].iter().find(|c| name.starts_with(**c)).unwrap_or(&CLUSTERS[0]),
        Cat::Gemtrans | Cat::Gemsup | Cat::Gemskill | Cat::Gemvaal => {
            let (level, quality, corrupted) = gem_variant(name).unwrap_or((1, 0, false));
            let k = match (level, quality) { (21.., 21..) => 0, (21.., _) => 1, (_, 21..) => 2, (20.., 20..) => 3, (20.., _) => 4, (_, 20..) => 5, _ => 6 };
            if cat == Cat::Gemvaal { VAAL_BANDS[k] } else if corrupted { BANDS[k] } else { BANDS[7 + k.saturating_sub(3)] }
        }
        _ => "",
    }
}
/// The level, the quality and whether it's corrupted, of "Arc 21/20c".
pub fn gem_variant(name: &str) -> Option<(u32, u32, bool)> {
    let v = name.rsplit_once(' ')?.1;
    let (v, corrupted) = v.strip_suffix('c').map_or((v, false), |v| (v, true));
    let (l, q) = v.split_once('/').unwrap_or((v, "0"));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit()).then(|| s.parse().ok()).flatten();
    Some((digits(l)?, digits(q)?, corrupted))
}
/// A row's name as its page says it: its fold's name isn't said again, and a
/// corrupted gem has a mark of its own.
pub fn row_name(name: &str, cat: Cat) -> &str {
    if cat == Cat::Jewclus { return CLUSTERS[1..].iter().find_map(|c| name.strip_prefix(*c)?.strip_prefix(", ")).unwrap_or(name) }
    if gem_corrupted(name, cat) { name.strip_suffix('c').unwrap_or(name) } else { name }
}
pub fn gem_corrupted(name: &str, cat: Cat) -> bool { cat.kind() == Kind::Gems && gem_variant(name).is_some_and(|v| v.2) }
/// The item that stands for a section; its own key until its page names it.
pub fn art(cat: Cat) -> &'static str { section(cat).map_or(cat.as_str(), |s| s.art) }
/// A section by its key, in either game.
pub fn section(cat: Cat) -> Option<&'static Section> {
    [false, true].into_iter().find_map(|two| sections(cat.kind(), two)?.iter().find(|s| s.cat == cat))
}
/// Only ever crafted: never on the ground.
pub fn crafted(cat: Cat) -> bool { matches!(cat, Cat::Legacy2 | Cat::Uniqcraft2) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pages_hold_their_own_sections() {
        for k in [Kind::Currency, Kind::Gold, Kind::Fragments, Kind::Cards, Kind::Uniques, Kind::Gems, Kind::Maps, Kind::Jewels, Kind::League] {
            for two in [false, true] {
                assert!(sections(k, two).unwrap_or(&[]).iter().all(|s| s.cat.kind() == k), "{k:?}");
                assert!(samples(k, two).iter().all(|c| c.kind() == k), "{k:?}");
            }
        }
        // Every section of a page that is built has its name.
        for c in Cat::ALL.iter().filter(|c| !matches!(c.kind(), Kind::Special | Kind::Flasks)) { assert!(section(*c).is_some(), "{c:?}") }
    }
    #[test]
    fn folds() {
        assert_eq!(group_of("Deafening Essence of Greed", Cat::Essences), "Deafening");
        assert_eq!(group_of("Essence of Horror", Cat::Essences), "Special");
        assert_eq!(group_of("Chaos Orb", Cat::Orbs), "");
        assert_eq!(group_of("Arc 21/20c", Cat::Gemskill), "Corrupted · 21/20");
        assert_eq!(group_of("Arc 20/20", Cat::Gemskill), "20/20");
        assert_eq!(group_of("Arc 20", Cat::Gemskill), "20/0");
        assert_eq!(group_of("Arc 1/20", Cat::Gemskill), "1/20");
        assert_eq!(group_of("Arc 1", Cat::Gemskill), "1/0+");
        assert_eq!(group_of("Vaal Grace 21/20c", Cat::Gemvaal), "21/20");
        assert_eq!(group_of("Large Cluster Jewel, 8 passives", Cat::Jewclus), "Large Cluster Jewel");
        assert_eq!(group_of("Fractured cluster jewel", Cat::Jewclus), "Any size");
    }
    #[test]
    fn rows_say_what_their_fold_does_not() {
        assert_eq!(row_name("Large Cluster Jewel, 8 passives", Cat::Jewclus), "8 passives");
        assert_eq!(row_name("Arc 21/20c", Cat::Gemskill), "Arc 21/20");
        assert_eq!(row_name("Arc", Cat::Gemskill), "Arc");
        assert_eq!(row_name("Sadist Garb", Cat::Uniqplain), "Sadist Garb");
    }
}
