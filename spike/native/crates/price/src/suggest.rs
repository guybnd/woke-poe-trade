//! "Add a mod" before anything is typed (TypeScript's add-mod-suggest.ts): the
//! stats your active PoB build has first; with no build, ones like those
//! already picked and the ones that sell on this gear. Only mods the item can
//! roll are offered.

use crate::actions::Tiers;
use crate::add::{Hit, Index};
use crate::filters::types::AddedModKind::Explicit;
use crate::filters::wanted;
use crate::tables::Tables;
use regex::Regex;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::modifiers::ModifierType;
use woke_core::{Game, GameData};

const LIMIT: usize = 8;

/// A line's wording without its numbers or their plus: "+(30-39) to maximum
/// Life" and "+# to maximum Life" are both "# to maximum life".
pub fn key(text: &str) -> String {
    static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\+?\(-?[0-9.]+--?[0-9.]+\)|[+-]?[0-9]+(?:\.[0-9]+)?").unwrap());
    NUMBER.replace_all(text, "#").replace("+#", "#").to_lowercase().trim().to_owned()
}

/// What this item can roll, as keys in the file's order; `None` for one with no
/// mod list (a map, a flask, a unique). Reads a file: not for the window's thread.
pub fn rolls(data: &Path, game: Game, tiers: &Tiers, item: &ParsedItem) -> Option<Vec<String>> {
    if item.rarity == Some(ItemRarity::Unique) { return None }
    class_rolls(data, game, tiers, item)
}
/// What any rare of its kind can roll, for a unique as well.
pub fn class_rolls(data: &Path, game: Game, tiers: &Tiers, item: &ParsedItem) -> Option<Vec<String>> {
    let class = tiers.class_key(item)?;
    #[derive(Deserialize)]
    struct Gear { mods: Vec<Vec<f64>>, #[serde(default)] desecrated: Vec<Vec<f64>>, #[serde(default)] otherworldly: Vec<Vec<f64>> }
    #[derive(Deserialize)]
    struct File { texts: Vec<String>, classes: HashMap<String, Gear>, coins: Option<Gear> }
    let mut file: File = crate::tables::read(data, if game == Game::Poe2 { "poe2/mod-tiers.json" } else { "craft-mods.json" }).ok()?;
    let gear = if class == "coins" { file.coins? } else { file.classes.remove(class)? };
    let texts = gear.mods.iter().chain(&gear.desecrated).chain(&gear.otherworldly).filter_map(|m| file.texts.get(*m.get(3)? as usize));
    Some(once(texts.flat_map(|t| t.split('\n')).map(key)))
}
/// Each one's first place.
fn once(all: impl Iterator<Item = String>) -> Vec<String> {
    let mut seen = HashSet::new();
    all.filter(|k| seen.insert(k.clone())).collect()
}

/// The PoB slots an item of this category goes in.
fn slots(category: &str) -> &'static [&'static str] {
    match category {
        "Helmet" => &["Helmet"],
        "Body Armour" => &["Body Armour"],
        "Gloves" => &["Gloves"],
        "Boots" => &["Boots"],
        "Belt" => &["Belt"],
        "Amulet" => &["Amulet"],
        "Ring" => &["Ring 1", "Ring 2", "Ring 3"],
        "Shield" | "Quiver" | "Fishing Rod" | "Focus" | "Buckler" => &["Weapon 2"],
        "Jewel" | "Abyss Jewel" => &["Jewel"],
        "Claw" | "Bow" | "Sceptre" | "Wand" | "Staff" | "Warstaff" | "Dagger" | "Rune Dagger" | "One-Handed Axe" | "Two-Handed Axe" | "One-Handed Mace"
        | "Two-Handed Mace" | "One-Handed Sword" | "Two-Handed Sword" | "Crossbow" | "Spear" | "Flail" | "Talisman" | "TrapTool" => &["Weapon 1", "Weapon 2"],
        _ => &[],
    }
}

/// The build's stats, most wanted first: the ones on its rares in this item's
/// slot, then those on the most pieces. `gear`: each piece's slot and its text.
pub fn build_stats(data: &GameData, gear: &[(String, String)], item: &ParsedItem) -> Vec<String> {
    let own = item.category.as_ref().map_or(&[][..], |c| slots(c.as_str()));
    let mut weight: Vec<(String, u32)> = Vec::new();
    for (slot, text) in gear {
        let Ok(piece) = woke_core::parser::parse(data, text) else { continue };
        let adds = if own.contains(&slot.as_str()) { 10 } else { 1 };
        let mut had = HashSet::new();
        for s in piece.stats_by_type.iter().filter(|s| !matches!(s.kind, ModifierType::Implicit | ModifierType::Enchant | ModifierType::Pseudo)) {
            if !had.insert(&s.stat.ref_) { continue }
            match weight.iter_mut().find(|w| w.0 == s.stat.ref_) { Some(w) => w.1 += adds, None => weight.push((s.stat.ref_.clone(), adds)) }
        }
    }
    weight.sort_by(|a, b| b.1.cmp(&a.1));
    weight.into_iter().map(|w| w.0).collect()
}

/// Jewels have no list of wanted mods: the ones that sell on them.
const JEWELS: [&str; 12] = [
    "#% increased maximum Life", "#% increased maximum Energy Shield", "#% to Global Critical Strike Multiplier", "#% increased Attack Speed",
    "#% to Damage over Time Multiplier", "# to maximum Life", "#% to Critical Strike Multiplier with Elemental Skills", "#% increased Cast Speed",
    "Minions have #% increased maximum Life", "#% to all Elemental Resistances", "# to maximum Energy Shield", "Adds # to # Lightning Damage to Attacks",
];
const JEWELS2: [&str; 10] = [
    "#% increased Critical Damage Bonus", "#% increased Attack Speed", "#% increased Cast Speed",
    "#% increased maximum Energy Shield", "Minions have #% increased maximum Life", "Minions deal #% increased Damage",
    "#% increased Magnitude of Ailments you inflict", "#% increased Spell Damage", "#% increased Area of Effect", "#% increased Elemental Damage",
];
/// The mods that sell on this kind of gear.
pub fn popular(tables: &Tables, item: &ParsedItem, poe2: bool) -> Vec<String> {
    let owned = |l: &[&str]| l.iter().map(|s| s.to_string()).collect();
    match item.category.as_ref().map(|c| c.as_str()) {
        Some("Jewel" | "Abyss Jewel") => if poe2 { owned(&JEWELS2) } else { owned(&JEWELS) },
        Some(_) => wanted::list_of(tables, item).map_or(vec![], |l| l.wanted.clone()),
        None => vec![],
    }
}

/// Words that say nothing of what a stat is about.
const PLAIN: [&str; 31] = ["to", "of", "with", "and", "the", "your", "you", "have", "has", "all", "adds", "increased", "reduced", "more", "less", "chance", "maximum", "damage",
    "total", "level", "gain", "as", "for", "on", "per", "second", "rating", "a", "an", "deal", "from"];
/// Fire Resistance is like Cold Resistance before it's like fire damage.
const TYPES: [&str; 6] = ["fire", "cold", "lightning", "chaos", "physical", "elemental"];
fn about(text: &str) -> Vec<String> {
    let text = text.to_lowercase();
    text.split(|c: char| !c.is_ascii_lowercase()).filter(|w| w.len() > 2 && !PLAIN.contains(w)).map(|w| w.strip_suffix('s').unwrap_or(w).to_owned()).collect()
}
fn likeness(text: &str, picked: &HashSet<String>) -> usize {
    about(text).iter().filter(|w| picked.contains(*w)).map(|w| if TYPES.contains(&w.as_str()) { 1 } else { 3 }).sum()
}

/// A total in the list counts these already.
fn counted(total: &str) -> &'static [&'static str] {
    const ALL: [&str; 8] = ["#% to fire resistance", "#% to cold resistance", "#% to lightning resistance", "#% to all elemental resistances",
        "#% to fire and cold resistances", "#% to fire and lightning resistances", "#% to cold and lightning resistances", "#% to chaos resistance"];
    match total {
        "# total maximum life" => &["# to maximum life"],
        "# total maximum mana" => &["# to maximum mana"],
        "# total maximum energy shield" => &["# to maximum energy shield"],
        "#% total elemental resistance" => ALL.split_at(7).0,
        "#% total resistance" => &ALL,
        "#% total to chaos resistance" => &["#% to chaos resistance"],
        "# total to strength" => &["# to strength"],
        "# total to dexterity" => &["# to dexterity"],
        "# total to intelligence" => &["# to intelligence"],
        "# total to all attributes" => &["# to all attributes"],
        _ => &[],
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum From { Build, Like, Popular }
impl From {
    pub fn label(self) -> &'static str { match self { From::Build => "Your Build", From::Like => "Like Your Picks", From::Popular => "Popular" } }
}

/// What the list goes by, read once for an item.
#[derive(Debug, Clone, Default)]
pub struct Known { pub rolls: Vec<String>, pub build: Vec<String>, pub popular: Vec<String> }

/// The list for an empty box. `have`: the stats on the item's list or added
/// already; `picked`: those of them ticked.
pub fn suggest(index: &Index, k: &Known, have: &[&str], picked: &[&str]) -> Vec<(Hit, From)> { suggest_up_to(LIMIT, index, k, have, picked) }
/// The same, as long as `limit`.
pub fn suggest_up_to(limit: usize, index: &Index, k: &Known, have: &[&str], picked: &[&str]) -> Vec<(Hit, From)> {
    let mut l = Listed {
        by_key: index.explicit_by_key(), rolls: k.rolls.iter().map(String::as_str).collect(), index,
        taken: have.iter().flat_map(|h| { let k = key(h); let more = counted(&k); std::iter::once(k).chain(more.iter().map(|m| m.to_string())) }).collect(),
        out: vec![], limit,
    };
    for s in &k.build { l.add(s, From::Build); }
    if l.out.is_empty() {
        let words: HashSet<String> = picked.iter().flat_map(|p| about(p)).collect();
        let mut like: Vec<(String, usize)> = once(k.popular.iter().chain(&k.rolls).map(|s| key(s))).into_iter().map(|s| { let n = likeness(&s, &words); (s, n) }).filter(|x| x.1 > 0).collect();
        like.sort_by(|a, b| b.1.cmp(&a.1));
        // Half the list at most: the popular ones follow.
        let mut left = LIMIT / 2;
        for (s, _) in like {
            if left == 0 { break }
            if l.add(&s, From::Like) { left -= 1 }
        }
    }
    for s in &k.popular { l.add(s, From::Popular); }
    l.out
}
struct Listed<'a> { index: &'a Index, by_key: &'a HashMap<String, usize>, rolls: HashSet<&'a str>, taken: HashSet<String>, out: Vec<(Hit, From)>, limit: usize }
impl Listed<'_> {
    fn add(&mut self, text: &str, from: From) -> bool {
        let k = key(text);
        if self.out.len() >= self.limit || self.taken.contains(&k) || !self.rolls.contains(k.as_str()) { return false }
        let Some(&at) = self.by_key.get(&k) else { return false };
        let own = key(self.index.stat_ref(at));
        if self.taken.contains(&own) { return false }
        self.taken.extend([k, own]);
        self.out.push((Hit::of(at, Explicit), from));
        true
    }
}
