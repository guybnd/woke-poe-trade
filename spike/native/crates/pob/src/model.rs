//! What a build means, for its window, the loot filter and the price check: which
//! gems go together, which item holds them, what the next stage changes
//! (build-model.ts). Which of its sets is in use is `in_use`.
use crate::gems::{live_gems, main_group};
use crate::in_use::{Loadout, real};
use crate::item::Item;
use crate::parse::{Details, Gem, Group, ItemSet, SkillSet, Slot, Stats};
use regex::Regex;
use std::sync::{Arc, LazyLock};
use woke_base::num::round;

macro_rules! re { ($name:ident, $text:literal) => { static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($text).unwrap()); } }
re!(SWAP, r"(?i)Swap|Set [0-9]");
re!(INSIDE, r"(?i)Abyssal|Socket|Graft");

// ---- items ----

impl Item {
    /// A relic is a unique in another frame.
    pub fn unique(&self) -> bool { matches!(self.rarity.as_str(), "UNIQUE" | "RELIC") }
    /// A unique by its name, anything else by its base.
    pub fn label(&self) -> &str { if self.unique() || self.base.is_empty() { &self.name } else { &self.base } }
    /// The base as filters and the trade site have it; "" for a magic item, whose name holds it.
    /// Guides write a note after some: "Two-Stone Ring (Fire/Cold)".
    pub fn plain_base(&self) -> String {
        re!(AFTER, r"\s+\([^()]*\)\s*$");
        let base = if !self.base.is_empty() { &self.base } else if self.rarity == "NORMAL" { &self.name } else { "" };
        AFTER.replace(base, "").into_owned()
    }
    /// "R-G-B B": the letters of each linked group.
    pub fn socket_groups(&self) -> Vec<Vec<String>> { woke_base::text::trim(&self.sockets).to_lowercase().split_whitespace().map(|g| g.split('-').filter(|c| !c.is_empty()).map(Into::into).collect()).collect() }
}
/// Gear to look for: no weapon you swap to, no abyssal sockets.
pub fn is_gear(slot: &str) -> bool { !SWAP.is_match(slot) && !INSIDE.is_match(slot) }
pub fn is_flask(slot: &str) -> bool { slot.strip_prefix("Flask ").is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit())) }
/// As the inventory reads: weapons and armour, then jewellery, then flasks.
const ORDER: [&str; 16] = ["Weapon 1", "Weapon 2", "Helmet", "Body Armour", "Gloves", "Boots", "Amulet", "Ring 1", "Ring 2", "Ring 3", "Belt", "Flask 1", "Flask 2", "Flask 3", "Flask 4", "Flask 5"];
pub fn gear_order(slot: &str) -> usize { ORDER.iter().position(|s| *s == slot).unwrap_or(ORDER.len()) }
pub fn slot_label(slot: &str) -> &str {
    match slot {
        "Weapon 1" => "Weapon", "Weapon 2" => "Offhand", "Body Armour" => "Body", "Ring 1" => "Ring",
        "Weapon 1 Swap" => "Weapon swap", "Weapon 2 Swap" => "Offhand swap",
        // PoE 2's third.
        "Weapon 1 Set 3" => "Weapon set 3", "Weapon 2 Set 3" => "Offhand set 3",
        s if is_flask(s) => "Flask",
        s => s,
    }
}

// ---- gems ----

/// The active skills, then their supports.
pub fn ordered(g: &Group) -> impl Iterator<Item = &Gem> { live_gems(g).filter(|x| !x.support).chain(live_gems(g).filter(|x| x.support)) }
/// As drawn on the Gear tab: in link order, then those PoB has switched off, which sit in no socket.
pub fn chain(g: &Group) -> Vec<&Gem> {
    if !g.enabled { return g.gems.iter().filter(|x| !x.name.is_empty()).collect() }
    ordered(g).chain(g.gems.iter().filter(|x| !x.enabled && !x.name.is_empty())).collect()
}
fn same(a: &Group, b: &Group) -> bool { std::ptr::eq(a, b) }
/// Every group you socket, for the Leveling tab: the main one, then by item. Not what the tree or a mechanic grants.
pub fn all_links(groups: &[Group]) -> Vec<&Group> {
    let main = main_group(groups);
    let mut rest: Vec<&Group> = groups.iter().filter(|g| !main.is_some_and(|m| same(m, g)) && g.enabled && live_gems(g).next().is_some() && !(g.source.as_ref().is_some_and(|s| !s.is_empty()) && g.slot.is_empty())).collect();
    rest.sort_by_key(|g| if g.slot.is_empty() { ORDER.len() + 1 } else { gear_order(&g.slot) });
    main.into_iter().chain(rest).collect()
}
/// The gems of these sets, each once.
pub fn gems_of(sets: &[&SkillSet]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for g in sets.iter().flat_map(|s| s.groups.iter()).filter(|g| g.enabled).flat_map(live_gems) { if !out.contains(&g.name) { out.push(g.name.clone()) } }
    out
}
/// Of the set in use and those after it: what only earlier ones had is done with.
pub fn wanted(d: &Details, l: &Loadout) -> Vec<String> {
    match &l.skills { Some(s) if s.by_stage => gems_of(&std::iter::once(s.item).chain(s.later.iter().copied()).collect::<Vec<_>>()), _ => gems_of(&real(&d.skill_sets)) }
}

// ---- the gems on the items that hold them ----

#[derive(Debug)]
pub struct Row<'a> { pub slot: &'a str, /** None: the gems name a slot this set of gear leaves empty. */ pub item: Option<&'a Arc<Item>>, pub groups: Vec<&'a Group> }
#[derive(Debug, Default)]
pub struct Layout<'a> { /** The item with the main skill. */ pub main: Option<Row<'a>>, /** Others with gems or sockets, most gems first. */ pub linked: Vec<Row<'a>>, /** With neither. */ pub plain: Vec<Row<'a>>, /** Groups tied to no item. */ pub loose: Vec<&'a Group> }
/// PoB keeps a slot for a group and nothing for a socket. A weapon you swap to
/// shows only with gems in it: most builds keep a stat stick there.
pub fn layout<'a>(slots: &'a [Slot], groups: &'a [Group]) -> Layout<'a> {
    let main_is = main_group(groups);
    let is_main = |g: &Group| main_is.is_some_and(|m| same(m, g));
    let mut rows: Vec<Row> = vec![];
    for s in slots.iter().filter(|s| !INSIDE.is_match(&s.slot)) {
        // One slot twice: the last, where the first was.
        match rows.iter_mut().find(|r| r.slot == s.slot) { Some(r) => r.item = Some(&s.item), None => rows.push(Row { slot: &s.slot, item: Some(&s.item), groups: vec![] }) }
    }
    let mut out = Layout::default();
    for g in groups.iter().filter(|g| g.gems.iter().any(|x| !x.name.is_empty())) {
        if g.slot.is_empty() {
            // Granted by the tree or a mechanic: nothing to socket, unless it's what the build is about.
            if g.source.as_ref().is_none_or(|s| s.is_empty()) || is_main(g) { out.loose.push(g) }
            continue
        }
        match rows.iter_mut().find(|r| r.slot == g.slot) { Some(r) => r.groups.push(g), None => rows.push(Row { slot: &g.slot, item: None, groups: vec![g] }) }
    }
    rows.retain(|r| !r.groups.is_empty() || !SWAP.is_match(r.slot));
    rows.sort_by_key(|r| gear_order(r.slot));
    if let Some(i) = rows.iter().position(|r| r.groups.iter().any(|g| is_main(g))) {
        let mut m = rows.remove(i);
        m.groups.sort_by_key(|g| !is_main(g));
        out.main = Some(m);
    }
    let sockets = |r: &Row| r.item.is_some_and(|i| i.socket_groups().iter().flatten().any(|c| c != "a"));
    let (mut linked, plain) = rows.into_iter().partition::<Vec<_>, _>(|r| !r.groups.is_empty() || sockets(r));
    linked.sort_by_key(|r| std::cmp::Reverse(r.groups.iter().filter(|g| g.enabled).map(|g| live_gems(g).count()).sum::<usize>()));
    (out.linked, out.plain) = (linked, plain);
    out
}

// ---- what the next stage changes ----

/// Gems that come, and those that go.
pub fn gem_change(from: &SkillSet, to: &SkillSet) -> (Vec<String>, Vec<String>) {
    let (before, after) = (gems_of(&[from]), gems_of(&[to]));
    (after.iter().filter(|g| !before.contains(g)).cloned().collect(), before.iter().filter(|g| !after.contains(g)).cloned().collect())
}
/// Slots that hold something new. Whole items compare, since guides call their
/// rares "New Item"; one that moved slot, as rings do, isn't new.
pub fn gear_change<'a>(from: &'a ItemSet, to: &'a ItemSet) -> Vec<(&'a str, Option<&'a Arc<Item>>)> {
    let key = |i: Option<&Arc<Item>>| i.map(|i| serde_json::to_string(&**i).unwrap_or_default());
    let before: Vec<_> = from.slots.iter().map(|s| key(Some(&s.item))).collect();
    let mut slots: Vec<&str> = vec![];
    for s in from.slots.iter().chain(&to.slots).map(|s| s.slot.as_str()).filter(|s| is_gear(s)) { if !slots.contains(&s) { slots.push(s) } }
    slots.sort_by_key(|s| gear_order(s));
    let at = |set: &'a ItemSet, slot: &str| set.slots.iter().find(|s| s.slot == slot).map(|s| &s.item);
    slots.into_iter().filter_map(|slot| {
        let (was, now) = (key(at(from, slot)), at(to, slot));
        let is = key(now);
        (was != is && !(now.is_some() && before.contains(&is))).then_some((slot, now))
    }).collect()
}

// ---- what PoB worked out ----

impl Stats { pub fn get(&self, k: &str) -> Option<f64> { self.0.iter().find(|s| s.0 == k).map(|s| s.1) } }
/// 5604073 is "5.6M", 63487 "63k", 4145 "4,145".
pub fn short(n: f64) -> String {
    let abs = n.abs();
    let one = |x: f64| woke_net::js::to_fixed(x, 1);
    // By the rounded value: 999,600 is "1.0M", not "1000k".
    if one(abs / 1e6).parse::<f64>().is_ok_and(|m| m >= 1000.) { return format!("{}B", one(n / 1e9)) }
    if round(abs / 1e3) >= 1000. { return format!("{}M", one(n / 1e6)) }
    if abs >= 1e4 { return format!("{}k", round(n / 1e3)) }
    let (sign, digits) = (if n <= -0.5 { "-" } else { "" }, (round(n).abs() as i64).to_string());
    let commas: Vec<&str> = digits.as_bytes().rchunks(3).rev().map(|c| std::str::from_utf8(c).unwrap()).collect();
    format!("{sign}{}", commas.join(","))
}
/// PoB fills in full DPS only for skills marked for it, older files lack
/// combined DPS, and a minion build's damage is the minion's: the largest.
pub fn dps(s: &Stats) -> f64 { ["FullDPS", "CombinedDPS", "TotalDPS", "TotalDotDPS", "MinionTotalDPS"].iter().filter_map(|k| s.get(k)).fold(0., f64::max) }
/// "5.6M DPS · 63k EHP", for a list.
pub fn stat_line(s: &Stats) -> String {
    let (dps, ehp) = (dps(s), s.get("TotalEHP").unwrap_or(0.));
    [(dps, "DPS"), (ehp, "EHP")].iter().filter(|x| x.0 != 0.).map(|(n, k)| format!("{} {k}", short(*n))).collect::<Vec<_>>().join(" · ")
}
/// The strip over a build: its name, the value, and for the resists each one.
#[derive(Clone, PartialEq, Debug)]
pub enum Cell { Number(&'static str, String), Resists([f64; 3]) }
pub fn stat_cells(s: &Stats) -> Vec<Cell> {
    let set = |k: &str| s.get(k).filter(|n| *n != 0.);
    let mut out: Vec<Cell> = [("DPS", Some(dps(s)).filter(|n| *n != 0.)), ("Life", set("Life").filter(|n| *n > 1.)), ("ES", set("EnergyShield")), ("EHP", set("TotalEHP"))]
        .into_iter().filter_map(|(k, n)| Some(Cell::Number(k, short(n?)))).collect();
    if let (Some(f), Some(c), Some(l)) = (s.get("FireResist"), s.get("ColdResist"), s.get("LightningResist")) { out.push(Cell::Resists([f, c, l])) }
    out
}

// ---- notes ----

/// "^xFF0000Fire ^7and ice": each part with its colour; none is the panel's own.
pub fn note_runs(raw: &str) -> Vec<(String, Option<u32>)> {
    re!(CODE, r"\^x([0-9a-fA-F]{6})|\^([0-9])");
    // PoB's black and dark grey would vanish on the panel.
    const OF: [Option<u32>; 10] = [None, Some(0xff5555), Some(0x55ff55), Some(0x7f9fff), Some(0xffff55), Some(0xff55ff), Some(0x55ffff), Some(0xffffff), Some(0xb0b0b0), None];
    let readable = |n: u32| { let [_, r, g, b] = n.to_be_bytes().map(f64::from); (0.299 * r + 0.587 * g + 0.114 * b >= 70.).then_some(n) };
    let (mut out, mut colour, mut at) = (vec![], None, 0);
    for c in CODE.captures_iter(raw) {
        let m = c.get(0).unwrap();
        if m.start() > at { out.push((raw[at..m.start()].to_string(), colour)) }
        colour = match c.get(1) { Some(h) => u32::from_str_radix(h.as_str(), 16).ok().and_then(readable), None => OF[c[2].parse::<usize>().unwrap()] };
        at = m.end();
    }
    if at < raw.len() { out.push((raw[at..].to_string(), colour)) }
    out
}
