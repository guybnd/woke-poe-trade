//! The Planner's counting, both games: "at least so many of the ticked mods"
//! as a stash search and as a trade search (TypeScript's plan-core.ts), and
//! PoE 1's own part of it, tier 17 maps (planner.ts).
//!
//! The stash box can't count. But "2 of these 5" is the same as "each four of
//! them have one": every such group is a term, which only fits for few mods. The
//! trade site counts by itself.
use crate::bonus::{Bonus, Bonuses};
use crate::lists::Lists;
use crate::texts::T17_OTHER_LINES;
use crate::token::{MAX_SEARCH, Min, Others, TOOLTIP, at_least, unique};
use regex::Regex;
use serde_json::{Map, Value, json};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;
use woke_price::maps::settings::{Goal as Farming, Rating, Ratings};

/// A mod the Planner lists.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Row {
    /// Where it is in its file.
    pub at: usize,
    pub key: String,
    pub prefix: bool,
    pub desecrated: bool,
    /// How much of the goal it gives.
    pub value: f64,
    /// Its lines as the lists have them; the search looks for one.
    pub lines: Vec<String>,
    /// Every wording its rating can be on.
    pub wordings: Vec<String>,
    /// The trade site's name for it.
    pub trade: Option<String>,
}
/// What the player set, as saved: ticked or not by hand, and how many.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Counts { pub on: Vec<String>, pub off: Vec<String>, pub need: usize, pub pre: usize, pub suf: usize }
impl Counts {
    pub fn read(v: &Value) -> Counts {
        let words = |k: &str| v[k].as_array().into_iter().flatten().filter_map(|t| t.as_str()).map(Into::into).collect();
        let n = |k: &str, new: usize| v[k].as_f64().map_or(new, |n| n.max(0.) as usize);
        Counts { on: words("on"), off: words("off"), need: n("need", 2), pre: n("pre", 0), suf: n("suf", 0) }
    }
    pub fn by_hand(&self) -> bool { !self.on.is_empty() || !self.off.is_empty() }
    pub fn toggle(&mut self, key: &str, ticked: bool) {
        self.on.retain(|k| k != key);
        self.off.retain(|k| k != key);
        if ticked { &mut self.off } else { &mut self.on }.push(key.into());
    }
}
pub type Ticked = HashSet<String>;
/// By hand, or not rated Bad.
pub fn is_ticked(row: &Row, counts: &Counts, ratings: &Ratings) -> bool {
    if counts.on.contains(&row.key) { return true }
    if counts.off.contains(&row.key) { return false }
    !row.wordings.iter().any(|m| ratings.get(m) == Some(Rating::Deadly))
}

/// Why the ticked mods can't meet the counts, for both searches.
pub fn problem(rows: &[Row], ticked: &Ticked, c: &Counts) -> Option<String> {
    let on = rows.iter().filter(|r| ticked.contains(&r.key)).count();
    if c.need > on { return Some(format!("Tick at least {} mods.", c.need)) }
    let pre = rows.iter().filter(|r| r.prefix && ticked.contains(&r.key)).count();
    if c.pre > pre { return Some(format!("Tick at least {} prefixes ({pre} ticked).", c.pre)) }
    (c.suf > on - pre).then(|| format!("Tick at least {} suffixes ({} ticked).", c.suf, on - pre))
}

fn groups(all: &[&str], k: usize) -> Vec<Vec<String>> {
    if k == 0 { return vec![vec![]] }
    if all.len() < k { return vec![] }
    let mut out: Vec<Vec<String>> = groups(&all[1..], k - 1).into_iter().map(|mut g| { g.insert(0, all[0].into()); g }).collect();
    out.extend(groups(&all[1..], k));
    out
}
/// "At least k of these" as terms; none when it takes more than could ever fit.
fn at_least_terms(tokens: &[&str], k: usize) -> Option<Vec<String>> {
    if k == 0 || k > tokens.len() { return Some(vec![]) }
    let size = tokens.len() - k + 1;
    let many = (1..=size).fold(1., |r, i| r * (tokens.len() - size + i) as f64 / i as f64);
    // Twenty terms of three texts of three letters are over 250 letters.
    if size != tokens.len() && many > 20. { return None }
    Some(groups(tokens, size).into_iter().map(|g| format!("\"{}\"", g.join("|"))).collect())
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Search {
    pub text: String,
    pub too_long: bool,
    /// Why there is none.
    pub problem: Option<String>,
    /// The least letters a mod's text was given: over 3, there was room for safer text.
    pub least: usize,
}
impl Search {
    pub fn usable(&self) -> bool { !self.text.is_empty() && !self.too_long }
    pub fn len(&self) -> usize { woke_base::text::utf16(&self.text) }
    pub fn is_empty(&self) -> bool { self.text.is_empty() }
}
/// `token`: a text that finds the row and nothing else, at least that long.
/// `lengths`: what to try, the longest and safest first. `total`: the term for the item's own number.
pub fn stash(rows: &[Row], ticked: &Ticked, c: &Counts, avoid: &[Row], total: Option<String>, lengths: &[usize], token: impl Fn(&Row, usize) -> Option<String>) -> Search {
    let mut out = Search::default();
    for &least in lengths {
        out = stash_at(least, rows, ticked, c, avoid, total.as_deref(), &token);
        if out.problem.is_some() || !out.too_long { break }
    }
    out
}
fn stash_at(least: usize, rows: &[Row], ticked: &Ticked, c: &Counts, avoid: &[Row], total: Option<&str>, token: impl Fn(&Row, usize) -> Option<String>) -> Search {
    let none = |why: String, too_long| Search { problem: Some(why), too_long, least, ..Search::default() };
    if let Some(p) = problem(rows, ticked, c) { return none(p, false) }
    let on: Vec<(&Row, Option<String>)> = rows.iter().filter(|r| ticked.contains(&r.key)).map(|r| (r, token(r, least))).collect();
    let lost: Vec<&str> = on.iter().filter(|x| x.1.is_none()).map(|x| x.0.key.as_str()).collect();
    if !lost.is_empty() { return none(format!("No stash search text for {}. Untick it or use the trade search.", lost.join(", ")), false) }
    let of = |keep: &dyn Fn(&Row) -> bool| on.iter().filter(|x| keep(x.0)).filter_map(|x| x.1.as_deref()).collect::<Vec<_>>();
    let mut terms: Vec<String> = vec![];
    for g in [at_least_terms(&of(&|_| true), c.need), at_least_terms(&of(&|r| r.prefix), c.pre), at_least_terms(&of(&|r| !r.prefix), c.suf)] {
        match g { Some(g) => terms.extend(g), None => return none("Too many combinations for a stash search.".into(), true) }
    }
    let mut seen = HashSet::new();
    let off: Vec<String> = rows.iter().filter(|r| !ticked.contains(&r.key)).chain(avoid).filter_map(|r| token(r, least)).filter(|t| seen.insert(t.clone())).collect();
    if !off.is_empty() { terms.push(format!("\"!{}\"", off.join("|"))) }
    terms.extend(total.map(Into::into));
    let mut seen = HashSet::new();
    terms.retain(|t| seen.insert(t.clone()));
    let mut out = Search { text: terms.join(" "), least, ..Search::default() };
    out.too_long = out.len() > MAX_SEARCH;
    out
}

/// The trade site takes no more in one search.
const MAX_FILTERS: usize = 35;
/// The trade search's groups of mods. `total`: the stat of the item's own number. None: the counts can't be met.
pub fn trade_stats(rows: &[Row], ticked: &Ticked, c: &Counts, avoid: &[Row], total: Option<(&str, f64)>) -> Option<Vec<Value>> {
    if problem(rows, ticked, c).is_some() { return None }
    let ids = |list: &mut dyn Iterator<Item = &Row>| {
        let mut seen = HashSet::new();
        list.filter_map(|r| r.trade.clone()).filter(|t| seen.insert(t.clone())).collect::<Vec<_>>()
    };
    // What to avoid first: a long list cuts the counts.
    let mut groups: Vec<(&str, usize, Vec<Value>)> = vec![];
    if let Some((id, min)) = total { groups.push(("and", 0, vec![json!({ "id": id, "value": { "min": whole(min) } })])) }
    let off = ids(&mut rows.iter().filter(|r| !ticked.contains(&r.key)).chain(avoid));
    groups.push(("not", 0, off.into_iter().map(|id| json!({ "id": id })).collect()));
    let on = || rows.iter().filter(|r| ticked.contains(&r.key));
    for (min, list) in [(c.need, ids(&mut on())), (c.pre, ids(&mut on().filter(|r| r.prefix))), (c.suf, ids(&mut on().filter(|r| !r.prefix)))] {
        if min > 0 { groups.push(("count", min, list.into_iter().map(|id| json!({ "id": id })).collect())) }
    }
    let mut room = MAX_FILTERS;
    let mut out = vec![];
    for (kind, min, mut filters) in groups {
        filters.truncate(room);
        room -= filters.len();
        if filters.is_empty() { continue }
        let mut g = Map::new();
        g.insert("type".into(), kind.into());
        if min > 0 { g.insert("value".into(), json!({ "min": min.min(filters.len()) })); }
        g.insert("filters".into(), filters.into());
        out.push(g.into());
    }
    Some(out)
}
/// A number as JavaScript would write it: 80, not 80.0.
pub(crate) fn whole(n: f64) -> Value { if n.fract() == 0. { json!(n as i64) } else { json!(n) } }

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
/// Those that give a fair share, half the best one's or more, the best first.
pub(crate) fn the_best(mut rows: Vec<Row>) -> Vec<Row> {
    let best = rows.iter().map(|r| r.value).fold(0., f64::max);
    rows.retain(|r| r.value > 0. && r.value * 2. >= best);
    rows.sort_by(|a, b| crate::lists::by_value((a.value, &a.key), (b.value, &b.key)));
    rows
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
/// Each row's text by its place and length: several lengths are tried, again for each click.
#[derive(Default)]
pub struct Texts(RefCell<HashMap<(usize, usize), Option<String>>>);
impl Texts {
    pub(crate) fn get(&self, row: &Row, least: usize, make: impl FnOnce() -> Option<String>) -> Option<String> {
        if let Some(t) = self.0.borrow().get(&(row.at, least)) { return t.clone() }
        let made = make();
        self.0.borrow_mut().insert((row.at, least), made.clone());
        made
    }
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

