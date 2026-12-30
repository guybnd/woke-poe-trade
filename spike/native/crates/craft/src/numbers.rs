//! The item's numbers: damage or defences with its mods, runes and quality now, and
//! the totals a Divine Orb moves.
use crate::catalysts::raised;
use crate::defence::{DefenceBase, Defences};
use crate::divine::{Total, line_totals};
use crate::item::{CraftItem, ItemMod};
use crate::runes::Rune;
use crate::sim::transform;
use crate::text::clean;
use crate::weapon::{WeaponBase, WeaponStats};
use std::collections::HashMap;
use woke_core::Game;

/// What a base brings beyond its mods; at most one of the two.
#[derive(Clone, Debug, Default)]
pub struct BaseNumbers { pub weapon: Option<WeaponBase>, pub defence: Option<DefenceBase> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Numbers { pub weapon: Option<WeaponStats>, pub defence: Option<Defences> }

/// What its runes turn into what ("Fire" into "Lightning").
pub fn transforms<'a>(names: impl IntoIterator<Item = &'a crate::Str>, runes: &[Rune]) -> HashMap<String, String> {
    names.into_iter().filter_map(|n| runes.iter().find(|r| r.name == *n)).flat_map(|r| r.effect.transform.clone()).collect()
}
/// Every line that counts on the item; `more`: a rune's, as if it were in it too.
pub fn stat_lines(item: &CraftItem, runes: &[Rune], more: Option<&Rune>) -> Vec<String> {
    let mut to = transforms(&item.runes, runes);
    if let Some(r) = more { to.extend(r.effect.transform.clone()) }
    // A ring's Evasion on a Grasping Mail is the player's, though it reads as the armour's own.
    let worn = |m: &ItemMod| item.game == Game::Poe2 && &*item.class == "Body Armours" && m.data.as_ref().is_some_and(|d| &*d.family == "IncreasedEvasionRating");
    let mods = item.mods.iter().filter(|m| !m.unrevealed && !worn(m)).flat_map(|m| { let by = item.raise(m); m.lines.iter().map(move |l| raised(l, by)) }).map(|l| transform(&clean(&l), &to));
    let enchants = item.enchant.iter().chain(&item.enchant2).filter(|l| !l.is_empty()).flat_map(|l| l.split('\n').map(clean));
    let socketed = item.runes.iter().filter_map(|n| runes.iter().find(|r| r.name == *n)).chain(more).flat_map(|r| r.lines.iter().cloned());
    mods.chain(item.rune_lines.iter().cloned()).chain(enchants).chain(socketed).collect()
}
impl BaseNumbers {
    /// Damage or defences with these lines, at the item's quality now (a Vaal Orb can raise it),
    /// and with its own implicits where Craft changed them.
    pub fn with(&self, item: &CraftItem, lines: &[String]) -> Numbers {
        let own = item.implicits.as_ref().map(|l| l.iter().map(|l| clean(l)).collect::<Vec<_>>());
        let fixed = |was: &Vec<String>| own.clone().unwrap_or_else(|| was.clone());
        // A catalyst's raises mods, not the base's own numbers.
        let quality = if item.catalyst.is_some() { 0 } else { item.quality };
        Numbers {
            weapon: self.weapon.as_ref().and_then(|w| WeaponBase { quality, fixed: fixed(&w.fixed), ..w.clone() }.with(lines)),
            defence: self.defence.as_ref().map(|d| DefenceBase { quality, fixed: fixed(&d.fixed), ..d.clone() }.with(lines)),
        }
    }
    /// The base's own, with no mods and no quality.
    pub fn bare(&self) -> Numbers {
        Numbers {
            weapon: self.weapon.as_ref().and_then(|w| WeaponBase { quality: 0, fixed: vec![], ..w.clone() }.with(&[])),
            defence: self.defence.as_ref().map(|d| DefenceBase { quality: 0, fixed: vec![], ..d.clone() }.with(&[])),
        }
    }
    /// The totals the Divine view follows.
    pub fn totals(&self, item: &CraftItem, runes: &[Rune]) -> Vec<Total> {
        let lines = stat_lines(item, runes, None);
        let now = self.with(item, &lines);
        let mut out = vec![];
        if let Some(w) = now.weapon { out.extend([("pdps", "Physical DPS", w.pdps), ("edps", "Elemental DPS", w.edps + w.cdps), ("dps", "Total DPS", w.dps)]) }
        if let Some(d) = now.defence { out.extend([("ar", "Armour", d[0]), ("ev", "Evasion", d[1]), ("es", "Energy Shield", d[2])]) }
        out.into_iter().filter(|x| x.2 != 0.).map(|(key, label, value)| Total { key, label, value }).chain(line_totals(&lines)).collect()
    }
}
