//! What a corrupting currency can do to the item, as the window lists it: in the two
//! boxes on the right, and in a unique's Corruption section.
use crate::actions::{Does, Op, actions};
use crate::engine::INFUSED;
use crate::implicits::ImplicitRoll;
use crate::item::CraftItem;
use crate::rail::rail_for;
use crate::sim::{CorruptOutcome, CorruptShape, became, each, infuse_corrupts, second_enchants, vaal_outcomes};
use crate::special::SpecialData;
use crate::text::pct;
use woke_core::Game;

/// The currencies that work on an item already corrupted.
pub fn on_corrupted(op: Op) -> bool { matches!(op, Op::Architect | Op::Cultivate | Op::Sacrifice | Op::Siphon) }
pub fn corrupts(op: Op) -> bool { matches!(op, Op::Corrupt | Op::Infuse | Op::Volatile) || on_corrupted(op) }
/// Those whose results are listed instead of the item's mods.
pub fn lists_results(op: Op) -> bool { corrupts(op) || op == Op::Chance }

pub struct With<'a> { /** The uniques an Orb of Chance can make it. */ pub chances: &'a [String], /** What an omen makes the currency do. */ pub does: Option<Does>, pub enchants: &'a [String], pub shape: &'a CorruptShape, pub special: Option<&'a SpecialData>, pub implicits: &'a [ImplicitRoll] }

/// The outcomes of the currency `op` on this item.
pub fn outcomes_of(op: Op, i: &CraftItem, x: &With) -> Vec<CorruptOutcome> {
    let one = |id, label: &str, list| vec![CorruptOutcome { list, ..CorruptOutcome::new(id, label) }];
    match op {
        Op::Cultivate => match x.special.and_then(|s| s.cultivation.get(&i.name)) {
            Some(own) => one("cult", "1 or 2 of its modifiers replaced from its own pool", own.clone()),
            None => one("cult-other", "Not a Vaal unique: replaced by another corrupted unique of its class, unknown which", vec![]),
        },
        Op::Sacrifice => {
            let up = |e: &String| format!("{e}  →  {}", x.special.and_then(|s| s.upgrade(e, &i.class)).unwrap_or("its upgrade (not in our data)"));
            one("sac", "Its corruption enchantment upgraded, and a random modifier removed", i.enchant.iter().chain(&i.enchant2).map(up).collect())
        }
        Op::Architect => {
            let list = second_enchants(i, x.enchants);
            let mut out = if list.is_empty() { vec![] } else { one("arch-enchant", "Gains a second corruption enchantment", list) };
            out.push(CorruptOutcome::new("arch-destroy", "The item is destroyed"));
            out
        }
        Op::Siphon => one("siphon", "After its kills: a random modifier down a tier, the others' numbers up, to 10% past their best", vec![]),
        Op::Infuse => {
            let p = infuse_corrupts(i);
            let mut out = vec![CorruptOutcome { chance: Some(1. - p), ..CorruptOutcome::new("infuse", "Quality up 1 or 2%, to 10% past its maximum at most") }];
            if p > 0. { out.push(CorruptOutcome { chance: Some(p), ..CorruptOutcome::new("infuse-corrupt", "Corrupted, with no more quality") }) }
            out
        }
        Op::Volatile => vec![CorruptOutcome::new("multiply", "Each modifier's values ×0.78–1.22, by players' reports"), CorruptOutcome::new("arch-destroy", "The item is destroyed")],
        Op::Chance => {
            let any = x.does == Some(Does::AnyUnique);
            let mut out = if x.chances.is_empty() { vec![] } else { one("unique", if any { "Becomes a random unique of its item class" } else { "Becomes a unique with its base" }, x.chances.to_vec()) };
            let (all, by) = became(x.chances);
            for o in &mut out { o.chances = by.clone(); if !any { o.chance = Some(all) } }
            if !any || out.is_empty() { out.push(if x.does == Some(Does::Spare) { CorruptOutcome::new("none", "Nothing: the omen keeps the item") } else { CorruptOutcome::new("arch-destroy", "The item is destroyed") }) }
            out
        }
        _ => vaal_outcomes(i.game, x.enchants, x.shape, x.implicits),
    }
}

/// An item that isn't unique, corrupted: what works on it now, then what its Vaal Orb could have made of it.
/// `was`: the item before that, where it's known, and its shape.
pub fn corrupted_blocks(i: &CraftItem, x: &With, was: Option<(&CraftItem, &CorruptShape)>) -> Vec<CorruptBlock> {
    if !i.corrupted { return vec![] }
    let works = |op| match op { Op::Architect => i.enchant2.is_none(), Op::Sacrifice => i.enchant.is_some(), Op::Siphon => i.mods.iter().any(|m| !m.fractured && !m.unrevealed), _ => false };
    let mut out: Vec<CorruptBlock> = rail_for(i, actions(i.game)).into_iter().filter(|a| works(a.op)).map(|a| {
        let (badge, note) = match a.op { Op::Architect => ("Architect", "half and half, by guides"), Op::Sacrifice => ("Sacrifice", "always"), _ => ("Siphoner", "always") };
        CorruptBlock { currency: &a.name, badge, note: note.into(), outcomes: outcomes_of(a.op, i, x) }
    }).collect();
    let (of, shape) = was.unwrap_or((i, x.shape));
    let outcomes = outcomes_of(Op::Corrupt, of, &With { chances: x.chances, does: None, enchants: x.enchants, shape, special: x.special, implicits: x.implicits });
    out.push(CorruptBlock { currency: "Vaal Orb", badge: "Vaal", note: format!("what it could have become, each {}", pct(each(&outcomes))), outcomes });
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct CorruptBlock { pub currency: &'static str, pub badge: &'static str, pub note: String, pub outcomes: Vec<CorruptOutcome> }
/// A unique: what each corrupting currency can do to it now, whatever is held. Not corrupted: the
/// Vaal Orb, and what else takes it. Corrupted, PoE 2: the Architect's Orb (once), the Vaal Cultivation
/// Orb, and what only this unique could have got of its Vaal Orb.
pub fn unique_blocks(i: &CraftItem, x: &With) -> Vec<CorruptBlock> {
    let vaal = |note: String, outcomes| CorruptBlock { currency: "Vaal Orb", badge: "Vaal", note, outcomes };
    let mut out = vec![];
    if !i.locked() {
        let outcomes = outcomes_of(Op::Corrupt, i, x);
        out.push(vaal(if outcomes.iter().any(|o| o.chance.is_some()) { "odds not published".into() } else { format!("each {} · odds not published", pct(each(&outcomes))) }, outcomes));
        for a in rail_for(i, actions(i.game)).into_iter().filter(|a| a.op == Op::Volatile || (a.op == Op::Infuse && (i.top_quality()..i.top_quality() + INFUSED).contains(&i.quality))) {
            out.push(CorruptBlock { currency: &a.name, badge: if a.op == Op::Infuse { "Infuser" } else { "Volatile" }, note: if a.op == Op::Infuse { "by players' counts" } else { "odds not published" }.into(), outcomes: outcomes_of(a.op, i, x) });
        }
    }
    if !i.corrupted { return out }
    if i.game == Game::Poe2 {
        let own = x.special.is_some_and(|s| s.cultivation.contains_key(&i.name));
        if i.enchant2.is_none() { out.push(CorruptBlock { currency: "Architect's Orb", badge: "Architect", note: "half and half, by guides".into(), outcomes: outcomes_of(Op::Architect, i, x) }) }
        out.push(CorruptBlock { currency: "Vaal Cultivation Orb", badge: "Cultivation", note: if own { "a Vaal unique: its own pool" } else { "not a Vaal unique" }.into(), outcomes: outcomes_of(Op::Cultivate, i, x) });
    } else if i.locked() { out.push(vaal("Corrupted: none of the currencies here changes it now.".into(), vec![])) }
    if i.locked() {
        let own: Vec<_> = outcomes_of(Op::Corrupt, i, x).into_iter().filter(|o| matches!(o.id, "headhunter" | "to-rare" | "unique")).collect();
        if !own.is_empty() { out.push(vaal("only before it was corrupted".into(), own)) }
    }
    out
}

/// The held currency's: its outcomes, the chance of each and where that's from.
#[derive(Clone, Debug, PartialEq)]
pub struct Held { pub outcomes: Vec<CorruptOutcome>, pub badge: &'static str, pub each: f64, pub why: &'static str, /** Whose outcomes these are, when not the held currency's own. */ pub what: &'static str }
pub fn held(op: Option<Op>, i: &CraftItem, x: &With) -> Held {
    // Once corrupted, a PoE 2 item lists what the Architect's Orb does.
    let its = match op { Some(o @ (Op::Cultivate | Op::Sacrifice | Op::Architect | Op::Siphon | Op::Infuse | Op::Volatile | Op::Chance)) => o, _ if i.corrupted && i.locked() && i.game == Game::Poe2 => Op::Architect, _ => Op::Corrupt };
    let outcomes = outcomes_of(its, i, x);
    let architect = its == Op::Architect;
    Held {
        badge: match its { Op::Architect => "Architect", Op::Cultivate => "Cultivation", Op::Sacrifice => "Sacrifice", Op::Siphon => "Siphoner", Op::Infuse => "Infuser", Op::Volatile => "Volatile", Op::Chance => "Chance", _ => "Vaal" },
        what: if architect && op != Some(its) { "an Architect's Orb" } else if its == Op::Corrupt && i.locked() { "a Vaal Orb" } else { "it" },
        each: if architect { 0.5 } else { each(&outcomes) },
        why: if architect { "GGG publishes no odds: guides give half and half." } else if outcomes.len() == 1 { "The only thing it can do." } else if its == Op::Chance { "An estimate from players' counts: 42 in 908 for a common unique, 1 in 3,492 for a Headhunter. GGG publishes none." } else if its == Op::Infuse { "From players' counts: no corruption at its maximum quality, then 5% more for each 1% past it." } else { "Vaal outcome odds aren't published: each counts as equally likely, and one that does nothing here as no change." },
        outcomes,
    }
}

/// An outcome's one word for the odds strip, and what kind it is, for its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone { Same, Enchant, Values, Socket, Quality, Rare, Unique, Destroyed }
pub fn word(id: &str) -> Option<(&'static str, Tone)> {
    Some(match id {
        "none" => ("same", Tone::Same), "enchant" | "enchants" | "headhunter" | "arch-enchant" => ("enchant", Tone::Enchant), "implicit" => ("implicit", Tone::Enchant),
        "reroll" | "brick" => ("reroll", Tone::Values), "loses" => ("modifier", Tone::Values), "multiply" | "siphon" => ("values", Tone::Values), "socket" => ("socket", Tone::Socket), "sockets" => ("sockets", Tone::Socket),
        "unique" | "other" => ("unique", Tone::Unique), "infuse-corrupt" => ("corrupted", Tone::Destroyed),
        "quality" | "flask" | "infuse" => ("quality", Tone::Quality), "to-rare" => ("rare", Tone::Rare), "arch-destroy" => ("destroyed", Tone::Destroyed),
        _ => return None,
    })
}
