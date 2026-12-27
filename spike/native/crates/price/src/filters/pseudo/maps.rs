//! Maps, waystones, charts and Valdo maps (TypeScript's maps.ts and map-kind.ts).

use super::properties::{Prop, open_roll, prop_row, pseudo_row};
use crate::Error;
use crate::filters::item_filters::is;
use crate::filters::resolve::{by_ref, find_by_ref, ids_of, not_row, pseudo_by_ref};
use crate::filters::stat_filters::Ctx;
use crate::filters::types::*;
use crate::filters::waystone::MANY_MODS;
use woke_core::js;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::meta::ItemCategory::{Chart, Map};
use woke_core::parser::modifiers::{ModifierType, StatRoll};

const MORE_MAPS: &str = "More Maps: #%";
const MORE_SCARABS: &str = "More Scarabs: #%";
const MORE_CURRENCY: &str = "More Currency: #%";
const MORE_CARDS: &str = "More Divination Cards: #%";

pub fn map_rows(ctx: &mut Ctx, bulk: bool) -> Result<(), Error> {
    let env = ctx.env;
    let item = env.item;
    if !is(item, Map) || item.map_completion_reward.is_some() || item.rarity == Some(ItemRarity::Unique) {
        return Ok(());
    }
    if env.data.is_poe2() {
        if bulk { return Ok(()) }
        waystone_rows(ctx)?;
        return waystone_extras(ctx);
    }
    if item.info.ref_name == "Map" {
        kind_rows(ctx);
    }
    if !bulk {
        area_rows(ctx)?;
        for (ref_, value, ticked) in [
            (MORE_MAPS, item.map_more_maps, false),
            (MORE_SCARABS, item.map_more_threads, true),
            (MORE_CURRENCY, item.map_more_currency, true),
            (MORE_CARDS, item.map_more_div_cards, true),
        ] {
            let Some(value) = js::truthy(value) else { continue };
            let mut row = pseudo_row(env, pseudo_by_ref(env.data, ref_)?, open_roll(value), false, ctx.range)?;
            row.disabled = !ticked;
            ctx.filters.push(row);
        }
        extra_rows(ctx)?;
    }
    // 3.30 maps can carry a 9th, rare-only mod.
    let explicit = |kind| matches!(kind, ModifierType::Explicit | ModifierType::Fractured);
    let mods = item.new_mods.iter().filter(|m| explicit(m.info.kind)).count();
    if mods >= 8 {
        let roll = Some(StatRoll { value: mods as f64, min: 0.0, max: 9.0 });
        let mut row = pseudo_row(env, pseudo_by_ref(env.data, "# Modifiers")?, roll, false, 0.0)?;
        row.disabled = false;
        ctx.filters.push(row);
    } else {
        many_row(ctx)?;
    }
    Ok(())
}

fn area_rows(ctx: &mut Ctx) -> Result<(), Error> {
    let item = ctx.env.item;
    for (ref_, id, value) in [
        ("Item Quantity: +#%", "item.map_item_quantity", item.area_item_quantity),
        ("Atlas Drops: +#%", "item.map_atlas_drops", item.area_atlas_drops),
        ("Item Rarity: +#%", "item.map_item_rarity", item.area_item_rarity),
        ("Monster Pack Size: +#%", "item.map_pack_size", item.area_pack_size),
    ] {
        if let Some(value) = js::truthy(value) {
            ctx.push_prop(Prop::new(ref_, id, open_roll(value), true))?;
        }
    }
    Ok(())
}

/// Numbers the map hasn't got: off and out of the list, for the map strip's + tile.
fn extra_rows(ctx: &mut Ctx) -> Result<(), Error> {
    let env = ctx.env;
    let mut rows = Vec::new();
    for (ref_, id) in [
        ("Atlas Drops: +#%", "item.map_atlas_drops"),
        ("Item Rarity: +#%", "item.map_item_rarity"),
        ("Monster Pack Size: +#%", "item.map_pack_size"),
    ] {
        rows.push(prop_row(env, Prop::new(ref_, id, open_roll(0.0), false), ctx.range)?);
    }
    for ref_ in [MORE_CURRENCY, MORE_SCARABS, MORE_MAPS, MORE_CARDS] {
        rows.push(pseudo_row(env, pseudo_by_ref(env.data, ref_)?, open_roll(0.0), false, ctx.range)?);
    }
    push_extras(ctx, rows);
    Ok(())
}
fn push_extras(ctx: &mut Ctx, rows: Vec<StatFilter>) {
    let have: Vec<_> = ctx.filters.iter().filter_map(|f| f.trade_id.first().cloned()).collect();
    for mut row in rows {
        if row.trade_id.first().is_some_and(|id| have.contains(id)) {
            continue;
        }
        row.map_extra = true;
        row.disabled = true;
        if let Some(roll) = &mut row.roll {
            roll.value = 0.0;
            roll.min = Some(1.0);
            roll.max = None;
        }
        ctx.filters.push(row);
    }
}

/// The numbers this waystone hasn't got, for the map search's tiles.
fn waystone_extras(ctx: &mut Ctx) -> Result<(), Error> {
    if !ctx.env.map_search { return Ok(()) }
    let mut rows = Vec::new();
    for (ref_, id) in [
        ("Item Rarity: +#%", "item.map_item_rarity"),
        ("Pack Size: +#%", "item.map_pack_size"),
        ("Waystone Drop Chance: +#%", "item.map_drop_chance"),
        ("Monster Rarity: +#%", "item.map_rare_monsters"),
        ("Monster Effectiveness: +#%", "item.map_magic_monsters"),
        ("Revives Available: #", "item.map_revives"),
    ] {
        rows.push(prop_row(ctx.env, Prop::new(ref_, id, open_roll(0.0), false), ctx.range)?);
    }
    push_extras(ctx, rows);
    many_row(ctx)
}

/// "8 mods" on a map that doesn't say how many it has: off, for its chip.
fn many_row(ctx: &mut Ctx) -> Result<(), Error> {
    let env = ctx.env;
    if !env.map_search || ctx.filters.iter().any(|f| f.stat_ref == "# Modifiers") { return Ok(()) }
    let mut row = pseudo_row(env, pseudo_by_ref(env.data, "# Modifiers")?, open_roll(MANY_MODS), false, 0.0)?;
    row.map_extra = true;
    row.disabled = true;
    ctx.filters.push(row);
    Ok(())
}

fn waystone_rows(ctx: &mut Ctx) -> Result<(), Error> {
    let Some(ws) = &ctx.env.item.waystone else { return mod_count_row(ctx) };
    let mut have = Vec::new();
    for (value, ref_, id, ticked) in [
        (ws.item_rarity, "Item Rarity: +#%", "item.map_item_rarity", true),
        (ws.pack_size, "Pack Size: +#%", "item.map_pack_size", true),
        (ws.drop_chance, "Waystone Drop Chance: +#%", "item.map_drop_chance", true),
        // The site's "Monster Rarity" is map_rare_monsters, "Monster Effectiveness" map_magic_monsters.
        (ws.monster_rarity, "Monster Rarity: +#%", "item.map_rare_monsters", false),
        (ws.effectiveness, "Monster Effectiveness: +#%", "item.map_magic_monsters", false),
        (ws.revives, "Revives Available: #", "item.map_revives", false),
        (ws.magic_monsters, "Magic Monsters: +#%", "item.map_magic_monsters", false),
        (ws.rare_monsters, "Rare Monsters: +#%", "item.map_rare_monsters", false),
    ] {
        let Some(value) = js::truthy(value).filter(|_| !have.contains(&id)) else { continue };
        have.push(id);
        ctx.push_prop(Prop::new(ref_, id, open_roll(value), ticked))?;
    }
    mod_count_row(ctx)
}

/// How many mods it has: on for one with eight or more, waiting on any other. A
/// copy without mod headers doesn't say which lines are one mod, so it gets none.
fn mod_count_row(ctx: &mut Ctx) -> Result<(), Error> {
    let env = ctx.env;
    let mods = env.item.new_mods.iter().filter(|m| m.info.generation.is_some()).count();
    let Some(stat) = pseudo_by_ref(env.data, "# Modifiers").ok().filter(|_| mods > 0) else { return Ok(()) };
    let mut row = pseudo_row(env, stat, open_roll(mods as f64), false, 0.0)?;
    row.disabled = (mods as f64) < MANY_MODS;
    ctx.filters.push(row);
    Ok(())
}

pub fn chart_rows(ctx: &mut Ctx, bulk: bool) -> Result<(), Error> {
    if bulk || !is(ctx.env.item, Chart) {
        return Ok(());
    }
    area_rows(ctx)?;
    if let Some(sulphur) = js::truthy(ctx.env.item.chart_sulphur) {
        ctx.push_prop(Prop::new("Dead Man's Sulphur: +#%", "item.chart_sulphur", open_roll(sulphur), true))?;
    }
    Ok(())
}

/// A void Valdo map searches void maps, any other maps without the mod.
pub fn valdo_void(ctx: &mut Ctx) -> Result<(), Error> {
    const VOID: &str = "Players who Die in area are sent to the Void";
    let item = ctx.env.item;
    if item.map_completion_reward.is_none() {
        return Ok(());
    }
    let stat = by_ref(ctx.env.data, VOID, ModifierType::Explicit, item.category.as_ref())?;
    let mut row = not_row(&stat, ModifierType::Explicit, false);
    row.id = ctx.env.new_id();
    row.not = !item.stats_by_type.iter().any(|c| c.stat.ref_ == VOID);
    row.valdo_void = true;
    ctx.filters.push(row);
    Ok(())
}

/// Mods that come in variants, searched as "any of them".
const FAMILIES: [(&str, [&str; 3]); 2] = [
    (
        "Evocator",
        [
            "Area contains an Evocator of Beidat",
            "Area contains an Evocator of Ghorr",
            "Area contains an Evocator of K'Tash",
        ],
    ),
    (
        "buried Sentinel",
        [
            "Area contains a buried Apex Sentinel",
            "Area contains a buried Stalker Sentinel",
            "Area contains a buried Pandemonium Sentinel",
        ],
    ),
];

pub fn mod_families(ctx: &mut Ctx) {
    let env = ctx.env;
    for (label, refs) in FAMILIES {
        let own = |f: &StatFilter| (f.map_mod || f.map_line) && refs.contains(&f.stat_ref.as_str());
        // Two kinds on one map: each stays its own, or one would match both.
        if ctx.filters.iter().filter(|f| own(f)).count() != 1 {
            continue;
        }
        let Some(row) = ctx.filters.iter_mut().find(|f| own(f)) else { continue };
        let kind = match row.tag {
            _ if row.map_mod => ModifierType::Explicit,
            FilterTag::Type(kind @ (ModifierType::Enchant | ModifierType::Implicit)) => kind,
            _ => continue,
        };
        let stats = refs.iter().filter_map(|r| find_by_ref(env.data, r, kind, env.item.category.as_ref()));
        let ids: Vec<String> = stats.flat_map(|s| ids_of(&s, kind)).collect();
        if ids.len() < 2 {
            continue;
        }
        let exact = std::mem::replace(&mut row.trade_id, ids.clone());
        row.any_of = Some(AnyOf { label: label.into(), ids, exact });
    }
}

// ------------------------------------------------------------ the map's kind

/// An influence, searched as there (some of its options), not there, or not at all.
pub struct KindFamily {
    pub name: &'static str,
    pub id: &'static str,
    pub text: &'static str,
    pub options: &'static [u32],
}
pub const KIND_FAMILIES: [KindFamily; 3] = [
    // 1 Shaper, 2 Elder.
    KindFamily {
        name: "elder",
        id: "implicit.stat_1792283443",
        text: "Area is influenced by The Elder or The Shaper",
        options: &[1, 2],
    },
    // 1 Baran, 2 Veritania, 3 Al-Hezmin, 4 Drox.
    KindFamily {
        name: "citadel",
        id: "implicit.stat_2563183002",
        text: "Map contains a conqueror's Citadel",
        options: &[1, 2, 3, 4],
    },
    KindFamily {
        name: "originator",
        id: "implicit.stat_2696470877",
        text: "Area is Influenced by the Originator's Memories",
        options: &[],
    },
];

/// The map's influence lines, which the three rows stand in for. The Elder's
/// guardian ("Map is occupied by The Purifier") stays a line of its own.
pub fn is_influence_line(ref_: &str) -> bool {
    let ref_ = ref_.to_lowercase();
    let citadel = |rest: &str| {
        rest.split_once(' ').is_some_and(|(name, rest)| !name.is_empty() && rest.starts_with("citadel"))
    };
    ref_.starts_with("area is influenced by") || ref_.strip_prefix("map contains ").is_some_and(citadel)
}

/// The option of a family the map has; 0 for one without options.
pub(crate) fn own_option(item: &ParsedItem, family: &KindFamily) -> Option<u32> {
    let mut own = None;
    for id in item.stats_by_type.iter().filter_map(|c| c.stat.trade.ids.get("implicit")).flatten() {
        let (base, option) = id.split_once('|').unwrap_or((id, ""));
        if base != family.id {
            continue;
        }
        if family.options.is_empty() {
            own = Some(0);
        } else if let Ok(option) = option.parse() {
            own = Some(option);
        }
    }
    own
}

fn kind_rows(ctx: &mut Ctx) {
    let mut elder = false;
    for family in &KIND_FAMILIES {
        let own = own_option(ctx.env.item, family);
        let pick = match own {
            Some(0) => "has".to_owned(),
            // A map is one kind: the Elder and Shaper come before a Citadel.
            Some(option) if !(elder && family.name == "citadel") => format!("has:{option}"),
            _ => "not".to_owned(),
        };
        elder |= family.name == "elder" && own.is_some();
        let tag = FilterTag::Type(ModifierType::Implicit);
        let mut row = StatFilter::new(vec![family.id.into()], family.text, family.text, tag);
        row.id = ctx.env.new_id();
        row.map_kind = Some(MapKindRow { family: family.name.into(), pick });
        ctx.filters.push(row);
    }
}
