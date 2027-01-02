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

/// The most mods "Best" ticks until the player picks another number, and the numbers there are.
pub const MOST: usize = 4;
pub const MOST_OF: std::ops::RangeInclusive<usize> = 1..=6;
/// Settings › Price check › "Mods ticked on rares": how a new check of a rare starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Start {
    Nothing,
    /// Only what this gear is bought for: resistances, a high life roll, its DPS.
    #[default]
    Obvious,
    /// The best few, filled up with rare mods.
    Best,
}
/// Settings › Price check › "Fractured mods": which of them a new check ticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Fractured {
    /// What this gear is bought for, by the tier and the kinds that count as obvious.
    #[default]
    Good,
    Always,
    Never,
}
/// What "Obvious" can be about, each on or off in the check's own settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { Resistances, Life, Defences, Deflection, /** "% of Armour also applies to Elemental Damage". */ ArmourAsEle, /** Spell damage and extra arrows too. */ Dps, Crit, Levels, /** Boots' speed, and the attack speed of gloves. */ Speed, Suppression, Links, Spirit, Rarity, Attributes }
impl Kind {
    pub const ALL: [Kind; 14] = [Kind::Resistances, Kind::Life, Kind::Defences, Kind::Deflection, Kind::ArmourAsEle, Kind::Dps, Kind::Crit, Kind::Levels, Kind::Speed, Kind::Suppression, Kind::Links, Kind::Spirit, Kind::Rarity, Kind::Attributes];
    /// Its name in the settings.
    pub fn id(self) -> &'static str {
        match self {
            Kind::Resistances => "resistances", Kind::Life => "life", Kind::Defences => "defences", Kind::Deflection => "deflection", Kind::ArmourAsEle => "armour-as-ele", Kind::Dps => "dps", Kind::Crit => "crit", Kind::Levels => "levels", Kind::Speed => "speed",
            Kind::Suppression => "suppression", Kind::Links => "links", Kind::Spirit => "spirit", Kind::Rarity => "rarity", Kind::Attributes => "attributes",
        }
    }
    /// What the game has of it.
    pub fn is_in(self, poe2: bool) -> bool { match self { Kind::Suppression | Kind::Links => !poe2, Kind::Deflection | Kind::ArmourAsEle | Kind::Spirit | Kind::Rarity => poe2, _ => true } }
    pub fn starts_on(self) -> bool { self != Kind::Attributes }
}
/// How "Obvious" is judged.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Obvious { /** A mod counts down to this tier. */ pub tier: f64, kinds: [bool; Kind::ALL.len()] }
impl Default for Obvious { fn default() -> Obvious { Obvious { tier: 3., kinds: Kind::ALL.map(Kind::starts_on) } } }
impl Obvious {
    pub fn has(&self, kind: Kind) -> bool { self.kinds[kind as usize] }
    pub fn set(&mut self, kind: Kind, on: bool) { self.kinds[kind as usize] = on }
}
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
    if env.start == Start::Nothing {
        rows.iter_mut().filter(|f| !f.frac_lead).for_each(|f| f.disabled = true);
        groups.iter_mut().for_each(FilterGroup::untick);
        return true;
    }
    let Some(list) = list_for(env) else { return false };
    if env.start == Start::Obvious { obvious_only(env, rows, groups, list); return true }
    let property = FilterTag::Property;
    let is_wanted = |f: &StatFilter, s: &StatSource| wants(list, f, s);
    let top = |f: &StatFilter, s: &StatSource| is_top(f, s, 2.0, Some(list));

    // Rows the player's own choice decides take no place from the list, or one each.
    // So does a fractured mod that leads.
    let (open, own): (Vec<usize>, Vec<usize>) = (0..rows.len()).filter(|&i| rows[i].hidden.is_none() && !rows[i].frac_lead).partition(|&i| choice(&env.ticks, &rows[i]).is_none());
    let always = own.iter().filter(|&&i| rows[i].tag != property && choice(&env.ticks, &rows[i]) == Some(true)).count()
        + rows.iter().filter(|f| f.frac_lead && !f.disabled).count();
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
    picks.truncate(env.most.saturating_sub(always));
    for &i in &picks {
        rows[i].disabled = false;
    }

    // Default totals give way to picked mods. Properties like DPS don't count.
    let on: Vec<usize> = open.into_iter().filter(|&i| !rows[i].disabled && rows[i].tag != property).collect();
    let extra = (on.len() + always).saturating_sub(env.most);
    let totals = on.into_iter().filter(|i| !picks.contains(i));
    let totals: Vec<usize> = totals.filter(|&i| rows[i].tag == FilterTag::Type(ModifierType::Pseudo)).collect();
    for i in totals.into_iter().take(extra) {
        rows[i].disabled = true;
    }
    true
}

/// A fractured mod's row starts ticked.
pub(super) fn ticks_fractured(env: &Env, row: &StatFilter) -> bool {
    // The player's own Always or Never for this mod goes first.
    if let Some(on) = choice(&env.ticks, row) { return on }
    match env.fractured {
        Fractured::Always => return true,
        Fractured::Never => return false,
        Fractured::Good if env.start == Start::Nothing && env.item.rarity == Some(woke_core::parser::item::ItemRarity::Rare) => return false,
        Fractured::Good => {}
    }
    let by = env.obvious;
    // Nobody made a list for jewels: by their tier alone, and a cluster jewel's by its notables.
    let Some(list) = list_for(env) else {
        return if env.item.category == Some(ClusterJewel) { super::tweaks::is_top_tier_row(env, row) } else { row.sources.iter().any(|s| is_top(row, s, by.tier, None)) };
    };
    row.sources.iter().any(|s| {
        let text = s.stat.stat.ref_.as_str();
        let kind = kind_of(env, text);
        // A listing's item and an essence's mod say no tier: then what the mod is decides.
        let high = is_top(row, s, by.tier, Some(list)) || (s.modifier.info.tier.is_none() && !is_filler(text) && !on_list(&list.never, s));
        high && match kind {
            Some(Kind::Attributes) => by.has(Kind::Attributes),
            // Two resistances in one mod are on no list.
            Some(Kind::Resistances) => by.has(Kind::Resistances) && !env.item.category.as_ref().is_some_and(woke_core::parser::meta::ItemCategory::is_weapon),
            Some(k) => by.has(k) && (on_list(&list.wanted, s) || sells(env, text).is_some()),
            None => on_list(&list.wanted, s),
        }
    })
}
/// The switch of the settings that a mod goes by.
fn kind_of(env: &Env, text: &str) -> Option<Kind> {
    let has = |words: &[&str]| words.iter().any(|w| text.contains(w));
    let weapon = env.item.category.as_ref().is_some_and(woke_core::parser::meta::ItemCategory::is_weapon);
    if let Some(k) = sells(env, text) { return Some(k) }
    if has(&["Resistance"]) { return Some(Kind::Resistances) }
    if has(&["maximum Life"]) { return Some(Kind::Life) }
    if has(&["maximum Energy Shield", "increased Armour", "Evasion Rating"]) { return Some(Kind::Defences) }
    if has(&["Critical Strike Chance", "Critical Hit Chance"]) { return Some(Kind::Crit) }
    if text.starts_with("Adds # to # ") || has(&["Spell Damage"]) || (weapon && has(&["increased Physical Damage", "increased Attack Speed", "increased Elemental Damage with Attack"])) { return Some(Kind::Dps) }
    if has(&["to Strength", "to Dexterity", "to Intelligence", "to all Attributes"]) { return Some(Kind::Attributes) }
    None
}

const DEFENCES: [&str; 4] = ["Armour: #", "Evasion Rating: #", "Energy Shield: #", "Ward: #"];
/// What an obvious row may be besides resistance, life, defences and DPS, per kind of gear.
fn sells(env: &Env, text: &str) -> Option<Kind> {
    let has = |words: &[&str]| words.iter().any(|w| text.contains(w));
    let (poe2, of) = (env.data.is_poe2(), env.item.category.as_ref());
    let suppress = has(&["chance to Suppress Spell"]);
    let spell = has(&["more Spell Damage", "increased Spell Damage"]);
    // On armour, and an amulet's increased Deflection Rating.
    if poe2 && has(&["Deflection Rating", "Damage from Deflected Hits"]) { return Some(Kind::Deflection) }
    if poe2 && has(&["of Armour also applies to Elemental Damage"]) { return Some(Kind::ArmourAsEle) }
    match of {
        Some(Boots) if has(&["increased Movement Speed"]) => Some(Kind::Speed),
        Some(Gloves) if has(&["increased Attack Speed"]) => Some(Kind::Speed),
        Some(Boots | Gloves | Helmet | BodyArmour | Shield | Buckler) if suppress => Some(Kind::Suppression),
        Some(Helmet | BodyArmour | Amulet) if has(&["to Spirit"]) => Some(Kind::Spirit),
        Some(Shield | Buckler) if has(&["to all maximum", "to all Maximum"]) => Some(Kind::Resistances),
        Some(Amulet | Ring) if poe2 && has(&["increased Rarity of Items found"]) => Some(Kind::Rarity),
        Some(Focus | Wand | Sceptre | RuneDagger | Staff) if spell => Some(Kind::Dps),
        Some(Wand | Sceptre | RuneDagger | Staff) if has(&["of Damage as Extra"]) => Some(Kind::Dps),
        Some(Wand | Sceptre | RuneDagger | Staff) if has(&["increased Spirit"]) => Some(Kind::Spirit),
        Some(Quiver) if has(&["additional Arrow"]) => Some(Kind::Dps),
        Some(Boots | Ring | Belt) | None => None,
        Some(c) if c.is_weapon() && has(&["additional Arrow", "additional Projectile", "additional bolt"]) => Some(Kind::Dps),
        _ => text.contains("to Level of ").then_some(Kind::Levels),
    }
}
/// Resistances always, life from its tier up, a defence with two such prefixes, DPS and a high critical chance on weapons, and what `sells`.
fn obvious_only(env: &Env, rows: &mut [StatFilter], groups: &mut [FilterGroup], list: &WantedMods) {
    use woke_core::parser::meta::ItemCategory;
    groups.iter_mut().for_each(FilterGroup::untick);
    let (tier, by) = (env.obvious.tier, env.obvious);
    let caster = matches!(env.item.category, Some(Wand | Sceptre | RuneDagger | Staff));
    let weapon = env.item.category.as_ref().is_some_and(ItemCategory::is_weapon);
    let crit = |text: &str| weapon && (text.contains("Critical Strike Chance") || text.contains("Critical Hit Chance"));
    let attributes = |text: &str| ["Strength", "Dexterity", "Intelligence", "Attributes"].iter().any(|w| text.contains(w));
    // A PoE 1 wand with high added damage is bought to attack with.
    let attack_wand = |row: &StatFilter| !env.data.is_poe2() && env.item.category == Some(Wand) && row.sources.iter().any(|s| s.modifier.info.tier.is_some_and(|t| t <= tier));
    for row in rows.iter_mut().filter(|r| r.hidden.is_none() && !r.frac_lead) {
        let top = |s: &StatSource| is_top(row, s, tier, Some(list));
        let has_top = || row.sources.iter().any(top);
        let text = row.stat_ref.as_str();
        let pseudo = row.tag == FilterTag::Type(ModifierType::Pseudo);
        let on = if let Some(yes) = choice(&env.ticks, row) { yes }
        else if row.tag == FilterTag::Property {
            if DEFENCES.contains(&text) {
                let mut mods: Vec<_> = vec![];
                for s in &row.sources {
                    let info = &s.modifier.info;
                    if info.generation == Some(woke_core::parser::mods::Generation::Prefix) && info.tier.is_some_and(|t| t <= tier) && !mods.iter().any(|m| std::sync::Arc::ptr_eq(m, &s.modifier)) { mods.push(s.modifier.clone()) }
                }
                by.has(Kind::Defences) && mods.len() >= 2
            } else { (text.ends_with("DPS: #") && by.has(Kind::Dps) && !row.disabled && (!caster || attack_wand(row))) || (crit(text) && by.has(Kind::Crit) && has_top()) }
        }
        else if sells_belt(row) { true }
        else if text.contains("Elemental Resistance") && pseudo { by.has(Kind::Resistances) && !weapon }
        else if text.contains("Chaos Resistance") { by.has(Kind::Resistances) && !weapon && has_top() }
        else if text.contains("maximum Life") { by.has(Kind::Life) && !weapon && has_top() }
        else if crit(text) { by.has(Kind::Crit) && !row.in_total && has_top() }
        else if text.starts_with("#% increased Elemental Damage with Attack") { by.has(Kind::Dps) && weapon && !caster && row.sources.iter().any(|s| is_top(row, s, tier.min(2.), Some(list))) }
        // On no list of what sells: its tier says it all.
        else if pseudo && attributes(text) { by.has(Kind::Attributes) && row.sources.iter().any(|s| s.modifier.info.tier.is_some_and(|t| t <= tier)) }
        else { row.sources.iter().any(|s| sells(env, text).or_else(|| sells(env, &s.stat.stat.ref_)).is_some_and(|k| by.has(k)) && top(s)) };
        row.disabled = !on;
    }
    let dps = |r: &StatFilter| r.hidden.is_none() && r.tag == FilterTag::Property && r.stat_ref.ends_with("DPS: #") && choice(&env.ticks, r).is_none();
    if by.has(Kind::Dps) && weapon && !caster && !rows.iter().any(|r| dps(r) && !r.disabled) && let Some(row) = rows.iter_mut().find(|r| dps(r)) { row.disabled = false }
}
