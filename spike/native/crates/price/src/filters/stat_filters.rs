//! An item's mods as search rows (TypeScript's create-stat-filters.ts).

use super::eldritch;
use super::item_filters::{fractured_base, is};
use super::pseudo::{atzoatl, maps, properties, small, totals};
use super::round::{percent_roll, percent_roll_delta, round_roll};
use super::tweaks;
use super::types::*;
use crate::Error;
use crate::tables::Tables;
use std::cell::Cell;
use std::sync::Arc;
use woke_core::data::{Decimals, GameData, Stat, StatBetter};
use woke_core::js;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::meta::ItemCategory::{self, *};
use woke_core::parser::modifiers::{
    ModifierMechanic, ModifierType, StatCalculated, is_option_stat, StatRoll, StatSource, TotalMode, stat_sources_total,
    translate_stat_with_roll,
};
use super::wanted::{Fractured, Start};
use woke_core::parser::mods::apply_incr;

/// What every row of a check is made from.
pub struct Env<'a> {
    pub data: &'a GameData,
    pub tables: &'a Tables,
    pub item: &'a ParsedItem,
    pub start: Start,
    /// The most mods "Best" ticks.
    pub most: usize,
    pub obvious: super::wanted::Obvious,
    pub fractured: super::wanted::Fractured,
    pub map_search: bool,
    /// `Options::ticks`.
    pub ticks: std::collections::BTreeMap<String, bool>,
    next: Cell<u32>,
}

impl<'a> Env<'a> {
    /// `next` is the first row id to give out.
    pub fn new(data: &'a GameData, tables: &'a Tables, item: &'a ParsedItem, next: u32) -> Env<'a> {
        Env { data, tables, item, start: Start::Best, most: super::wanted::MOST, obvious: Default::default(), fractured: super::wanted::Fractured::Always, map_search: false, ticks: Default::default(), next: Cell::new(next) }
    }
    /// The first id not given out.
    pub fn next_id(&self) -> u32 {
        self.next.get()
    }
    pub fn new_id(&self) -> RowId {
        let id = self.next.get();
        self.next.set(id + 1);
        RowId(id)
    }
}

/// The rows as they're being made.
pub struct Ctx<'a> {
    pub env: &'a Env<'a>,
    /// How far around a roll the search looks, in %.
    pub range: f64,
    pub filters: Vec<StatFilter>,
    pub groups: Vec<FilterGroup>,
    /// The summed mods that have no row yet.
    pub lines: Vec<StatCalculated>,
    /// Local mods folded into a property total (Energy Shield, Physical DPS...).
    pub in_total: Vec<StatCalculated>,
}

impl<'a> Ctx<'a> {
    pub fn new(env: &'a Env<'a>, range: f64, lines: Vec<StatCalculated>) -> Ctx<'a> {
        Ctx { env, range, filters: Vec::new(), groups: Vec::new(), lines, in_total: Vec::new() }
    }
    fn push_lines(&mut self) -> Result<(), Error> {
        for line in &self.lines {
            self.filters.push(row_of(self.env, line, self.range)?);
        }
        Ok(())
    }
    /// A PoE 2 line can have no trade id of its kind; such a row can't search.
    fn drop_unsearchable(&mut self) {
        if self.env.data.is_poe2() {
            self.filters.retain(|f| !f.trade_id.is_empty());
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Plain,
    /// A map by its numbers.
    Props,
    Bulk,
}

/// The rows of an item searched as it is: a base, a map, a flask...
pub fn exact_rows(env: &Env, lines: &[StatCalculated], range: f64, mode: Mode) -> Result<Vec<StatFilter>, Error> {
    let item = env.item;
    if item.info.area.as_ref().is_some_and(|a| a.blighted == Some(true)) || is(item, Invitation) {
        return Ok(Vec::new());
    }
    use ModifierType::*;
    let mut keep = vec![Pseudo, Fractured, Enchant, Necropolis, Imbued];
    if item.influences.is_empty()
        && !item.is_fractured
        && !matches!(item.category, Some(Tincture | Idol | Chart))
    {
        keep.push(Implicit);
    }
    let numbered = matches!(item.category, Some(ClusterJewel | Map | HeistContract | HeistBlueprint | Chart | Sentinel));
    let plain_map = is(item, Map) && item.rarity != Some(ItemRarity::Unique) && item.map_completion_reward.is_none();
    let map_mods = plain_map && mode == Mode::Props;
    if (item.rarity == Some(ItemRarity::Magic) && !numbered)
        || (item.rarity == Some(ItemRarity::Rare) && is(item, Idol))
        || map_mods
    {
        keep.push(Explicit);
    }
    if is(item, Flask) {
        keep.push(Crafted);
    }
    let kept = |c: &&StatCalculated| {
        keep.contains(&c.kind)
            || c.sources.iter().any(|s| s.modifier.info.mechanic == Some(ModifierMechanic::RareOnly))
    };
    let range = if mode == Mode::Props { range } else { js::min(2.0, range) };
    let mut ctx = Ctx::new(env, range, lines.iter().filter(kept).cloned().collect());

    properties::base_percentile(&mut ctx, false)?;
    properties::memory_strands(&mut ctx, None)?;
    properties::stored_experience(&mut ctx)?;
    maps::map_rows(&mut ctx, mode == Mode::Bulk)?;
    maps::chart_rows(&mut ctx, mode == Mode::Bulk)?;
    maps::valdo_void(&mut ctx)?;
    ctx.push_lines()?;
    ctx.drop_unsearchable();

    if map_mods {
        for f in &mut ctx.filters {
            f.map_mod = f.is_kind(Explicit) || f.tag == FilterTag::Mechanic(ModifierMechanic::RareOnly);
        }
    }
    if plain_map {
        for f in &mut ctx.filters {
            let line = f.is_kind(Implicit) || f.is_kind(Enchant) || f.tag == FilterTag::Variant;
            f.map_line = line && f.map_kind.is_none() && !f.sources.is_empty();
        }
        // Its influence lines are the kind's three rows.
        if item.info.ref_name == "Map" {
            ctx.filters.retain(|f| !(f.map_line && maps::is_influence_line(&f.stat_ref)));
        }
        maps::mod_families(&mut ctx);
    }

    if item.info.ref_name == "Chronicle of Atzoatl" {
        atzoatl::apply_rules(&mut ctx.filters);
        return Ok(ctx.filters);
    }
    if item.info.ref_name == "Mirrored Tablet" {
        small::reflections(&mut ctx.filters)?;
        return Ok(ctx.filters);
    }

    for f in &mut ctx.filters {
        if f.not || f.valdo_void || f.map_kind.is_some() || f.map_extra {
            continue;
        }
        f.hidden = None;
        if f.map_mod {
            f.disabled = true;
        } else if f.is_kind(Explicit) {
            f.disabled = !f.sources.iter().any(|s| s.modifier.info.tier.is_some_and(|t| t <= 2.0));
        } else if f.tag != FilterTag::Property && !f.is_kind(Pseudo) {
            f.disabled = false;
        }
        if f.stat_ref == "# uses remaining" {
            let roll = f.roll.as_mut().ok_or(Error("uses remaining without a number"))?;
            roll.min = Some(roll.value);
            roll.default = Range { min: roll.value, max: roll.value };
        }
    }

    match item.category {
        Some(ClusterJewel) => tweaks::cluster_jewel(&mut ctx.filters, true)?,
        Some(HeistContract | HeistBlueprint) => small::heist(&mut ctx)?,
        Some(Flask) => {
            tweaks::flask(&mut ctx.filters);
            small::flask_hybrid(&mut ctx)?;
        }
        Some(MemoryLine | SanctumRelic | Charm) => {
            ctx.filters.iter_mut().filter(|f| f.hidden.is_none()).for_each(|f| f.disabled = false);
        }
        Some(Idol) => {
            for f in ctx.filters.iter_mut().filter(|f| f.hidden.is_none()) {
                if f.roll.as_ref().and_then(|r| r.goodness).is_none_or(|g| g >= 0.66) {
                    f.disabled = false;
                }
            }
        }
        _ => {}
    }
    Ok(ctx.filters)
}

/// The rows of a finished item: totals, properties and its mods.
pub fn mod_rows(env: &Env, range: f64) -> Result<Vec<FilterOrGroup>, Error> {
    use ModifierType::*;
    let item = env.item;
    let as_explicit = |c: &StatCalculated| {
        let explicit = c.kind == Fractured && c.stat.trade.ids.has("explicit");
        StatCalculated { kind: if explicit { Explicit } else { c.kind }, ..c.clone() }
    };
    let range = if item.rarity == Some(ItemRarity::Normal) { 100.0 } else { range };
    let mut ctx = Ctx::new(env, range, lines_of(env).iter().map(as_explicit).collect());

    properties::equipment(&mut ctx)?;
    // Only a unique's base roll starts ticked: elsewhere the defence counts it.
    properties::base_percentile(&mut ctx, item.rarity != Some(ItemRarity::Unique))?;
    properties::memory_strands(&mut ctx, Some("hide_memory_strands"))?;

    // The totals are first made without the fractured mod, so it makes no total
    // of its own; then each total that's there counts it too, as the site does.
    let all = leads_by_fractured(env).then(|| ctx.lines.clone());
    let fractured: Vec<_> = if all.is_some() {
        ctx.lines.extract_if(.., |c| all_fractured(&c.sources)).collect()
    } else {
        Vec::new()
    };
    if item.info.ref_name != "Split Personality" {
        let from = ctx.filters.len();
        totals::add_totals(&mut ctx)?;
        if let Some(all) = all.filter(|_| !fractured.is_empty()) {
            count_fractured_in_totals(&mut ctx, from, all)?;
        }
    }
    ctx.lines.extend(fractured);
    if item.unique_base.as_ref().is_some_and(|b| b.ref_name == "Timeless Jewel") {
        small::timeless_jewel(&mut ctx)?;
    }
    if !item.is_fractured && !item.is_corrupted && !item.is_mirrored {
        ctx.lines.retain(|c| c.kind != Fractured);
        ctx.lines.extend(item.stats_by_type.iter().filter(|c| c.kind == Fractured).cloned());
    }
    if item.is_veiled {
        ctx.lines.retain(|c| c.kind != Veiled);
    }
    ctx.push_lines()?;
    if item.is_veiled {
        ctx.filters.iter_mut().for_each(|f| f.disabled = true);
    }

    tweaks::finish(&mut ctx)?;
    if item.is_veiled && env.data.is_poe2() {
        ctx.filters.extend(tweaks::unrevealed_rows(env));
    }
    // Rolls from the data aren't this copy's: nothing is ticked.
    if item.rolls_from_data {
        ctx.filters.iter_mut().for_each(|f| f.disabled = true);
        ctx.groups.iter_mut().for_each(|g| g.meta.disabled = true);
    }
    add_in_total_mods(&mut ctx)?;
    let rows = ctx.filters.into_iter().map(FilterOrGroup::Row);
    Ok(rows.chain(ctx.groups.into_iter().map(FilterOrGroup::Group)).collect())
}

impl Ctx<'_> {
    pub(super) fn drop_unsearchable_rows(&mut self) {
        self.drop_unsearchable();
    }
}

pub fn all_fractured(sources: &[StatSource]) -> bool {
    !sources.is_empty() && sources.iter().all(|s| s.modifier.info.kind == ModifierType::Fractured)
}

/// Each total made from the other mods swaps to its twin made from all of them,
/// keeping its tick: the site's totals, and the number a player reads, count
/// the fractured mod too.
fn count_fractured_in_totals(ctx: &mut Ctx, from: usize, all: Vec<StatCalculated>) -> Result<(), Error> {
    let mut full = Ctx::new(ctx.env, ctx.range, all);
    totals::add_totals(&mut full)?;
    for row in ctx.filters.iter_mut().skip(from).filter(|f| f.is_kind(ModifierType::Pseudo)) {
        let Some(value) = row.roll.as_ref().map(|r| r.value) else { continue };
        let twin = full.filters.iter().find(|g| g.stat_ref == row.stat_ref && g.roll.is_some());
        if let Some(twin) = twin.filter(|t| t.roll.as_ref().is_some_and(|r| r.value != value)) {
            *row = StatFilter { disabled: row.disabled, ..twin.clone() };
        }
    }
    Ok(())
}

/// A finished item's fractured mod is a mod like its others, unless the player's word is Always or Never.
pub(crate) fn leads_by_fractured(env: &Env) -> bool {
    env.item.is_fractured && (env.fractured != Fractured::Good || fractured_base(env.item))
}

/// The item's lines. A fractured mod that doesn't lead adds up with the same stat's other mods.
pub(crate) fn lines_of(env: &Env) -> Vec<StatCalculated> {
    use ModifierType::{Explicit, Fractured};
    let mut lines = env.item.stats_by_type.clone();
    if !env.item.is_fractured || leads_by_fractured(env) {
        return lines;
    }
    for mut line in lines.extract_if(.., |c| c.kind == Fractured && c.stat.trade.ids.has("explicit")).collect::<Vec<_>>() {
        let words = |c: &StatCalculated| c.sources.first().map(|s| s.stat.translation.string.clone());
        let same = |c: &&mut StatCalculated| c.kind == Explicit && c.stat.ref_ == line.stat.ref_ && (!is_option_stat(&line.stat) || words(c) == words(&line));
        if let Some(c) = lines.iter_mut().find(same) {
            c.sources.append(&mut line.sources);
            c.sources.sort_by_key(|s| place_on_item(env.item, std::slice::from_ref(s)));
        } else {
            lines.push(StatCalculated { kind: Explicit, ..line });
        }
    }
    lines.sort_by_key(|c| place_on_item(env.item, &c.sources));
    lines
}

/// A fractured item's fractured rows move to the top under the properties,
/// searching the fractured copy, ticked as the player's "Fractured mods" says.
pub(super) fn promote_fractured(ctx: &mut Ctx) -> Result<(), Error> {
    if !leads_by_fractured(ctx.env) {
        return Ok(());
    }
    let local: Vec<_> = ctx.in_total.extract_if(.., |c| all_fractured(&c.sources)).collect();
    for line in &local {
        ctx.filters.push(row_of(ctx.env, line, ctx.range)?);
    }
    let leads = |f: &mut StatFilter| {
        f.tag != FilterTag::Property && !f.is_kind(ModifierType::Pseudo) && !f.not && all_fractured(&f.sources)
    };
    let mut rows: Vec<_> = ctx.filters.extract_if(.., leads).collect();
    if rows.is_empty() {
        return Ok(());
    }
    for f in &mut rows {
        let ids = f.sources.first().and_then(|s| s.stat.stat.trade.ids.get("fractured"));
        if let Some(ids) = ids.filter(|ids| !ids.is_empty()) {
            f.trade_id = ids.to_vec();
        }
        f.hidden = None;
        f.in_total = false;
        f.frac_lead = true;
        f.disabled = !super::wanted::ticks_fractured(ctx.env, f);
    }
    let (props, rest): (Vec<_>, Vec<_>) =
        std::mem::take(&mut ctx.filters).into_iter().partition(|f| f.tag == FilterTag::Property);
    ctx.filters = props.into_iter().chain(rows).chain(rest).collect();
    Ok(())
}

/// Where the first of these mods stands on the item.
pub(crate) fn place_on_item(item: &ParsedItem, sources: &[StatSource]) -> Option<usize> {
    sources.iter().filter_map(|s| item.new_mods.iter().position(|m| Arc::ptr_eq(m, &s.modifier))).min()
}

/// Rows for lines that a total took in, unticked, with the marks a new check gives them.
pub(crate) fn rows_of_lines(env: &Env, lines: Vec<StatCalculated>, range: f64) -> Result<Vec<StatFilter>, Error> {
    let mut ctx = Ctx::new(env, range, lines);
    ctx.push_lines()?;
    tweaks::finish(&mut ctx)?;
    let mut rows = std::mem::take(&mut ctx.filters);
    // The item's own open sides come along.
    rows.retain(|f| ctx.lines.iter().any(|c| same_line(f, c)));
    for f in &mut rows {
        (f.disabled, f.hidden, f.in_total, f.opened) = (true, None, true, true);
        if env.data.is_poe2() { super::poe2::mark_origin(f) }
    }
    Ok(rows)
}

/// The local mods a property total is made of come back as unticked rows, placed
/// by where their mod sits on the item, so the list reads like the game's tooltip.
fn add_in_total_mods(ctx: &mut Ctx) -> Result<(), Error> {
    let place = |sources: &[StatSource]| place_on_item(ctx.env.item, sources);
    for line in std::mem::take(&mut ctx.in_total) {
        // An uncorrupted fractured mod is also a hidden Fractured row of the same
        // mod; this row replaces it.
        let twin = ctx.filters.iter().position(|f| same_line(f, &line));
        if let Some(at) = twin {
            ctx.filters.remove(at);
        }
        let mut row = row_of(ctx.env, &line, ctx.range)?;
        row.disabled = true;
        row.hidden = None;
        row.in_total = true;
        let mine = place(&line.sources).unwrap_or(usize::MAX);
        let next = ctx.filters.iter().position(|f| {
            f.tag != FilterTag::Property && !f.frac_lead && place(&f.sources).is_some_and(|at| at > mine)
        });
        ctx.filters.insert(next.unwrap_or(ctx.filters.len()), row);
    }
    Ok(())
}

/// The row was made of this very line.
pub(crate) fn same_line(row: &StatFilter, line: &StatCalculated) -> bool {
    row.tag != FilterTag::Property
        && !row.is_kind(ModifierType::Pseudo)
        && row.stat_ref == line.stat.ref_
        && row.sources.len() == line.sources.len()
        && row.sources.iter().zip(&line.sources).all(|(a, b)| {
            Arc::ptr_eq(&a.modifier, &b.modifier) && a.stat.translation.string == b.stat.translation.string
        })
}

/// The trade ids a line searches by; none for a line the site has no stat of.
/// A PoE 2 relic's mods have "sanctum" ids of their own.
pub(crate) fn stat_trade_id(stat: &Stat, kind: ModifierType, category: Option<&ItemCategory>) -> Vec<String> {
    let ids = &stat.trade.ids;
    let sanctum = ids.get("sanctum").filter(|_| category == Some(&SanctumRelic));
    sanctum.or_else(|| ids.get(kind.as_str())).unwrap_or_default().to_vec()
}

/// One summed line as a search row, `percent` around its roll.
pub fn row_of(env: &Env, calc: &StatCalculated, mut percent: f64) -> Result<StatFilter, Error> {
    let item = env.item;
    let StatCalculated { stat, kind, sources } = calc;
    let kind = *kind;
    let first = sources.first().ok_or(Error("a line without a mod"))?;
    let wording = &first.stat.translation;
    let is_option = stat.trade.option == Some(true);
    // A PoE 2 choice with a number of its own (a skill level) searches the number too.
    let option_roll = is_option && env.data.is_poe2() && wording.string.contains('#');
    if option_roll {
        percent = 0.0;
    }
    let mode = if item.info.ref_name == "Mirrored Tablet" { TotalMode::Max } else { TotalMode::Sum };
    let filled = stat_sources_total(sources, mode).map(|r| eldritch::fill_roll(env.tables, item, sources, r));
    let roll = filled.map(|f| f.roll);

    let (text, negate) = if is_option {
        (wording.string.clone(), wording.negates())
    } else {
        let found = translate_stat_with_roll(calc, roll.as_ref()).ok_or(Error("a stat without wordings"))?;
        (found.string, found.negate)
    };
    let mut row = StatFilter::new(
        stat_trade_id(stat, kind, item.category.as_ref()),
        stat.ref_.as_str(),
        text,
        FilterTag::Type(kind),
    );
    row.id = env.new_id();
    if is_option {
        if kind != ModifierType::Enchant {
            row.tag = FilterTag::Variant;
        }
        row.reminder_text = first.stat.stat.reminder_text.clone();
        // PoE 2's choice is the wording's own value; PoE 1 keeps the roll.
        row.option = match wording.value.filter(|_| env.data.is_poe2()) {
            Some(value) => Some(value),
            None => Some(first.contributes.ok_or(Error("a choice without its number"))?.value),
        };
    } else {
        row.oils = small::decode_oils(calc);
        row.reminder_text = sources.iter().find_map(|s| s.stat.stat.reminder_text.clone());
        row.disabled = true;
    }
    row.sources = sources.clone();

    let comparable = stat.better != StatBetter::NotComparable;
    if !comparable {
        if kind != ModifierType::Enchant {
            row.tag = FilterTag::Variant;
        }
        if row.oils.is_empty() {
            row.disabled = false;
        }
    }
    if matches!(kind, ModifierType::Implicit | ModifierType::Explicit) {
        if kind == ModifierType::Explicit
            && let Some(unique) = &item.info.unique
        {
            let variant = match &unique.fixed_stats {
                Some(fixed) => !fixed.contains(&row.stat_ref),
                None => sources.iter().any(|s| s.modifier.info.generation.is_some()),
            };
            if variant {
                row.tag = FilterTag::Variant;
            }
        }
        if let Some(mechanic) = sources.iter().find_map(|s| s.modifier.info.mechanic).filter(|m| *m != ModifierMechanic::Cultivated) {
            row.tag = FilterTag::Mechanic(mechanic);
        }
    }

    if stat.is_named_number() {
        row.trade_id = stat.named_ids(&wording.string, &row.trade_id);
        return Ok(row);
    }
    let Some(filled) = filled.filter(|_| !is_option || option_roll) else { return Ok(row) };
    let roll = filled.roll;
    // What a tablet does to its map is good for the player: Delirium Fog that dissipates 30% slower is wanted as much as it can be.
    let better = if comparable && roll.max < 0.0 && super::item_filters::is_tablet(item) { StatBetter::NegativeRoll } else { stat.better };
    let magic = item.rarity == Some(ItemRarity::Magic);
    if magic && (item.is_unmodifiable || item.is_corrupted || item.is_mirrored) {
        percent = 0.0;
    } else if item.rarity == Some(ItemRarity::Unique)
        || (magic && is(item, Jewel))
        // A total with a T1 fractured mod in it is still a total: normal range.
        || (kind != ModifierType::Pseudo
            && sources.iter().any(|s| {
                s.modifier.info.tier == Some(1.0) && s.modifier.info.kind == ModifierType::Fractured
            }))
    {
        let perfect = match better {
            StatBetter::PositiveRoll => roll.value >= roll.max,
            StatBetter::NegativeRoll => roll.value <= roll.min,
            StatBetter::NotComparable => false,
        };
        if perfect {
            percent = 0.0;
        }
    }

    let goodness = comparable.then(|| {
        if roll.min == roll.max {
            return 1.0;
        }
        let up = (roll.value - roll.min) / (roll.max - roll.min);
        if (better == StatBetter::NegativeRoll) != filled.counts_down { 1.0 - up } else { up }
    });
    let dp = stat.dp.filter(|dp| dp.is_on()).unwrap_or_else(|| {
        Decimals::Flag(sources.iter().any(|s| {
            s.stat.stat.ref_ == stat.ref_ && s.stat.roll.as_ref().is_some_and(|r| r.dp.is_on())
        }))
    });

    // A catalyst scales the tier, but the slider spans what the site holds: from
    // the uncatalysed roll to this item's catalysed one.
    let reach = roll_without_catalyst(sources, mode);
    let floor = |x| percent_roll(x, 0.0, f64::floor, dp);
    let ceil = |x| percent_roll(x, 0.0, f64::ceil, dp);
    let bounds = Range {
        min: floor(js::min(roll.min, reach.map_or(roll.min, |r| r.min))),
        max: ceil(js::max(roll.max, reach.map_or(roll.max, |r| r.max))),
    };
    let mut default = if !comparable {
        Range { min: roll.value, max: roll.value }
    } else if item.rarity == Some(ItemRarity::Unique) {
        let delta = roll.max - roll.min;
        Range {
            min: percent_roll_delta(roll.value, delta, -percent, f64::floor, dp),
            max: percent_roll_delta(roll.value, delta, percent, f64::ceil, dp),
        }
    } else {
        Range {
            min: percent_roll(roll.value, -percent, f64::floor, dp),
            max: percent_roll(roll.value, percent, f64::ceil, dp),
        }
    };
    if filled.fixed_tier {
        default = Range { min: round_roll(roll.value, dp), max: round_roll(roll.value, dp) };
    }
    default.min = js::max(default.min, bounds.min);
    default.max = js::min(default.max, bounds.max);

    let varies = roll.min != roll.max && comparable;
    let plain = reach
        .filter(|r| varies && (r.min > roll.min || r.max < roll.max))
        .map(|r| Range { min: floor(r.min), max: ceil(r.max) });
    let mut out = RowRoll {
        value: round_roll(roll.value, dp),
        min: None,
        max: None,
        default,
        bounds: varies.then_some(bounds),
        plain,
        trade_invert: stat.trade.inverted == Some(true),
        dp: dp.is_on(),
        dp_places: if let Decimals::Places(n) = dp { Some(n) } else { None },
        is_negated: false,
        goodness,
        better: None,
    };
    // An eldritch "every # seconds" counts down: at most, not at least.
    let higher = (better == StatBetter::PositiveRoll) != filled.counts_down;
    if !comparable || higher {
        out.min = Some(default.min);
    }
    if !comparable || !higher {
        out.max = Some(default.max);
    }
    if negate {
        negate_roll(&mut out);
    }
    out.better = Some(match (comparable, out.min) {
        (false, _) => 0,
        (true, Some(_)) => 1,
        (true, None) => -1,
    });
    row.roll = Some(out);
    Ok(row)
}

/// The roll as its negated wording reads it ("20% reduced" for -20% increased).
fn negate_roll(roll: &mut RowRoll) {
    let flip = |r: Range| Range { min: -r.max, max: -r.min };
    roll.trade_invert = !roll.trade_invert;
    roll.is_negated = true;
    roll.bounds = roll.bounds.map(flip);
    roll.plain = roll.plain.map(flip);
    roll.default = flip(roll.default);
    roll.value = -roll.value;
    (roll.min, roll.max) = (roll.max.map(|x| -x), roll.min.map(|x| -x));
}

/// The line's roll with no catalyst quality; `None` if no catalyst raised it.
pub fn roll_without_catalyst(sources: &[StatSource], mode: TotalMode) -> Option<StatRoll> {
    let raised = |s: &StatSource| {
        s.contributes.is_some()
            && js::truthy(s.modifier.info.roll_incr).is_some()
            && s.stat.roll.as_ref().is_some_and(|r| !r.unscalable)
    };
    if !sources.iter().any(raised) {
        return None;
    }
    let plain = |s: &StatSource| {
        let scaled = apply_incr(&s.modifier.info, &s.stat).and_then(|s| s.roll);
        let (Some(counts), Some(raw), Some(scaled)) = (s.contributes, s.stat.roll.as_ref(), scaled) else {
            return s.clone();
        };
        // Totals multiply a source (all resistances count three times): keep that.
        let times = if scaled.max != 0.0 {
            counts.max / scaled.max
        } else if scaled.min != 0.0 {
            counts.min / scaled.min
        } else {
            1.0
        };
        let contributes = StatRoll { value: raw.value * times, min: raw.min * times, max: raw.max * times };
        StatSource { contributes: Some(contributes), ..s.clone() }
    };
    stat_sources_total(&sources.iter().map(plain).collect::<Vec<_>>(), mode)
}
