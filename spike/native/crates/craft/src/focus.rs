//! Which parts of the window the held currency touches: those light up and unfold,
//! and while it's held the rest fade.
use crate::Str;
use crate::actions::{Action, Omen, Op};
use crate::corrupting::corrupts;
use crate::engine::Outcome;
use crate::item::{CraftItem, Mark};
use crate::pool::{Essence, Gen};
use crate::rows::State;

/// A part of the window that folds.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Implicits, Essences, Emotions,
    /** Everything of one side. */ Side(Gen),
    /** Its list of mods. */ List(Gen),
    /** Those of its list in one state. */ Mods(Gen, State),
    /** Those only its full side keeps off. */ Full(Gen),
    Bones(Gen),
    /** What the crafting bench has. */ Bench(Gen),
    /** The mods a rune unlocks. */ Pool(Gen, Str),
    Blood,
    /** The runes under the two boxes. */ Sockets, Steps,
    /** Runes that only change what the item can roll. */ CraftRunes,
}
impl Part {
    /// The extra sources start folded.
    pub fn starts_shut(&self) -> bool { matches!(self, Part::Blood | Part::Bones(_) | Part::Bench(_) | Part::Pool(..) | Part::Sockets | Part::Steps | Part::CraftRunes) }
    /// The folds to open so this one shows: its own, its side's list and its side.
    pub fn over(&self) -> Vec<Part> {
        match self {
            &Part::Mods(g, _) | &Part::Full(g) => vec![self.clone(), Part::List(g), Part::Side(g)],
            &Part::List(g) | &Part::Bones(g) | &Part::Bench(g) => vec![self.clone(), Part::Side(g)],
            Part::Blood => vec![Part::Blood, Part::Side(Gen::Suffix)],
            _ => vec![self.clone()],
        }
    }
    /// Whether it is lit: itself, or for a side's list any of its states.
    pub fn is_in(&self, lit: &[Part]) -> bool { lit.contains(self) || matches!(self, Part::List(g) if lit.iter().any(|p| matches!(p, Part::Mods(s, _) | Part::Full(s) if s == g))) }
}

/// What the picked currency touches.
pub fn lit_by(a: &Action, essence: Option<&Essence>, o: Option<&Outcome>) -> Vec<Part> {
    let both = |part: fn(Gen) -> Part| Gen::BOTH.map(part).to_vec();
    if let Some(e) = essence { return vec![if e.emotion.is_some() { Part::Emotions } else { Part::Essences }] }
    if corrupts(a.op) { return vec![Part::Implicits] }
    let on = both(|g| Part::Mods(g, State::On));
    match (a.op, a.mark) {
        (Op::Desecrate, _) => both(Part::Bones),
        (Op::Bench, _) => both(Part::Bench),
        // A forge mark lights what it can become; an Upgrading or Blood mark, the mods it can go on.
        (Op::Forgemark, Some(Mark::Blood)) => [vec![Part::Blood], on].concat(),
        (Op::Values, _) | (Op::Forgemark, Some(Mark::Upgrade)) => on,
        _ if o.is_some_and(Outcome::has_chances) => both(|g| Part::Mods(g, State::Can)),
        _ => vec![],
    }
}
/// Whether the boxes list only the held currency's own mods: a Bloodvial's, and a bone's once an
/// omen names its lord, or the crafting bench's. A plain bone and the Forgemarks show every mod.
pub fn own_list(a: &Action, omens: &[Omen]) -> bool { a.op == Op::Bench || a.mark == Some(Mark::Blood) || (a.op == Op::Desecrate && omens.iter().any(|o| o.lord.is_some())) }

/// Held, the parts it can touch: what it rolls, the item's own mods when it may take some off, and
/// what lights up. `lands`: it can add to that side. None: nothing to narrow to.
pub fn focus_of(item: &CraftItem, o: &Outcome, lit: &[Part], lands: impl Fn(Gen) -> bool) -> Option<Vec<Part>> {
    let own = own_list(&o.action, &o.omens);
    // It can't go on now: nothing fades, but a list of its own still stands alone.
    if !o.ok() { return own.then(|| lit.to_vec()) }
    let mut out: Vec<Part> = vec![];
    let mut add = |p: Part| if !out.contains(&p) { out.push(p) };
    for p in lit { if !matches!(p, Part::Bones(g) if !lands(*g)) { add(p.clone()) } }
    let op = o.action.op;
    // The Well shows the item's own mods too, unless an omen names a lord; a full side makes room.
    if op == Op::Desecrate && !own { for g in Gen::BOTH { if lands(g) { add(Part::Mods(g, State::Can)); add(Part::Full(g)) } } }
    // A Forgemark goes on one of the item's mods; a Vaal Orb can reroll them, an Orb of Sacrifice takes one.
    if o.action.mark == Some(Mark::Forge) || matches!(op, Op::Corrupt | Op::Sacrifice | Op::Siphon | Op::Volatile) { for g in Gen::BOTH { add(Part::Mods(g, State::On)) } }
    if op == Op::Corrupt { for g in Gen::BOTH { add(Part::Mods(g, State::Can)) } }
    for g in Gen::BOTH {
        if o.has_chances() && lands(g) { add(Part::Mods(g, State::Can)) }
        if o.removes.iter().any(|r| item.mods[r.0].side == g) { add(Part::Mods(g, State::On)) }
    }
    (!out.is_empty()).then_some(out)
}
