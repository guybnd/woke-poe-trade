//! PoE 2: an item as if its empty sockets held iron runes. Players add a few before they sell, as the trade site counts
//! what runes give in its DPS and defences.
use super::runes::{RuneLine, classes_of, runes_for};
use super::Edits;
use crate::filters::pseudo::properties::own_numbers;
use crate::filters::stat_filters::Env;
use crate::filters::presets::VIRTUAL;
use crate::filters::types::*;
use crate::look::dps::{ADDS_LIGHTNING, weapon_dps};
use crate::tables::Tables;
use std::collections::HashMap;
use woke_core::GameData;
use woke_core::data::Namespace;
use woke_core::js;
use woke_core::parser::item::ParsedItem;
use woke_core::parser::meta::ItemCategory;
use woke_core::parser::q20::{self, PropStats, prop_parts};

const IRON: &str = "Greater Iron Rune";
/// More DPS than iron on a weapon with hardly any physical damage of its own.
const STORM: &str = "Greater Storm Rune";
const DEFENCES: &str = "#% increased Armour, Evasion and Energy Shield";
const PHYSICAL: &str = "#% increased Physical Damage";

/// The rune that raises this item's number most, and how many more of it fit.
#[derive(Debug, Clone, PartialEq)]
pub struct RunesIn {
    pub rune: String,
    pub icon: String,
    /// Its line on this item, with "#" for each number, and what one rune gives.
    line: &'static str,
    gives: Vec<f64>,
    pub most: u32,
}

/// What runes and soul cores add is raised by some items.
fn raised(item: &ParsedItem) -> f64 {
    const RAISES: [&str; 2] = ["#% increased effect of Socketed Runes", "#% increased effect of Socketed Augment Items"];
    item.stats_by_type.iter().filter(|c| RAISES.contains(&c.stat.ref_.as_str())).flat_map(|c| &c.sources).filter_map(|s| s.contributes).map(|r| r.value).sum()
}

fn rune(data: &GameData, item: &ParsedItem, name: &str, line: &'static str, most: u32) -> Option<RunesIn> {
    let classes = classes_of(data, item)?;
    let rune = data.items_by_ref(Namespace::Item, name)?.first()?.clone();
    let gives = rune.augment.iter().flatten().find(|a| a.string == line && a.categories.iter().any(|c| classes.contains(c)))?;
    let more = 1. + raised(item) / 100.;
    Some(RunesIn { rune: rune.name.clone(), icon: rune.icon.clone(), line, gives: gives.values.iter().map(|v| (v * more + 1e-9).floor()).collect(), most })
}

/// What could go in its empty sockets; `used` of them hold something. None: nothing that raises its DPS or defences.
pub fn offer(data: &GameData, item: &ParsedItem, used: u32) -> Option<RunesIn> {
    // Nobody can put a rune in a mirrored item or in one that is only a name.
    if !data.is_poe2() || item.raw_text == VIRTUAL || item.is_mirrored { return None }
    let most = item.rune_sockets?.checked_sub(used).filter(|n| *n > 0)?;
    let there = |x| js::truthy(x).is_some();
    if item.category.as_ref().is_some_and(ItemCategory::is_armour) {
        return rune(data, item, IRON, DEFENCES, most).filter(|_| there(item.armour_ar) || there(item.armour_ev) || there(item.armour_es));
    }
    // A wand's iron rune gives spell damage, which is no part of its DPS.
    let iron = rune(data, item, IRON, PHYSICAL, most)?;
    let storm = rune(data, item, STORM, ADDS_LIGHTNING, most).filter(|_| there(item.weapon_elemental));
    let dps = |r: &RunesIn| weapon_dps(data, &r.put_in(data, item, r.most)).map_or(0., |d| d.total.value);
    let own = weapon_dps(data, item).ok()?.total.value;
    [Some(iron), storm].into_iter().flatten().map(|r| (dps(&r), r)).filter(|r| r.0 > own).reduce(|a, b| if b.0 > a.0 { b } else { a }).map(|r| r.1)
}

impl RunesIn {
    /// The item with `n` of them in it, as far as its DPS, its defences and their lines go.
    pub fn put_in(&self, data: &GameData, item: &ParsedItem, n: u32) -> ParsedItem {
        let mut out = item.clone();
        if n == 0 { return out }
        let gives: Vec<f64> = self.gives.iter().map(|v| v * f64::from(n)).collect();
        // Quality goes on top of it all, so it's the same before and after.
        let raise = |total: Option<f64>, stats: &PropStats| {
            let own = prop_parts(data, stats, item).ok()?.incr.value;
            Some(js::truthy(total)? * (1. + (own + gives[0]) / 100.) / (1. + own / 100.))
        };
        match self.line {
            DEFENCES => for (label, total, stats) in [("Armour", &mut out.armour_ar, q20::ARMOUR), ("Evasion Rating", &mut out.armour_ev, q20::EVASION), ("Energy Shield", &mut out.armour_es, q20::ENERGY_SHIELD)] {
                let Some(now) = raise(*total, &stats) else { continue };
                *total = Some(now);
                // Its line says it as the copy does.
                let label = format!("{label}: ");
                out.raw_text = out.raw_text.split('\n').map(|l| if l.starts_with(&label) { format!("{label}{} (augmented)", (now + 1e-9).floor()) } else { l.into() }).collect::<Vec<_>>().join("\n");
            },
            PHYSICAL => if let Some(now) = raise(out.weapon_physical, &q20::PHYSICAL_DAMAGE) { out.weapon_physical = Some(now) },
            _ => out.weapon_elemental = Some(out.weapon_elemental.unwrap_or(0.) + gives.iter().sum::<f64>() / gives.len() as f64),
        }
        let mut each = gives.iter();
        let line = self.line.split('#').map(String::from).reduce(|a, b| format!("{a}{}{b}", each.next().copied().unwrap_or(0.))).unwrap_or_default();
        out.rune_mods.get_or_insert_default().push(line);
        out
    }
    /// The rows of its DPS and defences with `n` of them in it.
    pub fn numbers(&self, data: &GameData, tables: &Tables, item: &ParsedItem, n: u32, range: f64) -> Vec<StatFilter> {
        let with = self.put_in(data, item, n);
        let mut rows = own_numbers(&Env::new(data, tables, &with, 1), range).unwrap_or_default();
        rows.retain(raises);
        rows
    }
}

/// A row whose number these runes can raise.
pub fn raises(f: &StatFilter) -> bool {
    f.tag == FilterTag::Property && f.trade_id.first().is_some_and(|id| matches!(id.as_str(), "item.armour" | "item.evasion_rating" | "item.energy_shield" | "item.total_dps" | "item.physical_dps" | "item.elemental_dps"))
}

/// Numbers set by hand: as they were set, the item's own then, and what became of them. From there they go up and back
/// down, so that no step rounds a rounded one.
#[derive(Debug, Clone, Default)]
pub struct ByHand(HashMap<(&'static str, RowId, u8, bool), (f64, f64, f64)>);

/// The rows of every search go from the numbers `was` has to those of `now`. One set by hand goes up or down as much. And
/// so does what the other clicks would put back.
pub fn follow(presets: &mut Presets, edits: &mut Edits, by_hand: &mut ByHand, was: &[StatFilter], now: &[StatFilter]) {
    let of = |rows: &[StatFilter], f: &StatFilter| rows.iter().find(|r| r.trade_id == f.trade_id).and_then(|r| r.roll.clone());
    for p in &mut presets.presets {
        for f in p.stats.iter_mut().filter_map(|s| match s { FilterOrGroup::Row(f) if raises(f) => Some(f), _ => None }) {
            let (Some(from), Some(to)) = (of(was, f), of(now, f)) else { continue };
            let (preset, id) = (p.id, f.id);
            // `which`: the row's own, or one of those that are put back.
            let mut one = |which: u8, top: bool, v: Option<f64>| {
                let (from_end, to_end) = if top { (from.max, to.max) } else { (from.min, to.min) };
                let scaled = |set: f64, at: f64| if at == to.value { set } else { js::round(set * to.value / at) };
                let key = (preset, id, which, top);
                if let (Some(v), Some(k)) = (v, by_hand.0.get_mut(&key)) && k.2 == v { k.2 = scaled(k.0, k.1); return Some(k.2) }
                if v == from_end { return to_end }
                let (set, next) = (v?, scaled(v?, from.value));
                by_hand.0.insert(key, (set, from.value, next));
                Some(next)
            };
            let mut ends = |which, min: &mut Option<f64>, max: &mut Option<f64>| (*min, *max) = (one(which, false, *min), one(which, true, *max));
            if let Some(((min, max), _)) = edits.before_exclude.get_mut(&id) { ends(1, min, max) }
            let base = edits.base.get_mut(preset).into_iter().flat_map(|b| b.kept());
            let white = edits.white.get_mut(preset).into_iter().flat_map(|w| w.kept());
            // A row left out asks for nothing, there too.
            for (i, k) in base.chain(white).enumerate() { if let Some(m) = k.1.iter_mut().find(|m| m.0 == id && !f.not) { ends(2 + i as u8, &mut m.2, &mut m.3) } }
            let Some(r) = &mut f.roll else { continue };
            if !f.not { ends(0, &mut r.min, &mut r.max) }
            (r.value, r.default, r.bounds) = (to.value, to.default, to.bounds);
        }
    }
}

/// How many of its sockets hold something, by the lines runes gave it. `lines`: each line one can give on this gear.
/// None: it can't be told.
pub fn used(lines: &[RuneLine], item: &ParsedItem) -> Option<u32> {
    let said = item.rune_mods.as_deref().unwrap_or_default();
    let own = item.rune_sockets.unwrap_or(0);
    let more = 1. + raised(item) / 100.;
    let shape = |l: &str, more: f64| {
        let (words, numbers) = q20::numbers_out(l);
        let value = (!numbers.is_empty()).then(|| numbers.iter().map(|v| if more > 1. { (v * more + 1e-9).floor() } else { *v }).sum::<f64>() / numbers.len() as f64);
        (words.replace("+#", "#"), value)
    };
    let mut known: Vec<RuneLine> = vec![];
    for l in lines {
        let (stat_ref, value) = shape(&l.line, more);
        // The data has a few of them twice.
        if !known.iter().any(|k| k.rune == l.rune && k.stat_ref == stat_ref) { known.push(RuneLine { stat_ref, value, ..l.clone() }) }
    }
    let is_known = |l: &(String, Option<f64>)| known.iter().any(|k| k.stat_ref == l.0);
    let (mut on, mut named, mut at) = (vec![], 0, 0);
    while let Some(l) = said.get(at) {
        at += 1;
        if l.starts_with("Bonded: ") { continue }
        // These say their name instead of what they do.
        if l.starts_with("Forged by the ") { named += 1; continue }
        let one = shape(l, 1.);
        if is_known(&one) { on.push(one); continue }
        // One rune's line can be two of the item's.
        let two = said.get(at).map(|next| shape(&format!("{l}\n{next}"), 1.)).filter(is_known)?;
        on.push(two);
        at += 1;
    }
    let near = |sum: f64, v: f64| (sum - v).abs() < 0.01 || sum.trunc() == v;
    // One that gives a line nothing else does is told by that, and its other lines are then less.
    let mut left = on;
    let runes: Vec<&str> = known.iter().enumerate().filter(|(i, k)| !known[..*i].iter().any(|o| o.rune == k.rune)).map(|k| k.1.rune.as_str()).collect();
    for rune in runes {
        let gives: Vec<&RuneLine> = known.iter().filter(|k| k.rune == rune).collect();
        let at = |l: &RuneLine, left: &[(String, Option<f64>)]| left.iter().position(|o| o.0 == l.stat_ref);
        if gives.len() < 2 || !gives.iter().all(|l| at(l, &left).is_some()) { continue }
        let Some(own_line) = gives.iter().find(|l| !known.iter().any(|k| k.rune != rune && k.stat_ref == l.stat_ref)) else { continue };
        let said = at(own_line, &left).and_then(|i| left[i].1);
        let n = said.zip(own_line.value).and_then(|(v, one)| (1..=own).find(|n| near(one * f64::from(*n), v))).unwrap_or(1);
        named += n;
        for l in &gives {
            let Some(i) = at(l, &left) else { continue };
            let rest = left[i].1.zip(l.value).map(|(v, one)| v - one * f64::from(n)).filter(|r| *r >= 1.);
            if rest.is_some() { left[i].1 = rest } else { left.remove(i); }
        }
    }
    let mut by: Vec<(&str, u32)> = vec![];
    for ((line, value), from) in left.iter().zip(runes_for(&known, &left)) {
        let from = from?;
        let several = known.iter().filter(|l| l.rune == from.rune).count() > 1;
        let n = match value {
            None => 1,
            // One that gives a few lines is the same rune in each of them.
            Some(v) if several => (1..=own).find(|n| from.value.is_some_and(|one| near(one * f64::from(*n), *v))).unwrap_or(1),
            // The same line from a few kinds. Mostly they are all one kind; where two kinds fit, the one that takes more
            // sockets, so that none is filled which may be full.
            Some(v) => {
                let mut ones: Vec<f64> = known.iter().filter(|l| l.stat_ref == *line).filter_map(|l| l.value).collect();
                // An older patch's number is no sum of today's.
                let about = (v / ones.iter().copied().fold(1., f64::max)).ceil().max(1.) as u32;
                let alike = (1..=own).rev().find(|n| ones.iter().any(|one| near(one * f64::from(*n), *v)));
                let mut sums = vec![0.];
                let tidy = |v: &mut Vec<f64>| { v.sort_by(f64::total_cmp); v.dedup() };
                tidy(&mut ones);
                let mixed = (1..=own).filter(|_| {
                    sums = sums.iter().flat_map(|s| ones.iter().map(move |o| s + o)).collect();
                    tidy(&mut sums);
                    sums.iter().any(|s| near(*s, *v))
                }).last();
                alike.or(mixed).unwrap_or(about)
            }
        };
        let key = if several { &*from.rune } else { line };
        match by.iter_mut().find(|b| b.0 == key) { Some(b) => b.1 = b.1.max(n), None => by.push((key, n)) }
    }
    Some((named + by.iter().map(|b| b.1).sum::<u32>()).min(own))
}
