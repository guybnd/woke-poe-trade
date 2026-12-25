//! What a corrupting currency can do to the item, as the window lists it: in the two
//! boxes on the right, and in a unique's Corruption section.
use crate::actions::Op;
use crate::implicits::ImplicitRoll;
use crate::item::CraftItem;
use crate::sim::{CorruptOutcome, CorruptShape, second_enchants, vaal_outcomes};
use crate::special::SpecialData;
use crate::text::pct;
use woke_core::Game;

/// The currencies that work on an item already corrupted.
pub fn on_corrupted(op: Op) -> bool { matches!(op, Op::Architect | Op::Cultivate | Op::Sacrifice) }
pub fn corrupts(op: Op) -> bool { op == Op::Corrupt || on_corrupted(op) }

pub struct With<'a> { pub enchants: &'a [String], pub shape: &'a CorruptShape, pub special: Option<&'a SpecialData>, pub implicits: &'a [ImplicitRoll] }

/// The outcomes of the currency `op` on this item.
pub fn outcomes_of(op: Op, i: &CraftItem, x: &With) -> Vec<CorruptOutcome> {
    let one = |id, label: &str, list| vec![CorruptOutcome { list, ..CorruptOutcome::new(id, label) }];
    match op {
        Op::Cultivate => match x.special.and_then(|s| s.cultivation.get(&i.name)) {
            Some(own) => one("cult", "1 or 2 of its modifiers replaced from its own pool", own.clone()),
            None => one("cult-other", "Not a Vaal unique: replaced by another corrupted unique of its class (which one isn't in our data)", vec![]),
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
        _ => vaal_outcomes(i.game, x.enchants, x.shape, x.implicits),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CorruptBlock { pub currency: &'static str, pub badge: &'static str, pub note: String, pub outcomes: Vec<CorruptOutcome> }
/// A unique: what each corrupting currency can do to it now, whatever is held. Not corrupted: the
/// Vaal Orb. Corrupted, PoE 2: the Architect's Orb (once) and the Vaal Cultivation Orb.
pub fn unique_blocks(i: &CraftItem, x: &With) -> Vec<CorruptBlock> {
    if !i.corrupted {
        let outcomes = outcomes_of(Op::Corrupt, i, x);
        return vec![CorruptBlock { currency: "Vaal Orb", badge: "Vaal", note: format!("each {} · odds not published", pct(1. / outcomes.len() as f64)), outcomes }];
    }
    if i.game != Game::Poe2 { return vec![CorruptBlock { currency: "Vaal Orb", badge: "Vaal", note: "Corrupted: none of the currencies here changes it now.".into(), outcomes: vec![] }] }
    let vaal = x.special.is_some_and(|s| s.cultivation.contains_key(&i.name));
    let cultivate = CorruptBlock { currency: "Vaal Cultivation Orb", badge: "Cultivation", note: if vaal { "a Vaal unique: its own pool" } else { "not a Vaal unique" }.into(), outcomes: outcomes_of(Op::Cultivate, i, x) };
    if i.enchant2.is_some() { return vec![cultivate] }
    vec![CorruptBlock { currency: "Architect's Orb", badge: "Architect", note: "half and half, by guides".into(), outcomes: outcomes_of(Op::Architect, i, x) }, cultivate]
}

/// The held currency's: its outcomes, the chance of each and where that's from.
#[derive(Clone, Debug, PartialEq)]
pub struct Held { pub outcomes: Vec<CorruptOutcome>, pub badge: &'static str, pub each: f64, pub why: &'static str, /** Whose outcomes these are, when not the held currency's own. */ pub what: &'static str }
pub fn held(op: Option<Op>, i: &CraftItem, x: &With) -> Held {
    // Once corrupted, a PoE 2 item lists what the Architect's Orb does.
    let its = match op { Some(o @ (Op::Cultivate | Op::Sacrifice | Op::Architect)) => o, _ if i.corrupted && i.game == Game::Poe2 => Op::Architect, _ => Op::Corrupt };
    let outcomes = outcomes_of(its, i, x);
    let architect = its == Op::Architect;
    Held {
        badge: match its { Op::Architect => "Architect", Op::Cultivate => "Cultivation", Op::Sacrifice => "Sacrifice", _ => "Vaal" },
        what: if architect && op != Some(its) { "an Architect's Orb" } else if its == Op::Corrupt && i.corrupted { "a Vaal Orb" } else { "it" },
        each: if architect { 0.5 } else { 1. / outcomes.len() as f64 },
        why: if architect { "GGG publishes no odds: guides give half and half." } else if outcomes.len() == 1 { "The only thing it can do." } else { "Vaal outcome odds aren't published: each counts as equally likely." },
        outcomes,
    }
}

/// An outcome's one word for the odds strip, and what kind it is, for its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone { Same, Enchant, Values, Socket, Quality, Rare, Destroyed }
pub fn word(id: &str) -> Option<(&'static str, Tone)> {
    Some(match id {
        "none" => ("same", Tone::Same), "enchant" | "headhunter" | "arch-enchant" => ("enchant", Tone::Enchant), "implicit" => ("implicit", Tone::Enchant),
        "reroll" | "brick" => ("reroll", Tone::Values), "multiply" => ("values", Tone::Values), "socket" => ("socket", Tone::Socket), "sockets" => ("sockets", Tone::Socket),
        "quality" => ("quality", Tone::Quality), "to-rare" => ("rare", Tone::Rare), "arch-destroy" => ("destroyed", Tone::Destroyed),
        _ => return None,
    })
}
