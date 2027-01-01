//! What starts ticked, what stays out of the way (the second half of
//! TypeScript's create-stat-filters.ts).

use super::item_filters::{is, is_any, is_tablet};
use super::pseudo::properties::BASE_PCTL_AFFECTED_IDS;
use super::pseudo::{cluster, small};
use super::stat_filters::{Ctx, Env, promote_fractured};
use super::types::*;
use super::wanted::{self, CHARM_SLOTS, best_tier, by_goodness, is_top, order};
use crate::Error;
use crate::look::order::affix_slots;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::meta::ItemCategory::{self, *};
use woke_core::parser::mods::Generation;
use woke_core::parser::modifiers::{ModifierMechanic, ModifierType, TotalMode, stat_sources_total};
use woke_core::parser::q20::{QUALITY_CHANGING_ENCHANT, prop_quality};
use woke_core::parser::stats::RollGeneration;

const CONST_ROLL: &str = "filters.hide_const_roll";
const PASSIVES: &str = "Adds # Passive Skills";
pub(super) const CLUSTER_NOTABLE: &str = "1 Added Passive Skill is ";
const ABYSS_SOCKETS: &str = "Has # Abyssal Sockets";
/// Uniques whose variants differ only in abyssal socket count.
const VARIABLE_ABYSS_SOCKETS: [&str; 6] = [
    "Bubonic Trail",
    "Lightpoacher",
    "Tombfist",
    "Shroud of the Lightless",
    "Command of the Pit",
    "Hale Negator",
];
/// A unique's roll this near the top of its range starts ticked.
pub const UNIQUE_HIGH_ROLL: f64 = 0.9;

/// The one mod these uniques are bought for: it starts ticked at this copy's
/// roll, or the search lists every roll and shows a bad one's price. Uniques
/// with several such mods stay with `UNIQUE_HIGH_ROLL`.
const BOUGHT_FOR: [(&str, &str); 3] = [
    ("Widowhail", "#% increased bonuses gained from Equipped Quiver"),
    ("The Brass Dome", "+#% to all maximum Elemental Resistances"),
    (
        "The Hand of Phrecia",
        "#% increased Effect of Non-Curse Auras from your Skills while you have a Linked Target",
    ),
];
const BOUGHT_FOR_POE2: [(&str, &str); 5] = [
    ("Widowhail", "#% increased bonuses gained from Equipped Quiver"),
    ("Thunderfist", "#% to Unarmed Melee Attack Critical Hit Chance"),
    ("Fireflower", "# to Level of all Fire Skills"),
    ("Mjölner", "# to Level of all Lightning Skills"),
    ("Spinehail", "#% increased Reservation Efficiency of Minion Skills"),
];

fn is_bought_for(env: &Env, row: &StatFilter) -> bool {
    let list: &[(&str, &str)] = if env.data.is_poe2() { &BOUGHT_FOR_POE2 } else { &BOUGHT_FOR };
    let own = env.item.info.ref_name.as_str();
    list.iter().any(|&(name, stat)| name == own && stat == row.stat_ref)
}

/// The row's first trade id. Today's app throws on a row with none.
fn first_id(row: &StatFilter) -> Result<&str, Error> {
    row.trade_id.first().map(String::as_str).ok_or(Error("a row the trade site has no stat for"))
}

pub(super) fn cluster_jewel(rows: &mut [StatFilter], exact: bool) -> Result<(), Error> {
    for row in rows {
        if row.stat_ref == "# Added Passive Skills are Jewel Sockets" {
            row.hidden = Some(CONST_ROLL);
            row.disabled = true;
        }
        // https://www.poewiki.net/wiki/Cluster_Jewel#Optimal_passive_skill_amounts
        if row.stat_ref == PASSIVES {
            row.disabled = false;
            let roll = row.roll.as_mut().ok_or(Error("a passive count without its number"))?;
            if roll.value == 4.0 {
                roll.max = Some(5.0);
            } else if roll.value == 5.0 && exact {
                roll.min = Some(roll.default.min);
            } else if [3.0, 6.0, 10.0, 11.0, 12.0].contains(&roll.value) {
                roll.min = Some(roll.default.min);
                roll.max = None;
            }
        }
    }
    Ok(())
}

pub(super) fn flask(rows: &mut [StatFilter]) {
    if rows.iter().any(|f| f.stat_ref == "Gains no Charges during Flask Effect") {
        return;
    }
    for row in rows.iter_mut().filter(|f| f.is_kind(ModifierType::Enchant)) {
        row.hidden = Some("hide_harvest_and_instilling");
        row.disabled = true;
    }
}

/// The open-affix search row for a side: searches 1, the item having `open`.
pub fn empty_affix_row(env: &Env, suffix: bool, open: usize) -> StatFilter {
    empty_affix(env.data.is_poe2(), env.new_id(), suffix, open)
}
/// The same for a side with no room, for a player who asks for it.
pub fn empty_affix(poe2: bool, id: RowId, suffix: bool, open: usize) -> StatFilter {
    let side = if suffix { "Suffix" } else { "Prefix" };
    let text = if poe2 { format!("1 Empty {side}") } else { format!("1 Empty or Crafted {side}") };
    let trade_id = vec!["item.has_empty_modifier".to_owned()];
    let mut row = StatFilter::new(trade_id, text.as_str(), text.as_str(), FilterTag::Type(ModifierType::Pseudo));
    row.id = id;
    row.disabled = true;
    row.option = Some(if suffix { 2.0 } else { 1.0 });
    row.roll = Some(RowRoll {
        value: open.min(1) as f64,
        min: Some(1.0),
        max: None,
        default: Range { min: 1.0, max: open.max(1) as f64 },
        bounds: None,
        plain: None,
        trade_invert: false,
        dp: false,
        dp_places: None,
        is_negated: false,
        goodness: None,
        better: None,
    });
    row
}

/// PoE 2's unrevealed desecrated mods: at least as many as this copy has. With some on
/// both sides the total is ticked, and each side has an unticked row of its own.
pub(super) fn unrevealed_rows(env: &Env) -> Vec<StatFilter> {
    let on = |side| {
        let mods = env.item.new_mods.iter().filter(|m| m.info.kind == ModifierType::Veiled);
        mods.filter(|m| m.info.generation == Some(side)).count()
    };
    let (prefix, suffix) = (on(Generation::Prefix), on(Generation::Suffix));
    let both = prefix > 0 && suffix > 0;
    let row = |id: &str, name: &str, n: usize, disabled: bool| {
        let trade_id = vec![format!("pseudo.pseudo_number_of_unrevealed_{id}")];
        let mut row = StatFilter::new(trade_id, name, name, FilterTag::Type(ModifierType::Pseudo));
        row.id = env.new_id();
        row.disabled = disabled;
        row.roll = Some(RowRoll {
            value: n as f64,
            min: Some(n as f64),
            max: None,
            default: Range { min: n as f64, max: n as f64 },
            bounds: None,
            plain: None,
            trade_invert: false,
            dp: false,
            dp_places: None,
            is_negated: false,
            goodness: None,
            better: None,
        });
        row
    };
    let mut out = Vec::new();
    if both {
        out.push(row("mods", "# Unrevealed Modifiers", prefix + suffix, false));
    }
    if prefix > 0 {
        out.push(row("prefix_mods", "# Unrevealed Prefix Modifiers", prefix, both));
    }
    if suffix > 0 {
        out.push(row("suffix_mods", "# Unrevealed Suffix Modifiers", suffix, both));
    }
    out
}

/// "Grants Lesser Assault Affinity": PoE 2 only; each copy rolls its own.
fn is_variable_affinity(env: &Env, row: &StatFilter) -> bool {
    let named = |ref_: &str| {
        let rest = ref_.strip_prefix("Grants ")?;
        let rest = ["Lesser ", "Moderate ", "Greater "].iter().find_map(|t| rest.strip_prefix(t))?;
        let word = rest.strip_suffix(" Affinity")?;
        Some(!word.is_empty() && word.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
    };
    env.data.is_poe2() && row.is_kind(ModifierType::Explicit) && named(&row.stat_ref) == Some(true)
}
fn is_variable_sockets(item: &ParsedItem, row: &StatFilter) -> bool {
    row.stat_ref == ABYSS_SOCKETS && VARIABLE_ABYSS_SOCKETS.contains(&item.info.ref_name.as_str())
}
fn is_charm_slots(env: &Env, row: &StatFilter) -> bool {
    env.data.is_poe2() && row.stat_ref == CHARM_SLOTS
}
/// More of them than its base always has.
pub(super) fn has_more_charm_slots(env: &Env, row: &StatFilter) -> bool {
    let lowest = stat_sources_total(&row.sources, TotalMode::Sum).map(|r| r.min);
    is_charm_slots(env, row) && row.roll.as_ref().is_some_and(|r| r.value > lowest.unwrap_or(r.value))
}

/// On a unique, a line every copy has the same is no search.
fn hide_fixed_stat(env: &Env, row: &mut StatFilter) -> Result<(), Error> {
    let item = env.item;
    let explicit = row.is_kind(ModifierType::Explicit);
    if item.rarity != Some(ItemRarity::Unique) || !(explicit || row.tag == FilterTag::Property) {
        return Ok(());
    }
    // The game shows no range for these socket counts, but they set the price.
    if is_variable_sockets(item, row)
        && let Some(roll) = &mut row.roll
    {
        roll.min = Some(roll.value);
        roll.max = Some(roll.value);
        row.disabled = false;
        return Ok(());
    }
    if is_variable_affinity(env, row) {
        row.disabled = false;
        return Ok(());
    }
    let scalable = |s: &woke_core::parser::modifiers::StatSource| s.stat.roll.as_ref().is_some_and(|r| !r.unscalable);
    // A stat a catalyst raised always shows.
    if woke_core::js::truthy(item.quality).is_some()
        && is_any(item, ItemCategory::is_jewellery)
        && row.sources.iter().any(|s| woke_core::js::truthy(s.modifier.info.roll_incr).is_some() && scalable(s))
    {
        return Ok(());
    }
    // So does a stat that scales on a corrupted item.
    if item.is_corrupted && row.sources.iter().any(scalable) {
        let volatile = item.new_mods.iter().flat_map(|m| &m.stats).any(|s| {
            s.roll.as_ref().is_some_and(|r| r.generation == Some(RollGeneration::Volatile))
        });
        if !volatile {
            row.disabled = false;
        }
        return Ok(());
    }

    let mut hide = None;
    match &row.roll {
        None => hide = Some(CONST_ROLL),
        Some(roll) if roll.bounds.is_none() => hide = Some(CONST_ROLL),
        Some(_) => {
            let fixed = |s: &woke_core::parser::modifiers::StatSource| s.stat.roll.as_ref().is_none_or(|r| r.min == r.max);
            if BASE_PCTL_AFFECTED_IDS.contains(&first_id(row)?)
                && row.sources.iter().all(fixed)
                && prop_quality(item) < 21.0
            {
                hide = Some("hide_variable_by_base_percentile_only");
            }
        }
    }
    if hide.is_some() {
        if let Some(roll) = &mut row.roll {
            roll.min = None;
            roll.max = None;
        }
        row.hidden = hide;
        row.disabled = true;
    }
    if item.is_foulborn && explicit {
        // A mod the foulborn one didn't replace can matter.
        row.disabled = false;
    }
    Ok(())
}

pub(super) fn finish(ctx: &mut Ctx) -> Result<(), Error> {
    let env = ctx.env;
    let item = env.item;
    let unique = item.rarity == Some(ItemRarity::Unique);
    if is(item, ClusterJewel) && !unique {
        cluster_jewel(&mut ctx.filters, false)?;
        cluster::add_resistance_total(ctx)?;
        cluster::mark_spots(&mut ctx.filters, &item.info.ref_name);
    } else if is(item, Flask) {
        flask(&mut ctx.filters);
        small::flask_hybrid(ctx)?;
    }

    // One row a side with room. Unticked ones aren't listed: the heading's chip
    // stands for them.
    if !item.is_corrupted
        && !item.is_mirrored
        && let Some(slots) = affix_slots(env.data, item)
    {
        for (suffix, side) in [(false, slots.prefix), (true, slots.suffix)] {
            if side.open >= 1 {
                ctx.filters.push(empty_affix_row(env, suffix, side.open));
            }
        }
    }

    if matches!(item.category, Some(Amulet | Ring)) {
        small::anointments(&mut ctx.filters, item);
    }

    for row in &mut ctx.filters {
        hide_fixed_stat(env, row)?;
        if row.is_kind(ModifierType::Enchant) {
            if QUALITY_CHANGING_ENCHANT.contains(&row.stat_ref.as_str()) {
                row.hidden = Some("hide_enchant_meta_stat");
            }
            // A Vaal Orb enchantment is what this copy has over others.
            if row.sources.iter().any(|s| s.modifier.info.mechanic == Some(ModifierMechanic::Corruption)) {
                row.disabled = false;
            }
        } else if row.is_kind(ModifierType::Fractured) {
            let own = item.stats_by_type.iter().find(|c| c.stat.ref_ == row.stat_ref);
            if own.is_some_and(|c| c.stat.trade.ids.has("explicit")) {
                row.hidden = Some("filters.hide_for_crafting");
            }
        } else if row.sources.first().is_some_and(|s| s.stat.stat.jewellery_quality.is_some()) {
            row.hidden = Some("hide_jewellery_quality");
        } else if row.is_kind(ModifierType::Implicit) {
            // A base implicit that rolls is a row like the unique's own mods;
            // a fixed one stays hidden: every copy has it.
            if unique && !item.is_corrupted && !is(item, Jewel) && !is_charm_slots(env, row) {
                let varies = row.roll.as_ref().and_then(|r| r.bounds).is_some_and(|b| b.min != b.max);
                if !varies {
                    row.hidden = Some("hide_unique_base_implicit");
                }
                row.disabled = true;
            }
        } else if matches!(
            row.tag,
            FilterTag::Variant | FilterTag::Mechanic(ModifierMechanic::Foulborn | ModifierMechanic::Vestigial)
        ) {
            row.disabled = false;
        }
    }

    ctx.drop_unsearchable_rows();
    promote_fractured(ctx)?;
    let frac_lead = ctx.filters.iter().any(|f| f.frac_lead && !f.disabled);
    // Bought for its fractured mod on that base: nothing else starts ticked.
    let alone = frac_lead && super::item_filters::fractured_base(item);
    tick_top_tiers(ctx, alone);
    // With none of them asked for it starts as any other item, and no other rule ticks them.
    if !frac_lead { ctx.filters.iter_mut().filter(|f| f.frac_lead).for_each(|f| f.disabled = true) }
    if env.data.is_poe2() && item.rarity == Some(ItemRarity::Magic) && is_tablet(item) {
        for row in ctx.filters.iter_mut().filter(|f| f.hidden.is_none() && f.is_kind(ModifierType::Explicit)) {
            row.disabled = false;
        }
    }

    let mut percentile = None;
    for (i, row) in ctx.filters.iter().enumerate() {
        if first_id(row)? == "item.base_percentile" {
            percentile = Some(i);
            break;
        }
    }
    if unique {
        if let Some(at) = percentile {
            let mut redundant = false;
            for row in &ctx.filters {
                if BASE_PCTL_AFFECTED_IDS.contains(&first_id(row)?) && row.hidden.is_none() {
                    redundant = true;
                    break;
                }
            }
            if redundant {
                ctx.filters[at].hidden = Some("hide_redundant");
                ctx.filters[at].disabled = true;
            }
        }
        for row in &mut ctx.filters {
            tick_unique_standout(env, row)?;
        }
        // A good armour base rarely sets a unique's price.
        if let Some(at) = percentile {
            ctx.filters[at].disabled = true;
        }
    }

    if alone {
        // A cluster jewel's base is its enchant and passive count.
        let cluster = is(item, ClusterJewel);
        for row in ctx.filters.iter_mut().filter(|f| !f.frac_lead) {
            if !(cluster && (row.is_kind(ModifierType::Enchant) || row.stat_ref == PASSIVES)) {
                row.disabled = true;
            }
        }
        ctx.groups.iter_mut().for_each(FilterGroup::untick);
    }
    Ok(())
}

/// A unique starts from its name, plus what sets this copy apart: corruption,
/// foulborn, vestigial and variant mods, and rolls near the top of their range.
fn tick_unique_standout(env: &Env, row: &mut StatFilter) -> Result<(), Error> {
    use ModifierType::{Explicit, Implicit, Pseudo};
    let item = env.item;
    if row.hidden.is_some() {
        return Ok(());
    }
    if is_charm_slots(env, row) {
        row.disabled = !has_more_charm_slots(env, row);
        return Ok(());
    }
    let standout = |m: Option<ModifierMechanic>| {
        matches!(m, Some(ModifierMechanic::Corruption | ModifierMechanic::Foulborn | ModifierMechanic::Vestigial))
    };
    if row.tag == FilterTag::Mechanic(ModifierMechanic::Corruption)
        || row.sources.iter().any(|s| standout(s.modifier.info.mechanic))
    {
        row.disabled = false;
        return Ok(());
    }
    if !matches!(row.tag, FilterTag::Property | FilterTag::Type(Explicit | Implicit | Pseudo)) {
        return Ok(());
    }
    if (row.is_kind(Implicit) && !item.is_corrupted) || (item.is_foulborn && row.is_kind(Explicit)) {
        return Ok(());
    }
    if ["item.memory_strands", "item.base_percentile"].contains(&first_id(row)?)
        || is_variable_sockets(item, row)
        || is_variable_affinity(env, row)
    {
        return Ok(());
    }
    let goodness = row.roll.as_ref().filter(|r| r.bounds.is_some()).and_then(|r| r.goodness);
    row.disabled = !is_bought_for(env, row) && !goodness.is_some_and(|g| g >= UNIQUE_HIGH_ROLL);
    Ok(())
}

/// A row whose own mod is a tier 1 or 2 one buyers search for.
pub fn is_top_tier_row(env: &Env, row: &StatFilter) -> bool {
    if row.tag == FilterTag::Property {
        return false;
    }
    // A cluster jewel's worth is in its notables; its other rolls are filler.
    if is(env.item, ClusterJewel) {
        return row.stat_ref.starts_with(CLUSTER_NOTABLE);
    }
    let list = wanted::list_for(env);
    row.sources.iter().any(|s| is_top(row, s, 2.0, list))
}

fn tick_top_tiers(ctx: &mut Ctx, frac_lead: bool) {
    let env = ctx.env;
    if env.item.rarity != Some(ItemRarity::Rare) || env.item.is_veiled || frac_lead {
        return;
    }
    if wanted::tick(env, &mut ctx.filters, &mut ctx.groups) {
        return;
    }
    let rows = &mut ctx.filters;
    let mut top: Vec<usize> =
        (0..rows.len()).filter(|&i| rows[i].hidden.is_none() && !rows[i].frac_lead && is_top_tier_row(env, &rows[i])).collect();
    top.sort_by(|&a, &b| {
        let tier = |i: usize| best_tier(&rows[i], |s| is_top(&rows[i], s, 2.0, None));
        order(tier(a), tier(b)).then_with(|| by_goodness(&rows[a], &rows[b]))
    });
    for i in top.into_iter().take(env.most) {
        rows[i].disabled = false;
    }
    // Default totals give way to top mods. Properties like DPS don't count.
    let shown = |f: &StatFilter| !f.disabled && f.hidden.is_none() && f.tag != FilterTag::Property;
    let ticked: Vec<usize> = (0..rows.len()).filter(|&i| shown(&rows[i])).collect();
    let extra = ticked.len().saturating_sub(env.most);
    let totals = |&i: &usize| rows[i].is_kind(ModifierType::Pseudo) && !is_top_tier_row(env, &rows[i]);
    let totals: Vec<usize> = ticked.into_iter().filter(totals).take(extra).collect();
    for i in totals {
        rows[i].disabled = true;
    }
}
