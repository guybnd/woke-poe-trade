//! The tiles of Your build (build-chip-art.ts): a starter base's picture for
//! each weapon class, off-hand and defence, and the weapons by hands.
use woke_loot::Str;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hands { One, Two, Ranged }
pub const HANDS: [(Hands, &str); 3] = [(Hands::One, "One hand"), (Hands::Two, "Two hand"), (Hands::Ranged, "Ranged")];
use Hands::*;
type Row = (&'static str, &'static str, &'static str, Hands);
const WEAPONS: [Row; 15] = [
    ("Claws", "Nailed Fist", "Claws", One), ("Daggers", "Glass Shank", "Daggers", One), ("Rune Daggers", "Carving Knife", "Rune daggers", One), ("One Hand Axes", "Rusted Hatchet", "Axes", One), ("One Hand Maces", "Driftwood Club", "Maces", One),
    ("One Hand Swords", "Rusted Sword", "Swords", One), ("Thrusting One Hand Swords", "Rusted Spike", "Thrusting", One), ("Sceptres", "Driftwood Sceptre", "Sceptres", One), ("Wands", "Driftwood Wand", "Wands", One), ("Staves", "Gnarled Branch", "Staves", Two),
    ("Warstaves", "Iron Staff", "Warstaves", Two), ("Two Hand Axes", "Stone Axe", "Axes", Two), ("Two Hand Maces", "Driftwood Maul", "Maces", Two), ("Two Hand Swords", "Corroded Blade", "Swords", Two), ("Bows", "Short Bow", "Bows", Ranged),
];
const WEAPONS2: [Row; 17] = [
    ("Daggers", "Arcane Dirk", "Daggers", One), ("Flails", "Guarded Flail", "Flails", One), ("One Hand Axes", "Bandit Hatchet", "Axes", One), ("One Hand Maces", "Wooden Club", "Maces", One), ("One Hand Swords", "Cutlass", "Swords", One), ("Sceptres", "Rattling Sceptre", "Sceptres", One),
    ("Spears", "Hardwood Spear", "Spears", One), ("Wands", "Withered Wand", "Wands", One), ("Quarterstaves", "Wrapped Quarterstaff", "Quarterstaves", Two), ("Staves", "Ashen Staff", "Staves", Two), ("Talismans", "Alpha Talisman", "Talismans", Two), ("Two Hand Axes", "Jagged Greataxe", "Axes", Two),
    ("Two Hand Maces", "Felled Greatclub", "Maces", Two), ("Two Hand Swords", "Arming Longsword", "Swords", Two), ("Bows", "Crude Bow", "Bows", Ranged), ("Crossbows", "Makeshift Crossbow", "Crossbows", Ranged), ("Traps", "Clay Trap", "Traps", Ranged),
];
/// (picture, short name, hands) of a weapon class.
pub fn weapon(poe2: bool, class: &str) -> Option<(&'static str, &'static str, Hands)> {
    let list: &[Row] = if poe2 { &WEAPONS2 } else { &WEAPONS };
    list.iter().find(|x| x.0 == class).map(|x| (x.1, x.2, x.3))
}
/// The game's weapon classes held that way, in the game's order.
pub fn group(poe2: bool, classes: &'static [Str], hands: Hands) -> Vec<&'static Str> { classes.iter().filter(|c| weapon(poe2, c).is_some_and(|w| w.2 == hands)).collect() }
pub fn off_hand(poe2: bool, key: &str) -> &'static str {
    match (key, poe2) { ("Shields", _) => "Splintered Tower Shield", ("Bucklers", _) => "Wooden Buckler", ("Foci", _) => "Twig Focus", (_, false) => "Serrated Arrow Quiver", _ => "Broadhead Quiver" }
}
/// (bit, name, picture) of each defence.
pub fn defences(poe2: bool) -> [(u8, &'static str, &'static str); 3] {
    if poe2 { [(1, "Armour", "Rusted Cuirass"), (2, "Evasion", "Leather Vest"), (4, "Energy shield", "Tattered Robe")] } else { [(1, "Armour", "Plate Vest"), (2, "Evasion", "Shabby Jerkin"), (4, "Energy shield", "Simple Robe")] }
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_loot::tables_gen as t;
    #[test]
    fn every_class_has_a_tile() {
        for (poe2, all) in [(false, t::WEAPON_CLASSES), (true, t::WEAPON_CLASSES2)] {
            assert_eq!(HANDS.iter().map(|h| group(poe2, all, h.0).len()).sum::<usize>(), all.len());
        }
    }
}
