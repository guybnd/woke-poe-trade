//! The changes you make to the item by hand (setup strip, right-click a mod, drag a
//! roll, click a line), each as the step it adds.
use crate::engine::INFUSED;
use crate::Random;
use crate::anoint::Recipe;
use crate::engine::rarity_for;
use crate::item::{CraftItem, ItemMod, Rarity, room_in};
use crate::metamods::implicit_blocks;
use crate::pool::{CraftMod, ModPool};
use crate::rolls::set_roll;
use crate::runes::Rune;
use crate::setup::{carry_mods, with_rarity};
use crate::sim::{Step, aldur, free_sockets, mark_label, mod_text, rerolled, rolled_mod, socket};
use crate::text::{clean, s};
use std::sync::Arc;
use woke_core::Game;

const YOURS: &str = "Your change, not a currency";
const PICKED: &str = "Your pick, not a currency";
/// A white item to craft on starts at 20% quality, unless it has its own.
pub const CRAFT_QUALITY: i32 = 20;
/// Most gear has one or two, and a Vaal Orb can add one more.
pub const MAX_SOCKETS: i32 = 3;

fn step(item: CraftItem, label: impl Into<String>, note: String) -> Step { Step { item: item.into(), label: label.into(), note, odds: YOURS.into(), used: None, uses: vec![], cost: vec![], roll: None } }
/// What a note calls a mod: its text, or what it is while it has none.
pub fn text(m: &ItemMod) -> String {
    if m.unrevealed { return format!("the unrevealed {}", m.side.word()) }
    if let (true, Some(k)) = (m.lines.is_empty(), &m.mark) { return format!("the {}", mark_label(k)) }
    m.lines.iter().map(|l| clean(l)).collect::<Vec<_>>().join(" / ")
}
fn texts(list: &[ItemMod]) -> String { list.iter().map(text).collect::<Vec<_>>().join(", ") }

/// Onto another base. `white`: that base, white, `pool`: its mods, `implicits`: its own, when its copy shows a Vaal Orb's.
pub fn base_step(i: &CraftItem, white: &CraftItem, pool: &ModPool, implicits: Option<&Vec<String>>) -> Step {
    let (mods, gone) = carry_mods(&i.mods, pool, &white.cannot_roll, &i.types);
    // What only its copy told of was the last base's.
    let mods = mods.into_iter().map(|m| ItemMod { more: 0, ..m }).collect();
    let base = &white.base;
    let mut next = CraftItem { base: base.clone(), class: white.class.clone(), kind: white.kind.clone(), cannot_roll: white.cannot_roll.clone(), base_room: white.base_room, implicit_rolls: white.implicit_rolls.clone(), ..i.changed(mods) };
    if i.name == i.base { next.name = base.clone() }
    // Another kind of gear: its runes stay behind, with the room they gave.
    if white.class != i.class { next.runes = vec![]; next.rune_gives = vec![]; next.rune_lines = vec![]; next.rune_sockets = None; next.sockets = 0; next.anoints = vec![]; next = fit_quality(i, next) }
    // A catalyst's quality stays only where one goes, and a ring has no other.
    if next.catalyst.is_some() && next.takes_catalysts() {
        // A Breach Ring takes more than another.
        let past = if i.quality > i.top_quality() && next.infusable() { INFUSED } else { 0 };
        next.quality = next.quality.min(next.top_quality() + past);
    } else if next.catalyst.take().is_some() || i.jewellery() != next.jewellery() {
        next.quality = if next.jewellery() || matches!(&*next.class, "Belts" | "Quivers" | "Jewels" | "Abyss Jewels") { 0 } else { CRAFT_QUALITY };
    }
    // PoE 1: a Vaal Orb's stay. PoE 2 has none of those: only what an Omen of the Blessed rolled, of the last base.
    if !i.corrupted || i.game == Game::Poe2 { next.implicits = implicits.cloned(); next.vaal_implicits = 0 }
    if let Some(b) = &i.before { next.before = Some(base_step(b, white, pool, implicits).item) }
    // Its base can have less room than the last one's.
    let (next, past) = fit_room(next);
    let one = gone.len() + past.len() == 1;
    let why: Vec<String> = [("it can't roll", &gone), ("it has no room for", &past)].into_iter().filter(|x| !x.1.is_empty()).map(|(what, all)| format!("{what} {}", texts(all))).collect();
    let note = if why.is_empty() { format!("{base}: every mod fits, all kept") } else { format!("{base}: {}, so {} off (Undo brings {} back)", why.join(" and "), if one { "that came" } else { "those came" }, if one { "it" } else { "them" }) };
    step(next, "Base", note)
}

/// Quality of a catalyst's type at its maximum, or none of any.
pub fn catalyst_step(i: &CraftItem, word: Option<&'static str>) -> Step {
    let quality = match word { None if i.jewellery() => 0, None => CRAFT_QUALITY, Some(_) => i.top_quality() };
    let note = match word { Some(w) => format!("{w} quality, {quality}%"), None => "No catalyst quality".into() };
    step(also(i, |i| (i.catalyst, i.quality) = (word, quality)), "Catalyst", note)
}

/// A change by hand on a corrupted item is there once it's uncorrupted too.
fn also(i: &CraftItem, change: impl Fn(&mut CraftItem)) -> CraftItem {
    let mut next = i.clone();
    change(&mut next);
    if let Some(b) = &mut next.before { change(Arc::make_mut(b)) }
    next
}
pub fn is_level(s: &Step) -> bool { s.label.starts_with("ilvl ") }
/// `from`: the item level the run of changes began at.
pub fn level_step(i: &CraftItem, from: i32, level: i32, pool: &ModPool) -> Step {
    let moved = pool.mods.iter().filter(|m| m.level > level.min(from) && m.level <= level.max(from)).count();
    step(also(i, |i| i.level = level), format!("ilvl {level}"), format!("Item level {from} → {level}: {moved} tier{} {}", s(moved), if level > from { "open up" } else { "out of reach" }))
}
pub fn is_quality(s: &Step) -> bool { s.label.starts_with("Q ") }
pub fn quality_step(i: &CraftItem, from: i32, q: i32) -> Step { step(also(i, |i| i.quality = q), format!("Q {q}%"), format!("Quality {from}% → {q}%")) }

pub fn rarity_step(i: &CraftItem, r: Rarity) -> Step {
    let (item, gone) = with_rarity(i, r);
    let note = format!("Made {}{}", r.word(), if gone.is_empty() { String::new() } else { format!(": {} came off", texts(&gone)) });
    step(item, r.name(), note)
}
/// Back to white: every mod comes off, a fractured one too.
pub fn white_step(i: &CraftItem, has_quality: bool) -> Step {
    let quality = if has_quality && i.quality == 0 { CRAFT_QUALITY } else { i.quality };
    let note = if quality != i.quality { format!("Back to white, quality {quality}%") } else { "Back to white".into() };
    step(CraftItem { quality, ..with_rarity(i, Rarity::Normal).0 }, "White", note)
}

#[derive(Clone, Debug)]
pub enum ModEdit { Remove, Fracture, Reroll, Best, Tier(Arc<CraftMod>) }
/// The card's right-click menu on the mod at this place.
pub fn mod_step(i: &CraftItem, at: usize, how: &ModEdit, rnd: Random) -> Step {
    let m = &i.mods[at];
    let rolled = |rnd: Random| ItemMod { lines: rerolled(m, rnd), ..m.clone() };
    let (next, note) = match how {
        ModEdit::Remove => return taken_off(i, at),
        ModEdit::Fracture => (ItemMod { fractured: !m.fractured, ..m.clone() }, format!("{} {}", if m.fractured { "Unfractured" } else { "Fractured" }, text(m))),
        ModEdit::Reroll => { let next = rolled(rnd); let note = format!("Rerolled {}", text(&next)); (next, note) }
        ModEdit::Best => { let next = rolled(&mut || 0.999999); let note = format!("Best roll: {}", text(&next)); (next, note) }
        ModEdit::Tier(to) => { let next = ItemMod { fractured: m.fractured, crafted: m.crafted, desecrated: m.desecrated, ..rolled_mod(to, rnd) }; let note = format!("Set to T{}: {}", to.tier, text(&next)); (next, note) }
    };
    let mut mods = i.mods.clone();
    mods[at] = next;
    step(i.changed(mods), "Edit", note)
}
/// One mod off, and those past the room it gave.
fn taken_off(i: &CraftItem, at: usize) -> Step {
    let next = i.changed(i.pick(|n| n != at));
    let (next, gone) = if next.extra() == i.extra() { (next, vec![]) } else { fit_room(next) };
    step(next, "Remove", format!("Removed {}{}", text(&i.mods[at]), no_room(&gone)))
}
/// Taken off from its row in the lists.
pub fn remove_step(i: &CraftItem, at: usize) -> Step { Step { odds: PICKED.into(), ..taken_off(i, at) } }

/// How a mod put on by hand comes: a bone's desecrated, the Reforging Bench's fractured. Only a Rare can have those.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Comes { pub fractured: bool, pub desecrated: bool, /** From the bench. */ pub crafted: bool }
impl Comes { pub fn rare_only(self) -> bool { self.fractured || self.desecrated } }
/// Put on by a click in the lists. With no room left it makes the item Magic, then Rare.
pub fn add_step(i: &CraftItem, data: &Arc<CraftMod>, rnd: Random, comes: Comes) -> Step {
    let m = ItemMod { fractured: comes.fractured, desecrated: comes.desecrated, crafted: comes.crafted, ..rolled_mod(data, rnd) };
    let rarity = rarity_for(i, m.side, comes.rare_only()).unwrap_or(i.rarity);
    let up = rarity != i.rarity;
    let note = format!("Added {}{}", text(&m), if up { format!(": now {}", rarity.name()) } else { String::new() });
    let mut next = CraftItem { rarity, fractured: i.fractured || m.fractured, ..i.clone() };
    if up { next.name = i.base.clone() }
    next.mods.push(m);
    Step { odds: PICKED.into(), ..step(next, "Add", note) }
}
/// Where a mod dragged from the lists can go: in place of these, or simply on the item.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fits { pub on: Vec<usize>, pub add: bool }
pub fn fits(i: &CraftItem, data: &CraftMod, comes: Comes) -> Fits {
    if i.finished() || i.mirrored || i.rarity == Rarity::Unique { return Fits::default() }
    // A crafted one: where the item has no more of those than it can once the other is gone.
    let crafts = |at: usize| { let (has, most) = crate::crafts::crafted(&i.without(at)); has < most };
    // It can't be there with one of its mod group, nor a desecrated one with another: only that one can go.
    let rivals: Vec<usize> = i.mods.iter().enumerate().filter(|(_, m)| m.data.as_ref().is_some_and(|d| data.clashes(d.families())) || (comes.desecrated && m.desecrated)).map(|m| m.0).collect();
    let goes = |at: usize| { let m = &i.mods[at]; m.side == data.side && !m.fractured && (!comes.crafted || crafts(at)) && (!comes.rare_only() || i.rarity == Rarity::Rare) && m.data.as_ref().is_none_or(|d| d.text != data.text || m.desecrated != comes.desecrated) };
    match rivals[..] {
        [] => Fits { on: (0..i.mods.len()).filter(|&at| goes(at)).collect(), add: if comes.crafted { crate::crafts::refusal(i, data).is_none() } else { rarity_for(i, data.side, comes.rare_only()).is_some() } },
        [one] if goes(one) => Fits { on: vec![one], add: false },
        _ => Fits::default(),
    }
}
/// Dropped on the mod at this place: that one goes, and those past the room it gave.
pub fn replace_step(i: &CraftItem, at: usize, data: &Arc<CraftMod>, rnd: Random, comes: Comes) -> Step {
    let m = ItemMod { fractured: comes.fractured, desecrated: comes.desecrated, crafted: comes.crafted, ..rolled_mod(data, rnd) };
    let mut mods = i.mods.clone();
    let was = std::mem::replace(&mut mods[at], m.clone());
    let mut next = i.changed(mods);
    next.fractured |= m.fractured;
    let (next, gone) = if next.extra() == i.extra() { (next, vec![]) } else { fit_room(next) };
    let cost = if comes.crafted { data.cost.clone() } else { vec![] };
    Step { odds: PICKED.into(), used: cost.first().map(|c| c.1.clone()), cost, ..step(next, "Replace", format!("Replaced {} with {}{}", text(&was), text(&m), no_room(&gone))) }
}

/// The item as it was before any corruption: exactly, when it was corrupted here; from a copy
/// corrupted already, its enchantments and a Vaal Orb's implicits come off (`implicits`: its own, back in their place).
pub fn uncorrupted(i: &CraftItem, implicits: Option<&Vec<String>>) -> CraftItem {
    if let Some(b) = &i.before { return (**b).clone() }
    CraftItem { corrupted: false, sanctified: false, gone: None, enchant: None, enchant2: None, implicits: implicits.cloned(), vaal_implicits: 0, cannot_roll: implicits.map_or_else(|| i.cannot_roll.clone(), |l| implicit_blocks(i.game, l)), base_room: implicits.map_or(i.base_room, room_in), ..i.clone() }
}
pub fn uncorrupt_step(i: &CraftItem, implicits: Option<&Vec<String>>) -> Step {
    let gone: Vec<&str> = i.enchant.iter().chain(&i.enchant2).map(String::as_str).collect();
    let more = if i.before.is_some() { ", as it was before".into() } else if gone.is_empty() { String::new() } else { format!(": {} came off", gone.join(", ")) };
    let (label, did) = if i.sanctified { ("Unsanctify", "Unsanctified") } else { ("Uncorrupt", "Uncorrupted") };
    step(uncorrupted(i, implicits), label, format!("{did}{more}"))
}
/// To Normal, Magic or Rare from anything: `clean` is the item uncorrupted, or a unique's white base.
pub fn reset_step(was: &CraftItem, clean: &CraftItem, r: Rarity) -> Step {
    let mut s = rarity_step(clean, r);
    if was.rarity == Rarity::Unique { s.note += &format!(", from {}", was.name) }
    if was.corrupted { s.note += ", uncorrupted" }
    s
}

/// A rune that let it have more quality is out: what an Infuser can still have given stays.
fn fit_quality(was: &CraftItem, mut i: CraftItem) -> CraftItem {
    if i.top_quality() < was.top_quality() { i.quality = i.quality.min(i.top_quality() + INFUSED) }
    i
}
/// A rune that gave room is out: the mods past it go too, last first.
fn fit_room(i: CraftItem) -> (CraftItem, Vec<ItemMod>) {
    if i.rarity == Rarity::Unique { return (i, vec![]) }
    let (item, gone) = with_rarity(&i, i.rarity);
    if gone.is_empty() { return (i, gone) }
    (CraftItem { name: i.name, ..item }, gone)
}
fn no_room(gone: &[ItemMod]) -> String { if gone.is_empty() { String::new() } else { format!("; no room for {}", texts(gone)) } }
/// As `also`, for what is in its sockets: the item, and the mods it has no room for any more.
fn both(i: &CraftItem, change: impl Fn(&CraftItem) -> (CraftItem, Vec<ItemMod>)) -> (CraftItem, Vec<ItemMod>) {
    let (mut next, gone) = change(i);
    if let Some(b) = &i.before { next.before = Some(Arc::new(change(b).0)) }
    (next, gone)
}
pub fn socket_step(i: &CraftItem, by: i32) -> Step {
    // A corruption can have added the one that comes off.
    let (item, _) = both(i, |i| (CraftItem { sockets: i.sockets + by.max(-free_sockets(i)), ..i.clone() }, vec![]));
    step(item, "Sockets", format!("{} {}: {} now", if by > 0 { "Added" } else { "Took off" }, if by.abs() == 1 { "a socket".into() } else { format!("{} sockets", by.abs()) }, i.sockets + by))
}
/// A rune in, with a socket for it when none is free.
pub fn rune_step(i: &CraftItem, pool: &ModPool, r: &Rune) -> Step {
    let full = |i: &CraftItem| free_sockets(i) == 0;
    let (item, _) = both(i, |i| (socket(&CraftItem { sockets: i.sockets + full(i) as i32, ..i.clone() }, pool, r), vec![]));
    let turned: Vec<String> = aldur(i, pool, r).iter().map(|(at, m)| format!("; {} is now {}", clean(&mod_text(&i.mods[*at])), clean(&mod_text(m)))).collect();
    let note = format!("Socketed {}{}: {}{}", r.name, if full(i) { " in a new socket" } else { "" }, r.lines.join(" / "), turned.concat());
    Step { odds: "A rune always gives this".into(), used: Some(r.name.clone()), ..step(item, "Rune", note) }
}
/// Another rune where one stands: what the old one gave goes with it.
pub fn change_rune_step(i: &CraftItem, pool: &ModPool, at: usize, r: &Rune) -> Step {
    let (item, gone) = both(i, |i| {
        if at >= i.runes.len() { return (i.clone(), vec![]) }
        let mut out = i.clone();
        out.runes.remove(at);
        out.rune_gives.remove(at);
        let mut next = socket(&out, pool, r);
        let (new, gives) = (next.runes.pop().unwrap_or_default(), next.rune_gives.pop().unwrap_or_default());
        next.runes.insert(at, new);
        next.rune_gives.insert(at, gives);
        fit_room(fit_quality(i, next))
    });
    Step { odds: "A rune always gives this".into(), used: Some(r.name.clone()), ..step(item, "Rune", format!("Changed {} to {}: {}{}", i.runes[at], r.name, r.lines.join(" / "), no_room(&gone))) }
}
/// One rune out, by its place.
pub fn unsocket_step(i: &CraftItem, at: usize) -> Step {
    let (item, gone) = both(i, |i| {
        if at >= i.runes.len() { return (i.clone(), vec![]) }
        let mut next = i.clone();
        next.runes.remove(at);
        next.rune_gives.remove(at);
        fit_room(fit_quality(i, next))
    });
    step(item, "Rune out", format!("Took out {}{}", i.runes[at], no_room(&gone)))
}
/// The runes a copy came with, all at once: it doesn't say which they are.
pub fn empty_sockets_step(i: &CraftItem) -> Step {
    let (item, gone) = both(i, |i| fit_room(fit_quality(i, CraftItem { rune_lines: vec![], rune_sockets: None, ..i.clone() })));
    step(item, "Runes out", format!("Took out its runes: {}{}", i.rune_lines.join(" / "), no_room(&gone)))
}

/// One number of a mod's line set by hand, its range kept; none when nothing changes. `from`: the item before this run of changes.
pub fn roll_step(i: &CraftItem, at: usize, line: usize, k: usize, value: f64, from: Option<&CraftItem>) -> Option<Step> {
    let now = &i.mods[at].lines[line];
    let to = set_roll(now, k, value);
    if to == *now { return None }
    let was = from.and_then(|f| f.mods.get(at)?.lines.get(line)).unwrap_or(now);
    let note = format!("Set {} → {}", clean(was), clean(&to));
    let mut next = i.clone();
    next.mods[at].lines[line] = to;
    Some(Step { roll: Some((at, line)), ..step(next, "Roll", note) })
}

/// Anoint (PoE 2: instil) an amulet: its notable replaces the one it had.
pub fn anoint_step(i: &CraftItem, r: &Recipe) -> Step {
    let poe2 = i.game == Game::Poe2;
    let was = if i.anoints.is_empty() { String::new() } else { format!(" (was {})", i.anoints.join(", ")) };
    let note = format!("{} {}{was}", if poe2 { "Instilled" } else { "Anointed" }, r.name);
    let label = if poe2 { "Instil" } else { "Anoint" };
    Step { odds: "Always".into(), used: r.oils.last().cloned(), uses: r.oils.clone(), ..step(CraftItem { anoints: vec![r.name.to_string()], ..i.clone() }, label, note) }
}
