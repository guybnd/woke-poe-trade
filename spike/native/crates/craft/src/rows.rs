//! Every mod this kind of gear has, as Craft of Exile lists them: on the item, able
//! to roll, special (an essence's or a bone's only) and blocked, with why it's
//! blocked and each tier's chance for the picked currency.
use crate::Str;
use crate::actions::{Action, Group, Op, essence_action};
use crate::engine::{Outcome, essence_outcome, free, homogenises, lines_of, outcome, rarity_for};
use crate::item::{CraftItem, ItemMod, Rarity};
use crate::metamods::{blocked_by, blocks_on, is_block, types_text};
use crate::pool::{CraftMod, Essence, Gen, ModPool, parts, same};
use crate::sim::{is_normal, lord_of, well_chances, well_choices};
use crate::text::{n, no_range, re};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use woke_base::names::by_name;
use woke_net::js::num;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum State { On, Can, Special, Blocked }
/// Why a blocked row can't roll, for its mark: its side is full (the row fades and keeps its odds),
/// its mod group is on the item (a link), the item level is too low, the held orb's grade is too
/// high, or something else (a lock).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock { Full, Group, Level, Grade, Other }

#[derive(Clone, Debug)]
pub struct TierRow { pub data: Arc<CraftMod>, pub chance: Option<f64>, pub too_high: bool, pub on_item: bool, pub below_grade: bool }

#[derive(Clone, Debug)]
pub struct ModRow {
    pub key: String,
    pub side: Gen,
    pub state: State,
    /// As it reads: the item's roll when on it, else the ranges of the tiers it can have.
    pub text: String,
    pub badge: String,
    pub why: String,
    /// The picked currency's chance of adding it (any tier); none: it can't, or no weights.
    pub chance: Option<f64>,
    pub tiers: Vec<TierRow>,
    /// A desecrated mod's lord.
    pub lord: Option<&'static str>,
    /// The mod a click adds (a desecrated one's; tiered rows add from their tiers).
    pub data: Option<Arc<CraftMod>>,
    /// Its mod group; "" for essence-only rows. Rows sharing one exclude each other.
    pub family: Str,
    /// Its tiers' spawn weight that fits the item level: the list's order, steady whatever is held.
    pub weight: f64,
    /// The tiers it can have at this item level: "T1–T9", or "T3".
    pub range: String,
    /// The item's mod this row is, by its place.
    pub on: Option<usize>,
    /// It can roll, but none of its tiers has a known weight: the list shows a dash, never an even share.
    pub unknown: bool,
    pub lock: Option<Lock>,
    /// The item level its lowest tier needs, when that's why it's blocked.
    pub need_level: Option<i32>,
    /// On a full side, its share of the pool once a slot opens there; only while no currency with chances is held.
    pub open: Option<f64>,
}
impl ModRow {
    pub(crate) fn new(key: String, side: Gen, state: State, text: String) -> ModRow {
        ModRow { key, side, state, text, badge: String::new(), why: String::new(), chance: None, tiers: vec![], lord: None, data: None, family: "".into(), weight: 0., range: String::new(), on: None, unknown: false, lock: None, need_level: None, open: None }
    }
}

/// "T1–T9", or "T3".
fn span(tiers: impl Iterator<Item = i32> + Clone) -> String {
    match (tiers.clone().min(), tiers.clone().max()) { (Some(a), Some(b)) => if tiers.count() > 1 { format!("T{a}–T{b}") } else { format!("T{a}") }, _ => String::new() }
}
pub(crate) fn shown(m: &ItemMod) -> String { m.lines.iter().map(|l| re!(r" \((?:desecrated|fractured|crafted)\)$").replace(&no_range(l), "").into_owned()).collect::<Vec<_>>().join("\n") }
pub(crate) fn group_note(m: &ItemMod) -> String { format!("Shares a group with: {}", shown(m).replace('\n', " / ")) }
/// The item's mod that shares a group with these families.
pub(crate) fn rival<'a>(item: &'a CraftItem, families: &[Str]) -> Option<&'a ItemMod> { item.mods.iter().find(|m| m.data.as_ref().is_some_and(|d| d.clashes(families))) }
fn total(chances: impl Iterator<Item = Option<f64>>) -> Option<f64> { chances.flatten().fold(None, |n, p| Some(n.unwrap_or(0.) + p)) }

/// "+(30-49) to maximum Life" from tiers: the lowest low to the highest high.
pub fn range_text<'a>(mods: impl Iterator<Item = &'a CraftMod> + Clone) -> String {
    let number = re!(r"\((-?[0-9.]+)-(-?[0-9.]+)\)|(-?[0-9]+(?:\.[0-9]+)?)");
    let Some(first) = mods.clone().next() else { return String::new() };
    first.text.split('\n').enumerate().map(|(i, line)| {
        // By tier: the line's numbers, each its low and high.
        let all: Vec<Vec<(f64, f64)>> = mods.clone().map(|m| number.captures_iter(m.text.split('\n').nth(i).unwrap_or("")).map(|c| match c.get(3) { Some(v) => (n(v.as_str()), n(v.as_str())), None => (n(&c[1]), n(&c[2])) }).collect()).collect();
        let mut k = 0;
        number.replace_all(line, |_: &regex::Captures| {
            let (lo, hi) = all.iter().filter_map(|t| t.get(k)).fold((f64::INFINITY, f64::NEG_INFINITY), |s, v| (s.0.min(v.0), s.1.max(v.1)));
            k += 1;
            if lo == hi { num(lo) } else { format!("({}-{})", num(lo), num(hi)) }
        }).into_owned()
    }).collect::<Vec<_>>().join("\n")
}

/// Every mod of one side, grouped and explained. `held`: the picked currency's outcome.
pub fn mod_rows(item: &CraftItem, pool: &ModPool, side: Gen, held: Option<&Outcome>) -> Vec<ModRow> {
    let action = held.map(|o| &o.action);
    // What a Homogenising omen matches, while one is on.
    let alike = held.filter(|o| o.ok() && homogenises(&o.omens) && !pool.counts.empty()).map(|_| pool.counts.on(&item.mods));
    let desecrates = action.is_some_and(|a| a.op == Op::Desecrate);
    let held = held.filter(|o| o.has_chances());
    // What "could it roll at all" means: a plain add, any level.
    let any = Action { count: Some(1), ..Action::new(item.game, "plain", "plain", Group::Basic, &[Rarity::Normal, Rarity::Magic, Rarity::Rare], Op::Add, "") };
    let as_is = CraftItem { rarity: if item.rarity == Rarity::Magic { Rarity::Magic } else { Rarity::Rare }, corrupted: false, sanctified: false, ..item.clone() };
    let plain = Some(outcome(&as_is, pool, &any, &[])).filter(Outcome::ok);
    fn chances<'a>(lines: impl Iterator<Item = &'a crate::engine::AddLine>) -> HashMap<*const CraftMod, f64> { lines.flat_map(|l| &l.tiers).filter_map(|t| Some((Arc::as_ptr(&t.0), t.1?))).collect() }
    // The picked currency's chances; with none, each mod's share of the pool, as Craft of Exile shows.
    let chance = held.or(plain.as_ref()).map_or(HashMap::new(), |o| chances(o.lines()));
    let possible: HashSet<*const CraftMod> = plain.iter().flat_map(Outcome::lines).flat_map(|l| &l.tiers).map(|t| Arc::as_ptr(&t.0)).collect();
    let full = free(item)[side] <= 0;
    let blocks = blocks_on(item, &item.mods);
    let min = action.and_then(|a| a.min_level).unwrap_or(0);
    // A full side keeps its odds, faded: each mod's share of the pool as if this side's mods were off the item.
    let opened = if full && held.is_none() {
        let off = CraftItem { mods: item.pick(|i| item.mods[i].side != side || is_block(&item.mods[i])), ..as_is.clone() };
        Some(outcome(&off, pool, &any, &[])).filter(Outcome::ok).map_or(HashMap::new(), |o| chances(o.adds[side].iter()))
    } else { HashMap::new() };
    let of = |from: &HashMap<*const CraftMod, f64>, m: &Arc<CraftMod>| from.get(&Arc::as_ptr(m)).copied();

    let lines = std::mem::take(&mut lines_of(pool.mods.iter().filter(|m| m.side == side).map(|m| (m, None)))[side]);
    let mut rows: Vec<ModRow> = lines.into_iter().map(|l| {
        let on = item.mods.iter().position(|m| l.has(m));
        let mods = || l.tiers.iter().map(|t| &*t.0);
        let fit = || mods().filter(|m| m.level <= item.level);
        let last = mods().last().expect("a ladder has a tier");
        let fits = fit().next().is_some();
        let best = fit().next().unwrap_or(last);
        let can = || l.tiers.iter().any(|t| possible.contains(&Arc::as_ptr(&t.0)));
        let text = match on { Some(i) => shown(&item.mods[i]), None if fits => range_text(fit()), None => range_text([best].into_iter()) };
        let mut row = ModRow::new(format!("{}|{}|{}{}", side.word(), l.family, l.words, if last.pool.is_some() { "|rune" } else { "" }), side, State::Can, text);
        row.chance = total(l.tiers.iter().map(|t| of(&chance, &t.0)));
        row.tiers = l.tiers.iter().map(|(m, _)| TierRow { chance: of(&chance, m), too_high: m.level > item.level, on_item: on.is_some_and(|i| same(&item.mods[i], m)), below_grade: m.level < min, data: m.clone() }).collect();
        row.weight = fit().fold(0., |n, m| n + m.weight);
        row.range = if fits { span(fit().map(|m| m.tier)) } else { format!("T{}", best.tier) };
        row.on = on;
        let blocked = |row: &mut ModRow, lock, badge: String, why: String| { row.state = State::Blocked; row.lock = Some(lock); row.badge = badge; row.why = why };
        if let Some(i) = on {
            row.state = State::On;
            row.badge = match item.mods[i].data.as_ref().map_or(0, |d| d.tier) { 0 => "On item".into(), t => format!("On item T{t}") };
        } else if min > 0 && fits && fit().all(|m| m.level < min) && (can() || (desecrates && full)) {
            // Rolls here, just not with this grade of orb.
            blocked(&mut row, Lock::Grade, format!("Below level {min}"), format!("Every tier that fits item level {} is under this {}'s level {min}: a lower grade can roll it", item.level, if desecrates { "bone" } else { "orb" }));
        } else if can() && alike.is_some_and(|on| !mods().any(|m| pool.counts.share(m, on))) {
            blocked(&mut row, Lock::Other, "No shared type".into(), "Shares no type with a modifier on the item: the omen keeps it out".into());
        } else if row.chance.is_some_and(|p| p > 0.) || can() {
            // Which tiers this press can give.
            row.badge = span(fit().filter(|m| m.level >= min).map(|m| m.tier));
            if row.badge.is_empty() { row.badge = "Can roll".into() }
            row.unknown = row.chance.is_none() && row.weight == 0.;
        } else if !fits {
            blocked(&mut row, Lock::Level, format!("Level {}", last.level), format!("Needs item level {} (this one is {})", last.level, item.level));
            row.need_level = Some(last.level);
        } else if let Some(by) = rival(item, best.families()) {
            blocked(&mut row, Lock::Group, "Blocked".into(), group_note(by));
        } else if mods().all(|m| blocked_by(m, &blocks).is_some()) {
            blocked(&mut row, Lock::Other, "Blocked".into(), format!("The item can't roll {}", types_text(&blocked_by(best, &blocks).into_iter().collect::<Vec<_>>(), "and")));
        } else if full {
            blocked(&mut row, Lock::Full, if side == Gen::Prefix { "Prefixes full" } else { "Suffixes full" }.into(), if !item.corrupted && rarity_for(item, side, false).is_some() { "Adding it by hand makes the item Rare".into() } else { format!("Room opens if a {} is removed", side.word()) });
            if held.is_none() {
                row.open = total(l.tiers.iter().map(|t| of(&opened, &t.0)));
                row.unknown = row.open.is_none() && row.weight == 0.;
            }
        } else { blocked(&mut row, Lock::Other, "Not now".into(), "Not on this item now".into()) }
        row.family = l.family;
        row
    }).collect();
    essence_only(item, pool, side, &mut rows);
    rows
}

/// Essence-only mods: what no orb rolls here.
fn essence_only(item: &CraftItem, pool: &ModPool, side: Gen, rows: &mut Vec<ModRow>) {
    struct Kind<'a> { e: &'a Essence, names: Vec<&'a str>, alloy: bool }
    let normal: HashSet<&str> = pool.mods.iter().filter(|m| m.side == side && m.pool.is_none()).map(|m| &*m.words).collect();
    let mut kinds: Vec<Kind> = vec![];
    // Every rank of each type on this kind of item.
    let mut ranks: HashMap<&str, HashSet<&str>> = HashMap::new();
    for e in &pool.essences { ranks.entry(essence_type(&e.essence)).or_default().insert(&e.essence); }
    // The Abyss's mark goes on either side: listed under both.
    for e in pool.essences.iter().filter(|e| e.sides.contains(&side) && !normal.contains(&*e.words)) {
        match kinds.iter_mut().find(|k| k.e.words == e.words) {
            Some(k) => { if !k.names.contains(&&*e.essence) { k.names.push(&e.essence) } k.alloy &= e.alloy }
            None => kinds.push(Kind { e, names: vec![&e.essence], alloy: e.alloy }),
        }
    }
    for k in kinds {
        let on = item.mods.iter().position(|m| !(m.crafted && item.game == woke_core::Game::Poe1) && m.data.as_ref().is_some_and(|d| d.words == k.e.words && d.pool.is_none()));
        // "Screaming Essence of Greed" and its other ranks are one essence here when every
        // rank gives the mod; else the ranks that do ("Perfect Essence of Ruin").
        let mut names: Vec<&str> = vec![];
        for name in &k.names {
            let t = essence_type(name);
            let say = if ranks[t].iter().all(|n| k.names.contains(n)) { t } else { name };
            if !names.contains(&say) { names.push(say) }
        }
        let mut row = ModRow::new(format!("{}|essence|{}", side.word(), k.e.words), side, if on.is_some() { State::On } else { State::Special }, k.e.text.to_string());
        row.badge = if on.is_some() { "On item" } else if k.alloy { "Alloy" } else { "Essence" }.into();
        row.why = format!("Only from {}", names.join(", "));
        row.on = on;
        rows.push(row);
    }
}

/// The essences that give an essence-only row's mod, best first.
pub fn essences_for<'a>(key: &str, pool: &'a ModPool) -> Vec<&'a Essence> {
    let Some((side, words)) = key.split_once("|essence|") else { return vec![] };
    let mut out: Vec<&Essence> = pool.essences.iter().filter(|e| *e.words == *words && e.sides.iter().any(|g| g.word() == side)).collect();
    out.sort_by_key(|e| -e.level);
    out
}
/// Whether an essence-only row's mod can go on the item now: some essence that gives it passes
/// (a Perfect one on a full side removes a mod itself).
pub fn essence_row_open(item: &CraftItem, pool: &ModPool, key: &str) -> bool {
    essences_for(key, pool).iter().any(|e| essence_outcome(item, pool, e, &essence_action(e, item.game), &[]).ok())
}

/// "Screaming Essence of Greed" is "Essence of Greed".
pub fn essence_type(name: &str) -> &str {
    ["Whispering ", "Muttering ", "Weeping ", "Wailing ", "Screaming ", "Shrieking ", "Deafening ", "Lesser ", "Greater ", "Perfect "].iter().find_map(|r| name.strip_prefix(r)).unwrap_or(name)
}
pub fn essence_rank(name: &str) -> &str { name[..name.len() - essence_type(name).len()].trim() }

/// The badge of the mods only an Altered Collarbone brings.
pub const OTHERWORLDLY: &str = "Otherworldly";
/// PoE 2's desecrated pool, by side: on the item, blocked, and the chance to be among the Well's three.
pub fn bone_rows(item: &CraftItem, pool: &ModPool, side: Gen) -> Vec<ModRow> {
    let veiled = item.mods.iter().position(|m| m.unrevealed && m.side == side);
    let has = item.mods.iter().any(|m| m.desecrated);
    let choices = veiled.map_or(vec![], |v| well_choices(item, pool, v));
    // Each choice's chance to be among the Well's three.
    let chances = well_chances(&choices, pool);
    let mut rows: Vec<ModRow> = pool.bones(true).filter(|d| d.side == side).map(|d| {
        let on = item.mods.iter().position(|m| same(m, d));
        let share = choices.iter().position(|c| c.iter().any(|m| Arc::ptr_eq(m, d))).map(|i| chances[i]);
        let in_well = share.is_some();
        let (lord, otherworldly) = (lord_of(d), pool.is_otherworldly(d));
        let state = if on.is_some() { State::On } else if in_well || (veiled.is_none() && !has && rival(item, d.families()).is_none()) { State::Can } else { State::Blocked };
        let mut row = ModRow::new(format!("{}|des|{}|{}", side.word(), d.name, d.text), side, state, on.map_or_else(|| d.text.to_string(), |i| shown(&item.mods[i])));
        row.badge = if otherworldly { OTHERWORLDLY } else { lord.unwrap_or("Abyss") }.into();
        row.why = if on.is_some() { "On the item".into() } else if let Some(by) = rival(item, d.families()) { group_note(by) } else if veiled.is_some() && !in_well && otherworldly { if veiled.is_some_and(|v| item.mods[v].veil.is_none()) { "Only if an Altered Collarbone was used" } else { "Only an Altered Collarbone brings it" }.into() } else if veiled.is_some() && !in_well { "Not allowed by this bone or omen".into() } else if veiled.is_none() && has { "Has a desecrated modifier already: one an item".into() } else { String::new() };
        row.chance = share;
        row.lord = lord;
        row.data = Some(d.clone());
        row.on = on;
        row
    }).collect();
    let name = |r: &ModRow| r.lord.unwrap_or("null");
    rows.sort_by(|a, b| b.chance.unwrap_or(0.).total_cmp(&a.chance.unwrap_or(0.)).then_with(|| by_name(name(a), name(b))));
    // The item's own mods the Well can also show: after the desecrated ones. A click would add one
    // tier of a range, so these rows only show (the list above adds it).
    rows.extend(choices.iter().zip(&chances).filter(|c| is_normal(pool, c.0)).map(|(tiers, share)| {
        let (best, worst) = (&tiers[0], &tiers[tiers.len() - 1]);
        let mut row = ModRow::new(format!("{}|well|{}|{}", side.word(), best.family, best.words), side, State::Can, range_text(tiers.iter().map(|m| &**m)));
        row.badge = "Normal".into();
        if tiers.len() > 1 { row.why = format!("Any of T{}–T{}{}", best.tier, worst.tier, if tiers.iter().any(|m| m.weight > 0.) { ", by weight" } else { "" }) }
        row.chance = Some(*share);
        row
    }));
    rows
}

/// The mods runes unlock (PoE 2's Soul, Decay ...) while none is in, by pool: each one's share of those
/// that fit the item level. Once the rune is in they are among the item's own (`ModPool::opened`).
pub fn pool_rows(item: &CraftItem, pool: &ModPool, side: Gen) -> Vec<(Str, Vec<ModRow>)> {
    let room = rarity_for(item, side, false).is_some();
    let mut names: Vec<&Str> = vec![];
    for p in pool.unlocked.iter().filter_map(|m| m.pool.as_ref()) { if !names.contains(&p) { names.push(p) } }
    names.into_iter().filter_map(|name| {
        let mods = || pool.unlocked.iter().filter(|m| m.pool.as_ref() == Some(name) && m.side == side);
        mods().next()?;
        let fitting = mods().filter(|m| m.level <= item.level).map(|m| m.weight).sum::<f64>();
        let lines = std::mem::take(&mut lines_of(mods().map(|m| (m, None)))[side]);
        let mut rows: Vec<ModRow> = lines.into_iter().map(|l| {
            let fit = || l.tiers.iter().map(|t| &*t.0).filter(|m| m.level <= item.level);
            let last = &*l.tiers[l.tiers.len() - 1].0;
            let count = fit().count();
            let on = item.mods.iter().position(|m| l.has(m));
            let by = if on.is_none() { rival(item, &parts(&l.family)) } else { None };
            let state = if on.is_some() { State::On } else if count == 0 || by.is_some() || !room { State::Blocked } else { State::Can };
            let text = match on { Some(i) => shown(&item.mods[i]), None if count > 0 => range_text(fit()), None => range_text([last].into_iter()) };
            let mut row = ModRow::new(format!("{}|pool|{name}|{}", side.word(), l.words), side, state, text);
            let low = count == 0;
            row.badge = if on.is_some() { "On item".into() } else if low { format!("Level {}", last.level) } else { span(fit().map(|m| m.tier)) };
            row.why = if on.is_some() { String::new() } else if low { format!("Needs item level {} (this one is {})", last.level, item.level) } else { by.map_or(String::new(), group_note) };
            row.chance = (on.is_none() && !low).then(|| fit().map(|m| m.weight).sum::<f64>() / fitting);
            row.tiers = l.tiers.iter().map(|(m, _)| { let too_high = m.level > item.level; TierRow { chance: (!too_high).then(|| m.weight / fitting), too_high, on_item: on.is_some_and(|i| same(&item.mods[i], m)), below_grade: false, data: m.clone() } }).collect();
            row.on = on;
            row
        }).collect();
        rows.sort_by(|a, b| b.chance.unwrap_or(0.).total_cmp(&a.chance.unwrap_or(0.)));
        Some((name.clone(), rows))
    }).collect()
}

/// A type's essences across the ranks (none: it lacks that one). A type whose ranks land on
/// different sides (PoE 2's Perfect Essence of Command is a suffix on a sceptre) has a row for each.
#[derive(Clone, Debug)]
pub struct GridRow<'a> { pub kind: &'a str, pub side: Gen, pub cells: Vec<Option<&'a Essence>> }
#[derive(Clone, Debug)]
pub struct EssenceGrid<'a> {
    /// Each rank column's head: its numeral, and its name for the hover.
    pub heads: Vec<(&'static str, &'static str)>,
    /// Prefixes first.
    pub rows: Vec<GridRow<'a>>,
    /// Those whose type has one rank only, for one row of their own, and that row's name.
    pub single: Vec<&'a Essence>,
    pub single_name: &'static str,
    /// They have no ranks: one each.
    pub alloys: Vec<&'a Essence>,
}
/// Ranks low to high, as each game names them; the plain name sits between Lesser and Greater in
/// PoE 2, and holds PoE 1's corrupted essences at the end. `all`: every essence of this gear, `list`: those to show.
pub fn essence_grid<'a>(list: &[&'a Essence], all: &'a [Essence]) -> EssenceGrid<'a> {
    let once = |l: &mut Vec<&'a Essence>| { let mut seen = HashSet::new(); l.retain(|e| seen.insert(e.essence.clone())) };
    let mut alloys: Vec<&Essence> = list.iter().copied().filter(|e| e.alloy).collect();
    alloys.sort_by(|a, b| by_name(&a.essence, &b.essence));
    once(&mut alloys);
    let mut ranks_of: HashMap<&str, HashSet<&str>> = HashMap::new();
    for e in all.iter().filter(|e| !e.alloy) { ranks_of.entry(essence_type(&e.essence)).or_default().insert(essence_rank(&e.essence)); }
    let poe2 = ranks_of.values().flatten().any(|r| matches!(*r, "Lesser" | "Greater" | "Perfect"));
    let order: &[&'static str] = if poe2 { &["Lesser", "", "Greater", "Perfect"] } else { &["Whispering", "Muttering", "Weeping", "Wailing", "Screaming", "Shrieking", "Deafening", ""] };
    let (mut single, ranked): (Vec<&Essence>, Vec<&Essence>) = list.iter().copied().filter(|e| !e.alloy).partition(|e| ranks_of.get(essence_type(&e.essence)).is_some_and(|r| r.len() == 1));
    once(&mut single);
    let ranks: Vec<usize> = (0..order.len()).filter(|&i| ranked.iter().any(|e| essence_rank(&e.essence) == order[i])).collect();
    let mut rows: Vec<GridRow> = vec![];
    for e in ranked {
        let Some(at) = ranks.iter().position(|&i| order[i] == essence_rank(&e.essence)) else { continue };
        let kind = essence_type(&e.essence);
        let row = match rows.iter().position(|r| r.kind == kind && r.side == e.side) { Some(i) => i, None => { rows.push(GridRow { kind, side: e.side, cells: vec![None; ranks.len()] }); rows.len() - 1 } };
        rows[row].cells[at].get_or_insert(e);
    }
    rows.sort_by_key(|r| r.side == Gen::Suffix);
    const ROMAN: [&str; 8] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII"];
    let heads = ranks.iter().map(|&i| (ROMAN[i], if order[i].is_empty() { if poe2 { "Essence" } else { "Plain" } } else { order[i] })).collect();
    EssenceGrid { heads, rows, single, single_name: if poe2 { "One of a kind" } else { "Corrupted" }, alloys }
}

/// Which columns a list's rows need: the fold caret only when some row has tiers to open; the tier
/// only when its labels say something (not "T1" on every row, as on jewels); the odds only when
/// some row has a number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Columns { pub caret: bool, pub tier: bool, pub odds: bool }
/// A special row is an essence's own mod: it shows that essence's icon.
pub fn tier_label(r: &ModRow) -> &str {
    match r.state { State::Special => "", State::On => r.badge.strip_prefix("On item ").unwrap_or(&r.badge), _ => if r.range.is_empty() { &r.badge } else { &r.range } }
}
pub fn columns<'a>(rows: impl Iterator<Item = &'a ModRow> + Clone) -> Columns {
    let mut labels = rows.clone().map(tier_label);
    let first = labels.next();
    let caret = rows.clone().any(|r| r.tiers.len() > 1);
    Columns { caret, tier: caret || rows.clone().any(|r| r.state == State::Special) || labels.any(|l| Some(l) != first), odds: rows.clone().any(|r| r.chance.or(Some(0.)) > Some(0.) || r.open.is_some_and(|p| p > 0.)) }
}

/// Why a row can't roll now, for its lock. `full`: an essence-only row with no room and no essence that makes some itself.
pub fn lock_text(r: &ModRow, full: bool) -> Option<String> {
    if r.state == State::Blocked { return Some(if r.why.is_empty() { r.badge.clone() } else { format!("{}: {}", r.badge, r.why) }) }
    full.then(|| format!("{} full: room opens if one is removed", if r.side == Gen::Prefix { "Prefixes" } else { "Suffixes" }))
}
/// Which mark a row that can't roll shows: a full side shows its faded odds instead of a lock.
pub fn lock_mark(r: &ModRow, full: bool) -> Option<Lock> {
    let lock = if r.state == State::Blocked { r.lock.unwrap_or(Lock::Other) } else if full { Lock::Full } else { return None };
    // No odds to fade (a currency's chances show, or an essence-only row): the lock stays.
    Some(if lock == Lock::Full && r.open.is_none() && !r.unknown { Lock::Other } else { lock })
}
/// The rows that exclude this one (one mod group), by their place.
pub fn clashes(rows: &[ModRow], at: usize) -> Vec<usize> {
    let own = parts(&rows[at].family);
    if own.is_empty() { return vec![] }
    (0..rows.len()).filter(|&i| rows[i].key != rows[at].key && parts(&rows[i].family).iter().any(|p| own.contains(p))).collect()
}
/// The chance of the new mod landing on this side.
pub fn side_chance(rows: &[ModRow]) -> Option<f64> {
    Some(rows.iter().filter(|r| r.state == State::Can).fold(0., |n, r| n + r.chance.unwrap_or(0.))).filter(|p| *p > 0.)
}
