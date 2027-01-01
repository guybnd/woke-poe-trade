//! The search a check sends to the trade site (TypeScript's createTradeRequest).
//! Rows that are off go along as `disabled`, so the site lists them unticked
//! when the search is opened there.

use super::category;
use crate::Error;
use crate::filters::pseudo::maps::KIND_FAMILIES;
use crate::filters::resolve::{ids_of, pseudo_by_ref};
use crate::filters::types::*;
use crate::filters::{pickers, poe2 as poe2_rows, waystone};
use serde_json::{Map, Value, json};
use woke_core::data::{GameData, Stat, StatOrGroup};
use woke_core::js;
use woke_core::parser::item::ItemInfluence;
use woke_core::parser::modifiers::ModifierType;

/// A number as JavaScript writes it: 30, not 30.0, and null for what JSON can't hold.
pub(super) fn number(v: f64) -> Value {
    if v.fract() == 0.0 && v.abs() < 9e15 { json!(v as i64) } else { json!(v) }
}

/// min and max, each only when set.
fn range(min: Option<f64>, max: Option<f64>) -> Map<String, Value> {
    let ends = [("min", min), ("max", max)];
    ends.into_iter().filter_map(|(k, v)| Some((k.to_owned(), number(v?)))).collect()
}

/// One of the site's stat groups.
#[derive(Default)]
pub(crate) struct Group {
    kind: &'static str,
    value: Option<Map<String, Value>>,
    disabled: Option<bool>,
    filters: Vec<Value>,
    /// "disabled" stands before "value", as today's app writes it.
    off_first: bool,
}
impl Group {
    fn json(self) -> Value {
        let mut out = json!({ "type": self.kind });
        let value = |out: &mut Value| {
            if let Some(value) = self.value {
                out["value"] = value.into();
            }
        };
        let off = |out: &mut Value| {
            if let Some(disabled) = self.disabled {
                out["disabled"] = disabled.into();
            }
        };
        if self.off_first {
            off(&mut out);
            value(&mut out);
        } else {
            value(&mut out);
            off(&mut out);
        }
        out["filters"] = self.filters.into();
        out
    }
}
fn count(min: f64, disabled: Option<bool>, filters: Vec<Value>) -> Group {
    Group { kind: "count", value: Some(range(Some(min), None)), disabled, filters, off_first: false }
}

struct Query {
    /// Said with as few filters as the site needs (`request`).
    light: bool,
    /// By group and key: "misc_filters", "ilvl".
    filters: Map<String, Value>,
    and: Vec<Value>,
    not: Vec<Value>,
    groups: Vec<Group>,
}

impl Query {
    fn at(&mut self, group: &str, key: &str) -> &mut Value {
        let group = self.filters.entry(group).or_insert_with(|| json!({ "filters": {} }));
        &mut group["filters"][key]
    }
    fn option(&mut self, group: &str, key: &str, option: impl Into<Value>) {
        self.at(group, key)["option"] = option.into();
    }
    fn number(&mut self, group: &str, key: &str, end: &str, value: f64) {
        self.at(group, key)[end] = number(value);
    }
    /// The site gets the filter with neither end too.
    fn range(&mut self, group: &str, key: &str, min: Option<f64>, max: Option<f64>) {
        *self.at(group, key) = range(min, max).into();
    }
    /// A chip's number, when the chip is on.
    fn at_least(&mut self, group: &str, key: &str, chip: Option<FilterNumeric>, cap: bool) {
        let Some(chip) = chip.filter(|c| !c.disabled) else { return };
        self.number(group, key, "min", chip.value);
        if let Some(max) = chip.max.filter(|_| cap) {
            self.number(group, key, "max", max);
        }
    }
    /// Every id of a row is one of the site's "any of these".
    fn row(&mut self, row: &Row) {
        let mut all = row.all();
        if all.len() == 1 { self.and.append(&mut all) } else { self.groups.push(count(1.0, Some(row.disabled), all)) }
    }
}

/// What of a row the request reads.
struct Row<'a> {
    ids: &'a [String],
    disabled: bool,
    value: Option<f64>,
    min: Option<f64>,
    max: Option<f64>,
    invert: bool,
    option: Option<f64>,
    /// Any one of these, for an added mod.
    options: &'a [f64],
}

impl<'a> Row<'a> {
    fn new(ids: &'a [String], disabled: bool) -> Row<'a> {
        Row { ids, disabled, value: None, min: None, max: None, invert: false, option: None, options: &[] }
    }
    fn of(f: &'a StatFilter) -> Row<'a> {
        let roll = f.roll.as_ref();
        Row {
            value: roll.map(|r| r.value),
            min: roll.and_then(|r| r.min),
            max: roll.and_then(|r| r.max),
            invert: roll.is_some_and(|r| r.trade_invert),
            option: f.option,
            ..Row::new(&f.trade_id, f.disabled)
        }
    }
    fn added(m: &'a AddedMod) -> Row<'a> {
        Row { min: m.min, max: m.max, invert: m.reversed, options: &m.options, ..Row::new(&m.trade_id, m.disabled) }
    }
    fn all(&self) -> Vec<Value> {
        self.ids.iter().flat_map(|id| {
            let one = self.options.is_empty().then(|| self.filter(id, self.option));
            one.into_iter().chain(self.options.iter().map(move |o| self.filter(id, Some(*o))))
        }).collect()
    }
    /// An id can start with how its number is searched: "{empty}" without one,
    /// "{empty_if_100}" without one at 100, "{div_by_3}" a third of it, "{is_67}" by exactly 67.
    fn filter(&self, id: &str, option: Option<f64>) -> Value {
        let (rule, id) = id.strip_prefix('{').and_then(|i| i.split_once('}')).unwrap_or(("", id));
        let open = rule == "empty" || (rule == "empty_if_100" && self.value == Some(100.0));
        let by = rule.strip_prefix("div_by_").map_or(1.0, js::number) * if self.invert { -1.0 } else { 1.0 };
        let fixed = rule.strip_prefix("is_").map(js::number);
        let end = |v: Option<f64>| fixed.or(v.filter(|_| !open).map(|v| v / by));
        let (min, max) = (end(self.min), end(self.max));
        let mut value = if self.invert { range(max, min) } else { range(min, max) };
        if let Some(option) = option {
            value.insert("option".into(), number(option));
        }
        json!({ "id": id, "value": value, "disabled": self.disabled })
    }
}

fn is_internal(row: &StatFilter) -> bool {
    row.trade_id.first().is_some_and(|id| id.starts_with("item."))
}

fn with_disc(name: &str, disc: Option<&String>) -> Value {
    match disc.filter(|d| !d.is_empty()) {
        Some(disc) => json!({ "discriminator": disc, "option": name }),
        None => json!(name),
    }
}

/// The body of a search, laid out for the open game's site. Fails where
/// today's app throws.
pub fn search_body(data: &GameData, filters: &ItemFilters, stats: &[FilterOrGroup]) -> Result<Value, Error> {
    let mut body = request(data, filters, stats, true)?;
    every_listing(&mut body);
    Ok(if data.is_poe2() { woke_core::trade2::lay_out(body) } else { body })
}

/// Never "collapse": the site would then send one listing of each seller, so Bulk finds nobody and a seller's
/// other items stay unseen. The table folds a seller's copies itself.
fn every_listing(body: &mut Value) {
    let Some(groups) = body.pointer_mut("/query/filters").and_then(Value::as_object_mut) else { return };
    let Some(trade) = groups.get_mut("trade_filters").and_then(|g| g["filters"].as_object_mut()) else { return };
    if trade.shift_remove("collapse").is_some() && trade.is_empty() { groups.shift_remove("trade_filters"); }
}

/// The same in PoE 1's layout, in both games: today's createTradeRequest, to
/// the letter. Its text names a search in the player's own price checks, so
/// the order of everything in it must stay today's.
pub fn search_request(data: &GameData, filters: &ItemFilters, stats: &[FilterOrGroup]) -> Result<Value, Error> {
    request(data, filters, stats, false)
}

/// `light` is how it is sent: the same said with fewer filters, as the trade site refuses a search over 100 by its own
/// count when the player isn't signed in. The name keeps the long one, so past price checks are still found.
fn request(data: &GameData, filters: &ItemFilters, stats: &[FilterOrGroup], light: bool) -> Result<Value, Error> {
    let trade = &filters.trade;
    let mut q = Query { light, filters: Map::new(), and: Vec::new(), not: Vec::new(), groups: Vec::new() };
    let mut query = json!({ "status": { "option": match trade {
        t if t.offline => "any",
        t if t.merchant_only => "securable",
        _ => "available",
    } }, "stats": [], "filters": {} });

    let relaxed = filters.search_relaxed.as_ref().filter(|r| !r.disabled);
    let mut search = relaxed.map_or(&filters.search_exact, |r| &r.search);
    if let Some(sub) = search.sub.as_ref().filter(|s| !s.disabled) {
        search = &sub.search;
    }
    let searched = waystone::at_tier(search, filters.map_tier);
    let search = &*searched;
    let set = |v: &Option<String>| js::filled(v.as_deref()).map(str::to_owned);
    if let Some(name) = set(&search.name_trade).or(set(&search.name)) {
        query["name"] = with_disc(&name, search.discriminator_trade.as_ref());
    }
    if let Some(base) = set(&search.base_type_trade).or(set(&search.base_type)) {
        query["type"] = with_disc(&base, search.discriminator_trade.as_ref());
    }
    how_to_trade(&mut q, filters);
    if let Some(category) = &search.category {
        let own = search.category_trade.as_deref();
        let id = own.or(category::trade_id(category)).ok_or(Error("a category the trade site doesn't have"))?;
        q.option("type_filters", "category", id);
    }
    chips(&mut q, filters);
    for stat in stats {
        if let FilterOrGroup::Row(row) = stat && !row.out {
            let id = row.trade_id.first().ok_or(Error("a row without a trade id"))?;
            if id == "item.has_empty_modifier" {
                open_affix(data, &mut q, row)?;
            } else if id.starts_with("item.") && !row.disabled {
                item_number(&mut q, id, row)?;
            }
        }
    }
    if data.is_poe2() {
        for stat in stats {
            if let FilterOrGroup::Row(row) = stat
                && !row.disabled && !row.out
            {
                poe2_number(&mut q, row);
            }
        }
        if filters.sanctified.is_some_and(|s| !s.disabled) {
            q.option("misc_filters", "sanctified", "true");
        }
        if let Some(filter) = &filters.mageblood {
            mageblood(&mut q, filter);
        }
    }
    if let Some(picker) = &filters.picker {
        picks(&mut q, picker);
    }

    for stat in stats {
        if let FilterOrGroup::Group(group) = stat {
            let all = || group.stats.iter().flat_map(|s| Row::of(s).all()).collect();
            let off = group.meta.disabled;
            match group.kind {
                GroupKind::Not => {
                    q.groups.push(Group { kind: "not", value: None, disabled: Some(off), filters: all(), ..Group::default() });
                }
                GroupKind::One => {
                    let off = off || group.stats.iter().all(|s| s.disabled);
                    q.groups.push(count(1.0, Some(off), all()));
                }
                GroupKind::Mercenary => mercenary(&mut q, &group.meta, &group.stats)?,
            }
        }
    }
    for stat in stats {
        match stat {
            FilterOrGroup::Row(row) if !is_internal(row) && stat.is_sent() && !(row.map_extra && row.disabled) => stat_row(&mut q, row),
            _ => {}
        }
    }
    if let Some(veiled) = &filters.veiled {
        for name in &veiled.stat_refs {
            let found = data.stat_by_ref(name).ok_or(Error("a veiled mod the data doesn't have"))?;
            let all: &[Stat] = match &found {
                StatOrGroup::Stat(stat) => std::slice::from_ref(stat),
                StatOrGroup::Group(group) => &group.stats,
            };
            let ids: Vec<String> =
                all.iter().filter_map(|s| s.trade.ids.get("veiled")?.first().cloned()).collect();
            q.row(&Row::new(&ids, veiled.disabled));
        }
    }
    for influence in &filters.influences {
        let ids = ids_of(&pseudo_by_ref(data, influence_ref(influence.value))?, ModifierType::Pseudo);
        q.row(&Row::new(&ids, influence.disabled));
    }
    if light && filters.map_blighted == Some(MapBlighted::No) { no_other_kind(&mut q, filters, stats) }
    added_mods(&mut q, filters);
    for m in &filters.template_not {
        q.not.extend(m.trade_id.iter().map(|id| json!({ "id": id, "disabled": false })));
    }

    let and = Group { kind: "and", filters: q.and, ..Group::default() };
    let not = Group { kind: "not", filters: q.not, ..Group::default() };
    let not = (!not.filters.is_empty()).then_some(not);
    query["stats"] = std::iter::once(and).chain(q.groups).chain(not).map(Group::json).collect();
    query["filters"] = q.filters.into();
    Ok(json!({ "query": query, "sort": { "price": "asc" } }))
}

fn how_to_trade(q: &mut Query, f: &ItemFilters) {
    let trade = &f.trade;
    if let Some(currency) = js::filled(trade.currency.as_deref()) {
        q.option("trade_filters", "price", currency);
    }
    // Only in the search's name: `search_body` takes it out.
    if trade.collapse_listings == Collapse::Api && trade.counts_sellers_once() {
        q.option("trade_filters", "collapse", "true");
    }
    if let Some(listed) = js::filled(trade.listed.as_deref()) {
        q.option("trade_filters", "indexed", listed);
    }

    if f.foil.is_some_and(|s| !s.disabled) {
        q.option("type_filters", "rarity", "uniquefoil");
    } else if let Some(rarity) = &f.rarity {
        q.option("type_filters", "rarity", if rarity.disabled { "nonunique" } else { &rarity.value });
    }
}

/// Everything the chips say.
fn chips(q: &mut Query, f: &ItemFilters) {
    let misc = "misc_filters";
    let yes_no = |b: bool| if b { "true" } else { "false" };
    if let Some(c) = f.corrupted.filter(|c| c.search != CorruptedSearch::Any) {
        q.option(misc, "corrupted", yes_no(c.search == CorruptedSearch::Corrupted));
    } else if f.gem_vaal.needs_corrupted() {
        q.option(misc, "corrupted", yes_no(true));
    }
    if let Some(fractured) = f.fractured {
        q.option(misc, "fractured_item", yes_no(fractured));
    }
    if f.imbued_gem {
        q.option(misc, "gem_imbued", "false");
    }
    // No map is split, and next to none are mirrored: a map's search is near the site's limit, so it says it only when the player did.
    let spare = |s: Switch| q.light && f.map_blighted.is_some() && s.hidden;
    let (split, mirrored) = [f.split, f.mirrored].map(|s| s.is_some_and(|s| s.disabled && !spare(s))).into();
    if split {
        q.option(misc, "split", "false");
    }
    if f.foulborn == Some(false) { q.option(misc, "foulborn_item", yes_no(false)) }
    if f.vestigial == Some(false) {
        q.option(misc, "vestigial", "false");
    }
    if mirrored {
        q.option(misc, "mirrored", "false");
    }
    q.at_least(misc, "gem_level", f.gem_level, true);
    if f.not_catalysed.is_some_and(|s| !s.disabled) {
        q.number(misc, "quality", "max", 0.0);
    }
    q.at_least(misc, "quality", f.quality, true);
    if let Some(level) = f.required_level.filter(|l| !l.disabled) {
        q.number("req_filters", "lvl", "max", level.value);
    }
    q.at_least(misc, "ilvl", f.item_level, true);
    q.at_least(misc, "stack_size", f.stack_size, false);

    // Links can have a cap: 6-links are 5-linked too.
    q.at_least("socket_filters", "links", f.linked_sockets, true);
    if let Some(white) = f.white_sockets.filter(|w| !w.disabled) {
        q.number("socket_filters", "sockets", "w", white.value);
    }
    for (colour, tile) in ["r", "g", "b"].into_iter().zip(f.socket_colours.into_iter().flatten()) {
        if !tile.disabled && tile.value > 0.0 {
            q.number("socket_filters", "sockets", colour, tile.value);
        }
    }

    let map = "map_filters";
    if let Some(tier) = f.map_tier.filter(|t| !t.disabled) {
        // Only this one, unless the box says how far up.
        q.range(map, "map_tier", Some(tier.value), Some(tier.max.unwrap_or(tier.value)));
    }
    match f.map_blighted {
        Some(MapBlighted::Blighted) => q.option(map, "map_blighted", "true"),
        Some(MapBlighted::BlightRavaged) => q.option(map, "map_uberblighted", "true"),
        Some(MapBlighted::No) => {
            q.option(map, "map_blighted", "false");
            q.option(map, "map_uberblighted", "false");
        }
        None => {}
    }
    if let Some(reward) = f.map_completion_reward.as_ref().filter(|r| !r.disabled) {
        q.option(map, "map_completion_reward", reward.name_trade.as_str());
    }
    if f.unidentified.is_some_and(|s| !s.disabled) {
        q.option(misc, "identified", "false");
    }
    q.at_least(map, "area_level", f.area_level, true);
    q.at_least("sentinel_filters", "sentinel_durability", f.sentinel_charge, false);
}

/// A row that is a number of the item, not a mod: one of the site's own filters.
fn item_number(q: &mut Query, id: &str, row: &StatFilter) -> Result<(), Error> {
    if id == "item.heist_target_priceless" {
        q.option("heist_filters", "heist_objective_value", "priceless");
        return Ok(());
    }
    let (group, key) = match id {
        "item.base_percentile" => ("armour_filters", "base_defence_percentile"),
        "item.armour" => ("armour_filters", "ar"),
        "item.evasion_rating" => ("armour_filters", "ev"),
        "item.energy_shield" => ("armour_filters", "es"),
        "item.ward" => ("armour_filters", "ward"),
        "item.block" => ("armour_filters", "block"),
        "item.total_dps" => ("weapon_filters", "dps"),
        "item.physical_dps" => ("weapon_filters", "pdps"),
        "item.elemental_dps" => ("weapon_filters", "edps"),
        "item.crit" => ("weapon_filters", "crit"),
        "item.aps" => ("weapon_filters", "aps"),
        "item.memory_strands" => ("misc_filters", "memory_level"),
        "item.stored_experience" => ("misc_filters", "stored_experience"),
        "item.map_item_quantity" => ("map_filters", "map_iiq"),
        "item.map_atlas_drops" | "item.map_drop_chance" => ("map_filters", "map_bonus"),
        "item.map_item_rarity" => ("map_filters", "map_iir"),
        "item.map_pack_size" => ("map_filters", "map_packsize"),
        "item.map_magic_monsters" => ("map_filters", "map_magic_monsters"),
        "item.map_rare_monsters" => ("map_filters", "map_rare_monsters"),
        "item.map_revives" => ("map_filters", "map_revives"),
        "item.chart_sulphur" => ("map_filters", "chart_sulphur"),
        "item.heist_job_agility" => ("heist_filters", "heist_agility"),
        "item.heist_job_bruteforce" => ("heist_filters", "heist_brute_force"),
        "item.heist_job_counterthaumaturgy" => ("heist_filters", "heist_counter_thaumaturgy"),
        "item.heist_job_deception" => ("heist_filters", "heist_deception"),
        "item.heist_job_demolition" => ("heist_filters", "heist_demolition"),
        "item.heist_job_engineering" => ("heist_filters", "heist_engineering"),
        "item.heist_job_lockpicking" => ("heist_filters", "heist_lockpicking"),
        "item.heist_job_perception" => ("heist_filters", "heist_perception"),
        "item.heist_job_trapdisarmament" => ("heist_filters", "heist_trap_disarmament"),
        "item.heist_wings_revealed" => ("heist_filters", "heist_wings"),
        "item.heist_wings_total" => ("heist_filters", "heist_max_wings"),
        _ => return Ok(()),
    };
    let roll = row.roll.as_ref().ok_or(Error("a number row without its number"))?;
    let (mut min, mut max) = (roll.min, roll.max);
    if id == "item.stored_experience" {
        // The row reads in millions.
        min = min.map(|v| (v * 1e6).floor());
        max = max.map(|v| (v * 1e6).ceil());
    } else if id.starts_with("item.heist_job_") {
        min = min.or(Some(1.0));
    }
    q.range(group, key, min, max);
    Ok(())
}

/// The numbers only PoE 2's items have, which go in after all others.
fn poe2_number(q: &mut Query, row: &StatFilter) {
    let (group, key) = match row.trade_id.first().map_or("", String::as_str) {
        "item.spirit" => ("equipment_filters", "spirit"),
        "item.rune_sockets" => ("equipment_filters", "rune_sockets"),
        "item.gem_sockets" => ("misc_filters", "gem_sockets"),
        _ => return,
    };
    if let Some(roll) = &row.roll {
        q.range(group, key, roll.min, roll.max);
    }
}

/// The open-affix row: how many empty slots, and on which side.
fn open_affix(data: &GameData, q: &mut Query, row: &StatFilter) -> Result<(), Error> {
    let side = match row.option {
        Some(0.0) => "",
        Some(1.0) => "Prefix ",
        Some(2.0) => "Suffix ",
        _ => return Err(Error("an open-affix row without its side")),
    };
    let off = row.disabled;
    let id_of = |ref_: &str| -> Result<String, Error> {
        let ids = ids_of(&pseudo_by_ref(data, ref_)?, ModifierType::Pseudo);
        ids.into_iter().next().ok_or(Error("a pseudo stat without a trade id"))
    };
    let filter = |id: &str, min: Option<f64>, max: Option<f64>| {
        json!({ "id": id, "value": range(min, max), "disabled": off })
    };
    let roll = row.roll.as_ref();
    let wanted = roll.and_then(|r| r.min).filter(|&n| n >= 1.0).map_or(1.0, f64::floor);
    let cap = roll.and_then(|r| r.max).filter(|&max| max >= wanted);
    let and = |filters| Group { kind: "and", value: None, disabled: Some(off), filters, off_first: false };

    let empty = id_of(&format!("# Empty {side}Modifiers"));
    if data.is_poe2() {
        // No bench crafts to count.
        if let Ok(empty) = empty {
            q.groups.push(and(vec![filter(&empty, Some(wanted), cap)]));
        }
        return Ok(());
    }
    let empty = empty?;
    let crafted = id_of(&format!("# Crafted {side}Modifiers"))?;
    let open_on_item = roll.map_or(1.0, |r| r.default.max);
    if wanted > 1.0 || cap.is_some() || open_on_item > 1.0 {
        // That many empty, or one fewer and a crafted mod to take off.
        let either = vec![filter(&empty, Some(wanted), None), filter(&crafted, Some(1.0), None)];
        q.groups.push(count(1.0, Some(off), either));
        if wanted > 1.0 || cap.is_some() {
            q.groups.push(and(vec![filter(&empty, js::truthy(Some(wanted - 1.0)), cap)]));
        }
        return Ok(());
    }
    // One slot: empty or crafted, and not an item with six mods besides.
    let total = id_of("# Modifiers")?;
    for (id, min) in [(&crafted, 1.0), (&total, 6.0)] {
        let filters = vec![filter(&empty, Some(1.0), Some(1.0)), filter(id, Some(min), None)];
        let value = Some(range(Some(1.0), Some(1.0)));
        q.groups.push(Group { kind: "count", value, disabled: Some(off), filters, off_first: false });
    }
    Ok(())
}

fn stat_row(q: &mut Query, row: &StatFilter) {
    if row.map_kind.is_some() {
        map_kind(q, row);
    } else if row.not {
        q.not.extend(Row::of(row).all());
    } else if row.tag == FilterTag::MercenaryPrimary {
        // A warrant is always searched by its main skill.
        q.row(&Row { disabled: false, ..Row::of(row) });
    } else {
        q.row(&Row::of(row));
    }
}

/// An option stat without an option matches nothing, so each influence goes in
/// by its options.
fn map_kind(q: &mut Query, row: &StatFilter) {
    let Some(kind) = row.map_kind.as_ref().filter(|_| !row.disabled) else { return };
    let Some(family) = KIND_FAMILIES.iter().find(|f| f.name == kind.family) else { return };
    // The site knows each option by an id of its own; asked for as a value it finds nothing.
    let light = q.light;
    let by_option = |option: u32| if light { json!({ "id": format!("{}|{option}", family.id) }) } else { json!({ "id": family.id, "value": { "option": option } }) };
    let bare = json!({ "id": family.id });
    match kind.pick.as_str() {
        "off" => {}
        "not" if family.options.is_empty() => q.not.push(bare),
        "not" => q.not.extend(family.options.iter().map(|&o| by_option(o))),
        pick => {
            let list = pick.strip_prefix("has:").filter(|_| !family.options.is_empty());
            let options: Option<Vec<Value>> =
                list.map(|l| l.split(',').filter_map(|o| o.parse().ok()).map(by_option).collect());
            match options {
                None => q.and.push(bare),
                Some(one) if one.len() == 1 => q.and.extend(one),
                Some(some) => q.groups.push(count(1.0, None, some)),
            }
        }
    }
}

/// "Map is occupied by The Purifier".
const GUARDIAN: &str = "implicit.stat_3624393862";

/// Every kind a map can be is an implicit of it: with no other implicits on this one, "no more than its own kinds" leaves
/// out all the rest, the blighted ones too. Said kind by kind the search is too big for the trade site when the player
/// isn't signed in (over 100 by its count). An Elder map's guardian is a line
/// of the same implicit: the site counts the two as one.
fn no_other_kind(q: &mut Query, filters: &ItemFilters, stats: &[FilterOrGroup]) {
    // One the player added is more than its kinds.
    if filters.added_mods.iter().any(|m| m.trade_id.iter().any(|id| id.starts_with("implicit."))) { return }
    let rows = || stats.iter().flat_map(|s| match s { FilterOrGroup::Row(r) => std::slice::from_ref(r), FilterOrGroup::Group(g) => &g.stats[..] });
    let other = |r: &StatFilter| r.map_kind.is_none() && r.trade_id.iter().any(|id| id.starts_with("implicit.") && id.split('|').next() != Some(GUARDIAN));
    if filters.map_unread_implicit || rows().any(other) { return }
    let kinds: Vec<_> = rows().filter(|r| !r.disabled).filter_map(|r| r.map_kind.as_ref()).filter(|k| k.pick != "off").collect();
    if kinds.len() != KIND_FAMILIES.len() || !kinds.iter().any(|k| k.pick == "not") { return }
    let more = kinds.iter().filter(|k| k.pick != "not").count() + 1;
    let is_elder = kinds.iter().any(|k| k.family == "elder" && k.pick == "has:2");
    // No unique map is the Elder's.
    if is_elder && filters.rarity.as_ref().is_some_and(|r| r.disabled || r.value == "nonunique") && let Some(kind) = q.filters.get_mut("type_filters").and_then(|g| g["filters"].as_object_mut()) {
        kind.shift_remove("rarity");
        if kind.is_empty() { q.filters.shift_remove("type_filters"); }
    }
    q.not.retain(|f| !KIND_FAMILIES.iter().any(|k| f["id"].as_str().and_then(|id| id.split('|').next()) == Some(k.id)));
    q.not.push(json!({ "id": "pseudo.pseudo_number_of_implicit_mods", "value": { "min": more } }));
    if let Some(map) = q.filters.get_mut("map_filters").and_then(|g| g["filters"].as_object_mut()) {
        for key in ["map_blighted", "map_uberblighted"] { map.shift_remove(key); }
        if map.is_empty() { q.filters.shift_remove("map_filters"); }
    }
}

fn influence_ref(influence: ItemInfluence) -> &'static str {
    match influence {
        ItemInfluence::Shaper => "Has Shaper Influence",
        ItemInfluence::Crusader => "Has Crusader Influence",
        ItemInfluence::Hunter => "Has Hunter Influence",
        ItemInfluence::Elder => "Has Elder Influence",
        ItemInfluence::Redeemer => "Has Redeemer Influence",
        ItemInfluence::Warlord => "Has Warlord Influence",
    }
}

// ------------------------------------------------------------ mercenaries

/// All of `all`, and at least `min` of `some`: a listing's matches are summed,
/// so each of `all` counts for more than `some` can have to spare.
fn weighted(all: &[&[String]], min: f64, some: &[Vec<String>]) -> Group {
    let weight = (some.len() as f64 - min).max(0.0) + 1.0;
    let mut ids: Vec<&String> = Vec::new();
    for id in all.iter().copied().flatten() {
        ids.extend(std::iter::repeat_n(id, weight as usize));
    }
    ids.extend(some.iter().flatten());
    Group {
        kind: "mercenary",
        value: Some(range(Some(min + all.len() as f64 * weight), None)),
        disabled: Some(false),
        filters: ids.into_iter().map(|id| json!({ "id": id })).collect(),
        off_first: true,
    }
}

/// A skill of the mercenary with its supports.
fn mercenary(q: &mut Query, skill: &StatFilter, stats: &[StatFilter]) -> Result<(), Error> {
    if skill.tag == FilterTag::MercenaryPrimary || !skill.disabled {
        q.row(&Row { disabled: false, ..Row::of(skill) });
    }
    let supports: Vec<&StatFilter> = stats.iter().filter(|s| !s.not && !is_internal(s)).collect();
    // A support is required (1) or one of the optional ones (0).
    let ticked = |option: f64| -> Vec<&StatFilter> {
        supports.iter().copied().filter(|s| !s.disabled && s.option == Some(option)).collect()
    };
    let (optional, required) = (ticked(0.0), ticked(1.0));
    let is_six_link = |s: &StatFilter| s.trade_id.first().is_some_and(|id| id == "item.mercenary_6link");
    let has_six_link = stats.iter().any(is_six_link);
    let nots: Vec<&StatFilter> = stats.iter().filter(|s| has_six_link && s.not && !s.disabled).collect();

    if !skill.disabled && required.len() != 5 {
        for stat in stats {
            if stat.not {
                if !has_six_link && !stat.disabled {
                    q.not.extend(Row::of(stat).all());
                }
            } else if is_six_link(stat) && (!stat.disabled || !nots.is_empty()) {
                six_link(q, skill, stat, &nots, &optional, &required)?;
            }
        }
    }

    if optional.len() >= 2 {
        let ids = |s: &&StatFilter| s.trade_id.clone();
        let mut all = vec![skill.trade_id.as_slice()];
        all.extend(required.iter().map(|s| s.trade_id.as_slice()));
        let some: Vec<Vec<String>> = optional.iter().map(ids).collect();
        q.groups.push(weighted(&all, optional.len() as f64 - 1.0, &some));
        return Ok(());
    }
    let mut filters = Row::of(skill).all();
    for s in &supports {
        let disabled = s.option == Some(0.0) || s.disabled;
        filters.extend(Row { option: None, disabled, ..Row::of(s) }.all());
    }
    let some = !skill.disabled && !required.is_empty();
    q.groups.push(Group {
        kind: "mercenary",
        value: some.then(|| range(Some(1.0 + required.len() as f64), None)),
        disabled: Some(skill.disabled || required.is_empty()),
        filters,
        off_first: false,
    });
    Ok(())
}

/// Five supports of those the skill can have, some of them at their top tier.
fn six_link(
    q: &mut Query,
    skill: &StatFilter,
    row: &StatFilter,
    nots: &[&StatFilter],
    optional: &[&StatFilter],
    required: &[&StatFilter],
) -> Result<(), Error> {
    let canonical = |s: &Stat| s.mercenary.as_ref().and_then(|m| m.canonical.clone());
    let excluded = |first: &Stat| {
        nots.iter().any(|n| n.stat_ref == first.ref_ || canonical(first).as_ref() == Some(&n.stat_ref))
    };
    let mut families = Vec::new();
    for family in &row.families {
        let first = family.first().ok_or(Error("an empty support family"))?;
        if !excluded(first) {
            families.push((first, family));
        }
    }
    let top = |list: &[&StatFilter]| {
        list.iter().filter(|s| s.mercenary.as_ref().is_some_and(|m| m.max_tier)).count() as f64
    };
    let ticked_top = top(required) + if optional.len() >= 2 { top(optional) - 1.0 } else { 0.0 };
    let mut best = row.roll.as_ref().and_then(|r| r.min).map_or(0.0, |min| min.clamp(0.0, 5.0));
    if (row.disabled && !nots.is_empty()) || ticked_top >= best {
        best = 0.0;
    }
    let ids = |s: &Stat| ids_of(s, ModifierType::Pseudo);
    let skill = [skill.trade_id.as_slice()];
    if best < 5.0 {
        let good = |(first, family): &(&std::sync::Arc<Stat>, &Vec<std::sync::Arc<Stat>>)| {
            let synthetic = first.mercenary.as_ref().and_then(|m| m.synthetic_family) == Some(true);
            let lowest = if family.len() < 3 { 0 } else if synthetic { 3 } else { 2 };
            let tier = |s: &Stat| s.mercenary.as_ref().and_then(|m| m.tier).unwrap_or(0);
            family.iter().filter(|s| tier(s) >= lowest).flat_map(|s| ids(s)).collect()
        };
        let some: Vec<Vec<String>> = families.iter().map(good).collect();
        q.groups.push(weighted(&skill, 5.0, &some));
    }
    if best > 0.0 {
        let last = |f: &(_, &Vec<std::sync::Arc<Stat>>)| f.1.last().map(|s| ids(s)).unwrap_or_default();
        let some: Vec<Vec<String>> = families.iter().map(last).collect();
        q.groups.push(weighted(&skill, best, &some));
    }
    Ok(())
}

// ------------------------------------------------------------ what the player adds

/// A mod whose group is gone sits in the first one.
pub fn group_of<'g>(m: &AddedMod, groups: &'g [AddedGroup]) -> Option<&'g AddedGroup> {
    groups.iter().find(|g| g.id == m.group).or(groups.first())
}

fn added_mods(q: &mut Query, filters: &ItemFilters) {
    let first = [AddedGroup { id: 0, kind: AddedGroupType::And, min: None, max: None }];
    let groups = if filters.added_groups.is_empty() { &first[..] } else { &filters.added_groups };
    for group in groups {
        let mine = |m: &&AddedMod| group_of(m, groups).is_some_and(|g| g.id == group.id);
        let mods: Vec<&AddedMod> = filters.added_mods.iter().filter(mine).collect();
        if mods.is_empty() {
            continue;
        }
        let kind = match group.kind {
            AddedGroupType::And => {
                mods.iter().for_each(|m| q.row(&Row::added(m)));
                continue;
            }
            AddedGroupType::Not => {
                mods.iter().for_each(|m| q.not.extend(Row::added(m).all()));
                continue;
            }
            AddedGroupType::If => "if",
            AddedGroupType::Count => "count",
            AddedGroupType::Weight => "weight",
            AddedGroupType::Weight2 => "weight2",
        };
        let is_count = kind == "count";
        let has_range = kind != "if";
        // Count with no min means at least 1.
        let min = group.min.or(is_count.then_some(1.0));
        let mut all = Vec::new();
        for m in &mods {
            for mut filter in Row::added(m).all() {
                if has_range && !is_count {
                    let weight = m.weight.filter(|w| w.is_finite()).unwrap_or(1.0);
                    filter["value"]["weight"] = number(weight);
                }
                all.push(filter);
            }
        }
        q.groups.push(Group {
            kind,
            value: Some(range(min, group.max)).filter(|r| has_range && !r.is_empty()),
            disabled: Some(mods.iter().all(|m| m.disabled)),
            filters: all,
            off_first: false,
        });
    }
}

// ------------------------------------------------------------ pickers and Mageblood

fn picks(q: &mut Query, picker: &PickerFilter) {
    if picker.disabled {
        return;
    }
    let finite = |v: Option<f64>| v.filter(|v| v.is_finite());
    let level = picker.num.filter(|_| picker.kind == PickerKind::Prism);
    let level = level.map_or_else(Map::new, |(min, max)| range(finite(min), finite(max)));
    let filters = |key: &String| -> Vec<Value> {
        let one = |(id, option): (String, Option<f64>)| {
            let mut value: Map<_, _> = option.map(|o| ("option".into(), number(o))).into_iter().collect();
            value.extend(level.clone());
            if let Some(r) = picker.range(key, &id) {
                let (min, max) = (finite(r.min), finite(r.max));
                value.extend(if r.invert { range(max.map(|v| -v), min.map(|v| -v)) } else { range(min, max) });
            }
            json!({ "id": id, "value": value, "disabled": false })
        };
        pickers::key_filters(key).into_iter().map(one).collect()
    };
    // Three of them asked by name say it already.
    if picker.three == Some(true) && picker.needed() < 3 && let Some(id) = picker.kind.three_id(true) {
        q.and.push(json!({ "id": id, "value": { "min": 3 }, "disabled": false }));
    }
    let list = picker.searched();
    if picker.kind == PickerKind::Megalo {
        let (must, want): (Vec<&String>, Vec<&String>) = list.iter().copied().partition(|k| picker.must.contains(k));
        q.and.extend(must.iter().flat_map(|k| filters(k)));
        let left = (picker.needed() as usize).saturating_sub(must.len()).min(want.len());
        if left > 0 {
            q.groups.push(count(left as f64, None, want.iter().flat_map(|k| filters(k)).collect()));
        }
    } else if picker.kind.counts() || picker.has_choice() && picker.needed() < picker.most() {
        if !list.is_empty() {
            q.groups.push(count(f64::from(picker.needed()), None, list.iter().flat_map(|k| filters(k)).collect()));
        }
    } else {
        q.and.extend(list.iter().flat_map(|k| filters(k)));
    }
}

/// "Legacy of #" has an option for each of the 14 legacies, and its value is
/// how many times that legacy is on the belt.
fn mageblood(q: &mut Query, filter: &MagebloodFilter) {
    if filter.disabled {
        return;
    }
    let slots = poe2_rows::LEGACY_SLOTS;
    let id = |legacy: u32| format!("explicit.stat_264262054|{legacy}");
    let there = |legacy: u32| json!({ "id": id(legacy), "disabled": false });
    let picks = &filter.picks[..filter.picks.len().min(slots as usize)];
    q.and.extend(picks.iter().map(|&p| there(p)));
    let extra = filter.extra.min(poe2_rows::max_extra(filter));
    if extra == 0 {
        return;
    }
    // Copies of any legacy at all are a search the site refuses from a player who isn't signed in.
    if (filter.copies_of_picks || q.light) && !picks.is_empty() {
        // N extra copies of one legacy are N + 1 of it: asking for more only makes the search bigger, and the
        // site refuses a big one from a player who isn't signed in.
        let most = if q.light { extra + 1 } else { 4 };
        let copies = |&pick: &u32| (2..=most).map(move |min| (pick, min));
        let copies = picks.iter().flat_map(copies).map(|(pick, min)| json!({ "id": id(pick), "value": { "min": min }, "disabled": false }));
        q.groups.push(count(f64::from(extra), None, copies.collect()));
    } else if !q.light {
        // N copies among 4 lines leave 4 - N different legacies.
        let value = Some(range(None, Some(f64::from(slots - extra))));
        q.groups.push(Group { kind: "count", value, disabled: None, filters: (1..=14).map(there).collect(), off_first: false });
    }
}
