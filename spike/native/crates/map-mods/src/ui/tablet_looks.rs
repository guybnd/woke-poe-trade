//! How a tablet mod is known at a glance: its picture, and the words that say what it is, in a colour.
use super::bits::Pic;
use gpui::Rgba;
use woke_price::maps::poe2::Family;
use woke_ui::parts::look::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part { Loot, Monsters, /** A mechanic's own. */ Own }
#[derive(Clone, Copy, Debug)]
pub(super) struct Look { pub words: &'static str, pub pic: Pic, pub part: Part, ink: Option<Rgba> }
/// An encounter any map can have: a mod for its chance, and one that adds one.
pub(super) struct Encounter { pub name: &'static str, pub chance: &'static str, pub extra: &'static str, pub pic: Pic }

const RARITY: Rgba = c(0xe3b95a);
pub(super) const MONSTERS: Rgba = c(0xb48cff);
const WAYSTONES: Rgba = c(0x9cc2e6);
const EXPERIENCE: Rgba = c(0x8fb8ff);
const RANDOM: Rgba = c(0xf0a868);
/// Each mechanic's colour.
pub(super) fn mechanic(kind: &str) -> Rgba {
    match kind { "Abyss" => c(0x9fd36a), "Breach" => c(0xc58dff), "Delirium" => c(0xb9c4d6), "Expedition" => c(0x5eb0f2), "Overseer" => c(0xff9a7a), "Ritual" => c(0xff7fb5), "Temple" => c(0xf0a040), _ => DIM }
}
pub(super) fn tone(m: &Family, l: &Look) -> Rgba { l.ink.unwrap_or_else(|| m.tablets.as_ref().and_then(|t| t.first()).map_or(FG, |t| mechanic(t))) }

const fn sign(s: char, ink: u32) -> Pic { Pic::Sign(s, c(ink)) }
pub(super) const ENCOUNTERS: [Encounter; 6] = [
    Encounter { name: "Shrines", chance: "Map has #% increased chance to contain Shrines", extra: "Map contains an additional Shrine", pic: sign('\u{f67f}', 0xbcae95) },
    Encounter { name: "Strongboxes", chance: "Map has #% increased chance to contain Strongboxes", extra: "Map contains an additional Strongbox", pic: sign('\u{f466}', 0xbcae95) },
    Encounter { name: "Essences", chance: "Map has #% increased chance to contain Essences", extra: "Map contains an additional Essence", pic: Pic::Item("Greater Essence of Haste") },
    Encounter { name: "Azmeri Spirits", chance: "Map has #% increased chance to contain Azmeri Spirits", extra: "Map contains # additional Azmeri Spirit", pic: Pic::Item("Bear Idol") },
    Encounter { name: "Rogue Exiles", chance: "Map has #% increased chance to contain Rogue Exiles", extra: "Map is inhabited by # additional Rogue Exile", pic: sign('\u{f70c}', 0xbcae95) },
    Encounter { name: "Summoning Circles", chance: "Map has #% increased chance to contain a Summoning Circle", extra: "Map contains an additional Summoning Circle", pic: sign('\u{f1ce}', 0xbcae95) },
];

/// A part of the mod's line, the words of it that count, its picture.
type Known = (&'static str, &'static str, Pic, Part, Option<Rgba>);
const fn any(line: &'static str, words: &'static str, pic: Pic, part: Part, ink: Rgba) -> Known { (line, words, pic, part, Some(ink)) }
const fn own(line: &'static str, words: &'static str, pic: Pic) -> Known { (line, words, pic, Part::Own, None) }
const ABYSS: u32 = 0x9fd36a;
const BREACH: u32 = 0xc58dff;
const DELIRIUM: u32 = 0xb9c4d6;
const EXPEDITION: u32 = 0x5eb0f2;
const OVERSEER: u32 = 0xff9a7a;
const RITUAL: u32 = 0xff7fb5;
const TEMPLE: u32 = 0xf0a040;
/// The first that fits counts.
const KNOWN: [Known; 74] = [
    any("Map has # additional random Modifier", "additional random Modifier", Pic::Item("Exalted Orb"), Part::Loot, RANDOM),
    any("Rarity of Items found in Map", "Rarity of Items", Pic::Own("maps/num-rarity2.png"), Part::Loot, RARITY),
    any("Quantity of Waystones found in Map", "Quantity of Waystones", Pic::Own("maps/num-waystones.png"), Part::Loot, WAYSTONES),
    any("increased Gold found", "Gold", Pic::Own("gold.png"), Part::Loot, RARITY),
    any("additional Rare Chests", "Rare Chests", sign('\u{f49e}', 0xe3b95a), Part::Loot, RARITY),
    any("Experience gain in Map", "Experience", sign('\u{f19d}', 0x8fb8ff), Part::Loot, EXPERIENCE),
    any("Unique Monsters have # additional Rare Modifier", "additional Rare Modifier", Pic::Item("Orb of Chance"), Part::Monsters, MONSTERS),
    any("Monsters have #% increased Effectiveness", "Effectiveness", Pic::Own("maps/sign-effect.png"), Part::Monsters, DOWN),
    any("#% increased Pack Size in Map", "Pack Size", Pic::Own("maps/num-pack.png"), Part::Monsters, UP),
    any("increased number of Rare Monsters", "Rare Monsters", Pic::Item("Orb of Alchemy"), Part::Monsters, MONSTERS),
    any("Map has #% increased Monster Rarity", "Monster Rarity", Pic::Item("Regal Orb"), Part::Monsters, MONSTERS),
    any("increased Magic Monsters", "Magic Monsters", Pic::Item("Orb of Transmutation"), Part::Monsters, MONSTERS),

    own("Quantity of Hiveblood", "Quantity of Hiveblood", sign('\u{f043}', BREACH)),
    own("Quantity of Wombgifts", "Quantity of Wombgifts", Pic::Item("Lavish Wombgift")),
    own("drop one Level higher", "one Level higher", Pic::Item("Ornate Wombgift")),
    own("Vruun, Marshal of Xesht", "Vruun, Marshal of Xesht", sign('\u{f521}', BREACH)),
    own("when Stabilised", "additional Rare Monsters", Pic::Item("Orb of Alchemy")),
    own("Effectiveness of Rare Breach Monsters", "Effectiveness", Pic::Own("maps/sign-effect.png")),
    own("Breaches in Map have #% increased Pack Size", "Pack Size", Pic::Own("maps/num-pack.png")),

    own("Explosive Area of Effect", "Explosive Area of Effect", sign('\u{f1e2}', EXPEDITION)),
    own("Expedition Logbooks dropped", "Expedition Logbooks", Pic::Item("Expedition Logbook")),
    own("Runic Monster Markers", "Runic Monster Markers", sign('\u{f3c5}', EXPEDITION)),
    own("drop #% increased Verisium", "increased Verisium", Pic::Item("Verisium")),
    own("unearthed Runic Monsters", "Rare Monsters", Pic::Item("Orb of Alchemy")),
    own("Verisium Sentries", "Verisium Sentries", Pic::Item("Exceptional Verisium")),
    own("Expedition Monster Rarity", "Expedition Monster Rarity", Pic::Item("Regal Orb")),
    own("Boss encased in ice", "Boss encased in ice", sign('\u{f2dc}', EXPEDITION)),
    own("buried Strongboxes", "buried Strongboxes", sign('\u{f466}', EXPEDITION)),
    own("Vaal Relics", "Vaal Relics", Pic::Item("Vaal Orb")),
    own("additional Verisium Remnant", "additional Verisium Remnant", Pic::Own("tag-icons/poe2/remnant.webp")),
    own("Duplicate Runic Monsters", "Duplicate Runic Monsters", Pic::Item("Mirror of Kalandra")),
    own("additional Runic Modifier", "additional Runic Modifier", Pic::Item("Runic Splinter")),

    own("Simulacrum Splinters", "Simulacrum Splinters", Pic::Item("Simulacrum Splinter")),
    own("additional seconds before dissipating", "additional seconds", sign('\u{f254}', DELIRIUM)),
    own("dissipates #% slower", "slower", sign('\u{f75f}', DELIRIUM)),
    own("Deliriousness to Players", "Deliriousness", sign('\u{f54c}', DELIRIUM)),
    own("Delirium Monsters in Map have", "Pack Size", Pic::Own("maps/num-pack.png")),
    own("Fracturing Mirrors", "Fracturing Mirrors", Pic::Item("Mirror of Kalandra")),
    own("pauses the Delirium Mirror Timer", "pauses the Delirium Mirror Timer", sign('\u{f04c}', DELIRIUM)),
    own("Delirium Encounters in Map", "Unique Bosses", sign('\u{f521}', DELIRIUM)),
    own("Mirror Shards", "Mirror Shards", sign('\u{f3a5}', DELIRIUM)),

    own("increased Tribute", "increased Tribute", sign('\u{f51e}', RITUAL)),
    own("Rerolling Favours at Ritual", "reduced Tribute", sign('\u{f2f1}', RITUAL)),
    own("Deferring Favours", "reduced Tribute", sign('\u{f04c}', RITUAL)),
    own("Favours Deferred", "sooner", sign('\u{f254}', RITUAL)),
    own("allow rerolling Favours", "additional times", sign('\u{f522}', RITUAL)),
    own("chance to cost no Tribute", "no Tribute", sign('\u{f06b}', RITUAL)),
    own("increased chance to be Magic", "Magic", Pic::Item("Orb of Transmutation")),
    own("increased chance to be Rare", "Rare", Pic::Item("Orb of Alchemy")),
    own("chance to be Omens", "Omens", Pic::Item("Omen of Light")),

    own("additional Strongboxes", "additional Strongboxes", sign('\u{f466}', OVERSEER)),
    own("additional Shrines", "additional Shrines", sign('\u{f67f}', OVERSEER)),
    own("additional Essences", "additional Essences", Pic::Item("Greater Essence of Haste")),
    own("additional Azmeri Spirits", "additional Azmeri Spirits", Pic::Item("Bear Idol")),
    own("Quantity of Waystones dropped by Map Bosses", "Quantity of Waystones", Pic::Own("maps/num-waystones.png")),
    own("Map Bosses grant", "Experience", sign('\u{f19d}', OVERSEER)),
    own("Rarity of Items dropped by Map Bosses", "Rarity of Items", Pic::Own("maps/num-rarity2.png")),
    own("Quantity of Items dropped by Map Bosses", "Quantity of Items", Pic::Own("maps/num-quant.png")),

    own("Abysses in Map spawn", "increased Monsters", Pic::Own("maps/num-pack.png")),
    own("spawned from Abysses", "additional Rare Monsters", Pic::Item("Orb of Alchemy")),
    own("Abyssal Monsters have", "Effectiveness", Pic::Own("maps/sign-effect.png")),
    own("Abyssal Depths", "Abyssal Depths", sign('\u{f6d9}', ABYSS)),
    own("an additional Abyss", "additional Abyss", sign('\u{f055}', ABYSS)),
    own("Abyss Pits", "Rewards", sign('\u{f06b}', ABYSS)),
    own("four additional Abysses", "four additional Abysses", sign('\u{f5fd}', ABYSS)),
    own("Abyssal Modifiers", "Abyssal Modifiers", Pic::Item("Exalted Orb")),
    own("Desecrated Currency", "Desecrated Currency", Pic::Item("Preserved Rib")),

    own("Pack Size for Monsters around Vaal Beacons", "Pack Size", Pic::Own("maps/num-pack.png")),
    own("# extra pack of Monsters", "extra pack of Monsters", sign('\u{f0c0}', TEMPLE)),
    own("chance for an extra packs", "extra packs of Monsters", sign('\u{f0c0}', TEMPLE)),
    own("summon additional Monsters", "additional Monsters", Pic::Own("maps/num-monsters.png")),
    own("additional Crystal", "additional Crystal", sign('\u{f3a5}', TEMPLE)),
    own("Vaal Beacon Unique Monster", "Vaal Beacon Unique Monster", sign('\u{f521}', TEMPLE)),
    own("Vaal Beacon Chests", "Vaal Beacon Chests are Rare", sign('\u{f49e}', TEMPLE)),
];
/// One the app doesn't know yet has a plain sign.
pub(super) fn look(m: &Family) -> Look {
    KNOWN.iter().find(|k| (k.3 == Part::Own) == m.tablets.is_some() && m.key().contains(k.0)).map_or(Look { words: "", pic: sign('\u{f5fd}', 0xbcae95), part: if m.tablets.is_some() { Part::Own } else { Part::Loot }, ink: None }, |k| Look { words: k.1, pic: k.2, part: k.3, ink: k.4 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_core::{Game, GameData, Namespace};
    use woke_price::maps::poe2::WaystoneMods;

    #[test]
    fn every_tablet_mod_is_known() {
        let public = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../renderer/public");
        let all = WaystoneMods::read(&std::fs::read(public.join("data/poe2/waystone-mods.json")).unwrap()).unwrap().tablet.mods;
        let data = GameData::load(&public, Game::Poe2).unwrap();
        let drawn = |p: Pic, of: &str| match p {
            Pic::Own(f) => assert!(public.join("images").join(f).exists(), "{of}: {f}"),
            Pic::Item(n) => assert!(data.items_by_ref(Namespace::Item, n).is_some_and(|i| !i.is_empty() && !i[0].icon.is_empty()), "{of}: {n}"),
            Pic::Sign(..) => {}
        };
        let mut used = std::collections::HashSet::new();
        for m in &all {
            if let Some(e) = ENCOUNTERS.iter().find(|e| e.chance == m.key() || e.extra == m.key()) { drawn(e.pic, e.name); continue }
            let l = look(m);
            assert!(!l.words.is_empty() && crate::poe2::juice::tablet_line(m).contains(l.words), "{}: {:?}", m.key(), l.words);
            assert!(used.insert(KNOWN.iter().position(|k| (k.3 == Part::Own) == m.tablets.is_some() && m.key().contains(k.0))), "{} looks like another", m.key());
            drawn(l.pic, m.key());
        }
        for e in &ENCOUNTERS { assert!([e.chance, e.extra].iter().all(|k| all.iter().any(|m| m.key() == *k)), "{}", e.name) }
        assert_eq!(used.len() + ENCOUNTERS.len() * 2, all.len());
    }
}
