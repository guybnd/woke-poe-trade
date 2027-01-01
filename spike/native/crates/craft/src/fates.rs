//! What the currency in hand would do to each modifier on the item, before the press: taken off and how likely,
//! kept, fractured, turned, raised or lowered; and the sides it adds to. From the same lists the press draws from.
use crate::actions::{Action, Does, Omen, Op, does};
use crate::engine::{Outcome, emotion_adds, essence_sides, limits_with, markable};
use crate::item::{CraftItem, Mark, Rarity};
use crate::metamods::{kept, leaves};
use crate::pool::{Gen, Sides};
use crate::special::pickable;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /** Taken off. */ Goes,
    /** A bench modifier locks it. */ Stays,
    Fractures,
    /** Into another element's. */ Turns(&'static str),
    /** By a catalyst. */ Raised,
    /** A tier down. */ Lowered,
    /** A click puts the Forgemark on it. */ Takes(Mark),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Fated { pub at: usize, pub fate: Fate, /** None: for sure. */ pub chance: Option<f64>, /** Its modifier level, where that is why. */ pub level: Option<i32> }

/// A modifier's level, as an Omen of Whittling goes by. An unrevealed one counts as 1 (PoE 2 wiki, 0.5; open for 1.0).
pub fn mod_level(m: &crate::item::ItemMod) -> Option<i32> { if m.unrevealed { Some(1) } else { m.data.as_ref().map(|d| d.level) } }

pub fn fates(item: &CraftItem, o: &Outcome) -> Vec<Fated> {
    if !o.ok() { return vec![] }
    let a = &o.action;
    let sure = |p: f64| (p < 1. - 1e-9).then_some(p);
    let all = |fate, list: &[(usize, f64)]| list.iter().map(|&(at, p)| Fated { at, fate, chance: sure(p), level: None }).collect::<Vec<_>>();
    let one_of = |list: Vec<usize>| { let p = 1. / list.len() as f64; list.into_iter().map(|i| (i, p)).collect::<Vec<_>>() };
    let to_all = |list: Vec<usize>| list.into_iter().map(|i| (i, 1.)).collect::<Vec<_>>();
    let mut out = match a.op {
        Op::Remove | Op::Swap | Op::Clear | Op::Uncraft | Op::Desecrate => all(Fate::Goes, &o.removes),
        Op::Essence if !o.removes.is_empty() => all(Fate::Goes, &o.removes),
        Op::Essence if o.destructive => all(Fate::Goes, &to_all((0..item.mods.len()).filter(|&i| !item.mods[i].fractured).collect())),
        Op::Reroll => all(Fate::Goes, &leaves(item).into_iter().enumerate().filter(|g| g.1 > 0.).collect::<Vec<_>>()),
        Op::Fracture => all(Fate::Fractures, &o.removes),
        Op::Flux => all(Fate::Turns(a.element.or(a.harvest.and_then(crate::harvest::Harvest::turns_to)).unwrap_or("")), &o.removes),
        Op::Sacrifice => all(Fate::Goes, &one_of(pickable(item))),
        Op::Siphon => all(Fate::Lowered, &one_of(pickable(item))),
        Op::Catalyst => { let typed = CraftItem { catalyst: a.element, quality: 1, ..item.clone() }; all(Fate::Raised, &to_all((0..item.mods.len()).filter(|&i| !item.mods[i].unscalable && typed.by_catalyst(&item.mods[i]) > 0).collect())) }
        Op::Forgemark => all(Fate::Takes(a.mark.unwrap_or(Mark::Forge)), &to_all(markable(item, a))),
        _ => vec![],
    };
    if o.omens.iter().any(|x| x.lowest) { for f in &mut out { f.level = mod_level(&item.mods[f.at]) } }
    // A fractured one says so itself.
    if matches!(a.op, Op::Remove | Op::Swap | Op::Clear | Op::Reroll | Op::Values) && does(&o.omens) != Some(Does::Implicits) {
        out.extend(kept(item).iter().enumerate().filter(|(i, k)| **k && !item.mods[*i].fractured).map(|(at, _)| Fated { at, fate: Fate::Stays, chance: None, level: None }));
    }
    out
}

/// A side the press can add to, and how likely, where that is known.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lands { pub on: bool, pub chance: Option<f64> }
pub fn lands(item: &CraftItem, o: &Outcome) -> Sides<Lands> {
    let mut out = Sides::<Lands>::default();
    if !o.ok() { return out }
    let many = o.omens.iter().find_map(|x: &Omen| x.count).or(o.action.count).is_some_and(|n| n > 1);
    match o.action.op {
        Op::Add | Op::Swap | Op::Desecrate => for g in Gen::BOTH {
            let p: f64 = o.adds[g].iter().filter_map(|l| l.chance).sum();
            let can = if o.has_chances() { p > 0. } else { !o.adds[g].is_empty() };
            out[g] = Lands { on: can, chance: Some(p).filter(|p| can && !many && o.has_chances() && *p < 1. - 1e-9) };
        },
        // PoE 1's reforges the item.
        Op::Essence => if let Some(e) = o.forced.as_ref().filter(|e| e.emotion.is_some() || item.game == woke_core::Game::Poe2) {
            let on: Vec<Gen> = if e.emotion.is_some() { emotion_adds(item, e).iter().map(|a| a.side).collect() } else {
                let after = |gone: Option<usize>| { let rest: Vec<_> = item.mods.iter().enumerate().filter(|(i, _)| Some(*i) != gone).map(|m| m.1).collect(); essence_sides(rest.iter().copied(), limits_with(item, Rarity::Rare, rest.iter().copied()), e) };
                if o.removes.is_empty() { after(None) } else { o.removes.iter().flat_map(|r| after(Some(r.0))).collect() }
            };
            for g in on { out[g].on = true }
        },
        _ => {}
    }
    out
}
/// The card's marks say all this omen does.
pub fn shown(x: &Omen, a: &Action) -> bool { x.lowest || x.desecrated || (x.side.is_some() && a.op != Op::Reroll) }
