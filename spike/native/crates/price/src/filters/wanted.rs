//! Which rows of a rare start ticked (TypeScript's wanted-mods.ts): the mods its
//! kind of gear is bought for, then the rest by how rare they spawn.

use super::stat_filters::Env;
use super::types::*;
use crate::look::dps::ADDS_CHAOS;
use crate::tables::{Tables, WantedMods};
use std::cmp::Ordering;
use woke_core::js;
use woke_core::parser::item::ParsedItem;
use woke_core::parser::meta::ItemCategory::*;
use woke_core::parser::modifiers::{ModifierType, StatSource};

const MAX_TICKED: usize = 4;
/// A wanted mod ticks down to this tier; any other only at 1 or 2.
const WANTED_MAX_TIER: f64 = 3.0;
pub(super) const CHARM_SLOTS: &str = "Has # Charm Slot";

/// The list for this item's kind of gear; none for jewels, flasks and the like.
pub fn list_for<'a>(env: &Env<'a>) -> Option<&'a WantedMods> { list_of(env.tables, env.item) }
pub fn list_of<'a>(tables: &'a Tables, item: &ParsedItem) -> Option<&'a WantedMods> {
    let group = match item.category.as_ref()? {
        Helmet => "Helmet",
        BodyArmour => "Body Armour",
        Gloves => "Gloves",
        Boots => "Boots",
        Shield | Buckler => "Shield",
        Focus => "Focus",
        Belt => "Belt",
        Amulet => "Amulet",
        Ring => "Ring",
        Quiver => "Quiver",
        Claw | Dagger | OneHandedAxe | OneHandedMace | OneHandedSword | TwoHandedAxe | TwoHandedMace
        | TwoHandedSword | Warstaff | Bow | Spear | Flail | Talisman | Crossbow | Trap => "Attack weapon",
        Wand | Sceptre | RuneDagger | Staff => "Caster weapon",
        _ => return None,
    };
    tables.wanted.get(group)
}

/// The list and the stat data don't always agree on the sign.
fn norm(text: &str) -> String {
    text.replace("+#", "#").trim().to_owned()
}

/// A stat as the list can name it: its ref or any of its wordings.
fn texts(source: &StatSource) -> Vec<String> {
    let stat = &source.stat.stat;
    std::iter::once(&stat.ref_).chain(stat.matchers.iter().map(|m| &m.string)).map(|t| norm(t)).collect()
}

pub fn on_list(list: &[String], source: &StatSource) -> bool {
    let texts = texts(source);
    list.iter().any(|x| texts.contains(&norm(x)))
}

/// Lowest spawn share of a source's stat; infinite when it isn't in the pool.
fn share_of(list: &WantedMods, source: &StatSource) -> f64 {
    let texts = texts(source);
    list.share.iter().filter(|(k, _)| texts.contains(&norm(k))).map(|(_, &v)| v).fold(f64::INFINITY, js::min)
}

/// One of its mods is one its gear is bought for, at a tier a new check ticks.
pub fn is_wanted(row: &StatFilter, list: &WantedMods) -> bool {
    row.sources.iter().any(|s| wants(list, row, s))
}
fn wants(list: &WantedMods, row: &StatFilter, source: &StatSource) -> bool {
    on_list(&list.wanted, source) && is_top(row, source, WANTED_MAX_TIER, Some(list))
}
/// A PoE 2 belt with more than one charm slot sells on it.
pub fn sells_belt(row: &StatFilter) -> bool {
    row.tag == FilterTag::Type(ModifierType::Implicit)
        && row.stat_ref == CHARM_SLOTS
        && row.roll.as_ref().is_some_and(|r| r.value > 1.0)
}

pub(super) fn is_filler(ref_: &str) -> bool {
    (ref_.starts_with("Reflects ") && ref_.ends_with(" to Melee Attackers"))
        || matches!(
            ref_,
            "#% increased Light Radius"
                | "#% increased Stun Duration on Enemies"
                | "#% increased Attribute Requirements"
                | "#% increased Stun and Block Recovery"
        )
}

/// A mod worth ticking the row for. `list` leaves out the mods nobody wants.
pub(super) fn is_top(row: &StatFilter, source: &StatSource, max_tier: f64, list: Option<&WantedMods>) -> bool {
    let info = &source.modifier.info;
    let ref_ = source.stat.stat.ref_.as_str();
    if is_filler(ref_) || list.is_some_and(|l| on_list(&l.never, source)) {
        return false;
    }
    if !matches!(info.kind, ModifierType::Explicit | ModifierType::Fractured)
        || info.tier.is_none_or(|tier| tier > max_tier)
    {
        return false;
    }
    // A hybrid's tier is about its main stat, not the one along for the ride.
    if let [first, _, ..] = &source.modifier.stats[..]
        && first.stat.ref_ != ref_
    {
        return false;
    }
    // Strength in a life total says nothing about the life.
    let has = |text: &str, words: &[&str]| words.iter().any(|w| text.contains(w));
    !(has(&row.stat_ref, &["Life", "Mana"]) && has(ref_, &["Strength", "Intelligence", "Attributes"]))
}

pub(super) fn best_tier(row: &StatFilter, ok: impl Fn(&StatSource) -> bool) -> f64 {
    row.sources.iter().filter(|s| ok(s)).map(|s| s.modifier.info.tier.unwrap_or(9.0)).fold(9.0, js::min)
}
pub(super) fn by_goodness(a: &StatFilter, b: &StatFilter) -> Ordering {
    let goodness = |f: &StatFilter| f.roll.as_ref().and_then(|r| r.goodness).unwrap_or(1.0);
    order(goodness(b), goodness(a))
}
pub(super) fn order(a: f64, b: f64) -> Ordering {
    a.partial_cmp(&b).unwrap_or(Ordering::Equal)
}

/// A row in the player's "Next price checks, tick this mod".
pub fn tick_key(tag: &str, row: &StatFilter) -> String { format!("{tag}|{}", row.stat_ref) }
/// This row was a pseudo total once: a choice saved then still counts.
pub fn was_total(row: &StatFilter) -> bool { row.tag.as_str() == "explicit" && row.stat_ref == "#% increased Movement Speed" }
/// Always (true), Never, or no choice.
pub fn choice(ticks: &std::collections::BTreeMap<String, bool>, row: &StatFilter) -> Option<bool> {
    let old = || was_total(row).then(|| ticks.get(&tick_key("pseudo", row))).flatten();
    ticks.get(&tick_key(row.tag.as_str(), row)).or_else(old).copied()
}

/// Ticks a new rare's rows; false when its gear has no list.
pub(super) fn tick(env: &Env, rows: &mut [StatFilter], groups: &mut [FilterGroup]) -> bool {
    if !env.rare_auto_tick {
        rows.iter_mut().for_each(|f| f.disabled = true);
        groups.iter_mut().for_each(FilterGroup::untick);
        return true;
    }
    let Some(list) = list_for(env) else { return false };
    let property = FilterTag::Property;
    let is_wanted = |f: &StatFilter, s: &StatSource| wants(list, f, s);
    let top = |f: &StatFilter, s: &StatSource| is_top(f, s, 2.0, Some(list));

    // Rows the player's own choice decides take no place from the list, or one each.
    let (open, own): (Vec<usize>, Vec<usize>) = (0..rows.len()).filter(|&i| rows[i].hidden.is_none()).partition(|&i| choice(&env.ticks, &rows[i]).is_none());
    let always = own.iter().filter(|&&i| rows[i].tag != property && choice(&env.ticks, &rows[i]) == Some(true)).count();
    // A total made only of mods its gear never sells on: a weapon's resistances.
    for &i in &open {
        let f = &rows[i];
        if f.tag == FilterTag::Type(ModifierType::Pseudo) && !f.sources.is_empty() && f.sources.iter().all(|s| on_list(&list.never, s)) {
            rows[i].disabled = true;
        }
    }
    // A ticked Total DPS counts the chaos damage already.
    let total = rows.iter().any(|f| !f.disabled && f.trade_id.first().is_some_and(|id| id == "item.total_dps"));
    let having = |test: &dyn Fn(&StatFilter, &StatSource) -> bool| -> Vec<usize> {
        let fits = |&i: &usize| rows[i].tag != property && !(total && rows[i].stat_ref == ADDS_CHAOS) && rows[i].sources.iter().any(|s| test(&rows[i], s));
        open.iter().copied().filter(fits).collect()
    };
    // Wanted mods first, best tier first; then other tier 1-2 mods, rarest first.
    let mut wanted = having(&is_wanted);
    wanted.sort_by(|&a, &b| {
        let tier = |i: usize| best_tier(&rows[i], |s| is_wanted(&rows[i], s));
        order(tier(a), tier(b)).then_with(|| by_goodness(&rows[a], &rows[b]))
    });
    let mut rest = having(&top);
    rest.retain(|i| !wanted.contains(i));
    rest.sort_by(|&a, &b| {
        let share = |i: usize| {
            let tops = rows[i].sources.iter().filter(|s| top(&rows[i], s));
            tops.map(|s| share_of(list, s)).fold(f64::INFINITY, js::min)
        };
        let tier = |i: usize| best_tier(&rows[i], |s| top(&rows[i], s));
        order(share(a), share(b))
            .then_with(|| order(tier(a), tier(b)))
            .then_with(|| by_goodness(&rows[a], &rows[b]))
    });
    let mut picks = wanted;
    picks.extend(rest);
    let charms = open.iter().copied().find(|&i| sells_belt(&rows[i]));
    if let Some(i) = charms.filter(|_| env.item.category == Some(Belt) && env.data.is_poe2()) {
        picks.insert(0, i);
    }
    picks.truncate(MAX_TICKED.saturating_sub(always));
    for &i in &picks {
        rows[i].disabled = false;
    }

    // Default totals give way to picked mods. Properties like DPS don't count.
    let on: Vec<usize> = open.into_iter().filter(|&i| !rows[i].disabled && rows[i].tag != property).collect();
    let extra = (on.len() + always).saturating_sub(MAX_TICKED);
    let totals = on.into_iter().filter(|i| !picks.contains(i));
    let totals: Vec<usize> = totals.filter(|&i| rows[i].tag == FilterTag::Type(ModifierType::Pseudo)).collect();
    for i in totals.into_iter().take(extra) {
        rows[i].disabled = true;
    }
    true
}
