//! PoE 2: an item as if its sockets held iron runes, the empty ones or all of them. Players add a few before they sell, as
//! the trade site counts what runes give in its DPS and defences.
use super::runes::{RuneLine, classes_of, runes_for};
use super::Edits;
use crate::filters::pseudo::properties::own_numbers;
use crate::filters::stat_filters::Env;
use crate::filters::poe2::{bound_runes, most_rune_sockets, rune_ids, takes_rune_sockets};
use crate::filters::presets::VIRTUAL;
use crate::filters::types::*;
use crate::look::dps::{ADDS_COLD, ADDS_FIRE, ADDS_LIGHTNING, weapon_dps};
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
const RUNIC_WARD: PropStats = PropStats { flat: &["+# to maximum Runic Ward"], incr: &["#% increased Runic Ward"] };
const PHYSICAL: &str = "#% increased Physical Damage";

/// The rune that raises this item's number most, and how many of it make sense.
#[derive(Debug, Clone, PartialEq)]
pub struct RunesIn {
    pub rune: String,
    pub icon: String,
    /// Its line on this item, with "#" for each number, and what one rune gives.
    line: &'static str,
    gives: Vec<f64>,
    /// The sockets it counts with: its own, or as many as the search asks for.
    pub sockets: u32,
    own: u32,
    /// So many of those are empty, as far as can be told. More of them go in place of what is in the others.
    pub empty: u32,
    /// Sockets whose rune never leaves them, and the lines of those.
    pub bound: u32,
    stays: Vec<String>,
    /// How many of them can be in it, each more than the one before. The last can be all its sockets, with what is in them taken out.
    pub steps: Vec<u32>,
}

/// What runes and soul cores add is raised by some items.
fn raised(item: &ParsedItem) -> f64 {
    const RAISES: [&str; 2] = ["#% increased effect of Socketed Runes", "#% increased effect of Socketed Augment Items"];
    item.stats_by_type.iter().filter(|c| RAISES.contains(&c.stat.ref_.as_str())).flat_map(|c| &c.sources).filter_map(|s| s.contributes).map(|r| r.value).sum()
}

/// What its sockets have room for.
struct Room { sockets: u32, own: u32, empty: u32, free: u32, bound: u32, stays: Vec<String> }

fn rune(data: &GameData, item: &ParsedItem, name: &str, line: &'static str, room: &Room) -> Option<RunesIn> {
    let classes = classes_of(data, item)?;
    let rune = data.items_by_ref(Namespace::Item, name)?.first()?.clone();
    let gives = rune.augment.iter().flatten().find(|a| a.string == line && a.categories.iter().any(|c| classes.contains(c)))?;
    let more = 1. + raised(item) / 100.;
    let gives = gives.values.iter().map(|v| (v * more + 1e-9).floor()).collect();
    let mut out = RunesIn { rune: rune.name.clone(), icon: rune.icon.clone(), line, gives, sockets: room.sockets, own: room.own, empty: room.empty, bound: room.bound, stays: room.stays.clone(), steps: vec![] };
    let mut best = worth(data, item);
    for n in (1..=room.empty).chain((room.free > room.empty).then_some(room.free)) {
        let with = worth(data, &out.put_in(data, item, n));
        // Less than one more isn't seen.
        if with.floor() > best.floor() { out.steps.push(n); best = with }
    }
    (!out.steps.is_empty()).then_some(out)
}
/// Its DPS, or all its defences.
fn worth(data: &GameData, item: &ParsedItem) -> f64 {
    if item.category.as_ref().is_some_and(ItemCategory::is_armour) {
        let at_20 = |total: Option<f64>, stats: &PropStats| js::truthy(total).and_then(|t| q20::prop_at_20_quality(data, t, stats, None, item).ok()).map_or(0., |p| p.roll.value);
        return at_20(item.armour_ar, &q20::ARMOUR) + at_20(item.armour_ev, &q20::EVASION) + at_20(item.armour_es, &q20::ENERGY_SHIELD);
    }
    weapon_dps(data, item).map_or(0., |d| d.total.value)
}

/// What could go in its sockets; `used` of them hold something, None where that can't be told. None: nothing raises its
/// DPS or defences. `asked`: the search is for one with so many sockets, as the trade site counts them. It is then
/// priced as if it had them, up to what the game gives one like it.
pub fn offer(data: &GameData, tables: &Tables, item: &ParsedItem, used: Option<u32>, asked: u32) -> Option<RunesIn> {
    // Nobody can put a rune in a mirrored item or in one that is only a name.
    if !data.is_poe2() || item.raw_text == VIRTUAL || item.is_mirrored { return None }
    let own = item.rune_sockets.unwrap_or(0);
    if own == 0 && !takes_rune_sockets(item) { return None }
    let (bound, stays) = bound_runes(data, tables, item);
    // The site doesn't count a socket whose rune never leaves it.
    let sockets = own.max(asked.saturating_add(bound).min(most_rune_sockets(item)));
    let free = sockets.checked_sub(bound).filter(|n| *n > 0)?;
    let room = Room { sockets, own, empty: sockets - own + used.map_or(0, |u| own.saturating_sub(u.max(bound))), free, bound, stays };
    let there = |x| js::truthy(x).is_some();
    if item.category.as_ref().is_some_and(ItemCategory::is_armour) {
        return rune(data, item, IRON, DEFENCES, &room).filter(|_| there(item.armour_ar) || there(item.armour_ev) || there(item.armour_es));
    }
    // A wand's iron rune gives spell damage, which is no part of its DPS.
    if !classes_of(data, item)?.iter().any(|c| data.items_by_ref(Namespace::Item, IRON).is_some_and(|i| i.iter().flat_map(|i| i.augment.iter().flatten()).any(|a| a.string == PHYSICAL && a.categories.contains(c)))) { return None }
    let storm = rune(data, item, STORM, ADDS_LIGHTNING, &room).filter(|_| there(item.weapon_elemental));
    let dps = |r: &RunesIn| worth(data, &r.put_in(data, item, r.most()));
    [rune(data, item, IRON, PHYSICAL, &room), storm].into_iter().flatten().map(|r| (dps(&r), r)).reduce(|a, b| if b.0 > a.0 { b } else { a }).map(|r| r.1)
}

impl RunesIn {
    pub fn most(&self) -> u32 { self.steps.last().copied().unwrap_or(0) }
    /// So many of them don't fit beside what is in its sockets: that is taken out.
    pub fn replaces(&self, n: u32) -> bool { n > self.empty }
    /// So many sockets hold something other than these with `n` of them in it.
    pub fn held(&self, n: u32) -> u32 { if self.replaces(n) { self.bound } else { self.sockets - self.empty } }
    /// It has too few sockets for `n` of them: how many that takes.
    pub fn more_sockets(&self, n: u32) -> Option<u32> { Some(self.held(n) + n).filter(|s| *s > self.own) }
    /// One step up or down from `n`, or `n` at the ends.
    pub fn step(&self, n: u32, up: bool) -> u32 {
        let next = if up { self.steps.iter().copied().find(|s| *s > n) } else { self.steps.iter().rev().copied().find(|s| *s < n).or(Some(0)) };
        next.unwrap_or(n)
    }
    /// The nearest to `n` that can be.
    pub fn fits(&self, n: u32) -> u32 { if n == 0 { 0 } else { self.steps.iter().rev().copied().find(|s| *s <= n).unwrap_or(0) } }
    /// This row is of a rune that is taken out with `n` of them in it.
    pub fn takes_out(&self, data: &GameData, f: &StatFilter, n: u32) -> bool {
        f.origin == Some(Origin::Rune) && self.replaces(n) && !self.stays.iter().any(|l| rune_ids(data, l).iter().any(|id| f.trade_id.contains(id)))
    }
    /// The item with `n` of them in it, as far as its DPS, its defences and their lines go.
    pub fn put_in(&self, data: &GameData, item: &ParsedItem, n: u32) -> ParsedItem {
        let mut out = item.clone();
        if n == 0 { return out }
        let gives: Vec<f64> = self.gives.iter().map(|v| v * f64::from(n)).collect();
        let mut each = gives.iter();
        let line = self.line.split('#').map(String::from).reduce(|a, b| format!("{a}{}{b}", each.next().copied().unwrap_or(0.))).unwrap_or_default();
        let lines = out.rune_mods.get_or_insert_default();
        if self.replaces(n) { lines.retain(|l| self.stays.contains(l)) }
        lines.push(line);

        // (base + flat) * increased, and quality on top of it all: that is the same before and after.
        let with = out.clone();
        let moved = |total: Option<f64>, stats: &PropStats, quality: f64| {
            let (was, now) = (prop_parts(data, stats, item).ok()?, prop_parts(data, stats, &with).ok()?);
            let (was, now) = ((was.flat.value, was.incr.value), (now.flat.value, now.incr.value));
            if was == now { return total }
            let (q, up) = (1. + quality / 100., |incr: f64| 1. + incr / 100.);
            let to = (total.unwrap_or(0.) / q / up(was.1) - was.0 + now.0) * up(now.1) * q;
            // Nothing of it was the item's own.
            (to >= 0.5).then_some(to)
        };
        let quality = q20::prop_quality(item);
        for (label, total, stats) in [("Armour", &mut out.armour_ar, q20::ARMOUR), ("Evasion Rating", &mut out.armour_ev, q20::EVASION), ("Energy Shield", &mut out.armour_es, q20::ENERGY_SHIELD), ("Runic Ward", &mut out.armour_ward, RUNIC_WARD)] {
            if js::truthy(*total).is_none() { continue }
            let now = moved(*total, &stats, quality);
            if now == *total { continue }
            *total = now;
            // Its line says it as the copy does.
            let label = format!("{label}: ");
            out.raw_text = out.raw_text.split('\n').filter(|l| now.is_some() || !l.starts_with(&label)).map(|l| match now { Some(v) if l.starts_with(&label) => format!("{label}{} (augmented)", (v + 1e-9).floor()), _ => l.into() }).collect::<Vec<_>>().join("\n");
        }
        if js::truthy(out.weapon_physical).is_some() { out.weapon_physical = moved(out.weapon_physical, &q20::PHYSICAL_DAMAGE, quality) }
        out.weapon_elemental = moved(out.weapon_elemental, &PropStats { flat: &[ADDS_FIRE, ADDS_COLD, ADDS_LIGHTNING], incr: &[] }, 0.);
        if js::truthy(item.weapon_elemental).is_some() && out.weapon_elemental.is_none() {
            out.raw_text = out.raw_text.split('\n').filter(|l| !["Fire", "Cold", "Lightning", "Elemental"].iter().any(|e| l.strip_prefix(e).is_some_and(|r| r.starts_with(" Damage: ")))).collect::<Vec<_>>().join("\n");
        }
        if js::truthy(out.armour_block).is_some() {
            let now = moved(out.armour_block, &PropStats { flat: &["#% to Block chance"], incr: &["#% increased Block chance"] }, 0.).map(js::round);
            if now != item.armour_block && let Some(v) = now {
                out.armour_block = now;
                out.raw_text = out.raw_text.split('\n').map(|l| if l.starts_with("Block chance: ") { format!("Block chance: {v}% (augmented)") } else { l.into() }).collect::<Vec<_>>().join("\n");
            }
        }
        if js::truthy(out.weapon_as).is_some() {
            let now = moved(out.weapon_as, &PropStats { flat: &[], incr: &["#% increased Attack Speed"] }, 0.);
            if now != out.weapon_as && let Some(v) = now {
                out.weapon_as = now;
                out.raw_text = out.raw_text.split('\n').map(|l| if l.starts_with("Attacks per Second: ") { format!("Attacks per Second: {v:.2}") } else { l.into() }).collect::<Vec<_>>().join("\n");
            }
        }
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

/// The number of `f` among these: an item of one kind of damage has no total of its own.
pub fn same_number<'a>(rows: &'a [StatFilter], f: &StatFilter) -> Option<&'a StatFilter> {
    let id = |r: &StatFilter| r.trade_id.first().cloned().unwrap_or_default();
    rows.iter().find(|r| r.trade_id == f.trade_id).or_else(|| (id(f) == "item.total_dps").then(|| rows.iter().find(|r| matches!(id(r).as_str(), "item.physical_dps" | "item.elemental_dps")))?)
}

/// A row whose number goes by what is in the sockets.
pub fn raises(f: &StatFilter) -> bool {
    f.tag == FilterTag::Property && f.trade_id.first().is_some_and(|id| matches!(id.as_str(), "item.armour" | "item.evasion_rating" | "item.energy_shield" | "item.ward" | "item.block" | "item.aps" | "item.total_dps" | "item.physical_dps" | "item.elemental_dps"))
}

/// Set as, the item's number then, what became of it, and the item's number it became that for.
type Typed = (f64, f64, f64, f64);
/// Where a row stands: in the search itself (0), or among what another click puts back.
type Place = (&'static str, RowId, u8);
/// Numbers set by hand. From what they were set as they go up and back down, so that no step rounds a rounded one.
#[derive(Debug, Clone, Default)]
pub struct ByHand(HashMap<(Place, bool), Typed>);

/// The rows of every search go from the numbers `was` has to those of `now`. One set by hand goes up or down as much. And
/// so does what the other clicks would put back. `gone`: a row the item has nothing for now.
pub fn follow(presets: &mut Presets, edits: &mut Edits, by_hand: &mut ByHand, was: &[StatFilter], now: &[StatFilter], gone: impl Fn(&StatFilter) -> bool) {
    for p in &mut presets.presets {
        for f in p.stats.iter_mut().filter_map(|s| match s { FilterOrGroup::Row(f) => Some(f), _ => None }) {
            if !raises(f) { f.out = gone(f); continue }
            let (preset, id) = (p.id, f.id);
            let to = same_number(now, f).and_then(|r| r.roll.clone());
            f.out = to.is_none();
            // One that comes back has the numbers it went with.
            let Some((from, to)) = same_number(was, f).and_then(|r| r.roll.clone()).zip(to) else { continue };
            let numbers = &mut by_hand.0;
            let places = if to.dp { 100. } else { 1. };
            let mut one = |which: u8, top: bool, v: Option<f64>| {
                let (from_end, to_end) = if top { (from.max, to.max) } else { (from.min, to.min) };
                let scaled = |set: f64, at: f64| if at == to.value { set } else { js::round(set * to.value / at * places) / places };
                let key = ((preset, id, which), top);
                // The same number typed again with other runes in is a new one.
                if let (Some(v), Some(k)) = (v, numbers.get(&key).copied()) && k.2 == v && k.3 == from.value { let next = scaled(k.0, k.1); numbers.insert(key, (k.0, k.1, next, to.value)); return Some(next) }
                if v == from_end { return to_end }
                let (set, next) = (v?, scaled(v?, from.value));
                numbers.insert(key, (set, from.value, next, to.value));
                Some(next)
            };
            let mut ends = |which, min: &mut Option<f64>, max: &mut Option<f64>| (*min, *max) = (one(which, false, *min), one(which, true, *max));
            if let Some(((min, max), _)) = edits.before_exclude.get_mut(&id) { ends(1, min, max) }
            // A row left out asks for nothing, there too.
            if f.not { says(f, &to); continue }
            let base = edits.base.get_mut(preset).into_iter().flat_map(|b| b.kept());
            let white = edits.white.get_mut(preset).into_iter().flat_map(|w| w.kept());
            for (i, k) in base.chain(white).enumerate() { if let Some(m) = k.1.iter_mut().find(|m| m.0 == id) { ends(2 + i as u8, &mut m.2, &mut m.3) } }
            if let Some(r) = &mut f.roll { ends(0, &mut r.min, &mut r.max) }
            says(f, &to);
        }
    }
}
/// What the row says the item has.
fn says(f: &mut StatFilter, to: &RowRoll) {
    if let Some(r) = &mut f.roll { (r.value, r.default, r.bounds) = (to.value, to.default, to.bounds) }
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
