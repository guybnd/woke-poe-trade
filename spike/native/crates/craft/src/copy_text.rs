//! The copy Craft opens when it isn't the Craft key's: the price check's item, or a
//! search entry made into one (a base Normal at item level 82, a unique at typical rolls).
use crate::setup::{craft_bases, item_class};
use crate::setup::Stats;
use crate::pool::ModFile;
use crate::text::{n, re};
use woke_base::num::round;
use woke_core::{BaseType, Game, Namespace};
use woke_net::js::num;

/// A base from search starts here: every top tier can roll.
pub const BASE_LEVEL: i32 = 82;

/// PoE 1 jewels with no list of their own (cluster jewels wait for their enchant setup; Timeless
/// jewels and Mycelium Core roll none): their copy names the base, on its own line or inside a
/// magic one's name ("Feverish Large Cluster Jewel of Potency").
fn no_list(text: &str) -> bool { re!(r"(?m)^(?:.+ )?(?:(?:Large|Medium|Small) Cluster Jewel|Timeless Jewel|Mycelium Core|Assembled Eye Jewel)(?: .+)?\r?$").is_match(text) }

/// Whether a copy is one Craft takes: gear and jewels, any rarity; not maps, waystones or anything
/// else with no mod list. Unidentified: no modifiers to read yet.
pub fn takes_copy(game: Game, text: &str) -> bool {
    if !re!(r"(?m)^Rarity: (?:Normal|Magic|Rare|Unique)\r?$").is_match(text) || !re!(r"(?m)^Item Class: ").is_match(text)
        || re!(r"(?m)^Item Class: (?:Maps|Waystones|Tablets?|Expedition Logbooks?|Heist .+|Blueprints|Contracts|Misc Map Items|Map Fragments|Divination Cards|Skill Gems|Support Gems|Uncut .+|Stackable Currency|Relics|Trial Coins|Inscribed Ultimatums?|Pieces)\r?$").is_match(text)
        || re!(r"(?m)^Unidentified(?: \(Tier [0-9]+\))?\r?$").is_match(text) { return false }
    // PoE 1's mod list is weapons, armour, jewellery, belts, quivers, jewels and abyss jewels: a cluster jewel, flask, chart or the like opens nowhere but a unique.
    game == Game::Poe2 || re!(r"(?m)^Rarity: Unique\r?$").is_match(text)
        || (re!(r"(?m)^Item Class: (?:Jewels|Abyss Jewels|Helmets|Gloves|Boots|Shields|Body Armours|Rings|Amulets|Belts|Quivers|(?:Thrusting )?One Hand Swords|One Hand Axes|One Hand Maces|Sceptres|Daggers|Rune Daggers|Claws|Wands|Two Hand Swords|Two Hand Axes|Two Hand Maces|Staves|Warstaves|Bows)\r?$").is_match(text) && !no_list(text))
}

/// "+(10-20) to Strength" rolled at the middle of its range: "+15(10-20) to Strength". Craft's Divine Orb reads the range.
pub fn typical_roll(line: &str) -> String {
    // "-(30-20)%" has its minus outside: the game writes "-25(-30--20)%".
    let line = re!(r"-\(([0-9]+(?:\.[0-9]+)?)-([0-9]+(?:\.[0-9]+)?)\)").replace_all(line, "(-$1--$2)");
    re!(r"\((-?[0-9]+(?:\.[0-9]+)?)-(-?[0-9]+(?:\.[0-9]+)?)\)").replace_all(&line, |c: &regex::Captures| {
        let mid = (n(&c[1]) + n(&c[2])) / 2.;
        let mid = if c[0].contains('.') { round(mid * 10.) / 10. } else { round(mid) };
        format!("{}{}", num(mid), &c[0])
    }).into_owned()
}
/// A Normal base's copy with only its name.
pub fn base_text(name: &str, class: &str) -> String { format!("Item Class: {class}\nRarity: Normal\n{name}\n--------\nItem Level: {BASE_LEVEL}") }
/// A unique's copy, its mods at typical rolls.
pub fn unique_text(name: &str, base: &str, class: &str, implicits: &[String], explicits: &[String]) -> String {
    let mut out = format!("Item Class: {class}\nRarity: Unique\n{name}\n{base}\n--------\nItem Level: {BASE_LEVEL}");
    for (head, lines) in [("{ Implicit Modifier }", implicits), ("{ Unique Modifier }", explicits)] {
        if lines.is_empty() { continue }
        out += "\n--------";
        for l in lines { out += &format!("\n{head}\n{}", typical_roll(l)) }
    }
    out
}

/// Whether search can open Craft on this entry: gear or a jewel base, or a unique on one. `base`: the unique's.
pub fn takes_entry(game: Game, info: &BaseType, base: Option<&BaseType>) -> bool {
    match info.namespace {
        Namespace::Unique => base.is_some_and(|b| b.craftable.is_some()),
        Namespace::Item => info.craftable.as_ref().is_some_and(|c| {
            let c = c.category.as_str();
            if game == Game::Poe2 { return re!(r"^(?:Helmet|Gloves|Boots|Shield|Buckler|Focus|Body Armour|Ring|Amulet|Belt|Quiver|One Hand (?:Sword|Axe|Mace)|Two Hand (?:Sword|Axe|Mace)|Sceptre|Dagger|Claw|Wand|Staff|Warstaff|Bow|Crossbow|Spear|Flail|Talisman|TrapTool|Jewel|Flask|Charm)$").is_match(c) }
            re!(r"^(?:Jewel|Abyss Jewel|Helmet|Gloves|Boots|Shield|Body Armour|Ring|Amulet|Belt|Quiver|One-Handed (?:Sword|Axe|Mace)|Two-Handed (?:Sword|Axe|Mace)|Sceptre|Dagger|Rune Dagger|Claw|Wand|Staff|Warstaff|Bow)$").is_match(c) && !no_list(&info.ref_name)
        }),
        _ => false,
    }
}
/// The copy Craft opens for a base: Normal at item level 82, with its damage or defences and its implicit where they're known.
pub fn entry_text(info: &BaseType, file: &ModFile, stats: &Stats) -> Option<String> {
    let category = info.craftable.as_ref()?.category.as_str();
    Some(craft_bases([info], file, stats).first().map_or_else(|| base_text(&info.ref_name, &item_class(file.game, category)), |b| b.copy(BASE_LEVEL)))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_typical_roll_keeps_a_minus_outside() {
        assert_eq!(super::typical_roll("+(10-20) to Strength"), "+15(10-20) to Strength");
        assert_eq!(super::typical_roll("-(30-20)% to Fire Resistance"), "-25(-30--20)% to Fire Resistance");
    }
}
