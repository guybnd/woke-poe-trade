//! A weapon's DPS by damage type, with the lowest and highest its mods could
//! have rolled. The trade site's DPS counts chaos, so the total here does too.
use woke_core::GameData;
use woke_core::ParseError;
use woke_core::js;
use woke_core::parser::item::ParsedItem;
use woke_core::parser::modifiers::{StatRoll, StatSource, TotalMode, stat_sources_total};
use woke_core::parser::q20::{PHYSICAL_DAMAGE, PropStats, prop_at_20_quality, prop_bounds};

pub const ADDS_FIRE: &str = "Adds # to # Fire Damage";
pub const ADDS_COLD: &str = "Adds # to # Cold Damage";
pub const ADDS_LIGHTNING: &str = "Adds # to # Lightning Damage";
pub const ADDS_CHAOS: &str = "Adds # to # Chaos Damage";

/// Each damage type's part of the total.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Split { pub phys: f64, pub fire: f64, pub cold: f64, pub lightning: f64, /** Not told apart. */ pub ele: f64, pub chaos: f64 }

#[derive(Debug, Clone, PartialEq)]
pub struct WeaponDps {
    pub aps: StatRoll,
    pub aps_sources: Vec<StatSource>,
    /// At 20% quality, as the trade site searches it.
    pub phys: StatRoll,
    pub ele: StatRoll,
    pub chaos: StatRoll,
    pub total: StatRoll,
    pub split: Split,
}

fn with(a: StatRoll, b: StatRoll, f: impl Fn(f64, f64) -> f64) -> StatRoll {
    StatRoll { value: f(a.value, b.value), min: f(a.min, b.min), max: f(a.max, b.max) }
}

/// Every mod line with this stat, summed (average damage for "Adds # to #").
fn mods_total(item: &ParsedItem, stat_ref: &str) -> StatRoll {
    item.stats_by_type.iter().filter(|c| c.stat.ref_ == stat_ref)
        .filter_map(|c| stat_sources_total(&c.sources, TotalMode::Sum))
        .fold(StatRoll::default(), |sum, r| with(sum, r, |a, b| a + b))
}

pub fn weapon_dps(data: &GameData, item: &ParsedItem) -> Result<WeaponDps, ParseError> {
    let times = |a, b| with(a, b, |x, y| x * y);
    let speed = PropStats { flat: &[], incr: &["#% increased Attack Speed"] };
    let attack = prop_bounds(data, item.weapon_as.unwrap_or(0.), &speed, item)?;
    let aps = attack.roll;
    let phys = times(prop_at_20_quality(data, item.weapon_physical.unwrap_or(0.), &PHYSICAL_DAMAGE, None, item)?.roll, aps);
    let added = PropStats { flat: &[ADDS_LIGHTNING, ADDS_COLD, ADDS_FIRE], incr: &[] };
    let ele = times(prop_bounds(data, item.weapon_elemental.unwrap_or(0.), &added, item)?.roll, aps);
    // The item has no "Chaos Damage:" line that's read, and nothing local raises it: the mods are all of it.
    let chaos = times(mods_total(item, ADDS_CHAOS), aps);

    let [fire, cold, lightning] = [ADDS_FIRE, ADDS_COLD, ADDS_LIGHTNING].map(|r| mods_total(item, r).value * aps.value);
    let known = fire + cold + lightning;
    let scale = if known > ele.value && known > 0. { ele.value / known } else { 1. };
    let split = Split {
        phys: phys.value,
        fire: fire * scale,
        cold: cold * scale,
        lightning: lightning * scale,
        ele: js::max(0., ele.value - known * scale),
        chaos: chaos.value,
    };
    let total = with(with(phys, ele, |a, b| a + b), chaos, |a, b| a + b);
    Ok(WeaponDps { aps, aps_sources: attack.sources, phys, ele, chaos, total, split })
}

/// How far up its range a roll got, 0 to 1; `None` when nothing on the item can change it.
pub fn roll_fill(value: f64, min: f64, max: f64) -> Option<f64> {
    (max > min).then(|| ((value - min) / (max - min)).clamp(0., 1.))
}
