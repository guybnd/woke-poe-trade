//! Harvest's crafts (PoE 1), and what each modifier counts as for them: from the game's own tables.
//! Not said anywhere, so estimates: how the sure modifier is picked (by weight here), which one goes
//! for the one added, and what a "similar tier" is (the same one here).
use crate::Str;
use crate::actions::{Action, Group, Op};
use crate::item::{CraftItem, ItemMod, Rarity};
use crate::metamods::kept;
use crate::pool::{CraftMod, ModPool};
use crate::text::{template, wording};
use std::collections::HashMap;
use std::sync::Arc;
use woke_core::Game;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Harvest {
    /** Reforges with one modifier of this type for sure. */ With(&'static str),
    /** Reforges with those sharing a type with one on the item so many times as often. */ Same(f64),
    /** Adds one of this type for another. */ Add(&'static str),
    /** Another element's: "Resistance" or "Damage", from, to. */ Turn(&'static str, &'static str, &'static str),
    /** Other influences, reforged with their modifiers. */ Influences,
}
/// The type of the modifiers only an influenced item has.
pub const INFLUENCE: &str = "influence";
impl Harvest {
    /// The type of the modifier it's sure to bring.
    pub fn sure(self) -> Option<&'static str> { match self { Harvest::With(t) | Harvest::Add(t) => Some(t), _ => None } }
    /// The element it turns one to.
    pub fn turns_to(self) -> Option<&'static str> { if let Harvest::Turn(.., to) = self { Some(to) } else { None } }
    /// What its part of the menu is called.
    pub fn head(self) -> &'static str {
        match self { Harvest::With(_) => "Reforge with", Harvest::Same(_) => "Reforge, same types", Harvest::Add(_) => "Add, and remove another", Harvest::Turn("Damage", ..) => "Change damage", Harvest::Turn(..) => "Change resistance", Harvest::Influences => "Influence" }
    }
    /// What it is there.
    pub fn word(self) -> String {
        match self { Harvest::With(t) | Harvest::Add(t) => type_word(t), Harvest::Same(k) => if k > 1. { "More likely" } else { "Less likely" }.into(), Harvest::Turn(_, a, b) => format!("{a} to {b}"), Harvest::Influences => "Randomise".into() }
    }
}
/// "defences" is "Defence".
pub fn type_word(t: &str) -> String { if t == "defences" { return "Defence".into() } let mut c = t.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect()) }
fn a_an(word: &str) -> &'static str { if word.starts_with(['A', 'E', 'I']) { "an" } else { "a" } }

const WILD: &str = "Wild Crystallised Lifeforce";
const VIVID: &str = "Vivid Crystallised Lifeforce";
const PRIMAL: &str = "Primal Crystallised Lifeforce";
const SACRED: &str = "Sacred Crystallised Lifeforce";
const RANCOUR: &str = "Crystallised Rancour";
const WITH: [(&str, i32, &str, i32); 16] = [
    ("fire", 50, WILD, 0), ("cold", 50, VIVID, 0), ("lightning", 50, PRIMAL, 0), ("physical", 50, VIVID, 0), ("life", 75, WILD, 0), ("defences", 75, PRIMAL, 0), ("chaos", 100, VIVID, 0), ("attack", 75, WILD, 0),
    ("caster", 75, PRIMAL, 0), ("speed", 150, VIVID, 0), ("critical", 150, PRIMAL, 0), ("minion", 200, PRIMAL, 3), ("elemental", 200, WILD, 1), ("attribute", 200, VIVID, 2), ("mana", 200, PRIMAL, 2), ("drop", 200, VIVID, 1),
];
const ADD: [(&str, i32, &str); 11] = [
    ("fire", 15000, WILD), ("cold", 15000, VIVID), ("lightning", 15000, PRIMAL), ("physical", 15000, VIVID), ("life", 17500, WILD), ("defences", 17500, PRIMAL), ("chaos", 17500, VIVID), ("attack", 17500, WILD),
    ("caster", 17500, PRIMAL), ("speed", 20000, VIVID), ("critical", 20000, PRIMAL),
];
const ELEMENTS: [(&str, &str); 3] = [("Fire", WILD), ("Cold", PRIMAL), ("Lightning", VIVID)];

/// Its crafts for gear, the first as the family's own: "harvest", then "harvest:with-cold".
pub fn crafts() -> Vec<Action> {
    const RARE: &[Rarity] = &[Rarity::Rare];
    const MODDED: &[Rarity] = &[Rarity::Magic, Rarity::Rare];
    let made = |how: Harvest, id: &str, name: String, takes, op, text: String, cost: Vec<(i32, &'static str)>| {
        let id = if id == "with-fire" { "harvest".to_owned() } else { format!("harvest:{id}") };
        let rolls = (op == Op::Reroll).then_some((4, 6));
        Action { harvest: Some(how), rolls, cost, ..Action::new(Game::Poe1, &id, &name, Group::Craft, takes, op, &text) }
    };
    let more = |mut cost: Vec<(i32, &'static str)>, n: i32, of| { if n > 0 { cost.push((n, of)) } cost };
    let with = |t: &'static str, cost| { let w = type_word(t); made(Harvest::With(t), &format!("with-{t}"), format!("Reforge {w}"), RARE, Op::Reroll, format!("Reforge a Rare item with random modifiers, including {} {w} modifier", a_an(&w)), cost) };
    let mut out: Vec<Action> = WITH.iter().map(|&(t, n, of, rancour)| with(t, more(vec![(n, of)], rancour, RANCOUR))).collect();
    for (k, id, word) in [(10., "same", "more"), (0.1, "other", "less")] { out.push(made(Harvest::Same(k), id, format!("Reforge, same types {word} likely"), RARE, Op::Reroll, format!("Reforge a Rare item, being {word} likely to receive the same modifier types"), vec![(200, WILD)])) }
    for (t, n, of) in ADD { let w = type_word(t); out.push(made(Harvest::Add(t), &format!("add-{t}"), format!("Add {w}"), MODDED, Op::Swap, format!("Add a new {w} modifier and remove another random modifier from a non-Influenced item"), vec![(n, of), (1, SACRED)])) }
    for what in ["Resistance", "Damage"] {
        for (to, has) in ELEMENTS { for (from, takes) in ELEMENTS.into_iter().filter(|e| e.0 != to) {
            let id = format!("{}-{from}-{to}", what).to_lowercase();
            let cost = more(vec![(300, takes), (300, has)], (what == "Damage") as i32, RANCOUR);
            out.push(made(Harvest::Turn(what, from, to), &id, format!("{from} to {to} {what}"), MODDED, Op::Flux, format!("Change a modifier that grants {from} {what} into a similar-tier modifier that grants {to} {what}"), cost));
        } }
    }
    out.push(made(Harvest::Influences, "influences", "Randomise influences".into(), &[Rarity::Normal, Rarity::Magic, Rarity::Rare], Op::Reroll, "Randomise the Influence types on an Influenced Normal, Magic or Rare Item, as well as reforging the item with new random modifiers".into(), vec![(1000, PRIMAL)]));
    out.push(with(INFLUENCE, vec![(5000, PRIMAL), (1, SACRED)]));
    out
}

/// What each modifier counts as ("fire", "life"), and those of one kind in each element.
#[derive(Debug, Default)]
pub struct Counts { names: Vec<String>, texts: HashMap<Str, u64>, /** By its words: what all those with them share. */ words: HashMap<String, u64>, /** Of what, its element, and whose twin it is. */ turns: Vec<(String, String, String)>, turned: HashMap<Str, Vec<usize>> }
impl Counts {
    pub fn new(texts: &[Str], tags: &[(String, Vec<usize>)], turns: &[(String, String, String, Vec<usize>)]) -> Counts {
        let mut out = Counts { names: tags.iter().map(|t| t.0.clone()).collect(), turns: turns.iter().map(|t| (t.0.clone(), t.1.clone(), t.2.clone())).collect(), ..Counts::default() };
        for (n, t) in tags.iter().enumerate().take(64) { for at in &t.1 { *out.texts.entry(texts[*at].clone()).or_default() |= 1 << n } }
        if !tags.is_empty() { for t in texts { let on = out.texts.get(t).copied().unwrap_or(0); out.words.entry(template(t)).and_modify(|w| *w &= on).or_insert(on); } }
        for (n, t) in turns.iter().enumerate() { for at in &t.3 { out.turned.entry(texts[*at].clone()).or_default().push(n) } }
        out
    }
    fn of(&self, m: &CraftMod) -> u64 { self.texts.get(&m.text).copied().unwrap_or(0) }
    /// A mod on the item: by the data's, else its own lines, else what its copy counts it as.
    fn has(&self, m: &ItemMod) -> u64 {
        if m.unrevealed { return 0 }
        if let Some(d) = &m.data { return self.texts.get(&d.text).or_else(|| self.words.get(&*d.words)).copied().unwrap_or(0) }
        let words = m.lines.iter().map(|l| wording(l)).collect::<Vec<_>>().join("\n");
        self.words.get(&words).copied().unwrap_or_else(|| m.tags.iter().fold(0, |n, t| n | self.bit(&t.to_lowercase())))
    }
    fn bit(&self, tag: &str) -> u64 { self.names.iter().position(|n| n == tag).map_or(0, |n| 1 << n) }
    /// Whether a mod on the item counts as this.
    pub fn marks(&self, m: &ItemMod, tag: &str) -> bool { self.has(m) & self.bit(tag) != 0 }
    /// The file says nothing of what they count as.
    pub fn empty(&self) -> bool { self.names.is_empty() }
    /// The file says which modifiers have this one.
    pub fn knows(&self, tag: &str) -> bool { self.names.iter().any(|n| n == tag) }
    pub fn is(&self, m: &CraftMod, tag: &str) -> bool { if tag == INFLUENCE { m.influence } else { self.names.iter().position(|n| n == tag).is_some_and(|n| self.of(m) >> n & 1 == 1) } }
    pub fn share(&self, m: &CraftMod, types: u64) -> bool { self.of(m) & types != 0 }
    /// Every type its modifiers have.
    pub fn on<'a>(&self, mods: impl IntoIterator<Item = &'a ItemMod>) -> u64 { mods.into_iter().fold(0, |n, m| n | self.has(m)) }
    fn sets(&self, m: &CraftMod) -> &[usize] { self.turned.get(&m.text).map_or(&[], |l| l) }
}
/// The other element's modifier Harvest makes of the one at this place, of the same tier or the nearest.
pub fn turned(item: &CraftItem, pool: &ModPool, at: usize, what: &str, from: &str, to: &str) -> Option<Arc<CraftMod>> {
    let (m, k) = (&item.mods[at], &pool.counts);
    let own = m.data.as_ref().filter(|_| !m.crafted && !m.unique && !kept(item)[at])?;
    let twins: Vec<&str> = k.sets(own).iter().map(|&n| &k.turns[n]).filter(|t| t.0 == what && t.1 == from).map(|t| &*t.2).collect();
    let is = |x: &CraftMod| k.sets(x).iter().map(|&n| &k.turns[n]).any(|t| t.0 == what && t.1 == to && twins.contains(&&*t.2));
    // An essence's has no tier of its own: the rolled one's of the same words, else by its level.
    let tier = if pool.mods.iter().any(|x| Arc::ptr_eq(x, own)) { Some(own.tier) } else { pool.mods.iter().find(|x| x.side == own.side && x.text == own.text).map(|x| x.tier) };
    let new = pool.mods.iter().filter(|x| x.side == m.side && x.influence == own.influence && is(x)).min_by_key(|x| (tier.map_or(0, |t| (x.tier - t).abs()), (x.level - own.level).abs()))?;
    let taken = item.mods.iter().enumerate().any(|(i, x)| i != at && x.data.as_ref().is_some_and(|d| new.clashes(d.families())));
    (!taken).then(|| new.clone())
}
