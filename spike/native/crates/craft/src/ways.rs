//! What brings a modifier with one use, on the item as it is: the currencies and crafts with their chance, and
//! the essence and the bench that always give one like it. No omens, and nothing of more than one step.
use crate::Str;
use crate::actions::{Action, Group, Op, actions, essence_action};
use crate::crafts;
use crate::engine::{Once, essence_outcome, once};
use crate::harvest::{Harvest, INFLUENCE};
use crate::item::CraftItem;
use crate::pool::{CraftMod, Gen, ModPool};
use crate::rail::places;
use crate::text::re;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub enum Chance { Always, Odds(f64), /** No weights are known. */ Unknown, /** Always one like it, of a lesser tier or its own range. */ Like }
#[derive(Clone, Debug)]
pub enum By { Action(Action), Essence(Str, Gen) }
#[derive(Clone, Debug)]
pub struct Way { pub by: By, pub name: String, /** What it gives, where that isn't the modifier asked for. */ pub gives: Option<Str>, pub chance: Chance }

/// "+(70-79) to maximum Life" is "+79"; none for one with more numbers.
pub fn up_to(text: &str) -> Option<String> {
    let all = re!(r"(\+?)\((-?[0-9.]+)-(-?[0-9.]+)\)(%?)");
    let mut found = all.captures_iter(text);
    let c = found.next()?;
    if found.next().is_some() { return None }
    Some(format!("{}{}{}", &c[1], &c[3], &c[4]))
}
/// Whether Harvest's has more to do with these than a Chaos Orb: its type is theirs.
fn about(h: Harvest, pool: &ModPool, want: &[Arc<CraftMod>], i: &CraftItem) -> bool {
    match h {
        Harvest::With(INFLUENCE) => want.iter().any(|m| m.influence),
        Harvest::With(t) | Harvest::Add(t) => want.iter().any(|m| pool.counts.is(m, t)),
        Harvest::Same(times) => { let on = pool.counts.on(&i.mods); want.iter().any(|m| pool.counts.share(m, on)) == (times > 1.) }
        Harvest::Turn(..) => true,
        Harvest::Influences => false,
    }
}
/// `want`: the tiers asked for, the best first. Those that always give it come first, then by their chance; those that always give one like it end the list.
pub fn ways(i: &CraftItem, pool: &ModPool, want: &[Arc<CraftMod>]) -> Vec<Way> {
    let Some(best) = want.first().filter(|_| i.gone.is_none()) else { return vec![] };
    // What the rail has for it: no bench for a jewel.
    let rail: Vec<&Action> = places(i, actions(i.game)).into_iter().flat_map(|p| p.all).collect();
    let is = |m: &CraftMod| want.iter().any(|w| std::ptr::eq(&**w, m));
    let mut out: Vec<Way> = rail.iter().filter(|a| a.harvest.is_none_or(|h| about(h, pool, want, i))).filter_map(|a| {
        let chance = match once(i, pool, a, &is)? { Once::Odds(p) => Chance::Odds(p), Once::Unknown => Chance::Unknown };
        let name = if a.harvest.is_some() { format!("Harvest: {}", a.name) } else if a.group == Group::Craft { format!("Crafting bench: {}", a.name) } else { a.name.to_string() };
        Some(Way { by: By::Action((*a).clone()), name, gives: None, chance })
    }).collect();
    let mut fixed = |by: By, name: String, text: &Str| { let own = want.iter().any(|m| m.text == *text); out.push(Way { by, name, gives: (!own).then(|| text.clone()), chance: if own { Chance::Always } else { Chance::Like } }) };
    let takes = |e: &&crate::pool::Essence| e.emotion.is_none() && e.words == best.words && e.sides.contains(&best.side) && essence_outcome(i, pool, e, &essence_action(e, i.game), &[]).ok();
    // The one that gives just this, else the best it takes.
    let essences: Vec<_> = pool.essences.iter().filter(takes).collect();
    if let Some(e) = essences.iter().find(|e| want.len() == 1 && e.text == best.text).or(essences.iter().max_by_key(|e| e.level)) { fixed(By::Essence(e.essence.clone(), e.side), e.essence.to_string(), &e.text) }
    if let Some(m) = pool.bench.iter().filter(|m| m.side == best.side && m.words == best.words && crafts::refusal(i, m).is_none()).min_by_key(|m| m.tier)
        && let Some(a) = rail.iter().find(|a| a.op == Op::Bench) { fixed(By::Action((*a).clone()), "Crafting bench".into(), &m.text) }
    let place = |c: &Chance| match c { Chance::Always => (0, 0.), Chance::Odds(p) => (1, -p), Chance::Unknown => (2, 0.), Chance::Like => (3, 0.) };
    out.sort_by(|a, b| { let (a, b) = (place(&a.chance), place(&b.chance)); a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)) });
    out
}
