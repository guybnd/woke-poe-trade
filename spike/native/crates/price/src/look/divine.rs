//! What a Divine Orb could still do for a number worked out from several mods: DPS, armour, evasion, energy shield, ward.
//! How good its rolls are, what each mod would add as a high roll, and how far 30% quality takes it.
use super::dps::{ADDS_CHAOS, ADDS_COLD, ADDS_FIRE, ADDS_LIGHTNING};
use super::text::{self, LineRanges};
use crate::filters::types::Range;
use woke_core::GameData;
use woke_core::js;
use woke_core::parser::item::ParsedItem;
use woke_core::parser::modifiers::{ModifierType as T, StatRoll, StatSource};
use woke_core::parser::q20::{self, PropStats, has_ref, prop_parts, prop_quality, trade_max_quality};

/// The quality the card tells of.
pub const HIGH_QUALITY: f64 = 30.;

#[derive(Debug, Clone, PartialEq)]
pub struct Divine {
    /// At 20% quality, as the search counts it, and whole as its line and its bar have them.
    pub now: f64,
    pub least: f64,
    pub most: f64,
    /// How far up that it got: 0 for the worst roll there is, 100 for a perfect one.
    pub percent: f64,
    /// Why no orb can be used on it: "Sanctified".
    pub stuck: Option<&'static str>,
    /// Each mod that rolls, and what it would add as a high roll. The most first.
    pub mods: Vec<(String, f64)>,
    /// At 30% quality: with these rolls, and with a perfect roll.
    pub quality: Option<[f64; 2]>,
    /// A PoE 1 armour's own roll, which only a Sacred Orb changes.
    pub base: Option<Base>,
    /// The item has less than the 20% the numbers are at.
    pub below_20: bool,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Base { pub now: f64, pub least: f64, pub most: f64, /** What its best roll would add. */ pub adds: f64 }

fn percent(now: f64, least: f64, most: f64) -> f64 { ((now - least) / (most - least) * 100.).clamp(0., 100.).round() + 0. }
impl Divine {
    pub fn worth_it(&self) -> bool { self.stuck.is_none() && self.percent < 50. }
}
impl Base { pub fn percent(&self) -> f64 { percent(self.now, self.least, self.most) } }

/// One number of the item: (base + flat) * increased, and quality on top.
struct Term { base: f64, flat: f64, incr: f64, quality: bool }
/// The mods of one stat that a Divine Orb rolls again, as one line.
struct Rolled { term: usize, flat: bool, ref_: String, roll: StatRoll, sources: Vec<StatSource> }
#[derive(Default)]
struct Sum { terms: Vec<Term>, /** Attacks per second: the last term, times the others. */ speed: bool, rolled: Vec<Rolled> }

impl Sum {
    fn add(&mut self, data: &GameData, item: &ParsedItem, total: f64, stats: &PropStats, quality: bool) -> Option<()> {
        let parts = prop_parts(data, stats, item).ok()?;
        let own = if quality { prop_quality(item) } else { 0. };
        let base = total / (1. + own / 100.) / (1. + parts.incr.value / 100.) - parts.flat.value;
        if !base.is_finite() { return None }
        let (mut flat, mut incr, term) = (parts.flat.value, parts.incr.value, self.terms.len());
        for s in parts.sources {
            let Some(roll) = s.contributes.filter(|_| rolls_again(data, &s)) else { continue };
            let is_flat = has_ref(data, stats.flat, &s.stat.stat.ref_);
            *(if is_flat { &mut flat } else { &mut incr }) -= roll.value;
            match self.rolled.iter_mut().find(|r| r.term == term && r.ref_ == s.stat.stat.ref_) {
                Some(r) => {
                    r.roll = StatRoll { value: r.roll.value + roll.value, min: r.roll.min + roll.min, max: r.roll.max + roll.max };
                    r.sources.push(s);
                }
                None => self.rolled.push(Rolled { term, flat: is_flat, ref_: s.stat.stat.ref_.clone(), roll, sources: vec![s] }),
            }
        }
        self.terms.push(Term { base, flat, incr, quality });
        Some(())
    }
    /// What it comes to with each stat at what `at` says. `base`: in place of the first term's own.
    fn total(&self, quality: f64, base: Option<f64>, at: impl Fn(usize, &StatRoll) -> f64) -> f64 {
        let mut each = self.terms.iter().enumerate().map(|(i, t)| {
            let of = |flat: bool| self.rolled.iter().enumerate().filter(|(_, r)| r.term == i && r.flat == flat).map(|(k, r)| at(k, &r.roll)).sum::<f64>();
            let base = base.filter(|_| i == 0).unwrap_or(t.base);
            (base + t.flat + of(true)) * (1. + (t.incr + of(false)) / 100.) * if t.quality { 1. + quality / 100. } else { 1. }
        }).collect::<Vec<_>>();
        let speed = if self.speed { each.pop().unwrap_or(0.) } else { 1. };
        each.iter().sum::<f64>() * speed
    }
}

/// A fractured mod is locked. PoE 1 has the Blessed Orb for implicits, in PoE 2 the Divine Orb rolls them too.
fn rolls_again(data: &GameData, s: &StatSource) -> bool {
    match s.modifier.info.kind { T::Explicit | T::Crafted => true, T::Implicit => data.is_poe2(), _ => false }
}

/// The range of a line that adds up several mods: "221(193-229)% increased Physical Damage".
pub fn summed_range(sources: &[StatSource]) -> Option<LineRanges> {
    let mut sum: Option<Vec<Range>> = None;
    for s in sources {
        let roll = s.stat.roll.as_ref()?;
        // Scaled by something: the copy has it as it was rolled.
        if s.contributes?.value != roll.value || s.stat.translation.negate == Some(true) { return None }
        let own: Vec<Range> = roll.ranges.as_ref()?.iter().map(|r| Range { min: r.min, max: r.max }).collect();
        sum = Some(match sum {
            None => own,
            Some(was) if was.len() == own.len() => was.iter().zip(own).map(|(a, b)| Range { min: a.min + b.min, max: a.max + b.max }).collect(),
            _ => return None,
        });
    }
    Some(LineRanges { ranges: sum?.into_iter().map(|r| (r.min != r.max).then_some(r)).collect(), top: false })
}
fn words(r: &Rolled, poe2: bool) -> String {
    let first = &r.sources[0].stat;
    let pair = r.sources.iter().map(|s| s.stat.roll.as_ref().and_then(|r| r.pair)).try_fold([0., 0.], |sum, p| p.map(|p| [sum[0] + p[0], sum[1] + p[1]]));
    let value = if first.translation.negate == Some(true) { r.roll.value.abs() } else { r.roll.value };
    let said: String = text::line(&first.translation.string, Some(value), pair, summed_range(&r.sources).as_ref(), poe2).into_iter().map(|p| p.0).collect();
    if first.stat.ref_.starts_with("+#") && !said.starts_with(['+', '-']) { format!("+{said}") } else { said }
}

fn read(data: &GameData, item: &ParsedItem, sum: &Sum, bounds: Option<[f64; 2]>) -> Option<Divine> {
    let quality = trade_max_quality(data, item);
    let at = |pick: fn(&StatRoll) -> f64| sum.total(quality, None, |_, r| pick(r));
    let (now, least, most) = (at(|r| r.value), at(|r| r.min), at(|r| r.max));
    // Nothing on it rolls, or a copy without its ranges.
    if !(now > 0. && most.round() > least.round()) { return None }
    let stuck = if item.is_sanctified { Some("Sanctified") } else if item.is_corrupted { Some("Corrupted") } else if item.is_mirrored { Some("Mirrored") } else if item.is_unmodifiable { Some("Unmodifiable") } else { None };
    let mut mods: Vec<(String, f64)> = sum.rolled.iter().enumerate().filter(|(_, r)| r.roll.max > r.roll.min)
        .map(|(k, r)| (words(r, data.is_poe2()), sum.total(quality, None, |i, r| if i == k { js::max(r.max, r.value) } else { r.value }) - now)).collect();
    mods.sort_by(|a, b| b.1.total_cmp(&a.1));
    let high = || [sum.total(HIGH_QUALITY, None, |_, r| r.value), sum.total(HIGH_QUALITY, None, |_, r| r.max)];
    // One out of its range was raised by something not counted here.
    let base = bounds.filter(|b| stuck.is_none() && b[1] > b[0] && (b[0] - 1.5..=b[1] + 1.5).contains(&sum.terms[0].base)).map(|[least, most]| {
        let own = sum.terms[0].base;
        Base { now: own, least, most, adds: js::max(0., sum.total(quality, Some(most), |_, r| r.value) - now) }
    });
    let raises = quality > 0. && sum.terms.iter().any(|t| t.quality);
    let (down, up) = (|v: f64| (v + 1e-9).floor(), |v: f64| (v - 1e-9).ceil());
    Some(Divine {
        now: down(now), least: down(least), most: up(most), percent: percent(now, least, most), stuck, mods, base,
        quality: (stuck.is_none() && raises && quality < HIGH_QUALITY).then(high).map(|q| q.map(down)).filter(|q| q[0] > down(now)),
        below_20: raises && prop_quality(item) < quality,
    })
}

/// Of all of a weapon's DPS.
pub fn of_weapon(data: &GameData, item: &ParsedItem) -> Option<Divine> {
    let mut sum = Sum { speed: true, ..Sum::default() };
    let there = |x| js::truthy(x);
    if let Some(v) = there(item.weapon_physical) { sum.add(data, item, v, &q20::PHYSICAL_DAMAGE, true)? }
    if let Some(v) = there(item.weapon_elemental) { sum.add(data, item, v, &PropStats { flat: &[ADDS_LIGHTNING, ADDS_COLD, ADDS_FIRE], incr: &[] }, false)? }
    // No line of the item that's read says it: the mods are all of it.
    let chaos: f64 = item.stats_by_type.iter().filter(|c| c.stat.ref_ == ADDS_CHAOS).flat_map(|c| &c.sources).filter_map(|s| s.contributes).map(|r| r.value).sum();
    if chaos > 0. { sum.add(data, item, chaos, &PropStats { flat: &[ADDS_CHAOS], incr: &[] }, false)? }
    sum.add(data, item, there(item.weapon_as)?, &PropStats { flat: &[], incr: &["#% increased Attack Speed"] }, false)?;
    read(data, item, &sum, None)
}

/// Of one of an armour's defences, by its tile's key.
pub fn of_defence(data: &GameData, item: &ParsedItem, key: &str) -> Option<Divine> {
    let base = item.unique_base.as_ref().unwrap_or(&item.info).armour.as_ref().filter(|_| !data.is_poe2());
    let (total, stats, bounds) = match key {
        "armour" => (item.armour_ar, q20::ARMOUR, base.and_then(|b| b.ar)),
        "evasion" => (item.armour_ev, q20::EVASION, base.and_then(|b| b.ev)),
        "es" => (item.armour_es, q20::ENERGY_SHIELD, base.and_then(|b| b.es)),
        "ward" => (item.armour_ward, q20::WARD, base.and_then(|b| b.ward)),
        _ => return None,
    };
    let mut sum = Sum::default();
    sum.add(data, item, js::truthy(total)?, &stats, true)?;
    read(data, item, &sum, bounds)
}
