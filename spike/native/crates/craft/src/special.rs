//! PoE 2's corruption currencies past the Vaal Orb, from poe2db
//! (poe2/corruption-special.json: its Vaal Cultivation Orb, Orb of Sacrifice and
//! Headhunter pages).
use crate::Random;
use crate::item::{CraftItem, Gone, ItemMod};
use crate::pool::Gen;
use crate::sim::{Pressed, one};
use crate::text::{re, roll_keep, s};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

#[derive(Deserialize)]
pub struct SpecialData {
    /// A Vaal unique's name, and the modifiers a Vaal Cultivation Orb can give it.
    pub cultivation: HashMap<String, Vec<String>>,
    /// Upgraded corruption enchantments, with the item tags that allow each.
    upgrades: Vec<Upgrade>,
    /// Headhunter's own corruption enchantments.
    pub headhunter: Vec<String>,
}
#[derive(Deserialize)]
struct Upgrade { text: String, on: Vec<String> }

/// 1.0: the Vaal Cultivation Orb can no longer remove this one.
fn stays(line: &str) -> bool { line.to_lowercase().contains("lose all power charges on reaching maximum") }
/// "(10-15)% increased Cast Speed" and "(16-20)% increased Cast Speed" are one stat;
/// "an additional Arrow" and "2 additional Arrows" too.
fn skeleton(t: &str) -> String {
    let bare = re!(r"\(-?[0-9.]+--?[0-9.]+\)|-?[0-9]+(?:\.[0-9]+)?|(?-u:\b)an?(?-u:\b)").replace_all(t, "#");
    re!(r"([0-9A-Za-z_])s(?-u:\b)").replace_all(&bare, "$1").to_lowercase()
}

const ARMOUR: &[&str] = &["armour", "str_armour", "dex_armour", "int_armour", "str_dex_armour", "str_int_armour", "dex_int_armour"];
/// An item class's tags, for an upgrade's list. The enchantment's own words say which defence a
/// piece has ("increased Armour and Evasion"), so armour counts as every kind.
fn tagged(class: &str, tag: &str) -> bool {
    const ONE: &[&str] = &["weapon", "one_hand_weapon"];
    const TWO: &[&str] = &["weapon", "two_hand_weapon"];
    let (own, group) = match class {
        "Rings" => ("ring", &[][..]), "Amulets" => ("amulet", &[][..]), "Belts" => ("belt", &[][..]), "Quivers" => ("quiver", &[][..]), "Jewels" => ("jewel", &[][..]),
        "Body Armours" => ("body_armour", ARMOUR), "Helmets" => ("helmet", ARMOUR), "Gloves" => ("gloves", ARMOUR), "Boots" => ("boots", ARMOUR), "Shields" | "Bucklers" => ("shield", ARMOUR), "Foci" => ("focus", ARMOUR),
        "Wands" => ("wand", ONE), "Sceptres" => ("sceptre", ONE), "One Hand Maces" => ("mace", ONE), "One Hand Swords" => ("sword", ONE), "One Hand Axes" => ("axe", ONE),
        "Flails" => ("flail", ONE), "Daggers" => ("dagger", ONE), "Spears" => ("spear", ONE), "Claws" => ("claw", ONE),
        "Staves" => ("staff", TWO), "Bows" => ("bow", TWO), "Crossbows" => ("crossbow", TWO), "Quarterstaves" => ("warstaff", TWO), "Two Hand Maces" => ("mace", TWO), "Two Hand Swords" => ("sword", TWO), "Two Hand Axes" => ("axe", TWO),
        "Talismans" | "Traps" => ("weapon", TWO),
        _ => return false,
    };
    own == tag || group.contains(&tag)
}

impl SpecialData {
    /// An enchantment's upgraded version for this item class.
    pub fn upgrade(&self, enchant: &str, class: &str) -> Option<&str> {
        let key = skeleton(&re!(r"[0-9]+(?:\.[0-9]+)?\(([-0-9.]+-[-0-9.]+)\)").replace_all(enchant, "($1)"));
        let found = || self.upgrades.iter().filter(|u| skeleton(&u.text) == key);
        found().find(|u| u.on.iter().any(|t| tagged(class, t))).or_else(|| found().find(|u| u.on.is_empty())).map(|u| u.text.as_str())
    }
}

/// Vaal Cultivation Orb on a corrupted unique.
pub fn cultivate(item: &CraftItem, data: Option<&SpecialData>, rnd: Random) -> Pressed {
    let Some(own) = data.and_then(|d| d.cultivation.get(&item.name)) else {
        return Pressed { item: CraftItem { gone: Some(Gone::Replaced), ..item.clone() }, note: "Vaal Cultivation Orb: replaced by another corrupted unique of its class (which one: not in our data)".into(), odds: "Not a Vaal unique: it is always replaced".into() };
    };
    let has: HashSet<String> = item.mods.iter().flat_map(|m| &m.lines).map(|l| skeleton(l)).collect();
    let mut fresh: Vec<&String> = own.iter().filter(|t| !t.split('\n').any(|l| has.contains(&skeleton(l)))).collect();
    let mut can: Vec<usize> = item.mods.iter().enumerate().filter(|(_, m)| !m.unrevealed && !m.lines.iter().any(|l| stays(l))).map(|m| m.0).collect();
    let k = (1 + (rnd() * 2.) as usize).min(can.len()).min(fresh.len());
    let gone: Vec<usize> = (0..k).map(|_| can.remove((rnd() * can.len() as f64) as usize)).collect();
    let mut next = item.clone();
    for at in gone {
        let text = fresh.remove((rnd() * fresh.len() as f64) as usize);
        next.mods[at] = ItemMod { lines: text.split('\n').map(|l| roll_keep(l, rnd)).collect(), unique: true, ..ItemMod::new(Gen::Prefix) };
    }
    Pressed { item: next, note: format!("Vaal Cultivation Orb: {k} modifier{} replaced", s(k)), odds: format!("1 or 2 replaced, each from {} in this unique's pool (equal odds taken)", own.len()) }
}

/// An Orb of Sacrifice: the corruption enchantment upgraded, a random modifier gone.
pub fn sacrifice(item: &CraftItem, data: Option<&SpecialData>, rnd: Random) -> Option<Pressed> {
    let second = item.enchant2.is_some() && rnd() < 0.5;
    let now = if second { item.enchant2.as_ref() } else { item.enchant.as_ref() }?;
    let up = data.and_then(|d| d.upgrade(now, &item.class));
    let can: Vec<usize> = item.mods.iter().enumerate().filter(|(_, m)| !m.fractured && !m.unrevealed).map(|m| m.0).collect();
    let gone = (!can.is_empty()).then(|| *one(&can, rnd));
    let mut next = gone.map_or_else(|| item.clone(), |g| item.without(g));
    if let Some(up) = up { *(if second { &mut next.enchant2 } else { &mut next.enchant }) = Some(roll_keep(up, rnd)) }
    Some(Pressed {
        item: next,
        note: if up.is_some() { format!("Orb of Sacrifice: {} upgraded, a modifier removed", re!(r"\(.*?\)").replace_all(now, "")) } else { "Orb of Sacrifice: a modifier removed (the upgraded enchantment is not in our data)".into() },
        odds: if can.is_empty() { String::new() } else { format!("Which modifier: 1 in {}", can.len()) },
    })
}
