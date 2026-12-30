//! PoE 1's bench mods that change what a currency may touch: "Prefixes /
//! Suffixes Cannot Be Changed" and "Cannot roll Attack / Caster Modifiers"
//! (poewiki's Metamod table, 3.30):
//! - Chaos, Alteration, Scouring, Annulment, Divine and a Vaal Orb's reroll keep
//!   the locked side; its open slots can still fill.
//! - Augmentation, Regal and Exalted never add a blocked type. A reroll does
//!   once the block itself is rerolled away: it is a suffix, so only
//!   "Suffixes Cannot Be Changed" keeps it.
//! - Removing a mod, or corrupting, takes no notice of the blocks.
//! - Essences refuse the item.
//!
//! "1 / 2 Prefix Modifiers cannot be changed" (3.30) lock mods picked at random: each press
//! picks them anew (open: the game may pick them once). An essence refuses them.
use crate::item::{CraftItem, ItemMod};
use crate::pool::{CraftMod, Gen};
use crate::text::re;
use woke_core::Game;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocked { Attack, Caster }
impl Blocked { pub fn word(self) -> &'static str { match self { Blocked::Attack => "attack", Blocked::Caster => "caster" } } }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Metamods { /** The sides whose mods stay. */ pub keeps: Vec<Gen>, /** The types that can't be added. */ pub blocks: Vec<Blocked>, /** How many of a side's stay, whichever. */ pub some: Vec<(Gen, usize)> }

fn lock(line: &str) -> Option<Gen> {
    let c = re!(r"^(?i-u:(?:(Prefix|Suffix)es|(Prefix|Suffix) Modifiers) Cannot Be Changed)$").captures(line)?;
    Some(if c.get(1).or(c.get(2))?.as_str().eq_ignore_ascii_case("prefix") { Gen::Prefix } else { Gen::Suffix })
}
fn counted_lock(line: &str) -> Option<(Gen, usize)> {
    let c = re!(r"^(?i-u:([0-9]+) (Prefix|Suffix) Modifiers? Cannot Be Changed)$").captures(line)?;
    Some((if c[2].eq_ignore_ascii_case("prefix") { Gen::Prefix } else { Gen::Suffix }, c[1].parse().ok()?))
}
fn block(line: &str) -> Option<Blocked> {
    let c = re!(r"^(?i-u:Cannot roll (Attack|Caster) Mod(?:ifier)?s)$").captures(line)?;
    Some(if c[1].eq_ignore_ascii_case("attack") { Blocked::Attack } else { Blocked::Caster })
}
fn once<T: PartialEq>(list: &mut Vec<T>, x: T) { if !list.contains(&x) { list.push(x) } }

pub fn metamods<'a>(game: Game, mods: impl IntoIterator<Item = &'a ItemMod>) -> Metamods {
    let mut out = Metamods::default();
    if game == Game::Poe2 { return out }
    for line in mods.into_iter().flat_map(|m| &m.lines) {
        if let Some(g) = lock(line) { once(&mut out.keeps, g) }
        if let Some(b) = block(line) { once(&mut out.blocks, b) }
        if let Some(s) = counted_lock(line) { once(&mut out.some, s) }
    }
    out
}
/// The types a base's implicit keeps off it (a Kinetic Wand's). No currency takes these away.
pub fn implicit_blocks(game: Game, lines: &[String]) -> Vec<Blocked> {
    if game == Game::Poe2 { vec![] } else { lines.iter().filter_map(|l| block(l)).collect() }
}
/// The types the item can't roll with these of its mods on it.
pub fn blocks_on<'a>(item: &CraftItem, mods: impl IntoIterator<Item = &'a ItemMod>) -> Vec<Blocked> {
    let mut out = vec![];
    for b in item.cannot_roll.iter().copied().chain(metamods(item.game, mods).blocks) { once(&mut out, b) }
    out
}
pub fn is_block(m: &ItemMod) -> bool { m.lines.iter().any(|l| block(l).is_some()) }
/// Which mods a currency can't take off or change: fractured ones, and a locked side's.
pub fn kept(item: &CraftItem) -> Vec<bool> {
    let meta = metamods(item.game, &item.mods);
    // As many as the side has: all of them.
    let all = |g: Gen| meta.some.iter().any(|s| s.0 == g && s.1 >= can_stay(item, g));
    item.mods.iter().map(|m| m.fractured || m.stays || meta.keeps.contains(&m.side) || all(m.side)).collect()
}
/// How many of a side's mods a counted lock picks from: a fractured one stays anyway.
fn can_stay(item: &CraftItem, g: Gen) -> usize { item.mods.iter().filter(|m| m.side == g && !m.fractured).count() }
/// How likely each mod is one a currency can take or change: 0 for one that stays; with "1 Prefix Modifier cannot be
/// changed" on three prefixes, 2 in 3 for each, until the press has picked.
pub fn leaves(item: &CraftItem) -> Vec<f64> {
    let some = if item.mods.iter().any(|m| m.stays) { vec![] } else { metamods(item.game, &item.mods).some };
    let free = |g: Gen| 1. - some.iter().filter(|s| s.0 == g).map(|s| s.1).sum::<usize>() as f64 / can_stay(item, g).max(1) as f64;
    kept(item).iter().zip(&item.mods).map(|(k, m)| if *k { 0. } else { free(m.side).max(0.) }).collect()
}
/// The item with the mods picked that a "1 Prefix Modifier cannot be changed" keeps this time.
pub fn picked(item: &CraftItem, rnd: &mut dyn FnMut() -> f64) -> Option<CraftItem> {
    let some = metamods(item.game, &item.mods).some;
    if some.is_empty() { return None }
    let mut out = item.clone();
    for (g, k) in some {
        let mut can: Vec<usize> = (0..out.mods.len()).filter(|&i| out.mods[i].side == g && !out.mods[i].fractured).collect();
        for _ in 0..k { if can.is_empty() { break } let i = can.remove((rnd() * can.len() as f64) as usize); out.mods[i].stays = true }
    }
    Some(out)
}
/// Every way that pick can fall, each as likely; the item alone where nothing is picked.
pub fn ways(item: &CraftItem) -> Vec<CraftItem> {
    let mut out = vec![item.clone()];
    if item.mods.iter().any(|m| m.stays) { return out }
    for (g, k) in metamods(item.game, &item.mods).some {
        let can: Vec<usize> = (0..item.mods.len()).filter(|&i| item.mods[i].side == g && !item.mods[i].fractured).collect();
        let sets = some_of(&can, k);
        out = out.iter().flat_map(|w| sets.iter().map(|s| { let mut w = w.clone(); for &i in s { w.mods[i].stays = true } w })).collect();
    }
    out
}
/// Every set of so many of these, or all of them.
pub fn some_of(list: &[usize], n: usize) -> Vec<Vec<usize>> {
    (0u32..1 << list.len()).filter(|x| x.count_ones() as usize == n.min(list.len())).map(|x| list.iter().enumerate().filter(|(k, _)| x >> k & 1 == 1).map(|k| *k.1).collect()).collect()
}
/// The type that keeps a mod from being added.
pub fn blocked_by(m: &CraftMod, blocks: &[Blocked]) -> Option<Blocked> {
    blocks.iter().copied().find(|b| match b { Blocked::Attack => m.attack, Blocked::Caster => m.caster })
}
/// The item's line that stops an essence.
pub fn essence_stopper(item: &CraftItem) -> Option<&str> {
    if item.game == Game::Poe2 { return None }
    item.mods.iter().flat_map(|m| &m.lines).find(|l| lock(l).is_some() || counted_lock(l).is_some() || block(l).is_some()).map(String::as_str)
}
/// "prefixes", "prefixes and suffixes".
pub fn sides_text(sides: &[Gen]) -> String { sides.iter().map(|s| format!("{}es", s.word())).collect::<Vec<_>>().join(" and ") }
/// "attack modifiers", "attack and caster modifiers".
pub fn types_text(types: &[Blocked], join: &str) -> String { format!("{} modifiers", types.iter().map(|t| t.word()).collect::<Vec<_>>().join(&format!(" {join} "))) }
