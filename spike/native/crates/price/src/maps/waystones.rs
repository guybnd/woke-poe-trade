//! PoE 2's Planner: waystones with so many mods that add what you're after
//! (TypeScript's poe2/planner.ts). The counting is plan.rs's.
use super::num;
use super::plan::{Counts, Row, Search, Texts, Ticked, is_ticked, stash, the_best, trade_stats, whole};
use super::poe2::Family;
use super::settings::{Rating, Ratings};
use super::token::{Others, at_least, unique};
use serde_json::{Map, Value, json};
use std::collections::HashSet;
use woke_core::GameData;

/// What a waystone mod can add, as the file names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reward { Rarity, Pack, Monsters, Effect, Waystones }
impl Reward {
    /// As they stand on a row.
    pub const ALL: [Reward; 5] = [Reward::Rarity, Reward::Pack, Reward::Monsters, Reward::Effect, Reward::Waystones];
    pub fn key(self) -> &'static str { ["rarity", "pack", "magicRare", "effect", "waystones"][self as usize] }
    pub fn of(key: &str) -> Option<Reward> { Reward::ALL.into_iter().find(|r| r.key() == key) }
    /// As the tooltip says it: "15% more Waystones found".
    pub fn word(self) -> &'static str { ["Item Rarity", "Pack Size", "Monster Rarity", "Monster Effectiveness", "Waystones Found"][self as usize] }
    pub fn from(self, m: &Family) -> f64 { m.reward(self.key()).unwrap_or(0.) }
}
/// What a waystone or tablet says besides its mods, with every tablet's implicit.
pub const POE2_TOOLTIP: [&str; 40] = [
    "item class: waystones",
    "item class: tablet",
    "rarity: rare",
    "rarity: magic",
    "rarity: normal",
    "waystone (tier 16)",
    "waystone tier: 16",
    "revives available: 2",
    "item rarity: +100%",
    "pack size: +100%",
    "magic monsters: +100%",
    "rare monsters: +100%",
    "monster rarity: +100%",
    "monster effectiveness: +100%",
    "waystone drop chance: +100%",
    "item level: 80",
    "corrupted",
    "unidentified",
    "rarity: unique",
    "can be used in a map device, allowing you to enter a map. waystones can only be used once.",
    "can be used in a personal map device to add modifiers to a map.",
    "10 uses remaining",
    "note: ~price 1 exalted",
    "breach tablet",
    "delirium tablet",
    "ritual tablet",
    "expedition tablet",
    "abyss tablet",
    "irradiated tablet",
    "overseer tablet",
    "temple tablet",
    "precursor tablet",
    "adds abysses to a map",
    "adds an otherworldy breach to a map",
    "adds a mirror of delirium to a map",
    "adds a kalguuran expedition to a map",
    "adds irradiated to a map",
    "empowers the map boss of a map",
    "adds ritual altars to a map",
    "adds vaal beacons to a map",
];

/// Monsters' effectiveness is a cost, not a goal.
pub const GOALS: [Reward; 4] = [Reward::Rarity, Reward::Pack, Reward::Waystones, Reward::Monsters];
#[derive(Debug, Clone, PartialEq)]
pub struct Plan { pub goal: Reward, pub counts: Counts, /** The least the waystone's own total may be; 0 for any. */ pub total: f64, /** The least tier in the trade search; 0 for any. */ pub tier: f64 }
impl Plan {
    pub fn read(saved: &Value) -> Plan {
        let n = |k: &str, new: f64| saved[k].as_f64().unwrap_or(new);
        Plan { goal: saved["goal"].as_str().and_then(Reward::of).filter(|g| GOALS.contains(g)).unwrap_or(Reward::Rarity), counts: Counts::read(saved), total: n("total", 0.), tier: n("tier", 15.) }
    }
}
fn row(at: usize, m: &Family, value: f64) -> Row {
    Row { at, key: m.key().into(), prefix: m.prefix(), desecrated: m.desecrated(), value, lines: m.lines.clone(), wordings: vec![m.key().into()], trade: None }
}
pub fn rows(mods: &[Family], goal: Reward) -> Vec<Row> { the_best(mods.iter().enumerate().map(|(i, m)| row(i, m, goal.from(m))).collect()) }
/// Mods the list leaves out that are rated Bad: the searches avoid them all the same.
pub fn rated_avoid(mods: &[Family], listed: &[Row], ratings: &Ratings) -> Vec<Row> {
    mods.iter().enumerate().filter(|(_, m)| ratings.get(m.key()) == Some(Rating::Deadly) && !listed.iter().any(|r| r.key == m.key())).map(|(i, m)| row(i, m, 0.)).collect()
}

/// A goal can have over twenty mods, too many for a stash search. So only the
/// best start ticked: at most eight, and no more than fit. The others are left out,
/// neither counted nor avoided, until they're ticked or unticked by hand.
#[derive(Debug, Clone, PartialEq)]
pub struct Ticks { pub ticked: Ticked, /** What the searches see. */ pub seen: Vec<Row>, pub left: HashSet<String> }
pub fn ticks(rows: &[Row], plan: &Plan, ratings: &Ratings, mods: &[Family], avoid: &[Row], texts: &Texts) -> Ticks {
    let c = &plan.counts;
    let by_hand = |r: &Row| c.on.contains(&r.key) || c.off.contains(&r.key);
    let on = |r: &&Row| is_ticked(r, c, ratings);
    let free: Vec<&Row> = rows.iter().filter(|r| !by_hand(r)).filter(on).collect();
    let at = |n: usize| {
        let ticked: Ticked = rows.iter().filter(|r| by_hand(r)).filter(on).chain(free[..n].iter().copied()).map(|r| r.key.clone()).collect();
        Ticks { seen: rows.iter().filter(|r| ticked.contains(&r.key) || !on(r)).cloned().collect(), left: free[n..].iter().map(|r| r.key.clone()).collect(), ticked }
    };
    let most = free.len().min(8);
    (0..=most).rev().map(at).find(|t| stash_waystones(&t.seen, &t.ticked, plan, mods, avoid, texts).usable()).unwrap_or_else(|| at(most))
}
/// The line of the waystone with a goal's total. Old ones have "Rare Monsters" where "Monster Rarity" is now.
/// A real plus: "-60%" never meets a minimum.
pub fn total_prefix(goal: Reward) -> &'static str {
    match goal { Reward::Rarity => r"em rarity: \+", Reward::Pack => r"ck size: \+", Reward::Waystones => r"op chance: \+", _ => r"(ster rarity|re monsters): \+" }
}
pub fn stash_waystones(rows: &[Row], ticked: &Ticked, plan: &Plan, mods: &[Family], avoid: &[Row], texts: &Texts) -> Search {
    let token = |r: &Row, least: usize| texts.get(r, least, || {
        let mine = r.lines.join("\n").to_lowercase();
        let others: Vec<String> = mods.iter().map(|m| m.lines.join("\n")).filter(|m| m.to_lowercase() != mine).collect();
        // A line another mod has too can't stand for this one.
        let shared: HashSet<String> = others.iter().flat_map(|o| o.split('\n')).map(str::to_lowercase).collect();
        let own: Vec<&str> = r.lines.iter().map(String::as_str).filter(|l| !shared.contains(&l.to_lowercase())).collect();
        let text = if own.is_empty() { r.lines.join("\n") } else { own.join("\n") };
        unique(&text, &Others::new(others.iter().map(String::as_str).chain(POE2_TOOLTIP), false), least)
    });
    let total = (plan.total > 0.).then(|| format!("\"{}{}%\"", total_prefix(plan.goal), at_least(plan.total, if plan.goal == Reward::Waystones { 4 } else { 3 })));
    stash(rows, ticked, &plan.counts, avoid, total, &[6, 5, 4], token)
}

/// The trade site's name for a mod: by its lines, then its first line, then
/// with its lowest rolls in them ("for 3 out of every 10 seconds").
pub fn trade_id(data: &GameData, m: &Family) -> Option<String> { trade_ids(data, m).into_iter().next() }
/// All of them: the site keeps some mods under two.
pub fn trade_ids(data: &GameData, m: &Family) -> Vec<String> {
    let fill = |t: &str| {
        let Some(rolls) = m.tiers.first().filter(|r| !r.is_empty()) else { return t.to_owned() };
        let mut parts = t.split('#');
        let mut out = parts.next().unwrap_or("").to_owned();
        for (i, p) in parts.enumerate() { out += &num(rolls[i.min(rolls.len() - 1)].0); out += p }
        out
    };
    let all = m.lines.join("\n");
    [all.clone(), m.key().into(), fill(&all), fill(m.key())].iter().find_map(|text| {
        let stat = data.stat_by_match(text)?.0;
        let id = |kind: &str| stat.trade.ids.get(kind).filter(|i| !i.is_empty()).map(|i| i.to_vec());
        id("desecrated").filter(|_| m.desecrated()).or_else(|| id("explicit"))
    }).unwrap_or_default()
}
pub fn trade_waystones(rows: &[Row], ticked: &Ticked, plan: &Plan, avoid: &[Row]) -> Option<Value> {
    let stats = trade_stats(rows, ticked, &plan.counts, avoid, None)?;
    let mut map = Map::new();
    if plan.tier > 0. { map.insert("map_tier".into(), json!({ "min": whole(plan.tier) })); }
    if plan.total > 0. {
        let filter = match plan.goal { Reward::Rarity => "map_iir", Reward::Pack => "map_packsize", Reward::Waystones => "map_bonus", _ => "map_rare_monsters" };
        map.insert(filter.into(), json!({ "min": whole(plan.total) }));
    }
    let mut filters = json!({ "type_filters": { "filters": { "category": { "option": "map.waystone" } } } });
    if !map.is_empty() { filters["map_filters"] = json!({ "filters": map }) }
    Some(json!({ "filters": filters, "stats": stats }))
}
