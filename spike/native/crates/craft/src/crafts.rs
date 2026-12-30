//! PoE 1's crafting bench: a modifier you pick, crafted. One an item, three with "Can have up to 3 Crafted
//! Modifiers" (itself one of them). Not said anywhere, so an estimate: a Normal item becomes Magic by it.
use crate::item::{CraftItem, ItemMod, Rarity};
use crate::pool::{CraftMod, Gen, ModPool, same};
use crate::engine::{limits, lines_of, used};
use crate::rows::{Lock, ModRow, State, TierRow, group_note, range_text, rival, shown};
use crate::sim::{Step, mod_text, rolled_mod};
use crate::{Random, Str};
use std::sync::Arc;

const MANY: &str = "Can have up to 3 Crafted Modifiers";
/// How many crafted ones it has, and how many it can.
pub fn crafted(i: &CraftItem) -> (usize, usize) { (i.mods.iter().filter(|m| m.crafted).count(), if i.mods.iter().any(|m| m.lines.iter().any(|l| l == MANY)) { 3 } else { 1 }) }
fn becomes(i: &CraftItem) -> Rarity { if i.rarity == Rarity::Normal { Rarity::Magic } else { i.rarity } }
/// Why the bench can't put it on the item, and the mark for that.
pub fn refusal(i: &CraftItem, m: &CraftMod) -> Option<(String, Lock)> {
    if i.finished() { return Some(("The item is corrupted".into(), Lock::Other)) }
    if i.mirrored { return Some(("The item is mirrored".into(), Lock::Other)) }
    if i.rarity == Rarity::Unique { return Some(("Not on a unique".into(), Lock::Other)) }
    if let Some(by) = rival(i, m.families()) { return Some((group_note(by), Lock::Group)) }
    let (has, most) = crafted(i);
    if has >= most { return Some((if most == 1 { format!("Has a crafted modifier already: remove it first, or craft “{MANY}” before the others") } else { "Has 3 crafted modifiers already".into() }, Lock::Other)) }
    (limits(i, becomes(i))[m.side] <= used(&i.mods)[m.side]).then(|| (format!("No free {} slot", m.side.word()), Lock::Other))
}
/// It on the item, for what it costs.
pub fn step(i: &CraftItem, m: &Arc<CraftMod>, rnd: Random) -> Step {
    let new = ItemMod { crafted: true, ..rolled_mod(m, rnd) };
    let note = format!("Crafted {}", mod_text(&new));
    let mut item = CraftItem { rarity: becomes(i), ..i.clone() };
    item.mods.push(new);
    Step { item: item.into(), label: "Bench".into(), note, odds: "Always".into(), used: m.cost.first().map(|c| c.1.clone()), uses: vec![], cost: m.cost.clone(), roll: None }
}
/// What the bench has for one side.
pub fn rows(i: &CraftItem, pool: &ModPool, side: Gen) -> Vec<ModRow> {
    std::mem::take(&mut lines_of(pool.bench.iter().map(|m| (m, None)))[side]).into_iter().map(|l| {
        let on = i.mods.iter().position(|m| m.crafted && l.has(m));
        let why = if on.is_some() { None } else { refusal(i, &l.tiers[0].0) };
        let text = on.map_or_else(|| range_text(l.tiers.iter().map(|t| &*t.0)), |at| shown(&i.mods[at]));
        let mut row = ModRow::new(format!("{}|bench|{}|{}", side.word(), l.family, l.words), side, if on.is_some() { State::On } else if why.is_some() { State::Blocked } else { State::Can }, text);
        row.tiers = l.tiers.iter().map(|t| TierRow { chance: None, too_high: false, on_item: on.is_some_and(|at| same(&i.mods[at], &t.0)), below_grade: false, data: t.0.clone() }).collect();
        row.on = on;
        if let Some((why, lock)) = why { row.why = why; row.lock = Some(lock) }
        row
    }).collect()
}
/// The bench's modifier in a copy: its rank there isn't the data's tier.
pub fn find(pool: &ModPool, side: Gen, lines: &[String]) -> Option<Arc<CraftMod>> { pool.worded(pool.bench.iter(), side, lines) }
pub type Cost = Vec<(i32, Str)>;
