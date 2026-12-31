//! Catalysts: quality of one type on a ring, amulet, belt or jewel, which raises the numbers of
//! the modifiers of that type. A type is worded as the copy has it: "Quality (Mana Modifiers): +20%".
use crate::Str;
use crate::actions::{Action, Omen};
use crate::harvest::Counts;
use crate::item::{CraftItem, ItemMod, Rarity};
use crate::pool::{CraftMod, Gen};
use crate::text::{RANGE, clean, decimals, n, re, template, wording};
use std::collections::HashMap;
use std::sync::Arc;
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

/// Which types each modifier counts as, from the mod file.
#[derive(Debug, Default)]
pub struct Types { /** By its text, ranges and all: every one the file has. */ texts: HashMap<Str, Vec<&'static str>>, /** By its words ("# to maximum Life"): the types all those with them share. */ words: HashMap<String, Vec<&'static str>>,
    /** What each counts as in the game's own words, finer than a catalyst's. */ pub counts: Arc<Counts>,
    /** PoE 2: a modifier in fire, cold, lightning and chaos, for Aldur's runes. */ pub elements: Vec<[Option<CraftMod>; 4]> }
impl Types {
    pub fn new(game: Game, texts: &[Str], types: &[(String, Vec<usize>)], counts: Arc<Counts>, elements: Vec<[Option<CraftMod>; 4]>) -> Types {
        let mut of: Vec<Vec<&'static str>> = vec![vec![]; texts.len()];
        for (word, list) in types { if let Some(word) = typed(game, word) { for t in list { of[*t].push(word) } } }
        let mut words: HashMap<String, Vec<&'static str>> = HashMap::new();
        for (t, l) in texts.iter().zip(&of) { words.entry(template(t)).and_modify(|w| w.retain(|x| l.contains(x))).or_insert_with(|| l.clone()); }
        Types { texts: texts.iter().cloned().zip(of).collect(), words, counts, elements }
    }
    pub fn of(&self, m: &CraftMod, word: &str) -> bool {
        by_side(word, Some(m.side)).unwrap_or_else(|| self.texts.get(&m.text).or_else(|| self.words.get(&*m.words)).is_some_and(|l| l.contains(&word)))
    }
    /// The tiers of a modifier this gear can't roll (one an Aldur's rune made), the best first; none for one no rune makes.
    pub fn ladder(&self, d: &CraftMod) -> Vec<Arc<CraftMod>> {
        for k in 0..4 {
            let row = |at: usize| self.elements.get(at).and_then(|e| e[k].as_ref()).filter(|x| x.side == d.side && x.family == d.family && x.words == d.words);
            let Some(at) = (0..self.elements.len()).find(|&at| row(at).is_some_and(|x| x.text == d.text && x.name == d.name && x.level == d.level)) else { continue };
            // One kind of gear's tiers follow each other in the table, the lowest first.
            let up = |a: usize| a > 0 && matches!((row(a - 1), row(a)), (Some(x), Some(y)) if x.level <= y.level);
            let (mut from, mut to) = (at, at);
            while up(from) { from -= 1 }
            while up(to + 1) { to += 1 }
            let mut out: Vec<&CraftMod> = (from..=to).rev().filter_map(row).collect();
            out.dedup_by_key(|x| x.level);
            let own = out.iter().position(|x| x.level == d.level).unwrap_or(0) as i32;
            return out.into_iter().zip(0..).map(|(x, n)| { let mut x = x.clone(); (x.tier, x.tiers) = (d.tier + n - own, d.tiers); Arc::new(x) }).filter(|x| x.tier > 0).collect();
        }
        vec![]
    }
    /// What such a modifier is on the gear of this pool: known there by the one a rune makes it from.
    pub fn turned(&self, d: &CraftMod, rolls: impl Fn(&CraftMod) -> bool) -> Option<Arc<CraftMod>> {
        let of = self.elements.iter().flat_map(|e| (0..4).filter_map(move |k| Some((e[k].as_ref()?, e, k)))).filter(|(x, ..)| x.side == d.side && x.words == d.words);
        let (x, ..) = of.filter(|(_, e, k)| (0..4).any(|j| j != *k && e[j].as_ref().is_some_and(&rolls))).min_by_key(|(x, ..)| (x.name != d.name, x.level != d.level, x.text != d.text))?;
        let mut x = x.clone();
        (x.tier, x.tiers) = (d.tier, d.tiers);
        Some(Arc::new(x))
    }
    /// A mod on the item: by the data's, else its own lines, else what its copy counts it as.
    fn on(&self, m: &ItemMod, word: &'static str) -> bool {
        if m.unscalable { return false }
        if m.typed == Some(word) { return true }
        if let Some(d) = &m.data { return self.of(d, word) }
        if let Some(side) = by_side(word, (!m.unique).then_some(m.side)) { return side }
        self.words.get(&m.lines.iter().map(|l| wording(l)).collect::<Vec<_>>().join("\n")).map_or_else(|| m.tags.iter().any(|t| tags(word).contains(&t.as_str())), |l| l.contains(&word))
    }
    /// A line of no mod we know (a Two-Stone Ring's "to Fire and Cold Resistances"): by what it says.
    fn line(&self, line: &str, word: &str) -> bool {
        if line.contains("Unscalable Value") || by_side(word, None).is_some() { return false }
        let w = wording(line);
        self.words.get(&w).map_or_else(|| w.split(' ').any(|x| x == word), |l| l.contains(&word))
    }
}
/// Which mods a line of the item's raises.
enum Raises { All, Side(Gen), Desecrated, Tag(String) }
impl Raises {
    fn fits(&self, m: &ItemMod, counts: &Counts) -> bool { match self { Raises::All => true, Raises::Side(g) => !m.unique && m.side == *g, Raises::Desecrated => m.desecrated, Raises::Tag(t) => counts.marks(m, t) } }
}
/// "13% increased Explicit Physical Modifier magnitudes", "51% increased Effect of Suffixes", a Helical Ring's "50% increased Suffix Modifier magnitudes": how much, and what.
fn raiser(line: &str) -> Option<(i32, Raises)> {
    if !line.contains("Modifier magnitudes") && !line.contains("Effect of ") { return None }
    let line = clean(line);
    let c = re!(r"^([0-9]+)% (increased|reduced) (?:(Explicit(?: ([A-Za-z ]+))?|Desecrated|(Prefix|Suffix)) Modifier magnitudes|Effect of (Prefix|Suffix)es)$").captures(&line)?;
    let by = n(&c[1]) as i32 * if &c[2] == "reduced" { -1 } else { 1 };
    let what = match (c.get(5).or(c.get(6)).map(|s| s.as_str()), c.get(4)) {
        (Some("Prefix"), _) => Raises::Side(Gen::Prefix),
        (Some(_), _) => Raises::Side(Gen::Suffix),
        (_, Some(t)) => Raises::Tag(match t.as_str() { "Defence" => "defences".into(), t => t.to_lowercase().replace(' ', "_") }),
        _ if &c[3] == "Desecrated" => Raises::Desecrated,
        _ => Raises::All,
    };
    Some((by, what))
}
/// The types that go by a mod's side alone (PoE 1); none for any other.
fn by_side(word: &str, side: Option<Gen>) -> Option<bool> { match word { PREFIX => Some(side == Some(Gen::Prefix)), SUFFIX => Some(side == Some(Gen::Suffix)), _ => None } }
/// What a copy's heading says of a mod of this type.
fn tags(word: &'static str) -> Vec<&'static str> { match word { "Life and Mana" => vec!["Life", "Mana"], "Defence" | "Armour, Evasion and Energy Shield" => vec!["Defences"], w => vec![w] } }

impl CraftItem {
    /// How much this mod is raised, in %: by the item's catalyst quality, by its other mods, and by what only its copy tells of.
    pub fn raise(&self, m: &ItemMod) -> i32 { if m.unscalable { 0 } else { self.by_catalyst(m) + self.by_mods(m).iter().map(|x| x.1).sum::<i32>() + m.more } }
    /// The same in words.
    pub fn raised_by(&self, m: &ItemMod) -> String {
        let mut by: Vec<String> = self.by_mods(m).into_iter().map(|x| x.0).collect();
        let quality = self.by_catalyst(m);
        if quality > 0 { by.insert(0, format!("{quality}% {} quality", self.catalyst.unwrap_or(""))) }
        if m.more > 0 { by.push(format!("{}% more in its copy", m.more)) }
        format!("Raised by: {}", by.join(" · "))
    }
    /// The item's lines that raise this mod ("13% increased Explicit Physical Modifier magnitudes"), and by how much: they add up.
    fn by_mods(&self, m: &ItemMod) -> Vec<(String, i32)> {
        if m.unscalable || m.unrevealed || m.lines.iter().any(|l| raiser(l).is_some()) { return vec![] }
        let all = self.mods.iter().filter(|x| !x.unrevealed).flat_map(|x| &x.lines).chain(self.rune_says()).chain(self.implicits.as_ref().unwrap_or(&self.implicit_rolls));
        all.filter_map(|l| { let (by, what) = raiser(l)?; what.fits(m, &self.types.counts).then(|| (clean(l), by)) }).collect()
    }
    /// What its copy says raises its mods ("— 51% Increased") past what we can tell from its own lines.
    pub(crate) fn told(mut self) -> CraftItem {
        for at in 0..self.mods.len() {
            let Some(by) = self.mods[at].heading.take() else { continue };
            let known: i32 = self.by_mods(&self.mods[at]).iter().map(|x| x.1).sum();
            if self.quality > 0 && by - known == self.quality { self.mods[at].typed = self.catalyst }
            self.mods[at].more = (by - self.raise(&self.mods[at])).max(0);
        }
        self
    }
    /// How much its catalyst quality raises this mod, in %; 0 when it isn't of the type.
    pub fn by_catalyst(&self, m: &ItemMod) -> i32 { self.catalyst.filter(|w| self.types.on(m, w)).map_or(0, |_| self.quality) }
    /// The same for one of its implicits.
    pub fn raise_line(&self, line: &str) -> i32 { self.catalyst.filter(|w| self.types.line(line, w)).map_or(0, |_| self.quality) }
    /// The most quality it takes without a Vaal Infuser: a Breach Ring's own implicit makes it more.
    pub fn top_quality(&self) -> i32 {
        let more = self.implicit_rolls.iter().chain(self.mods.iter().flat_map(|m| &m.lines)).filter_map(|l| re!(r"^\+([0-9]+)% to Maximum Quality$").captures(l)).map(|c| n(&c[1]) as i32).sum::<i32>();
        // Ixchel's Temptation: "Maximum Quality is 200%"; a Legacy of Serle's Grit in a mace: 40%.
        let set = self.mods.iter().flat_map(|m| &m.lines).chain(self.rune_says()).filter_map(|l| re!(r"^Maximum Quality is ([0-9]+)%$").captures(l)).map(|c| n(&c[1]) as i32).max();
        set.unwrap_or(20) + more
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
    let up = |v: &str, range: Option<regex::Match>| {
        let range = range.map_or("", |r| r.as_str());
        let x = n(v);
        format!("{}{range}", num(x.signum() * incr_roll(x.abs() + 1e-9, by as f64, if decimals(v) > 0 || range.contains('.') { 2 } else { 0 })))
    };
    // A number, or two that go together: "Adds 4 to 14".
    re!(r"(-?[0-9]+(?:\.[0-9]+)?)(\(-?[0-9.]+--?[0-9.]+\))?(?: to ([0-9]+(?:\.[0-9]+)?)(\(-?[0-9.]+--?[0-9.]+\))?)?").replace_all(line, |c: &regex::Captures| {
        // Without ranges only the first is the mod's: "20% increased Damage for 4 seconds".
        if !(c.get(2).is_some() || c.get(4).is_some() || (!ranged && std::mem::take(&mut first))) { return c[0].to_owned() }
        format!("{}{}", up(&c[1], c.get(2)), c.get(3).map_or(String::new(), |b| format!(" to {}", up(b.as_str(), c.get(4)))))
    }).into_owned()
}

/// The least a catalyst adds on this item, by its level: Craft of Exile's numbers, GGG publishes none. When that is 1, it's 2 one time in five.
pub fn least(item: &CraftItem) -> i32 { if item.rarity == Rarity::Unique { 1 } else { ((30. * (-item.level as f64 / 30.).exp() - 0.3).floor() as i32).clamp(1, 20) } }

pub const CATALYSING: &str = "Omen of Catalysing Exaltation";
/// What an Omen of Catalysing Exaltation makes likelier on this item, and how many times: Craft of Exile's numbers.
pub fn likelier(item: &CraftItem, omens: &[Omen]) -> Option<(&'static str, f64)> {
    let word = item.catalyst.filter(|_| item.quality > 0 && omens.iter().any(|o| o.name == CATALYSING))?;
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
            ("-10(-12--8)% to Fire Resistance", 20, "-12(-12--8)% to Fire Resistance"), ("Adds 4 to 14 Physical Damage to Attacks", 20, "Adds 4 to 16 Physical Damage to Attacks"), ("Adds 5 to 12(10-13) Cold Damage", 20, "Adds 6 to 14(10-13) Cold Damage"), ("Adds 3(2-4) to 9(8-10) Fire Damage", 40, "Adds 4(2-4) to 12(8-10) Fire Damage"),
        ] { assert_eq!(super::raised(line, by), to) }
    }
}
