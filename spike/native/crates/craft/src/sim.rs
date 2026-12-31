//! Press a currency and get one real result, drawn with the chances the lists
//! show, so you can try a craft, undo, and go on. The random numbers come from
//! outside, in the same order as today's app takes them.
use crate::actions::{Action, Does, Group, Omen, Op, does};
use crate::catalysts::{least, likelier};
use crate::engine::{spread, spread_text, bone_replaces, INFUSED, cleared_rarity, emotion_pairs, essence_outcome, essence_sides, first_of_each, free, limits, markable, fluxed, outcome, PUTREFIED, putrefied};
use crate::harvest::{Harvest, turned, type_word};
use crate::implicits::ImplicitRoll;
use crate::item::{CraftItem, Gone, ItemMod, Mark, Marked, Rarity, Veil};
use crate::metamods::{kept, metamods, sides_text, ways};
use crate::pool::{CraftMod, Essence, Gen, ModPool, holds};
use crate::runes::Rune;
use crate::special::{SpecialData, cultivate, sacrifice, siphon, stealing, stolen, turns};
use crate::text::{clean, decimals, n, pct, ranges, re, roll, roll_keep, rolled, s, template, wording};
use crate::{Random, Str, engine};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;
use woke_base::num::round;
use woke_core::Game;
use woke_net::js::num;

pub struct Pressed { pub item: CraftItem, /** What changed: "Added +34 to maximum Life". */ pub note: String, /** How likely that was. */ pub odds: String }

/// One step of a craft.
#[derive(Clone, Debug)]
pub struct Step {
    pub item: Arc<CraftItem>,
    /// What was pressed, for the steps ("Exalted Orb", "Rune", "Reveal").
    pub label: String,
    pub note: String,
    pub odds: String,
    /// The currency's name, for its icon.
    pub used: Option<Str>,
    /// Every currency it took, when more than one (an anoint's three oils).
    pub uses: Vec<Str>,
    /// So many of each, where it takes more than one of itself (the bench, Harvest).
    pub cost: Vec<(i32, Str)>,
    /// A roll set by hand: which mod by its place, and which line. Moves in a row are one step.
    pub roll: Option<(usize, usize)>,
}

pub(crate) fn one<'a, T>(list: &'a [T], rnd: Random) -> &'a T { &list[(rnd() * list.len() as f64) as usize] }
/// One pick by weight.
fn weighted(list: impl Iterator<Item = f64> + Clone, rnd: Random) -> Option<usize> {
    let total = list.clone().fold(0., |n, w| n + w);
    if total <= 0. { return None }
    let mut r = rnd() * total;
    let mut last = 0;
    for (i, w) in list.enumerate() { r -= w; last = i; if r <= 0. { return Some(i) } }
    Some(last)
}
/// A mod's lines with new numbers in their tier's ranges. A line of an advanced copy has its own
/// range ("177(170-179)%"): that one is used and kept; else the data's text gives it.
pub fn rerolled(m: &ItemMod, rnd: Random) -> Vec<String> {
    let data: Vec<&str> = m.data.as_ref().map_or(vec![], |d| d.text.split('\n').collect());
    (0..m.lines.len().max(data.len())).map(|i| {
        let (line, own) = (m.lines.get(i).filter(|l| !l.is_empty()), data.get(i));
        let copy = re!(r"-?[0-9.]+(\(-?[0-9.]+--?[0-9.]+\))");
        match (line, own) {
            (Some(line), _) if copy.is_match(line) => copy.replace_all(line, |c: &regex::Captures| format!("{}{}", roll(&c[1], rnd), &c[1])).into_owned(),
            // Nothing to roll: it stays as the item has it ("+3 to Level of all Attack Skills", from an older patch than the data's "+2").
            (Some(line), Some(own)) if !re!(r"\(-?[0-9.]+--?[0-9.]+\)").is_match(own) => line.clone(),
            (_, Some(own)) => roll_keep(own, rnd),
            (line, None) => line.cloned().unwrap_or_default(),
        }
    }).collect()
}
/// A mod of the data on an item, its numbers rolled.
pub fn rolled_mod(m: &Arc<CraftMod>, rnd: Random) -> ItemMod {
    ItemMod { name: m.name.clone(), tier: Some(m.tier), lines: m.text.split('\n').map(|l| roll_keep(l, rnd)).collect(), data: Some(m.clone()), ..ItemMod::new(m.side) }
}
/// Essence of the Breach's is a "guaranteed Fractured Crafted modifier" (its own text).
fn essence_mod(e: &Essence, side: Gen, rnd: Random) -> ItemMod {
    let breach = &*e.essence == "Essence of the Breach";
    ItemMod { name: e.essence.clone(), lines: e.text.split('\n').map(|l| roll(l, rnd)).collect(), fractured: breach, crafted: breach, data: Some(Arc::new(e.as_mod(side))), ..ItemMod::new(side) }
}
pub fn mod_text(m: &ItemMod) -> String { if m.unrevealed { format!("Unrevealed desecrated {}", m.side.word()) } else { m.lines.join(" / ") } }

/// What a press says when no weight is known for the mods it adds.
pub const UNKNOWN_ODDS: &str = "Odds unknown: no weights for these mods (each taken as equally likely)";

/// The mods a Divine Orb rerolls: rolled or unique ones, not fractured, and not one its bench mod locks (PoE 1).
pub fn divinable(item: &CraftItem) -> Vec<bool> {
    kept(item).iter().zip(&item.mods).map(|(k, m)| (m.data.is_some() || m.unique) && !m.unrevealed && !k).collect()
}
/// ", kept the suffixes", when a bench mod locks a side; ", kept +50 to maximum Life" for one it picked.
fn kept_note(item: &CraftItem) -> String {
    let keeps = metamods(item.game, &item.mods).keeps;
    let sides = (!keeps.is_empty()).then(|| format!("the {}", sides_text(&keeps)));
    let all: Vec<String> = sides.into_iter().chain(item.mods.iter().filter(|m| m.stays).map(mod_text)).collect();
    if all.is_empty() { String::new() } else { format!(", kept {}", all.join(" and ")) }
}
fn kept_mods(item: &CraftItem) -> Vec<ItemMod> { let k = kept(item); item.pick(|i| k[i]) }

struct Added { chance: f64, line: f64 }
/// Adds one mod to the item the way `a` does (its least level, an omen's side).
fn add_one(item: &mut CraftItem, pool: &ModPool, a: &Action, omens: &[Omen], rnd: Random) -> Option<Added> {
    let single: Vec<Omen> = omens.iter().filter(|o| o.count.is_none()).cloned().collect();
    let plain = Action { op: Op::Add, takes: &[Rarity::Normal, Rarity::Magic, Rarity::Rare], becomes: None, count: Some(1), min_mods: None, ..a.clone() };
    let out = outcome(item, pool, &plain, &single);
    if !out.ok() { return None }
    let tiers: Vec<_> = out.lines().flat_map(|l| l.tiers.iter().map(move |t| (t, l))).collect();
    // No weights known (PoE 2's flasks and jewels): every mod as likely, but for an Omen of Catalysing Exaltation's.
    let more = likelier(item, &single);
    let even = |m: &CraftMod| more.filter(|(word, _)| item.types.of(m, word)).map_or(1., |x| x.1);
    let at = weighted(tiers.iter().map(|t| t.0.1.unwrap_or(0.)), rnd).or_else(|| more.and_then(|_| weighted(tiers.iter().map(|t| even(&t.0.0)), rnd)));
    let at = match at { Some(at) => at, None if tiers.is_empty() => return None, None => (rnd() * tiers.len() as f64) as usize };
    let ((m, chance), line) = tiers[at];
    item.mods.push(rolled_mod(m, rnd));
    Some(Added { chance: chance.unwrap_or(0.), line: line.chance.unwrap_or(0.) })
}
/// One of these, by its chance.
fn how_many(spread: &[(usize, f64)], rnd: Random) -> usize { spread[weighted(spread.iter().map(|s| s.1), rnd).unwrap_or(0)].0 }
/// How many mods a PoE 1 rare comes out with.
fn rare(item: &CraftItem, kind: Option<&str>, rnd: Random) -> usize {
    let chaos = Action { rolls: Some((4, 6)), ..Action::new(Game::Poe1, "chaos", "Chaos Orb", Group::Basic, &[Rarity::Rare], Op::Reroll, "") };
    how_many(&spread(&chaos, kind, limits(item, Rarity::Rare)), rnd)
}
/// The mods a removal can take (never fractured ones or a locked side's; an omen narrows it).
fn removable(item: &CraftItem, pool: &ModPool, a: &Action, omens: &[Omen]) -> Vec<usize> {
    let out = outcome(item, pool, &Action { op: Op::Remove, count: Some(1), ..a.clone() }, omens);
    if out.ok() { out.removes.iter().map(|r| r.0).collect() } else { vec![] }
}

/// What a press can need besides the item and its mods.
#[derive(Default)]
pub struct Extra<'a> {
    pub corruptions: &'a [String],
    /** Those it can give (PoE 1), with their chances. */ pub implicits: &'a [ImplicitRoll],
    pub shape: CorruptShape,
    pub special: Option<&'a SpecialData>,
    /** The uniques an Orb of Chance can make it. */ pub chances: &'a [String],
    /** The mod a Forgemark goes on, by its place. */ pub target: Option<usize>,
    /** A unique's white base and its mods: what a Vaal Orb that makes it a Rare builds on. */ pub white: Option<(&'a CraftItem, &'a ModPool)>,
    /** A unique by its name: what a Vaal Orb can turn the item into. */ pub made: Option<&'a dyn Fn(&str) -> Option<CraftItem>>,
}
/// The Bloodforged suffixes for each kind of gear (poe2/forgemarks.json, from the game files).
#[derive(Deserialize)]
pub struct ForgeData { pub level: i32, pub blood: HashMap<String, Vec<Blood>> }
#[derive(Clone, Debug, Deserialize)]
pub struct Blood { pub text: Str, pub vials: Vec<String> }
impl ForgeData {
    pub fn blood(&self, kind: &str) -> &[Blood] { self.blood.get(kind).map_or(&[], |b| b) }
    /// A Bloodforged suffix as a mod.
    pub fn made(level: i32, text: &Str) -> Arc<CraftMod> { Arc::new(CraftMod::new("of Blood".into(), Gen::Suffix, format!("Bloodforged: {text}").into(), level, text.clone())) }
}

/// One press on the item, drawn at random. None when it can't be used.
pub fn press(item: &CraftItem, pool: &ModPool, a: &Action, omens: &[Omen], rnd: Random, extra: &Extra) -> Option<Pressed> {
    let held = crate::metamods::picked(item, rnd);
    let mut p = match pressed(held.as_ref().unwrap_or(item), pool, a, omens, rnd, extra) {
        // The pick left nothing for it to work on: one that does.
        None if held.is_some() => {
            let can: Vec<CraftItem> = ways(item).into_iter().filter(|w| outcome(w, pool, a, omens).ok()).collect();
            if can.is_empty() { return None }
            pressed(one(&can, rnd), pool, a, omens, rnd, extra)?
        }
        p => p?,
    };
    if held.is_some() { for m in &mut p.item.mods { m.stays = false } }
    if !item.finished() && p.item.finished() { p.item.before = Some(Arc::new(item.clone())) }
    Some(p)
}
fn pressed(item: &CraftItem, pool: &ModPool, a: &Action, omens: &[Omen], rnd: Random, extra: &Extra) -> Option<Pressed> {
    if item.gone.is_some() { return None }
    match a.op {
        Op::Architect => return architect(item, rnd, extra),
        Op::Cultivate => return item.corrupted.then(|| cultivate(item, extra.special, rnd)),
        Op::Sacrifice => return if item.corrupted { sacrifice(item, extra.special, rnd) } else { None },
        Op::Siphon => return outcome(item, pool, a, omens).ok().then(|| siphon(item, pool, rnd)).flatten(),
        _ => {}
    }
    let check = outcome(item, pool, a, omens);
    if item.locked() || !check.ok() { return None }
    let becomes = a.becomes.unwrap_or(item.rarity);
    let count = omens.iter().find_map(|o| o.count).or(a.count).unwrap_or(1);
    match a.op {
        Op::Forgemark => forgemark(item, a, extra.target?),
        Op::Add => {
            let mut next = CraftItem { rarity: becomes, ..item.clone() };
            let (from, mut odds) = (next.mods.len(), None);
            // A Homogenising omen looks at the item as it was: the first of two doesn't count for the second.
            let a = &Action { like: Some(pool.counts.on(&item.mods)), ..a.clone() };
            for _ in 0..count.max(1) {
                let Some(got) = add_one(&mut next, pool, a, omens, rnd) else { break };
                odds.get_or_insert_with(|| if got.chance > 0. { format!("This tier: {} · this line: {}", pct(got.chance), pct(got.line)) } else if let Some((word, times)) = likelier(item, omens) { format!("No weights known: {word} modifiers taken as {} times as likely as the rest", num(round(times * 10.) / 10.)) } else { UNKNOWN_ODDS.into() });
            }
            let mut note = format!("Added {}", next.mods[from..].iter().map(mod_text).collect::<Vec<_>>().join(", and "));
            if likelier(item, omens).is_some() { (next.catalyst, next.quality) = (None, 0); note += "; its catalyst quality is used up" }
            Some(Pressed { item: next, note, odds: odds? })
        }
        Op::Swap => {
            if a.count.is_some_and(|n| n > 1) { return swaps(item, pool, a, rnd) }
            // Harvest's leaves room for the one it adds.
            let out = if a.harvest.is_some() { check.removes.iter().map(|r| r.0).collect() } else { removable(item, pool, a, omens) };
            if out.is_empty() { return None }
            let gone = *one(&out, rnd);
            let was = mod_text(&item.mods[gone]);
            let mut next = item.without(gone);
            let left: Vec<Omen> = omens.iter().filter(|o| o.side.is_none() && !o.lowest).cloned().collect();
            Some(match add_one(&mut next, pool, a, &left, rnd) {
                None => Pressed { item: next, note: format!("Removed {was}; nothing could be added"), odds: format!("Each of {} could go", out.len()) },
                Some(got) => {
                    let note = format!("Removed {was}, added {}", mod_text(next.mods.last().expect("just added")));
                    Pressed { item: next, note, odds: format!("Removed: 1 in {} · added: {}", out.len(), if got.chance > 0. { format!("tier {}", pct(got.chance)) } else { "odds unknown".into() }) }
                }
            })
        }
        Op::Remove => {
            let mut next = item.clone();
            let (mut gone, mut of) = (vec![], 0);
            for _ in 0..count {
                let out = removable(&next, pool, a, omens);
                if out.is_empty() { break }
                if of == 0 { of = out.len() }
                gone.push(mod_text(&next.mods.remove(*one(&out, rnd))));
            }
            (!gone.is_empty()).then(|| Pressed { item: next, note: format!("Removed {}", gone.join(", and ")), odds: format!("Each of {of} could go") })
        }
        Op::Reroll => {
            // Fractured mods and a locked side's stay; the rest roll anew.
            let mut next = CraftItem { rarity: becomes, ..item.with(kept_mods(item)) };
            let from = next.mods.len();
            let spread = spread(a, item.kind.as_deref(), limits(&next, next.rarity));
            let many = how_many(&spread, rnd);
            let most = omens.iter().find_map(|o| o.most);
            let mut a = Action { like: Some(pool.counts.on(&item.mods)), ..a.clone() };
            let sure = a.harvest.and_then(Harvest::sure);
            if sure.is_some() { add_one(&mut next, pool, &a, omens, rnd); a.harvest = None }
            let a = &a;
            for _ in next.mods.len()..many {
                let side = most.filter(|&g| free(&next)[g] > 0);
                let omens = side.map(|g| Omen { name: "most", side: Some(g), ..Omen::default() });
                if add_one(&mut next, pool, a, omens.as_slice(), rnd).is_none() { break }
            }
            let new = next.mods.len() - from;
            Some(Pressed { item: next, note: format!("Rolled {new} new modifier{}{}", s(new), kept_note(item)), odds: format!("{} modifiers, each by its weight{}", spread_text(&spread), sure.map_or(String::new(), |t| format!("; the first a {} one", type_word(t)))) })
        }
        Op::Clear => {
            let mods = kept_mods(item);
            let locked = kept_note(item);
            let rarity = cleared_rarity(item.rarity, mods.len());
            let gone: Vec<String> = check.removes.iter().map(|r| mod_text(&item.mods[r.0])).collect();
            // The rare's own name goes with its mods, unless it stays Rare.
            let name = if rarity == Rarity::Rare { &item.name } else { &item.base }.clone();
            Some(Pressed { item: CraftItem { rarity, name, ..item.with(mods) }, note: if locked.is_empty() { "Removed every modifier".into() } else { format!("Removed {}{locked}", gone.join(", and ")) }, odds: "Always".into() })
        }
        Op::Values if does(omens) == Some(Does::Implicits) => {
            let next = blessed(item, rnd);
            let note = format!("Rerolled its implicit: {}", next.implicits.iter().flatten().cloned().collect::<Vec<_>>().join(" / "));
            Some(Pressed { item: next, note, odds: "Each number anywhere in its range".into() })
        }
        Op::Values if does(omens) == Some(Does::Sanctify) => Some(Pressed { item: sanctified(item, rnd), note: "Sanctified: each modifier's numbers multiplied (×0.78–1.22)".into(), odds: "Each multiplier as likely".into() }),
        Op::Chance => {
            let how = does(omens);
            if how == Some(Does::AnyUnique) && extra.chances.is_empty() { return None }
            let (all, by) = became(extra.chances);
            let made = if extra.chances.is_empty() || (how != Some(Does::AnyUnique) && rnd() >= all) { None } else { weighted(by.iter().copied(), rnd).map(|k| (&extra.chances[k], by[k])) };
            let odds = match made { _ if extra.chances.is_empty() => "No unique it can become has this base".into(), Some((_, p)) if how == Some(Does::AnyUnique) => format!("{} of its class, an estimate", pct(p)), Some((_, p)) => format!("{}, an estimate", pct(all * p)), None => format!("{}, an estimate", pct(1. - all)) };
            Some(match made {
                Some((name, _)) => Pressed { item: become_unique(item, name, extra, rnd).unwrap_or_else(|| CraftItem { gone: Some(Gone::Replaced), ..item.clone() }), note: format!("Orb of Chance: became {name}"), odds },
                None if how == Some(Does::Spare) => Pressed { item: item.clone(), note: "Orb of Chance: no unique, and the omen kept the item".into(), odds },
                None => Pressed { item: CraftItem { gone: Some(Gone::Destroyed), ..item.clone() }, note: "Orb of Chance: the item was destroyed".into(), odds },
            })
        }
        Op::Values => Some(Pressed { item: divined(item, rnd), note: format!("Rerolled every number within its tier{}", kept_note(item)), odds: "Each number anywhere in its tier".into() }),
        Op::Uncraft => Some(Pressed { item: item.changed(item.pick(|i| !check.removes.iter().any(|r| r.0 == i))), note: format!("Removed {}", check.removes.iter().map(|r| mod_text(&item.mods[r.0])).collect::<Vec<_>>().join(", and ")), odds: "Always".into() }),
        Op::Flux => {
            let at = one(&check.removes, rnd).0;
            let new = match a.harvest { Some(Harvest::Turn(what, from, to)) => turned(item, pool, at, what, from, to), _ => fluxed(item, pool, at, a.element?) }?;
            let (was, mut next) = (&item.mods[at], item.clone());
            next.mods[at] = ItemMod { crafted: was.crafted, desecrated: was.desecrated, mark: was.mark.clone(), ..rolled_mod(&new, rnd) };
            let note = format!("Turned {} into {}", mod_text(was), mod_text(&next.mods[at]));
            Some(Pressed { item: next, note, odds: format!("1 in {}", check.removes.len()) })
        }
        Op::Catalyst => {
            let word = a.element?;
            let was = if item.catalyst == Some(word) { item.quality } else { 0 };
            let by = match least(item) { 1 if rnd() < 0.2 => 2, n => n };
            let quality = (was + by).min(item.top_quality());
            Some(Pressed { item: CraftItem { quality, catalyst: Some(word), ..item.clone() }, note: format!("{word} quality to {quality}%"), odds: if least(item) == 1 { "1%, or 2% one time in five".into() } else { "Always".into() } })
        }
        Op::Fracture => {
            let at = one(&check.removes, rnd).0;
            let mut next = CraftItem { fractured: true, ..item.clone() };
            next.mods[at].fractured = true;
            Some(Pressed { item: next, note: format!("Fractured {}", mod_text(&item.mods[at])), odds: format!("1 in {}", check.removes.len()) })
        }
        Op::Desecrate => desecrate(item, pool, a, omens, rnd),
        Op::Corrupt => Some(corrupt(item, pool, omens, rnd, extra)),
        Op::Infuse => {
            let fails = infuse_corrupts(item);
            Some(if rnd() >= fails {
                let quality = (item.quality + if rnd() < 0.2 { 2 } else { 1 }).min(item.top_quality() + INFUSED);
                Pressed { item: CraftItem { quality, ..item.clone() }, note: format!("Quality to {quality}%"), odds: format!("{} by players' counts; 2% one time in five", pct(1. - fails)) }
            } else { Pressed { item: CraftItem { corrupted: true, ..item.clone() }, note: "Corrupted, with no more quality".into(), odds: format!("{} by players' counts", pct(fails)) } })
        }
        Op::Volatile => Some(if rnd() < 0.5 { Pressed { item: CraftItem { gone: Some(Gone::Destroyed), ..item.clone() }, note: "Volatile Vaal Orb: the item was destroyed".into(), odds: EVEN.into() } }
            else { Pressed { item: CraftItem { mods: krangled(item, rnd), corrupted: true, ..item.clone() }, note: "Corrupted: each modifier's values multiplied (×0.78–1.22)".into(), odds: EVEN.into() } }),
        Op::Essence | Op::Architect | Op::Cultivate | Op::Sacrifice | Op::Siphon | Op::Bench => None,
    }
}
/// Several random mods go, then as many come.
fn swaps(item: &CraftItem, pool: &ModPool, a: &Action, rnd: Random) -> Option<Pressed> {
    // All drawn before any goes: a lock counts till the end.
    let mut can = removable(item, pool, a, &[]);
    let of = can.len();
    let off: Vec<usize> = (0..a.count?.min(of)).map(|_| can.remove((rnd() * can.len() as f64) as usize)).collect();
    let gone: Vec<String> = off.iter().map(|&i| mod_text(&item.mods[i])).collect();
    let mut next = item.with(item.pick(|i| !off.contains(&i)));
    let from = next.mods.len();
    for _ in 0..gone.len() { if add_one(&mut next, pool, a, &[], rnd).is_none() { break } }
    let came: Vec<String> = next.mods[from..].iter().map(mod_text).collect();
    Some(Pressed { note: format!("Removed {}; added {}", gone.join(", "), came.join(", ")), odds: format!("{} of {of} went, each as likely; the new ones by weight", gone.len()), item: next })
}
/// How often an Orb of Chance makes an item this unique, by players' pooled counts (Timesaver, up to 1.0): Cat O' Nine Tails
/// 42 of 908, Vertex 2 of 250, Headhunter 1 of 3,492, Mageblood 0 of 3,207. Others weren't counted: taken as common.
fn chanced(name: &str) -> f64 { match name { "Headhunter" | "Mageblood" => 1. / 3500., "The Vertex" | "Vertex" => 0.008, _ => 0.046 } }
/// The chance of a unique at all, and each one's share of it.
pub fn became(uniques: &[String]) -> (f64, Vec<f64>) {
    let by: Vec<f64> = uniques.iter().map(|u| chanced(u)).collect();
    let sum: f64 = by.iter().sum();
    (by.iter().copied().fold(0., f64::max), by.iter().map(|p| p / sum).collect())
}
/// How often an Infuser corrupts: never at the item's own maximum, 5 points more for each 1% past it (1,734 uses counted, before 1.0).
pub fn infuse_corrupts(item: &CraftItem) -> f64 { 0.05 * (item.quality - item.top_quality()).max(0) as f64 }
/// The unique an orb makes of the item: its own mods, each at a roll of its own; the runes and the anoint stay.
fn become_unique(item: &CraftItem, name: &str, extra: &Extra, rnd: Random) -> Option<CraftItem> {
    let i = extra.made?(name)?;
    let mods = i.mods.iter().map(|m| ItemMod { lines: rerolled(m, rnd), ..m.clone() }).collect();
    Some(CraftItem { mods, level: item.level, quality: item.quality, catalyst: item.catalyst, sockets: item.sockets, runes: item.runes.clone(), rune_gives: item.rune_gives.clone(), rune_lines: item.rune_lines.clone(), rune_sockets: item.rune_sockets, anoints: item.anoints.clone(), ..i })
}
/// The item with its implicits as its only mods, for what rolls those.
pub fn implicits_only(item: &CraftItem) -> CraftItem { item.with(vec![ItemMod { unique: true, lines: item.implicit_rolls.clone(), ..ItemMod::new(Gen::Prefix) }]) }
/// A Divine Orb with an Omen of the Blessed: the implicits' numbers, and no other.
fn blessed(item: &CraftItem, rnd: Random) -> CraftItem {
    let lines = rerolled(&implicits_only(item).mods[0], rnd);
    CraftItem { implicits: Some(lines.iter().map(|l| clean(l)).collect()), implicit_rolls: lines, ..item.clone() }
}
/// A Divine Orb with an Omen of Sanctification: each mod's numbers as they are times one factor of its own. 0.5.0:
/// "multiplies each modifier value based on the current value, instead of randomising values"; 1.0.0: "the intended 78–122%".
fn sanctified(item: &CraftItem, rnd: Random) -> CraftItem {
    let times = |m: &ItemMod, rnd: Random| if m.fractured || m.unrevealed { m.clone() } else { multiplied(m, 0.78 + rnd() * 0.44) };
    CraftItem { sanctified: true, mods: item.mods.iter().map(|m| times(m, rnd)).collect(), ..item.clone() }
}
/// What a Divine Orb makes of the item, with the omen on it.
pub fn valued(item: &CraftItem, does: Option<Does>, rnd: Random) -> CraftItem { match does { Some(Does::Implicits) => blessed(item, rnd), Some(Does::Sanctify) => sanctified(item, rnd), _ => divined(crate::metamods::picked(item, rnd).as_ref().unwrap_or(item), rnd) } }
/// The item with every number a Divine Orb rolls rolled.
pub fn divined(item: &CraftItem, rnd: Random) -> CraftItem {
    let on = divinable(item);
    let mut next = item.clone();
    for (m, _) in next.mods.iter_mut().zip(on).filter(|m| m.1) { m.lines = rerolled(m, rnd) }
    next
}

fn desecrate(item: &CraftItem, pool: &ModPool, a: &Action, omens: &[Omen], rnd: Random) -> Option<Pressed> {
    if does(omens) == Some(Does::Putrefy) {
        let mut next = putrefied(item);
        let open = free(&next);
        for g in Gen::BOTH {
            if !pool.desecrated.iter().any(|d| d.side == g) { continue }
            for _ in 0..open[g].min(PUTREFIED - next.mods.iter().filter(|m| m.unrevealed).count() as i32) { next.mods.push(ItemMod { desecrated: true, unrevealed: true, veil: Some(Veil { lord: None, min_level: a.min_level, otherworldly: a.otherworldly }), ..ItemMod::new(g) }) }
        }
        let new = next.mods.iter().filter(|m| m.unrevealed).count();
        if new == 0 { return None }
        next.corrupted = true;
        return Some(Pressed { item: next, note: format!("Putrefied: {new} unrevealed modifier{}, and corrupted", s(new)), odds: "How many isn't published: every open slot here".into() });
    }
    let side = omens.iter().find_map(|o| o.side);
    let free = free(item);
    // No room on the sides its mods go on: it replaces one of those at random.
    let full = bone_replaces(item, pool, limits(item, item.rarity), side);
    let gone = match &full { Some(f) if f.out.is_empty() => return None, Some(f) => Some(*one(&f.out, rnd)), None => None };
    let sides = match (&full, gone) {
        (Some(f), _) if f.mark => f.sides.clone(),
        (_, Some(g)) => vec![item.mods[g].side],
        _ => Gen::BOTH.into_iter().filter(|&g| side.is_none_or(|s| s == g) && free[g] > 0 && pool.desecrated.iter().any(|d| d.side == g)).collect(),
    };
    if sides.is_empty() { return None }
    let g = *one(&sides, rnd);
    let lord = omens.iter().find_map(|o| o.lord);
    let only = lord.map_or(String::new(), |l| format!(" ({l} only)"));
    let mut next = gone.map_or_else(|| item.clone(), |g| item.without(g));
    next.mods.push(ItemMod { desecrated: true, unrevealed: true, veil: Some(Veil { lord, min_level: a.min_level, otherworldly: a.otherworldly }), ..ItemMod::new(g) });
    let word = g.word();
    Some(match (full, gone) {
        (Some(f), Some(at)) => Pressed { item: next, note: format!("Replaced {} with an unrevealed desecrated {word}{only}", mod_text(&item.mods[at])), odds: if f.mark { "The Mark of the Abyssal Lord: always".into() } else { format!("No room: 1 in {} of the {word}es replaced", f.out.len()) } },
        _ => Pressed { item: next, note: format!("Added an unrevealed desecrated {word}{only}"), odds: if side.is_some() { "Side set by the omen".into() } else if sides.len() > 1 { "Prefix or suffix: 1 in 2".into() } else { format!("Only a {word} had room") } },
    })
}

/// A Forgemark on the clicked mod: forge and blood marks take its place, an Upgrading one sits on it.
fn forgemark(item: &CraftItem, a: &Action, at: usize) -> Option<Pressed> {
    if !markable(item, a).contains(&at) { return None }
    let kind = a.mark.unwrap_or(Mark::Forge);
    let grade = if a.id.ends_with(":greater") { Some("Greater") } else if a.id.ends_with(":perfect") { Some("Perfect") } else { None };
    let mark = Some(Marked { kind, grade, min_level: a.min_level, vial: a.vial });
    let was = &item.mods[at];
    let what = match kind {
        Mark::Upgrade => "an Upgrading Forgemark on".into(),
        Mark::Blood => format!("a Bloodmark ({}) in place of", a.vial.unwrap_or("")),
        Mark::Forge => format!("a{} Forgemark in place of", grade.map_or(String::new(), |g| format!(" {g}"))),
    };
    let mut next = item.clone();
    next.mods[at] = if kind == Mark::Upgrade { ItemMod { mark, ..was.clone() } } else { ItemMod { mark, ..ItemMod::new(was.side) } };
    Some(Pressed { item: next, note: format!("Put {what} {}", mod_text(was)), odds: "Your pick".into() })
}
/// What a mark shows on the item.
pub fn mark_label(m: &Marked) -> String {
    match m.kind { Mark::Upgrade => "Upgrading Forgemark".into(), Mark::Blood => format!("Bloodmark ({})", m.vial.unwrap_or("")), Mark::Forge => format!("{}Forgemark", m.grade.map_or(String::new(), |g| format!("{g} "))) }
}
/// The Reforging Bench: every mark at once becomes a fractured mod. A forge mark rolls a new mod
/// on its side by the usual weights (Greater: level 35 or more, Perfect: 50); an Upgrading mark raises
/// its mod one tier (past the item's level); a Bloodmark becomes one of its vial's Bloodforged suffixes.
pub fn reforge(item: &CraftItem, pool: &ModPool, forge: Option<&ForgeData>, rnd: Random) -> Option<Pressed> {
    let marks = item.mods.iter().filter(|m| m.mark.is_some()).count();
    if marks == 0 { return None }
    let blood = item.mods.iter().any(|m| m.mark.as_ref().is_some_and(|m| m.kind == Mark::Blood));
    let mut next = item.clone();
    let mut notes = vec![];
    let mut at = 0;
    while at < next.mods.len() {
        let Some(mark) = next.mods[at].mark.clone() else { at += 1; continue };
        let mk = next.mods[at].clone();
        let mut same = false;
        let got = match mark.kind {
            Mark::Upgrade => {
                // The same stat one tier up: a family can hold several stats with their own tiers.
                let better = mk.data.as_ref().and_then(|d| pool.mods.iter().chain(&pool.unlocked).find(|m| m.family == d.family && m.side == mk.side && m.tier == d.tier - 1 && m.words == d.words && m.pool == d.pool));
                // One an Aldur's rune made has its tiers in the runes' table.
                let turned = || { let d = mk.data.as_ref()?; item.types.ladder(d).into_iter().find(|m| m.tier == d.tier - 1) };
                let better = better.cloned().or_else(turned);
                if better.is_none() { same = true; notes.push(format!("{} was already its best tier", mod_text(&mk))) }
                Some(better.map_or_else(|| mk.clone(), |b| rolled_mod(&b, rnd)))
            }
            Mark::Blood => {
                let list: Vec<&Blood> = forge.map_or(&[][..], |f| f.blood(&pool.kind)).iter().filter(|b| b.vials.iter().any(|v| Some(v.as_str()) == mark.vial)).collect();
                (!list.is_empty()).then(|| { let r = *one(&list, rnd); rolled_mod(&ForgeData::made(forge.map_or(65, |f| f.level), &r.text), rnd) })
            }
            Mark::Forge => {
                let mut rest = next.without(at);
                let base = Action { min_level: mark.min_level, ..Action::new(Game::Poe2, "reforge", "Reforging Bench", Group::Forge, &[Rarity::Rare], Op::Add, "") };
                add_one(&mut rest, pool, &base, &[Omen { name: "mark", side: Some(mk.side), ..Omen::default() }], rnd).and_then(|_| rest.mods.pop())
            }
        };
        let Some(got) = got else { notes.push(format!("a {} found nothing to become", mark_label(&mark))); next.mods.remove(at); continue };
        next.mods[at] = ItemMod { fractured: true, mark: None, ..got };
        if !same { notes.push(mod_text(&next.mods[at])) }
        at += 1;
    }
    next.fractured = true;
    Some(Pressed { item: next, note: format!("Reforged {marks} mark{}: {}", s(marks), notes.join(", ")), odds: if blood { "Bloodforged: each as likely (no weights published)" } else { "Each by its weight" }.into() })
}

const EVEN: &str = "Half the time each here: the real odds aren't published";
/// What a Vaal Orb can do to this item.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CorruptShape {
    /** Armour, shields, foci and martial weapons (PoE 2): one more augment socket. */ pub socketable: bool,
    /** Wands, staves, flasks and charms: quality up to 23% instead. */ pub quality: bool,
    /** Its values multiplied (×0.78–1.22) instead of mods rerolled. */ pub unique: bool,
    /** Headhunter's own enchantments. */ pub headhunter: Vec<String>,
    /** Strugglescream can become a rare. */ pub to_rare: bool,
    /** PoE 1: no sockets to turn white. */ pub socketless: bool,
    /** PoE 1: a ring, an amulet, a belt or a quiver. */ pub jewellery: bool,
    /** The uniques it can become, and the chance of that where it's known. */ pub turns: (&'static [&'static str], Option<f64>),
    /** Always changed: an Omen of Corruption, or one of Atziri's Soul Cores in it. */ pub sure: bool,
    /** Always two enchantments: an Essence of Insanity's belt. */ pub two: bool,
    /** Glimpse of Chaos has outcomes of its own. */ pub glimpse: bool,
    /** PoE 2: no socket to gain, so nothing half the time (Maxroll; Craft of Exile has jewels so too). */ pub half: bool,
    /** PoE 2: a flask or charm, whose quality always changes. */ pub flask: bool,
}
/// Jewellery, jewels and quivers have none. (Maxroll's 1.0 corruption page: caster weapons, flasks and charms get quality, not a socket.)
fn no_socket(class: &str) -> bool { matches!(class, "Rings" | "Amulets" | "Belts" | "Jewels" | "Quivers" | "Waystones" | "Tablets" | "Relics") }
/// Whether this class of PoE 2 gear has augment sockets at all.
pub fn can_socket(class: &str) -> bool { !no_socket(class) && !matches!(class, "Life Flasks" | "Mana Flasks" | "Flasks" | "Charms") }
pub const SURE: &str = "Omen of Corruption";
pub fn corrupt_shape(item: &CraftItem, has_runes: bool, special: Option<&SpecialData>) -> CorruptShape {
    let (class, name) = (&*item.class, item.name.as_str());
    let quality = matches!(class, "Wands" | "Staves" | "Life Flasks" | "Mana Flasks" | "Flasks" | "Charms");
    let unique = item.rarity == Rarity::Unique;
    CorruptShape {
        // A unique has no mod list, so no rune list either: its class decides.
        socketable: !quality && !no_socket(class) && (has_runes || unique),
        quality, unique,
        headhunter: special.filter(|_| unique && name == "Headhunter").map_or(vec![], |s| s.headhunter.iter().map(|l| stealing(l)).collect()),
        to_rare: unique && name == "Strugglescream",
        socketless: no_socket(class) || matches!(class, "Abyss Jewels" | "Life Flasks" | "Mana Flasks" | "Hybrid Flasks" | "Utility Flasks" | "Tinctures"),
        jewellery: item.game == Game::Poe1 && matches!(class, "Rings" | "Amulets" | "Belts" | "Quivers"),
        turns: turns(item),
        sure: item.rune_lines.iter().any(|l| l.starts_with("Corrupting will always result in change")) || item.runes.iter().any(|r| r.starts_with("Atziri's Soul Core of ")),
        two: item.gains_two(),
        glimpse: unique && name == "Glimpse of Chaos",
        half: item.game == Game::Poe2 && matches!(class, "Rings" | "Amulets" | "Belts" | "Quivers" | "Jewels"),
        flask: item.game == Game::Poe2 && !unique && matches!(class, "Life Flasks" | "Mana Flasks" | "Flasks" | "Charms"),
    }
}
/// One thing a corrupting currency can do. `chances`: each of the list's, where the game files give them; else all as likely. `chance`: its own, where it's known.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CorruptOutcome { pub id: &'static str, pub label: String, pub list: Vec<String>, pub chances: Vec<f64>, pub chance: Option<f64> }
/// This one's.
pub fn chance_of(all: &[CorruptOutcome], o: &CorruptOutcome) -> f64 { o.chance.unwrap_or_else(|| each(all)) }
/// The chance of each outcome whose own isn't known: an even share of what the others leave.
pub fn each(all: &[CorruptOutcome]) -> f64 { (1. - all.iter().filter_map(|o| o.chance).sum::<f64>()) / all.iter().filter(|o| o.chance.is_none()).count().max(1) as f64 }
impl CorruptOutcome { pub(crate) fn new(id: &'static str, label: &str) -> CorruptOutcome { CorruptOutcome { id, label: label.into(), ..CorruptOutcome::default() } } }
/// The Vaal Orb's: no enchantment where the class has none in the data. Their odds aren't published.
pub fn vaal_outcomes(game: Game, enchants: &[String], shape: &CorruptShape, implicits: &[ImplicitRoll]) -> Vec<CorruptOutcome> {
    if shape.two && !enchants.is_empty() { return vec![CorruptOutcome { list: enchants.to_vec(), ..CorruptOutcome::new("enchants", "Gains two corrupted enchantments") }] }
    let mut out = vec![];
    let mut add = |on: bool, id, label: &str, list: &[String]| if on { out.push(CorruptOutcome { list: list.to_vec(), ..CorruptOutcome::new(id, label) }) };
    let turned: Vec<String> = shape.turns.0.iter().map(|t| (*t).to_owned()).collect();
    let others = "Becomes another unique, unknown which";
    if game == Game::Poe2 {
        if shape.flask { return vec![CorruptOutcome::new("flask", "Quality up or down by up to 10%, to 23% at most")] }
        add(!shape.sure, "none", if shape.half { "No change: only Corrupted (half the time)" } else { "No change: only Corrupted" }, &[]);
        add(!enchants.is_empty(), "enchant", "Gains a corrupted enchantment", enchants);
        add(shape.unique, "multiply", "Each modifier's values ×0.78–1.22 (can pass its range)", &[]);
        add(!shape.unique, "reroll", "1 to 3 modifiers rerolled", &[]);
        add(shape.socketable, "socket", "Gains an augment socket, past the limit", &[]);
        add(shape.quality, "quality", "Quality raised, up to 23%", &[]);
        add(!shape.headhunter.is_empty(), "headhunter", "Gains a Headhunter enchantment, for one of 73 modifiers", &shape.headhunter);
        add(shape.to_rare, "to-rare", "Becomes a Rare (what it rolls then isn't published)", &[]);
        add(!turned.is_empty(), "unique", "Becomes another unique (about 2.7%, players' count)", &turned);
        add(shape.glimpse && !enchants.is_empty(), "enchants", "Gains several corrupted enchantments", enchants);
        add(shape.glimpse, "other", others, &[]);
        for o in &mut out { o.chance = match o.id { "none" if shape.half => Some(0.5), "unique" => shape.turns.1, _ => None } }
        return out;
    }
    if shape.glimpse {
        add(true, "loses", "Loses one of its modifiers", &[]);
        add(true, "implicit", "Gains an implicit only it can have, unknown which", &[]);
        add(true, "other", others, &[]);
        add(true, "brick", "Rerolled as a rare with new modifiers", &[]);
        return out;
    }
    add(true, "none", "No change: only Corrupted", &[]);
    out.push(CorruptOutcome { list: implicits.iter().map(|x| x.text.to_string()).collect(), chances: implicits.iter().map(|x| x.chance).collect(), ..CorruptOutcome::new("implicit", "Gains a corrupted implicit, in place of its own") });
    if !shape.socketless { out.push(CorruptOutcome::new("sockets", "One or more of its sockets turn white")) }
    out.push(CorruptOutcome::new("brick", "Rerolled as a rare with new modifiers"));
    // The fourth outcome is the sockets': on jewellery and quivers it does nothing.
    if shape.jewellery { out[0].chance = Some(0.5) }
    if !turned.is_empty() { out.push(CorruptOutcome { list: turned, ..CorruptOutcome::new("unique", if shape.unique { "Becomes the unique only corruption makes" } else { "Becomes a unique only corruption makes" }) }) }
    out
}
/// The enchantments an Architect's Orb can still give: not the one the item has, whatever it rolled.
pub fn second_enchants(item: &CraftItem, list: &[String]) -> Vec<String> {
    let has = wording(item.enchant.as_deref().unwrap_or(""));
    list.iter().filter(|e| template(e) != has).cloned().collect()
}

/// Architect's Orb (PoE 2): a second corruption enchantment, or the item destroyed. Guides give half and half.
fn architect(item: &CraftItem, rnd: Random, extra: &Extra) -> Option<Pressed> {
    if !item.corrupted || item.enchant2.is_some() { return None }
    let odds = "Half the time each, by guides (GGG publishes no odds)".to_owned();
    let list = if rnd() < 0.5 { vec![] } else { second_enchants(item, extra.corruptions) };
    if list.is_empty() { return Some(Pressed { item: CraftItem { gone: Some(Gone::Destroyed), ..item.clone() }, note: "Architect's Orb: the item was destroyed".into(), odds }) }
    let e = roll(one(&list, rnd), rnd);
    Some(Pressed { note: format!("Architect's Orb: gained {e}"), item: CraftItem { enchant2: Some(e), ..item.clone() }, odds })
}

/// A unique's mod after the Vaal outcome: each number times one factor, its range kept.
fn multiplied(m: &ItemMod, k: f64) -> ItemMod {
    let times = |v: &str| {
        let v = n(v);
        let out = if v.abs() >= 10. || v.fract() == 0. { round(v * k) } else { round(v * k * 10.) / 10. };
        // A 1 never drops to 0 (0.2.0).
        num(if v.abs() >= 1. && out == 0. { v.signum() } else { out })
    };
    let line = |l: &String| re!(r"(-?[0-9]+(?:\.[0-9]+)?)(\(-?[0-9.]+-?-?[0-9.]+\))?").replace_all(l, |c: &regex::Captures| format!("{}{}", times(&c[1]), c.get(2).map_or("", |r| r.as_str()))).into_owned();
    ItemMod { lines: m.lines.iter().map(line).collect(), ..m.clone() }
}

fn krangled(item: &CraftItem, rnd: Random) -> Vec<ItemMod> { item.mods.iter().map(|m| if m.unrevealed { m.clone() } else { multiplied(m, 0.78 + rnd() * 0.44) }).collect() }

fn corrupt(item: &CraftItem, pool: &ModPool, omens: &[Omen], rnd: Random, extra: &Extra) -> Pressed {
    let odds = if item.game == Game::Poe1 { "Which outcome: each as likely, by guides; on jewellery nothing half the time" } else { if extra.shape.flask { "Always" } else if extra.shape.half && !extra.shape.sure && !omens.iter().any(|o| o.name == SURE) { "Which outcome: not published; nothing half the time, by guides" } else { "Which outcome: not published, each taken as equally likely" } }.to_owned();
    let shape = CorruptShape { sure: extra.shape.sure || omens.iter().any(|o| o.name == SURE), ..extra.shape.clone() };
    let all = vaal_outcomes(pool.game, extra.corruptions, &shape, extra.implicits);
    let rest = each(&all);
    let o = if all.iter().all(|o| o.chance.is_none()) { one(&all, rnd) } else { &all[weighted(all.iter().map(|o| o.chance.unwrap_or(rest)), rnd).unwrap_or(0)] };
    let done = CraftItem { corrupted: true, ..item.clone() };
    // As a Rare it is its base, with that base's mods.
    let white = extra.white.filter(|_| item.rarity == Rarity::Unique);
    let as_base = |i: CraftItem| match white { Some((w, _)) => CraftItem { kind: w.kind.clone(), base: w.base.clone(), cannot_roll: w.cannot_roll.clone(), base_room: w.base_room, implicit_rolls: w.implicit_rolls.clone(), ..i }, None => i };
    let (item, note) = match o.id {
        "enchants" => {
            let e = roll(one(&o.list, rnd), rnd);
            let next = CraftItem { enchant: Some(e.clone()), enchant2: None, ..done };
            let left = second_enchants(&next, &o.list);
            let more = (!left.is_empty()).then(|| roll(one(&left, rnd), rnd));
            let note = format!("Corrupted: gained {e}{}", more.as_ref().map_or(String::new(), |m| format!(", and {m}")));
            (CraftItem { enchant2: more, ..next }, note)
        }
        "unique" => {
            let name = one(&o.list, rnd);
            let next = become_unique(item, name, extra, rnd).map_or_else(|| CraftItem { gone: Some(Gone::Replaced), ..done }, |i| CraftItem { corrupted: true, ..i });
            (next, format!("Corrupted: became {name}"))
        }
        "other" => (CraftItem { gone: Some(Gone::Replaced), ..done }, "Corrupted: became another unique, unknown which".into()),
        "loses" if !item.mods.is_empty() => {
            let gone = (rnd() * item.mods.len() as f64) as usize;
            (CraftItem { corrupted: true, ..item.without(gone) }, format!("Corrupted: lost {}", mod_text(&item.mods[gone])))
        }
        "enchant" | "headhunter" => { let e = roll(&stolen(one(&o.list, rnd), rnd), rnd); let note = format!("Corrupted: gained {e}"); (CraftItem { enchant: Some(e), ..done }, note) }
        "to-rare" => { let mut i = as_base(CraftItem { rarity: Rarity::Rare, ..done }); for m in &mut i.mods { m.unique = false } (i, "Corrupted: became a Rare".into()) }
        "multiply" => {
            (CraftItem { mods: krangled(item, rnd), ..done }, "Corrupted: each modifier's values multiplied (×0.78–1.22)".into())
        }
        "flask" => { let quality = (item.quality - 10 + (rnd() * 21.) as i32).clamp(0, 23); (CraftItem { quality, ..done }, format!("Corrupted: quality to {quality}%")) }
        "quality" => { let quality = (item.quality.max(20) + 1 + (rnd() * 3.) as i32).min(23); (CraftItem { quality, ..done }, format!("Corrupted: quality to {quality}%")) }
        "reroll" => {
            // 1 to 3 of its mods replaced by new ones (fractured ones stay).
            let mut can: Vec<usize> = (0..item.mods.len()).filter(|&i| !item.mods[i].fractured && !item.mods[i].unrevealed).collect();
            let k = 1 + (rnd() * 3.) as usize;
            let mut gone = vec![];
            while gone.len() < k && !can.is_empty() { gone.push(can.remove((rnd() * can.len() as f64) as usize)) }
            let mut next = item.with(item.pick(|i| !gone.contains(&i)));
            let a = Action::new(pool.game, "vaal", "Vaal Orb", Group::Other, &[Rarity::Rare], Op::Add, "");
            for _ in 0..gone.len() { if add_one(&mut next, pool, &a, &[], rnd).is_none() { break } }
            next.corrupted = true;
            (next, format!("Corrupted: {} modifier{} rerolled", gone.len(), s(gone.len())))
        }
        "socket" => (CraftItem { sockets: item.sockets + 1, ..done }, "Corrupted: gained an augment socket".into()),
        "brick" => {
            // Any rarity comes out a rare.
            let mut next = as_base(CraftItem { rarity: Rarity::Rare, ..item.with(kept_mods(item)) });
            if let Some((w, _)) = white { next.name = w.base.clone() }
            let a = Action::new(Game::Poe1, "chaos", "Chaos Orb", Group::Basic, &[Rarity::Rare], Op::Add, "");
            let many = rare(&next, next.kind.as_deref(), rnd);
            for _ in next.mods.len()..many { if add_one(&mut next, white.map_or(pool, |w| w.1), &a, &[], rnd).is_none() { break } }
            next.corrupted = true;
            (next, format!("Corrupted: rerolled as a rare{}", kept_note(item)))
        }
        "implicit" => match weighted(extra.implicits.iter().map(|x| x.chance), rnd) {
            None => (done, "Corrupted: gained a corrupted implicit, unknown which".into()),
            Some(at) => {
                let got = &extra.implicits[at];
                let lines: Vec<String> = got.text.split('\n').map(|l| roll(l, rnd)).collect();
                let note = format!("Corrupted: its implicit became {}", lines.join(" / "));
                return Pressed { item: CraftItem { vaal_implicits: lines.len(), implicits: Some(lines), ..done }, note, odds: format!("{odds} · this implicit: {}", pct(got.chance)) };
            }
        },
        "sockets" => (done, "Corrupted: one or more sockets turned white".into()),
        _ => (done, "Corrupted: no other change".into()),
    };
    Pressed { item, note, odds }
}

/// An essence on the item: its mod added, and for some, one gone first.
pub fn press_essence(item: &CraftItem, pool: &ModPool, e: &Essence, a: &Action, omens: &[Omen], rnd: Random) -> Option<Pressed> {
    let out = essence_outcome(item, pool, e, a, omens);
    if !out.ok() { return None }
    if e.emotion.is_some() { return press_emotion(item, e, rnd) }
    if item.game == Game::Poe2 {
        // The outcome lists only those that leave room for the essence's mod.
        let gone = (!out.removes.is_empty()).then(|| one(&out.removes, rnd).0);
        let mut next = CraftItem { rarity: Rarity::Rare, ..gone.map_or_else(|| item.clone(), |g| item.without(g)) };
        // The side it lands on: one of those with room, at random (Essence of the Abyss: 50/50 when
        // both have room). Unverified: with room on only one side, it's assumed to take that one.
        let sides = essence_sides(&next.mods, limits(&next, Rarity::Rare), e);
        let side = if sides.is_empty() { e.side } else { *one(&sides, rnd) };
        let m = essence_mod(e, side, rnd);
        let note = gone.map_or_else(|| format!("Added {}", mod_text(&m)), |g| format!("Removed {}, added {}", mod_text(&item.mods[g]), mod_text(&m)));
        next.fractured |= m.fractured;
        next.mods.push(m);
        let which = if sides.len() > 1 { format!(" · {}: 1 in {}", side.word(), sides.len()) } else { String::new() };
        return Some(Pressed { item: next, note, odds: format!("{}{which}", if gone.is_some() { format!("Removed: 1 in {}", out.removes.len()) } else { "The essence's modifier: always".into() }) });
    }
    // PoE 1: reforged as rare, the guaranteed mod and random ones, 4 to 6 in all.
    let mut next = CraftItem { rarity: Rarity::Rare, ..item.with(item.pick(|i| item.mods[i].fractured)) };
    let room = engine::free(&next);
    let m = essence_mod(e, e.sides.iter().copied().find(|&g| room[g] > 0).unwrap_or(e.side), rnd);
    let note = format!("Reforged with {}", mod_text(&m));
    next.mods.push(m);
    let many = rare(&next, item.kind.as_deref(), rnd);
    next.level = engine::essence_cap(&e.essence).map_or(item.level, |c| c.min(item.level));
    for _ in next.mods.len()..many { if add_one(&mut next, pool, a, &[], rnd).is_none() { break } }
    next.level = item.level;
    Some(Pressed { item: next, note, odds: "The essence's modifier: always; the rest by weight".into() })
}
/// A Liquid Emotion on a rare jewel: one that leaves room goes, then its crafted mod.
fn press_emotion(item: &CraftItem, emotion: &Essence, rnd: Random) -> Option<Pressed> {
    let pairs = emotion_pairs(item, emotion);
    if pairs.is_empty() { return None }
    let gones = first_of_each(&pairs);
    let gone = *one(&gones, rnd);
    let add = one(&pairs.iter().filter(|p| p.0 == gone).collect::<Vec<_>>(), rnd).1;
    let e = add.emotion.as_ref()?;
    let m = ItemMod { name: e.name.clone(), crafted: true, fractured: e.fractured, ..essence_mod(add, add.side, rnd) };
    let note = format!("Removed {}, added {}", mod_text(&item.mods[gone]), mod_text(&m));
    let mut next = CraftItem { rarity: Rarity::Rare, ..item.without(gone) };
    next.fractured |= m.fractured;
    next.mods.push(m);
    Some(Pressed { item: next, note, odds: format!("Removed: 1 in {}{}", gones.len(), if emotion.alts().is_empty() { "" } else { " · which of its two: not published" }) })
}

/// What the Well of Souls draws its three from: every desecrated mod of the veiled side and, unless
/// an omen named a lord, the item's own mods of that side too (the game offers both). A normal mod is
/// one choice whatever its tier: those that fit the item level and the bone's. How likely each is: `well_chances`.
pub fn well_choices(item: &CraftItem, pool: &ModPool, veiled: usize) -> Vec<Vec<Arc<CraftMod>>> {
    let v = &item.mods[veiled];
    let (lord, min, otherworldly) = v.veil.as_ref().map_or((None, 0, false), |v| (v.lord, v.min_level.unwrap_or(0), v.otherworldly));
    let taken: Vec<Str> = item.mods.iter().enumerate().filter(|(i, _)| *i != veiled).filter_map(|m| m.1.data.as_deref()).flat_map(CraftMod::families).cloned().collect();
    let free = |m: &CraftMod| m.side == v.side && m.level >= min && !m.clashes(&taken);
    // No item level check: every desecrated mod of armour and weapons is level 65 in the data, yet
    // Gnawed bones are made for items up to 64 (poe2db).
    let mut out: Vec<Vec<Arc<CraftMod>>> = pool.bones(otherworldly).filter(|d| free(d) && (lord.is_none() || lord_of(d) == lord)).map(|d| vec![d.clone()]).collect();
    if lord.is_some() { return out }
    let from = out.len();
    let mut by: HashMap<(&Str, &Str, Option<&Str>), usize> = HashMap::new();
    for m in pool.mods.iter().filter(|m| free(m) && m.level <= item.level) {
        let at = *by.entry((&m.family, &m.words, m.pool.as_ref())).or_insert_with(|| { out.push(vec![]); out.len() - 1 });
        out[at].push(m.clone());
    }
    for tiers in &mut out[from..] { tiers.sort_by_key(|m| m.tier) }
    out
}
/// Whether a Well choice is one of the item's normal mods.
pub fn is_normal(pool: &ModPool, choice: &[Arc<CraftMod>]) -> bool { !pool.bones(true).any(|d| Arc::ptr_eq(d, &choice[0])) }
/// The lord a desecrated mod's name says ("Kurgal's", "of Ulaman"); none for the Abyss's own.
pub fn lord_of(m: &CraftMod) -> Option<&'static str> { ["Ulaman", "Amanamu", "Kurgal"].into_iter().find(|l| m.name.contains(l)) }
/// A Well option past the first being a desecrated mod: 1 in 85%, 2 in 14% and 3 in 1% of 563 counted reveals (before 1.0).
const DESECRATED_TOO: f64 = 0.08;
/// How likely the Well shows this many desecrated mods and this many of the item's own, of so many it could.
fn well_shows(desecrated: usize, own: usize) -> Vec<(usize, usize, f64)> {
    let p = DESECRATED_TOO;
    [(1, (1. - p) * (1. - p)), (2, 2. * p * (1. - p)), (3, p * p)].map(|(k, chance)| {
        let d = usize::min(k, desecrated);
        let n = usize::min(3 - d, own);
        (usize::min(3 - n, desecrated), n, chance)
    }).into()
}
fn weight_of(choice: &[Arc<CraftMod>], own: bool) -> f64 { if own { choice.iter().map(|m| m.weight).sum::<f64>().max(1e-9) } else { 1. } }
/// The chance of each to be among `k` picked by weight, none twice.
fn among(weights: &[f64], k: usize) -> Vec<f64> {
    fn go(w: &[f64], left: f64, k: usize, p: f64, on: &mut Vec<usize>, out: &mut [f64]) {
        if k == 0 { return }
        for i in 0..w.len() {
            if on.contains(&i) { continue }
            let q = p * w[i] / left;
            out[i] += q;
            on.push(i);
            go(w, left - w[i], k - 1, q, on, out);
            on.pop();
        }
    }
    if k >= weights.len() { return vec![1.; weights.len()] }
    let mut out = vec![0.; weights.len()];
    go(weights, weights.iter().sum(), k, 1., &mut vec![], &mut out);
    out
}
/// The chance of each choice to be among the Well's three.
pub fn well_chances(choices: &[Vec<Arc<CraftMod>>], pool: &ModPool) -> Vec<f64> {
    let own: Vec<bool> = choices.iter().map(|c| is_normal(pool, c)).collect();
    let weights = |side: bool| choices.iter().zip(&own).filter(|c| *c.1 == side).map(|c| weight_of(c.0, side)).collect::<Vec<_>>();
    let (des, its) = (weights(false), weights(true));
    let (mut d, mut n) = (vec![0.; des.len()], vec![0.; its.len()]);
    for (a, b, p) in well_shows(des.len(), its.len()) {
        for (x, y) in d.iter_mut().zip(among(&des, a)) { *x += p * y }
        for (x, y) in n.iter_mut().zip(among(&its, b)) { *x += p * y }
    }
    let (mut d, mut n) = (d.into_iter(), n.into_iter());
    own.iter().map(|o| if *o { n.next() } else { d.next() }.unwrap_or(0.)).collect()
}
/// The Well of Souls: three to pick from (fewer if there are fewer). One is a desecrated mod, each as likely; the others
/// are mostly the item's own by their weight, now and then desecrated too.
pub fn draw_reveal(choices: Vec<Vec<Arc<CraftMod>>>, pool: &ModPool, rnd: Random) -> Vec<Arc<CraftMod>> {
    let (mut own, mut desecrated): (Vec<_>, Vec<_>) = choices.into_iter().partition(|c| is_normal(pool, c));
    let shows = well_shows(desecrated.len(), own.len());
    let (d, n, _) = shows[weighted(shows.iter().map(|s| s.2), rnd).unwrap_or(0)];
    let mut out = vec![];
    for (list, many, its) in [(&mut desecrated, d, false), (&mut own, n, true)] {
        for _ in 0..many {
            let Some(at) = weighted(list.iter().map(|c| weight_of(c, its)), rnd) else { break };
            let mut tiers = list.remove(at);
            let tier = weighted(tiers.iter().map(|m| m.weight), rnd).unwrap_or_else(|| (rnd() * tiers.len() as f64) as usize);
            out.push(tiers.swap_remove(tier));
        }
    }
    out
}
/// The veiled mod replaced by the one picked at the Well.
pub fn reveal(item: &CraftItem, veiled: usize, picked: &Arc<CraftMod>, rnd: Random) -> CraftItem {
    let mut next = item.clone();
    next.mods[veiled] = ItemMod { desecrated: true, ..rolled_mod(picked, rnd) };
    next
}

/// This gear's own of a modifier of the elements' table; none where the gear rolls no such.
fn own(pool: &ModPool, m: &CraftMod) -> Option<Arc<CraftMod>> {
    pool.all().find(|x| x.side == m.side && x.name == m.name && x.text == m.text).cloned().or_else(|| pool.essences.iter().find(|e| e.sides.contains(&m.side) && e.text == m.text).map(|e| Arc::new(e.as_mod(m.side))))
}
/// What a copied mod its gear can't roll is, where an Aldur's rune made it ("Adds 35 to 69 Chaos damage" on a sword).
pub(crate) fn made_by_aldur(item: &CraftItem, pool: &ModPool, m: &ItemMod) -> Option<Arc<CraftMod>> {
    let words = m.lines.iter().map(|l| wording(l)).collect::<Vec<_>>().join("\n");
    let all = || item.types.elements.iter().flatten().flatten().filter(|d| d.side == m.side && d.name == m.name && *d.words == *words);
    let d = all().find(|d| holds(d, &m.lines)).or_else(|| all().next())?;
    Some(own(pool, d).unwrap_or_else(|| { let mut d = d.clone(); d.tier = m.tier.unwrap_or(d.tier); Arc::new(d) }))
}
/// Those of its mods an Aldur's rune (PoE 2) turns into the same of another element, by their place: "further added
/// modifiers will not be transformed". Which one each becomes is the game's own table.
pub fn aldur(item: &CraftItem, pool: &ModPool, r: &Rune) -> Vec<(usize, ItemMod)> {
    const ALL: [&str; 4] = ["Fire", "Cold", "Lightning", "Chaos"];
    let to: Vec<(usize, usize)> = (0..4).filter_map(|k| { let to = r.effect.transform.get(ALL[k])?; Some((k, ALL.iter().position(|e| e == to)?)) }).collect();
    let known = |m: &CraftMod| own(pool, m);
    let turned = |m: &ItemMod| {
        let d = m.data.as_ref().filter(|_| !to.is_empty() && !m.unrevealed && !m.lines.is_empty())?;
        let twins = to.iter().flat_map(|&(from, to)| item.types.elements.iter().filter_map(move |e| Some((e[from].as_ref()?, e[to].as_ref()?))));
        // A few read the same on two kinds of gear: the one of its name and level, whose twin this gear has.
        let (_, twin) = twins.filter(|t| t.0.side == d.side && t.0.text == d.text).max_by_key(|t| (t.0.name == d.name, t.0.level == d.level, known(t.1).is_some()))?;
        let new = known(twin).unwrap_or_else(|| { let mut t = twin.clone(); (t.tier, t.tiers) = (d.tier, d.tiers); Arc::new(t) });
        Some(ItemMod { name: new.name.clone(), tier: m.tier.map(|_| new.tier), lines: placed(&new.text, &d.text, &m.lines), tags: vec![], typed: None, data: Some(new), ..m.clone() })
    };
    item.mods.iter().enumerate().filter_map(|(at, m)| Some((at, turned(m)?))).collect()
}
/// This text with each number as far up its range as those of `lines` are up theirs in `was`. (Where they land isn't published.)
fn placed(text: &str, was: &str, lines: &[String]) -> Vec<String> {
    text.split('\n').zip(was.split('\n').map(Some).chain(std::iter::repeat(None))).enumerate().map(|(i, (text, was))| {
        let up: Vec<f64> = match (was, lines.get(i)) {
            (Some(was), Some(line)) => ranges(was).iter().zip(rolled(line)).map(|((lo, hi), v)| if hi > lo { ((v - lo) / (hi - lo)).clamp(0., 1.) } else { 0.5 }).collect(),
            _ => vec![],
        };
        let mut at = 0;
        re!(r"\((-?[0-9.]+)-(-?[0-9.]+)\)|-?[0-9]+(?:\.[0-9]+)?").replace_all(text, |c: &regex::Captures| {
            at += 1;
            let Some((lo, hi)) = c.get(1).zip(c.get(2)) else { return c[0].to_owned() };
            let f = 10f64.powi(decimals(lo.as_str()).max(decimals(hi.as_str())) as i32);
            let (lo, hi) = (n(lo.as_str()), n(hi.as_str()));
            format!("{}{}", num(round((lo + (hi - lo) * up.get(at - 1).copied().unwrap_or(0.5)) * f) / f), &c[0])
        }).into_owned()
    }).collect()
}
/// A rune socketed, with all it gives and all it turns.
pub fn socket(item: &CraftItem, pool: &ModPool, r: &Rune) -> CraftItem {
    let mut next = item.clone();
    for (at, m) in aldur(item, pool, r) { next.mods[at] = m }
    next.runes.push(r.name.clone());
    next.rune_gives.push(r.lines.clone());
    next
}
/// Sockets the copy's own runes fill: all it had, as it doesn't say which runes, or how many.
pub fn copied_sockets(item: &CraftItem) -> i32 { if item.rune_lines.is_empty() { 0 } else { item.rune_sockets.unwrap_or(item.sockets) } }
pub fn free_sockets(item: &CraftItem) -> i32 { (item.sockets - copied_sockets(item) - item.runes.len() as i32).max(0) }
