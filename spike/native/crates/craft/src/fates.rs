//! What the currency in hand would do to each modifier on the item, before the press: taken off and how likely,
//! kept, fractured, turned, raised or lowered; and the sides it adds to. From the same lists the press draws from.
use crate::catalysts::least;
use crate::actions::{Does, Omen, Op, does};
use crate::engine::{Outcome, emotion_adds, essence_sides, limits_with, markable};
use crate::item::{CraftItem, Mark, Rarity};
use crate::metamods::{kept, leaves};
use crate::pool::{Gen, Sides};
use crate::special::{SpecialData, cultivated, pickable, tier_down};
use crate::pool::ModPool;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /** Taken off. */ Goes,
    /** A bench modifier locks it. */ Stays,
    Fractures,
    /** Into another element's. */ Turns(&'static str),
    /** By a catalyst. */ Raised,
    /** A tier down, or its catalyst quality lost. */ Lowered,
    /** A click puts the Forgemark on it. */ Takes(Mark),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Fated { pub at: usize, pub fate: Fate, /** None: for sure. */ pub chance: Option<f64> }

/// A modifier's level, as an Omen of Whittling goes by. An unrevealed one counts as 1 (PoE 2 wiki, 0.5; open for 1.0).
pub fn mod_level(m: &crate::item::ItemMod) -> Option<i32> { if m.unrevealed { Some(1) } else { m.data.as_ref().map(|d| d.level) } }

/// All the item shows of a press.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shows { pub fates: Vec<Fated>, pub adding: Sides<Lands>, /** With an Omen of Whittling on: the level of each it could come to. */ pub levels: Vec<(usize, i32)> }
pub fn shows(item: &CraftItem, pool: &ModPool, special: Option<&SpecialData>, o: &Outcome) -> Shows {
    if !crate::bench::usable(item, &o.action, o) { return Shows::default() }
    let side = o.omens.iter().find_map(|x| x.side);
    let levels = if !o.omens.iter().any(|x| x.lowest) { vec![] } else {
        item.mods.iter().enumerate().filter(|(_, m)| !m.fractured && side.is_none_or(|g| g == m.side)).filter_map(|(at, m)| Some((at, mod_level(m)?))).collect()
    };
    Shows { fates: fates(item, pool, special, o), adding: lands(item, o), levels }
}
/// The same with one more omen on, as a click on it would have it. None when it is on already, or not for this.
pub fn with_omen(b: &crate::bench::Bench, name: &str) -> Option<Shows> {
    if !b.omens.iter().any(|(o, on)| o.name == name && !on) { return None }
    let (pick, all) = (b.pick.as_ref()?, crate::actions::omens(b.item.game));
    let on: Vec<String> = b.omens.iter().filter(|o| o.1).map(|o| o.0.name.to_owned()).collect();
    let on = crate::rail::toggled(&on, name, all);
    let pick = crate::bench::Pick { omens: all.iter().filter(|o| on.iter().any(|n| n == o.name)).cloned().collect(), ..pick.clone() };
    Some(shows(&b.item, &b.pool, None, &crate::bench::outcome_of(&b.item, &b.pool, &pick)))
}

pub fn fates(item: &CraftItem, pool: &ModPool, special: Option<&SpecialData>, o: &Outcome) -> Vec<Fated> {
    if !o.ok() { return vec![] }
    let a = &o.action;
    let sure = |p: f64| (p < 1. - 1e-9).then_some(p);
    let all = |fate, list: &[(usize, f64)]| list.iter().map(|&(at, p)| Fated { at, fate, chance: sure(p) }).collect::<Vec<_>>();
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
        Op::Siphon => {
            // One at its lowest stays as it is.
            all(Fate::Lowered, &one_of(pickable(item)).into_iter().filter(|x| tier_down(&item.mods[x.0], pool).is_some()).collect::<Vec<_>>())
        }
        Op::Cultivate => all(Fate::Goes, &cultivated(item, special)),
        Op::Catalyst => {
            // Another type's quality goes, and this one starts over.
            let was = if item.catalyst == a.element { item.quality } else { 0 };
            let typed = CraftItem { catalyst: a.element, quality: was + least(item), ..item.clone() };
            let by = |i: usize| typed.by_catalyst(&item.mods[i]) - item.by_catalyst(&item.mods[i]);
            let those = |up: bool| to_all((0..item.mods.len()).filter(|&i| !item.mods[i].unscalable && if up { by(i) > 0 } else { by(i) < 0 }).collect());
            [all(Fate::Raised, &those(true)), all(Fate::Lowered, &those(false))].concat()
        }
        Op::Forgemark => all(Fate::Takes(a.mark.unwrap_or(Mark::Forge)), &to_all(markable(item, a))),
        _ => vec![],
    };
    // A fractured one says so itself.
    if matches!(a.op, Op::Remove | Op::Swap | Op::Clear | Op::Reroll | Op::Values | Op::Flux) && does(&o.omens) != Some(Does::Implicits) {
        out.extend(kept(item).iter().enumerate().filter(|(i, k)| **k && !item.mods[*i].fractured).map(|(at, _)| Fated { at, fate: Fate::Stays, chance: None }));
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
        // Its side is the one of the mod it replaces; with room on both, either.
        Op::Desecrate if does(&o.omens) != Some(Does::Putrefy) => {
            let open = Gen::BOTH.into_iter().filter(|&g| !o.adds[g].is_empty()).count() as f64;
            let side = o.omens.iter().find_map(|x| x.side);
            for g in Gen::BOTH {
                let p = if o.removes.is_empty() { if o.adds[g].is_empty() { 0. } else { 1. / open } } else { o.removes.iter().filter(|r| side.unwrap_or(item.mods[r.0].side) == g).map(|r| r.1).sum() };
                out[g] = Lands { on: p > 0., chance: Some(p).filter(|p| *p > 0. && *p < 1. - 1e-9) };
            }
        }
        Op::Add | Op::Swap | Op::Desecrate => for g in Gen::BOTH {
            let p: f64 = o.adds[g].iter().filter_map(|l| l.chance).sum();
            let can = if o.has_chances() { p > 0. } else { !o.adds[g].is_empty() };
            out[g] = Lands { on: can, chance: Some(p).filter(|p| can && !many && o.has_chances() && *p < 1. - 1e-9) };
        },
        // PoE 1's reforges the item.
        Op::Essence => if let Some(e) = o.forced.as_ref().filter(|e| e.emotion.is_some() || item.game == woke_core::Game::Poe2) {
            // Which of an emotion's two comes isn't published.
            if e.emotion.is_some() { for a in emotion_adds(item, e) { out[a.side].on = true } } else {
                let after = |gone: Option<usize>| { let rest: Vec<_> = item.mods.iter().enumerate().filter(|(i, _)| Some(*i) != gone).map(|m| m.1).collect(); essence_sides(rest.iter().copied(), limits_with(item, Rarity::Rare, rest.iter().copied()), e) };
                let ways = if o.removes.is_empty() { vec![(after(None), 1.)] } else { o.removes.iter().map(|r| (after(Some(r.0)), r.1)).collect() };
                for g in Gen::BOTH {
                    let p: f64 = ways.iter().filter(|w| w.0.contains(&g)).map(|(on, p)| p / on.len() as f64).sum();
                    out[g] = Lands { on: p > 0., chance: Some(p).filter(|p| *p > 0. && *p < 1. - 1e-9) };
                }
            }
        },
        _ => {}
    }
    out
}
/// The card's marks say all this omen does.
pub fn shown(x: &Omen, o: &Outcome) -> bool { let a = &o.action; o.ok() && (a.op != Op::Essence || !o.removes.is_empty()) && (x.lowest || x.desecrated || (x.side.is_some() && a.op != Op::Reroll)) }
