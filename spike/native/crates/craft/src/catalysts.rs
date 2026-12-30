//! Catalysts: quality of one type on a ring, amulet, belt or jewel, which raises the numbers of
//! the modifiers of that type. A type is worded as the copy has it: "Quality (Mana Modifiers): +20%".
use crate::Str;
use crate::actions::{Action, Omen};
use crate::item::{CraftItem, ItemMod, Rarity};
use crate::pool::{CraftMod, Gen};
use crate::text::{RANGE, decimals, n, re, template, wording};
use std::collections::HashMap;
use woke_core::Game;
use woke_core::parser::mods::incr_roll;
use woke_net::js::num;

/// Each catalyst, and the type of its quality.
pub const POE2: &[(&str, &str)] = &[
    ("Flesh Catalyst", "Life"), ("Neural Catalyst", "Mana"), ("Adaptive Catalyst", "Attribute"), ("Carapace Catalyst", "Armour, Evasion and Energy Shield"),
    ("Xoph's Catalyst", "Fire"), ("Tul's Catalyst", "Cold"), ("Esh's Catalyst", "Lightning"), ("Chayula's Catalyst", "Chaos"), ("Uul-Netol's Catalyst", "Physical"),
    ("Reaver Catalyst", "Attack"), ("Sibilant Catalyst", "Caster"), ("Skittering Catalyst", "Speed"), ("Necrotic Catalyst", "Minion"),
];
pub const POE1: &[(&str, &str)] = &[
    ("Fertile Catalyst", "Life and Mana"), ("Intrinsic Catalyst", "Attribute"), ("Tempering Catalyst", "Defence"), ("Prismatic Catalyst", "Resistance"),
    ("Turbulent Catalyst", "Elemental Damage"), ("Noxious Catalyst", "Physical and Chaos Damage"), ("Abrasive Catalyst", "Attack"), ("Imbued Catalyst", "Caster"),
    ("Unstable Catalyst", "Critical"), ("Accelerating Catalyst", "Speed"), ("Sinistral Catalyst", PREFIX), ("Dextral Catalyst", SUFFIX),
];
const PREFIX: &str = "Prefix";
const SUFFIX: &str = "Suffix";
pub fn all(game: Game) -> &'static [(&'static str, &'static str)] { if game == Game::Poe2 { POE2 } else { POE1 } }
/// The type a copy names; none for one we have no catalyst of.
pub fn typed(game: Game, word: &str) -> Option<&'static str> { all(game).iter().map(|x| x.1).find(|w| *w == word || (word.starts_with("Defence") && (*w == "Defence" || w.starts_with("Armour")))) }

/// Which types each modifier counts as, by its words ("# to maximum Life"), from the mod file.
#[derive(Debug, Default)]
pub struct Types(HashMap<String, Vec<&'static str>>);
impl Types {
    pub fn new(game: Game, texts: &[Str], types: &[(String, Vec<usize>)]) -> Types {
        let mut out: HashMap<String, Vec<&'static str>> = HashMap::new();
        for (word, list) in types {
            let Some(word) = typed(game, word) else { continue };
            for t in list { let l = out.entry(template(&texts[*t])).or_default(); if !l.contains(&word) { l.push(word) } }
        }
        Types(out)
    }
    fn is(&self, words: &str, side: Option<Gen>, word: &str) -> bool {
        match (word, side) { (PREFIX, s) => s == Some(Gen::Prefix), (SUFFIX, s) => s == Some(Gen::Suffix), _ => self.0.get(words).is_some_and(|l| l.contains(&word)) }
    }
    pub fn of(&self, m: &CraftMod, word: &str) -> bool { self.is(&m.words, Some(m.side), word) }
    /// A mod on the item: by the data's, else its own lines, else what its copy counts it as.
    fn on(&self, m: &ItemMod, word: &str) -> bool {
        let own = || self.is(&m.lines.iter().map(|l| wording(l)).collect::<Vec<_>>().join("\n"), (!m.unique).then_some(m.side), word);
        m.data.as_ref().is_some_and(|d| self.of(d, word)) || own() || m.tags.iter().any(|t| t == word)
    }
    /// A line of no mod we know (a Two-Stone Ring's "to Fire and Cold Resistances"): by what it says.
    fn line(&self, line: &str, word: &str) -> bool { let w = wording(line); if self.0.contains_key(&w) { self.is(&w, None, word) } else { w.split(' ').any(|x| x == word) } }
}

impl CraftItem {
    /// How much its catalyst quality raises this mod, in %; 0 when it isn't of the type.
    pub fn raise(&self, m: &ItemMod) -> i32 { self.catalyst.filter(|w| self.types.on(m, w)).map_or(0, |_| self.quality) }
    /// The same for one of its implicits.
    pub fn raise_line(&self, line: &str) -> i32 { self.catalyst.filter(|w| self.types.line(line, w)).map_or(0, |_| self.quality) }
    /// The most quality it takes without a Vaal Infuser: a Breach Ring's own implicit makes it more.
    pub fn top_quality(&self) -> i32 {
        let more = self.implicit_rolls.iter().chain(self.mods.iter().flat_map(|m| &m.lines)).filter_map(|l| re!(r"^\+([0-9]+)% to Maximum Quality$").captures(l)).map(|c| n(&c[1]) as i32).sum::<i32>();
        20 + more
    }
    /// Quality of a type is all it can have: jewellery and jewels.
    pub fn jewellery(&self) -> bool { matches!(&*self.class, "Rings" | "Amulets") || (self.game == Game::Poe2 && &*self.class == "Jewels") || (self.game == Game::Poe1 && &*self.class == "Belts") }
    /// Whether a Vaal Infuser takes it past its maximum: no jewel, and none of PoE 1's jewellery.
    pub fn infusable(&self) -> bool { !self.jewellery() || (self.game == Game::Poe2 && &*self.class != "Jewels") }
    /// "Catalysts can be applied to this item" (a Grasping Mail).
    fn mail(&self) -> bool { self.game == Game::Poe2 && self.base.ends_with("Grasping Mail") }
    pub fn takes_catalysts(&self) -> bool { self.jewellery() || self.mail() }
    pub fn takes_catalyst(&self, a: &Action) -> bool { self.takes_catalysts() && a.id.starts_with("refined") == (self.game == Game::Poe2 && &*self.class == "Jewels") }
}

/// A line with its numbers raised by so many %: whole ones stay whole, the rest is cut, as the game does.
/// "+178(165-179) to maximum Mana" by 18 is "+210(165-179)": the range is the tier's own.
pub fn raised(line: &str, by: i32) -> String {
    if by == 0 { return line.to_owned() }
    let (ranged, mut first) = (RANGE.is_match(line), true);
    re!(r"(-?[0-9]+(?:\.[0-9]+)?)(\(-?[0-9.]+--?[0-9.]+\))?").replace_all(line, |c: &regex::Captures| {
        // Without ranges only the first number is the mod's: "20% increased Damage for 4 seconds".
        if !(c.get(2).is_some() || (!ranged && std::mem::take(&mut first))) { return c[0].to_owned() }
        let v = n(&c[1]);
        let part = decimals(&c[1]) > 0 || c.get(2).is_some_and(|r| r.as_str().contains('.'));
        format!("{}{}", num(v.signum() * incr_roll(v.abs() + 1e-9, by as f64, if part { 2 } else { 0 })), c.get(2).map_or("", |r| r.as_str()))
    }).into_owned()
}

/// The least a catalyst adds on this item, by its level: Craft of Exile's numbers, GGG publishes none. When that is 1, it's 2 one time in five.
pub fn least(item: &CraftItem) -> i32 { if item.rarity == Rarity::Unique { 1 } else { ((30. * (-item.level as f64 / 30.).exp() - 0.3).floor() as i32).clamp(1, 20) } }

pub const CATALYSING: &str = "Omen of Catalysing Exaltation";
/// What an Omen of Catalysing Exaltation makes likelier on this item, and how many times: Craft of Exile's numbers.
pub fn likelier(item: &CraftItem, omens: &[Omen]) -> Option<(&'static str, f64)> {
    let word = item.catalyst.filter(|_| omens.iter().any(|o| o.name == CATALYSING))?;
    let (to, past) = (item.quality.min(20) as f64, (item.quality - 20).max(0) as f64);
    Some((word, 1. + 0.2 * to + 0.12 * past))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_catalyst_raises_whole_numbers_whole() {
        for (line, by, to) in [
            ("+178(165-179) to maximum Mana", 18, "+210(165-179) to maximum Mana"), ("Regenerate 8.1(6-9.5) Life per second", 20, "Regenerate 9.72(6-9.5) Life per second"),
            ("+3 to Level of all Minion Skills", 20, "+3 to Level of all Minion Skills"), ("20% increased Damage for 4 seconds", 20, "24% increased Damage for 4 seconds"),
            ("-10(-12--8)% to Fire Resistance", 20, "-12(-12--8)% to Fire Resistance"), ("Adds 3(2-4) to 9(8-10) Fire Damage", 40, "Adds 4(2-4) to 12(8-10) Fire Damage"),
        ] { assert_eq!(super::raised(line, by), to) }
    }
}
