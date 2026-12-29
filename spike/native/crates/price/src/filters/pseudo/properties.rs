//! Rows for an item's own numbers: defences, DPS, base percentile...
//! (TypeScript's item-property.ts).

use crate::Error;
use crate::filters::item_filters::is_any;
use crate::filters::presets::VIRTUAL;
use crate::filters::stat_filters::{Ctx, Env, row_of};
use crate::filters::types::{FilterTag, StatFilter};
use crate::look::dps::weapon_dps;
use serde_json::json;
use std::sync::Arc;
use woke_core::data::{Decimals, Stat};
use woke_core::js;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::meta::ItemCategory::{self, *};
use woke_core::parser::modifiers::{ModifierType, StatCalculated, StatRoll, StatSource};
use woke_core::parser::mods::ParsedModifier;
use woke_core::parser::q20::{self, PropStats, prop_at_20_quality, prop_bounds};
use woke_core::parser::stats::{ParsedStat, Roll};

pub const BASE_PCTL_AFFECTED_IDS: [&str; 4] =
    ["item.armour", "item.evasion_rating", "item.energy_shield", "item.ward"];

/// A row for a number of the item's own.
pub struct Prop<'a> {
    pub ref_: &'a str,
    pub id: &'a str,
    pub roll: Option<StatRoll>,
    pub sources: Vec<StatSource>,
    pub dp: bool,
    pub ticked: bool,
    pub hidden: Option<&'static str>,
}

impl<'a> Prop<'a> {
    pub fn new(ref_: &'a str, id: &'a str, roll: Option<StatRoll>, ticked: bool) -> Prop<'a> {
        Prop { ref_, id, roll, sources: Vec::new(), dp: false, ticked, hidden: None }
    }
}

/// A number with nothing to say how high it could be.
pub fn open_roll(value: f64) -> Option<StatRoll> {
    Some(StatRoll { value, min: 0.0, max: 9_007_199_254_740_991.0 })
}

pub fn prop_row(env: &Env, prop: Prop, range: f64) -> Result<StatFilter, Error> {
    // Stat has a private field, so it can only be read, not written out.
    let stat: Stat = serde_json::from_value(json!({
        "ref": prop.ref_,
        "matchers": [{ "string": prop.ref_ }],
        "better": 1,
        "trade": { "ids": { "pseudo": [prop.id] } }
    }))
    .map_err(|_| Error("a property's stat"))?;
    let mut row = pseudo_row(env, stat, prop.roll, prop.dp, range)?;
    row.disabled = !prop.ticked;
    row.hidden = prop.hidden;
    row.tag = FilterTag::Property;
    row.sources = prop.sources;
    Ok(row)
}

/// A pseudo stat's row for a number that comes from no mod.
pub fn pseudo_row(env: &Env, stat: Stat, roll: Option<StatRoll>, dp: bool, range: f64) -> Result<StatFilter, Error> {
    let stat = Arc::new(stat);
    let translation = stat.matchers.first().ok_or(Error("a stat without wordings"))?.clone();
    let parsed = ParsedStat {
        stat: stat.clone(),
        translation,
        roll: roll.map(|r| Roll {
            unscalable: false,
            generation: None,
            dp: Decimals::Flag(dp),
            value: r.value,
            min: r.min,
            max: r.max,
            pair: None,
            ranges: None,
        }),
    };
    let modifier = Arc::new(ParsedModifier::new(ModifierType::Pseudo, Vec::new()));
    let sources = vec![StatSource { modifier, stat: parsed, contributes: roll }];
    let mut row = row_of(env, &StatCalculated { stat, kind: ModifierType::Pseudo, sources }, range)?;
    row.sources.clear();
    Ok(row)
}

impl Ctx<'_> {
    pub fn push_prop(&mut self, prop: Prop) -> Result<(), Error> {
        let row = prop_row(self.env, prop, self.range)?;
        self.filters.push(row);
        Ok(())
    }
}

/// A base's own numbers, without its mods.
pub fn own_numbers(env: &Env, range: f64) -> Result<Vec<StatFilter>, Error> {
    let mut ctx = Ctx::new(env, range, vec![]);
    equipment(&mut ctx)?;
    for row in &mut ctx.filters { (row.disabled, row.hidden) = (true, None) }
    Ok(ctx.filters)
}

pub fn equipment(ctx: &mut Ctx) -> Result<(), Error> {
    if is_any(ctx.env.item, ItemCategory::is_armour) {
        armour(ctx)?;
    }
    if is_any(ctx.env.item, ItemCategory::is_weapon) {
        weapon(ctx)?;
    }
    // A name says nothing of the copy that's wanted: each number is there to click, none is asked for.
    let item = ctx.env.item;
    if item.raw_text == VIRTUAL && item.rarity != Some(ItemRarity::Unique) {
        for row in &mut ctx.filters { (row.disabled, row.hidden) = (true, None) }
    }
    Ok(())
}

pub fn base_percentile(ctx: &mut Ctx, unticked: bool) -> Result<(), Error> {
    let Some(value) = ctx.env.item.base_percentile else { return Ok(()) };
    let roll = Some(StatRoll { value, min: 0.0, max: 100.0 });
    ctx.push_prop(Prop::new("Base Percentile: #%", "item.base_percentile", roll, !(unticked || value < 50.0)))
}

pub fn memory_strands(ctx: &mut Ctx, hidden: Option<&'static str>) -> Result<(), Error> {
    let Some(value) = ctx.env.item.memory_strands else { return Ok(()) };
    let roll = Some(StatRoll { value, min: 0.0, max: 100.0 });
    let ticked = !(value < 60.0 || hidden.is_some());
    ctx.push_prop(Prop { hidden, ..Prop::new("Memory Strands: #", "item.memory_strands", roll, ticked) })
}

/// A Facetor's Lens in millions, rounded down so the search never asks for more
/// than the lens holds.
pub fn stored_experience(ctx: &mut Ctx) -> Result<(), Error> {
    let Some(experience) = ctx.env.item.stored_experience else { return Ok(()) };
    let value = (experience / 1e4).floor() / 100.0;
    let roll = Some(StatRoll { value, min: 0.0, max: value });
    ctx.push_prop(Prop {
        dp: true,
        ..Prop::new("Stored Experience: #M", "item.stored_experience", roll, value != 0.0)
    })
}

/// Block on armour also scales with "increased Chance to Block" (added in 3.25).
const BLOCK: PropStats = PropStats { flat: &["+#% Chance to Block"], incr: &["#% increased Chance to Block"] };

fn armour(ctx: &mut Ctx) -> Result<(), Error> {
    let (data, item) = (ctx.env.data, ctx.env.item);
    // A PoE 2 base's defences don't roll, and the data's can disagree with the copy.
    let base = item.unique_base.as_ref().unwrap_or(&item.info).armour.as_ref().filter(|_| !data.is_poe2());
    let single =
        [item.armour_ar, item.armour_ev, item.armour_es, item.armour_ward].iter().flatten().count() == 1;
    let [ar, ev, es, ward] = BASE_PCTL_AFFECTED_IDS;
    let mut any = false;
    for (ref_, id, total, stats, bounds) in [
        ("Armour: #", ar, item.armour_ar, q20::ARMOUR, base.and_then(|b| b.ar)),
        ("Evasion Rating: #", ev, item.armour_ev, q20::EVASION, base.and_then(|b| b.ev)),
        ("Energy Shield: #", es, item.armour_es, q20::ENERGY_SHIELD, base.and_then(|b| b.es)),
        ("Ward: #", ward, item.armour_ward, q20::WARD, base.and_then(|b| b.ward)),
    ] {
        let Some(total) = js::truthy(total) else { continue };
        any = true;
        let prop = prop_at_20_quality(data, total, &stats, bounds, item)?;
        ctx.push_prop(Prop { sources: prop.sources, ..Prop::new(ref_, id, Some(prop.roll), single) })?;
    }
    if let Some(block) = js::truthy(item.armour_block) {
        any = true;
        let prop = prop_bounds(data, block, &BLOCK, item)?;
        ctx.push_prop(Prop { sources: prop.sources, ..Prop::new("Block: #%", "item.block", Some(prop.roll), false) })?;
    }
    if any {
        let used = [q20::ARMOUR, q20::EVASION, q20::ENERGY_SHIELD, q20::WARD, BLOCK];
        set_aside(ctx, |ref_| used.iter().any(|p| p.flat.contains(&ref_) || p.incr.contains(&ref_)));
    }
    Ok(())
}

/// PoE 2's local crit mod adds to the weapon's Critical Hit Chance.
const POE2_LOCAL_CRIT: &str = "#% to Critical Hit Chance";
const CRIT: &str = "#% increased Critical Strike Chance";
const WEAPON_STATS: [&str; 7] = [
    "Adds # to # Physical Damage",
    "#% increased Physical Damage",
    "#% increased Attack Speed",
    CRIT,
    "Adds # to # Lightning Damage",
    "Adds # to # Cold Damage",
    "Adds # to # Fire Damage",
];

fn weapon(ctx: &mut Ctx) -> Result<(), Error> {
    let (data, item) = (ctx.env.data, ctx.env.item);
    let poe2 = data.is_poe2();
    let parts = weapon_dps(data, item)?;
    let there = |x| js::truthy(x).is_some();
    let (physical, elemental) = (there(item.weapon_physical), there(item.weapon_elemental));
    // The shares that pick and hide rows leave chaos out; Total DPS counts it, as the site does.
    let dps = parts.phys.value + parts.ele.value;
    let small = |part: f64| part / dps < 0.67;
    // One DPS row starts ticked: Physical over three quarters of all of it, else Total, or the only kind there is.
    let phys_on = physical && attack_weapon(item) && parts.phys.value / parts.total.value > PHYSICAL_SHARE;

    let kinds = [physical, elemental, there(Some(parts.chaos.value))];
    let several = kinds.iter().filter(|&&k| k).count() >= 2;
    if several {
        ctx.push_prop(Prop::new("Total DPS: #", "item.total_dps", Some(parts.total), !phys_on))?;
    }
    if elemental {
        let small = small(parts.ele.value);
        ctx.push_prop(Prop {
            hidden: small.then_some("filters.hide_ele_dps"),
            ..Prop::new("Elemental DPS: #", "item.elemental_dps", Some(parts.ele), !several)
        })?;
    }
    if physical {
        let small = small(parts.phys.value);
        ctx.push_prop(Prop {
            hidden: small.then_some("filters.hide_phys_dps"),
            ..Prop::new("Physical DPS: #", "item.physical_dps", Some(parts.phys), phys_on)
        })?;
    }
    // A PoE 2 caster weapon has no attack speed.
    if !poe2 || there(item.weapon_as) {
        ctx.push_prop(Prop {
            sources: parts.aps_sources,
            dp: true,
            ..Prop::new("Attacks per Second: #", "item.aps", Some(parts.aps), false)
        })?;
    }
    if let Some(crit) = js::truthy(item.weapon_crit) {
        let (ref_, stats) = if poe2 {
            ("Critical Hit Chance: #%", PropStats { flat: &[POE2_LOCAL_CRIT], incr: &[] })
        } else {
            ("Critical Strike Chance: #%", PropStats { flat: &[], incr: &[CRIT] })
        };
        let prop = prop_bounds(data, crit, &stats, item)?;
        ctx.push_prop(Prop {
            sources: prop.sources,
            dp: true,
            ..Prop::new(ref_, "item.crit", Some(prop.roll), false)
        })?;
    }
    if physical || elemental || there(item.weapon_as) || there(item.weapon_crit) {
        set_aside(ctx, |ref_| WEAPON_STATS.contains(&ref_) || (poe2 && ref_ == POE2_LOCAL_CRIT));
    }
    Ok(())
}

/// The mods a property total counts leave the totals and the mod rows; they come
/// back as unticked rows of their own.
fn set_aside(ctx: &mut Ctx, used: impl Fn(&str) -> bool) {
    let poe2 = ctx.env.data.is_poe2();
    let (aside, rest) = std::mem::take(&mut ctx.lines).into_iter().partition::<Vec<_>, _>(|line| {
        let ref_ = line.stat.ref_.as_str();
        used(ref_) || (poe2 && used(&format!("+{ref_}")))
    });
    ctx.lines = rest;
    ctx.in_total.extend(aside);
}

/// Physical DPS starts ticked over this share of the whole.
const PHYSICAL_SHARE: f64 = 0.75;

/// A wand's or a staff's physical damage sells nothing.
fn attack_weapon(item: &ParsedItem) -> bool {
    !is_any(item, |c| matches!(c, Wand | Sceptre | RuneDagger | Staff | FishingRod))
}
