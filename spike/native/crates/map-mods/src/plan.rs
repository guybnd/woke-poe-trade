//! PoE 1's part of the Planner, tier 17 maps (TypeScript's planner.ts). The
//! counting is `woke_price::maps::plan`'s, which the search has too.
use crate::bonus::{Bonus, Bonuses};
use crate::lists::Lists;
use crate::texts::T17_OTHER_LINES;
use crate::token::{Min, Others, TOOLTIP, at_least, unique};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::LazyLock;
pub use woke_price::maps::plan::*;
use woke_price::maps::settings::{Goal as Farming, Rating, Ratings};

/// PoE 1: what the tier 17 maps should bring. Atlas Drops and rarity hardly
/// differ from mod to mod, so they are no goal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Goal { Currency, Maps, Threads, Pack }
impl Goal {
    pub const ALL: [Goal; 4] = [Goal::Currency, Goal::Maps, Goal::Threads, Goal::Pack];
    pub fn key(self) -> &'static str { self.bonus().key() }
    pub fn bonus(self) -> Bonus { [Bonus::Currency, Bonus::Maps, Bonus::Threads, Bonus::Pack][self as usize] }
    /// The map's line with its total.
    fn min(self) -> Min { [Min::Currency, Min::Maps, Min::Scarabs, Min::PackSize][self as usize] }
    fn total(self) -> Option<&'static str> {
        match self { Goal::Currency => Some("pseudo.pseudo_map_more_currency_drops"), Goal::Maps => Some("pseudo.pseudo_map_more_map_drops"), Goal::Threads => Some("pseudo.pseudo_map_more_scarab_drops"), Goal::Pack => None }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Plan { pub goal: Goal, /** Picked in the Planner: it no longer follows what the player farms. */ pub picked: bool, pub counts: Counts, /** The least the map's own total may be; 0 for any. */ pub total: f64 }
impl Plan {
    pub fn read(saved: &Value, farming: Farming) -> Plan {
        let picked = crate::entry::truthy(&saved["goalPicked"]);
        let own = saved["goal"].as_str().and_then(|g| Goal::ALL.into_iter().find(|a| a.key() == g)).unwrap_or(Goal::Currency);
        let goal = match farming { _ if picked => own, Farming::Currency => Goal::Currency, Farming::Atlas => Goal::Maps, Farming::Any => own };
        Plan { goal, picked, counts: Counts::read(saved), total: saved["total"].as_f64().unwrap_or(0.) }
    }
}

/// "Players have (25-30)% less Defences" reads as "Players have #% less Defences".
fn same_wording(a: &str, b: &str) -> bool {
    static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[+-]?\([0-9.]+-[0-9.]+\)|[+-]?[0-9.#]+").unwrap());
    let canon = |t: &str| NUMBER.replace_all(&t.to_lowercase(), "#").into_owned();
    canon(a) == canon(b)
}
fn t17_rows(data: &Bonuses, lists: &Lists, goal: Bonus) -> Vec<Row> {
    data.mods.iter().enumerate().filter(|(_, m)| m.t17()).filter_map(|(at, m)| {
        let stats: Vec<_> = m.refs.iter().map(|r| lists.said(r)).collect();
        // The wording it rolls: Diluted is "less effect of Flasks", not "more".
        let lines: Vec<String> = stats.iter().flatten().filter_map(|s| s.all.iter().find(|w| m.lines.iter().any(|l| same_wording(w, l))).or(s.usual.first()).cloned()).collect();
        (!lines.is_empty()).then(|| Row {
            at, key: m.name.clone(), prefix: m.prefix(), desecrated: false, value: m.of(goal), lines,
            wordings: stats.iter().flatten().flat_map(|s| s.all.clone()).collect(), trade: stats[0].and_then(|s| s.trade.clone()),
        })
    }).collect()
}
pub fn rows(data: &Bonuses, lists: &Lists, goal: Goal) -> Vec<Row> { the_best(t17_rows(data, lists, goal.bonus())) }
/// Tier 17 mods the list leaves out that are rated Bad: the searches avoid them all the same.
pub fn rated_avoid(data: &Bonuses, lists: &Lists, listed: &[Row], ratings: &Ratings) -> Vec<Row> {
    let mut all = t17_rows(data, lists, Bonus::Currency);
    all.retain(|r| !listed.iter().any(|l| l.key == r.key) && r.wordings.iter().any(|m| ratings.get(m) == Some(Rating::Deadly)));
    all
}
/// Every line a tier 17 map can have. Only tier 17 mods are on them, so texts need only differ from those: much shorter ones do.
pub fn universe(data: &Bonuses, lists: &Lists) -> Vec<String> {
    let mut seen = HashSet::new();
    T17_OTHER_LINES.iter().map(|l| (*l).to_owned())
        .chain(data.mods.iter().filter(|m| m.t17()).flat_map(|m| &m.refs).filter_map(|r| lists.said(r)).flat_map(|s| s.all.clone()))
        .filter(|l| seen.insert(l.clone())).collect()
}
/// `universe`: what `universe` gave. `texts` is kept as long as the data is.
pub fn stash_t17(rows: &[Row], ticked: &Ticked, plan: &Plan, avoid: &[Row], universe: &[String], names: &[String], texts: &Texts) -> Search {
    let token = |r: &Row, least: usize| texts.get(r, least, || {
        let mine: HashSet<String> = r.lines.iter().chain(&r.wordings).map(|m| m.to_lowercase()).collect();
        let others = Others::new(universe.iter().filter(|u| !mine.contains(&u.to_lowercase())).map(String::as_str).chain(TOOLTIP).chain(names.iter().map(String::as_str)));
        // The first line with a text of its own stands for the mod.
        r.lines.iter().find_map(|m| unique(m, &others, least))
    });
    let total = (plan.total > 0.).then(|| format!("\"{}{}%\"", plan.goal.min().prefix(), at_least(plan.total, 3)));
    stash(rows, ticked, &plan.counts, avoid, total, &[6, 5, 4, 3], token)
}
pub fn trade_t17(rows: &[Row], ticked: &Ticked, plan: &Plan, avoid: &[Row]) -> Option<Value> {
    // Pack size is a filter of the site, the others' totals are stats.
    let stats = trade_stats(rows, ticked, &plan.counts, avoid, plan.goal.total().filter(|_| plan.total > 0.).map(|id| (id, plan.total)))?;
    let mut map = json!({ "map_tier": { "min": 17, "max": 17 } });
    if plan.goal == Goal::Pack && plan.total > 0. { map["map_packsize"] = json!({ "min": whole(plan.total) }) }
    Some(json!({ "filters": { "type_filters": { "filters": { "category": { "option": "map" } } }, "map_filters": { "filters": map } }, "stats": stats }))
}

