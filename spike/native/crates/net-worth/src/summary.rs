//! What a run says as it stops: how it did against your others of its name, the
//! best drops, each map's time, and up to three tips its numbers back. Loot
//! can't be pinned to a map, so no tip says which one paid. Ported from
//! net-worth/run-summary.ts.
use crate::marks::Times;
use crate::outside::of_tally;
use crate::runs::{Compared, Run, compare, is_map_cost, is_special_map};
use serde::{Deserialize, Serialize};
use woke_base::num::median;
use woke_net::js::{num as text, round};
use woke_sessions::maps::MapRun;
use woke_sessions::rates::RateTime;
use woke_sessions::saved::{each, num, num_or, soft, whole};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drop {
    pub key: String,
    pub name: String,
    pub icon: String,
    pub count: f64,
    /// One you left out: what it would be.
    pub chaos: f64,
    pub out: bool,
    pub edited: bool,
    /// Put in by hand: it can only be taken out.
    pub manual: Option<String>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tip { #[serde(skip)] pub id: &'static str, #[serde(deserialize_with = "soft")] pub lead: String, #[serde(deserialize_with = "soft")] pub text: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Summary {
    /// Your others of this name added up.
    pub usual: Option<Compared>,
    pub drops: Vec<Drop>,
    pub maps: Vec<MapRun>,
    pub average: Option<f64>,
    pub median: Option<f64>,
    pub deaths: i64,
    pub spent: f64,
    /// Kept for each chaos of it.
    pub returned: Option<f64>,
    /// Its two biggest parts.
    pub spent_on: Vec<String>,
    pub tips: Vec<Tip>,
}
/// What the run came to.
#[derive(Clone, Copy, Debug, Default)]
pub struct Came { pub profit: f64, pub per_map: Option<f64>, pub per_hour: Option<f64>, pub cost_per_map: Option<f64>, pub runs: f64, pub time: Option<Times> }

const DROPS: usize = 4;
fn drops(run: &Run, also: &[&str]) -> Vec<Drop> {
    let mut out = vec![];
    for (k, t) in run.rows().came {
        // Traded in and out while its price moved: a gain with no more of it.
        if t.net() <= 0. || (t.cost || also.contains(&k) || is_map_cost(&t.name, None)) && !is_special_map(&t.name) { continue }
        let e = run.edits.get(&of_tally(k)).copied().unwrap_or_default();
        let chaos = t.worth(Some(&crate::outside::Edit { out: false, ..e }));
        if chaos > 0.5 { out.push(Drop { key: k.into(), name: t.name.clone(), icon: t.icon.clone(), count: e.count.unwrap_or(t.net().max(1.)), chaos, out: e.out, edited: e.priced(), manual: None }) }
    }
    for m in run.manual.iter().filter(|m| m.is_in() && m.worth() > 0.5) {
        out.push(Drop { key: m.key.clone().unwrap_or_else(|| format!("manual:{}", m.id)), name: m.name.clone(), icon: m.icon.clone().unwrap_or_default(), count: m.count, chaos: m.worth(), manual: Some(m.id.clone()), ..Drop::default() })
    }
    out.sort_by(|a, b| b.chaos.total_cmp(&a.chaos));
    // Those left out keep their place, and take none of a counted one.
    let mut counted = 0;
    out.into_iter().take(DROPS + 2).take_while(|d| { let more = counted < DROPS; counted += !d.out as usize; more }).collect()
}
fn spent(run: &Run, runs: f64, also: &[&str]) -> (f64, Vec<String>) {
    let mut parts: Vec<(&str, f64)> = run.costs.iter().map(|c| (c.name.as_str(), c.of(runs))).chain(run.once.iter().map(|o| (o.name.as_str(), o.chaos.max(0.)))).collect();
    for (k, t) in &run.tally {
        if run.costs.iter().any(|c| c.key.as_ref() == Some(k)) || !(t.cost || also.contains(&k.as_str())) { continue }
        let v = t.worth(run.edits.get(&of_tally(k)));
        if v < 0. { parts.push((&t.name, -v)) }
    }
    parts.extend(run.manual.iter().filter(|m| m.side == "out").map(|m| (m.name.as_str(), m.worth())));
    let sum = parts.iter().map(|p| p.1).sum();
    parts.retain(|p| p.1 > 0.);
    parts.sort_by(|a, b| b.1.total_cmp(&a.1));
    (sum, parts.into_iter().take(2).map(|p| p.0.into()).collect())
}

fn average(l: &[f64]) -> Option<f64> { (!l.is_empty()).then(|| l.iter().sum::<f64>() / l.len() as f64) }
/// "4:05", "1:04:05".
pub fn clock(ms: f64) -> String {
    let s = round(ms / 1000.).max(0.) as i64;
    let (h, m, s) = (s / 3600, s % 3600 / 60, s % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}
fn minutes(ms: f64) -> String { let m = round(ms / 60_000.); format!("{} {}", text(m.max(1.)), if m == 1. { "minute" } else { "minutes" }) }

type Money<'a> = &'a dyn Fn(f64) -> String;
fn pace(maps: &[MapRun], per_hour: Option<f64>, fmt: Money) -> Option<Tip> {
    let ms: Vec<f64> = maps.iter().map(|m| m.map_ms as f64).filter(|m| *m > 0.).collect();
    if ms.len() < 9 { return None }
    let third = ms.len() / 3;
    let (first, last) = (average(&ms[..third])?, average(&ms[ms.len() - third..])?);
    let change = (last - first) / first;
    if change.abs() < 0.15 { return None }
    let end = per_hour.filter(|p| change < 0. && *p > 0.).map(|p| p * (average(&ms).unwrap_or(0.) / last));
    Some(Tip {
        id: "pace", lead: if change < 0. { "You got faster as you went" } else { "You slowed down as you went" }.into(),
        text: format!("{} a map in the first third, {} in the last.{}", clock(first), clock(last), end.map_or(String::new(), |c| format!(" At the end pace this run makes about {} an hour.", fmt(c)))),
    })
}
fn slow(maps: &[MapRun], med: Option<f64>) -> Option<Tip> {
    const FACTOR: f64 = 1.8;
    let med = med.filter(|m| maps.len() >= 6 && *m > 0.)?;
    let mut slow: Vec<&MapRun> = maps.iter().filter(|m| m.map_ms as f64 > med * FACTOR).collect();
    if slow.is_empty() { return None }
    let (n, lost): (usize, f64) = (slow.len(), slow.iter().map(|m| m.map_ms as f64 - med).sum());
    let (deaths, all): (i64, i64) = (slow.iter().map(|m| m.deaths).sum(), maps.iter().map(|m| m.deaths).sum());
    // Who met you in most of them.
    let mut npcs: indexmap::IndexMap<&str, usize> = indexmap::IndexMap::new();
    for m in &slow { for who in m.npcs.iter().collect::<indexmap::IndexSet<_>>() { *npcs.entry(who).or_default() += 1 } }
    let least = 2.max((n as f64 * 0.6).ceil() as usize);
    npcs.retain(|_, c| *c >= least);
    npcs.sort_by(|_, a, _, b| b.cmp(a));
    slow.sort_by_key(|m| std::cmp::Reverse(m.map_ms));
    let named: Vec<String> = slow.iter().take(3).map(|m| format!("{} {}", m.name.strip_suffix(" Map").unwrap_or(&m.name), clock(m.map_ms as f64))).collect();
    let mut bits = vec![format!("Over {}× your middle map time ({}): {}{}.", text(FACTOR), clock(med), named.join(", "), if n > 3 { "…" } else { "" })];
    if deaths > 0 { bits.push(format!("{deaths} of your {all} {} in them.", if all == 1 { "death was" } else { "deaths were" })) }
    if let Some((who, _)) = npcs.first() { bits.push(format!("{who} was in {}.", if n == 1 { "it" } else { "most of them" })) }
    bits.push(format!("They cost about {} over a usual map.", minutes(lost)));
    Some(Tip { id: "slow", lead: if n == 1 { "1 map took far longer than the rest".into() } else { format!("{n} maps took far longer than the rest") }, text: bits.join(" ") })
}
fn kit_price(run: &Run, others: &[&Run], came: &Came, usual: Option<&Compared>, fmt: Money) -> Option<Tip> {
    let (cost, was) = (came.cost_per_map?, usual?.cost_per_map.filter(|u| *u > 0.)?);
    let diff = cost - was;
    if diff.abs() < 1. || diff.abs() / was < 0.1 { return None }
    // The line that moved most the same way since the last run of the name.
    let last = others.iter().filter(|r| !r.costs.is_empty() && r.stopped_at.unwrap_or(0) <= run.start_at).fold(None::<&Run>, |m, r| if m.is_none_or(|m| r.start_at > m.start_at) { Some(r) } else { m });
    let (mut moved, mut best) = (String::new(), 0f64);
    for c in last.iter().flat_map(|_| &run.costs) {
        let Some(old) = last.and_then(|l| l.costs.iter().find(|x| x.name == c.name)) else { continue };
        let d = (c.unit_chaos - old.unit_chaos) * c.qty;
        if d * diff > 0. && d.abs() > best.abs() && (c.unit_chaos - old.unit_chaos).abs() >= 0.5 { (best, moved) = (d, format!(" {} went from {} to {}.", c.name, fmt(old.unit_chaos), fmt(c.unit_chaos))) }
    }
    let still = match (came.per_map, usual?.per_map) { (Some(p), Some(u)) if diff > 0. => if p >= u { " Profit a map still beat your usual." } else { " Profit a map was below your usual too." }, _ => "" };
    Some(Tip { id: "kit-price", lead: format!("A map cost {} {} than usual", fmt(diff.abs()), if diff > 0. { "more" } else { "less" }), text: format!("{} a map in kit and items used up, against {} on your other runs.{moved}{still}", fmt(cost), fmt(was)) })
}
fn hideout(came: &Came, average: Option<f64>, fmt: Money) -> Option<Tip> {
    let (t, average) = (came.time?, average.filter(|a| *a > 0.)?);
    let part = t.hub / t.there();
    if !(t.there() > 0.) || part < 0.25 { return None }
    // Of map time only, so at most this many.
    let maps = (t.hub / average).floor();
    if maps < 2. { return None }
    Some(Tip {
        id: "hideout", lead: format!("Hideout and town took {}% of the run", text(round(part * 100.))),
        text: format!("{}, about {} maps' worth at your map pace{}. Some of it is restocking and selling.", minutes(t.hub), text(maps), came.per_map.filter(|p| *p > 0.).map_or(String::new(), |p| format!(" ({} at this run's profit a map)", fmt(maps * p)))),
    })
}
/// With and without one line of the kit, over your runs of this name.
fn kit_compare(run: &Run, others: &[&Run], time: RateTime, also: &[&str], fmt: Money) -> Option<Tip> {
    const RUNS: usize = 3;
    let all: Vec<&Run> = std::iter::once(run).chain(others.iter().copied()).filter(|r| r.done.is_some() && r.stopped_at.is_some()).collect();
    let names: indexmap::IndexSet<&str> = all.iter().flat_map(|r| r.costs.iter().map(|c| c.name.as_str())).collect();
    let mut best: Option<(&str, [(f64, f64, usize); 2])> = None;
    for name in names {
        let (with, without): (Vec<&Run>, Vec<&Run>) = all.iter().partition(|r| r.costs.iter().any(|c| c.name == name));
        if with.len() < RUNS || without.len() < RUNS { continue }
        // All as one, whatever each is called.
        let sum = |l: &[&Run]| { let same: Vec<Run> = l.iter().map(|r| Run { name: String::new(), ..(*r).clone() }).collect(); let c = compare(&same, time, true, also).into_iter().next()?; Some((c.per_map?, c.runs(), l.len())) };
        let (Some(w), Some(wo)) = (sum(&with), sum(&without)) else { continue };
        if best.as_ref().is_none_or(|b| (w.0 - wo.0).abs() > (b.1[0].0 - b.1[1].0).abs()) { best = Some((name, [w, wo])) }
    }
    let (name, [w, wo]) = best.filter(|b| (b.1[0].0 - b.1[1].0).abs() >= 1.)?;
    Some(Tip {
        id: "kit-compare", lead: format!("{name} {}", if w.0 > wo.0 { "looks worth it" } else { "doesn't look worth it" }),
        text: format!("Runs with it: {} a map ({} runs, {} maps). Without: {} ({} runs, {} maps).", fmt(w.0), w.2, text(w.1), fmt(wo.0), wo.2, text(wo.1)),
    })
}

/// `done`: all that are over; `maps`: those of this one.
pub fn summarize(run: &Run, done: &[Run], mut maps: Vec<MapRun>, came: &Came, time: RateTime, also: &[&str], fmt: Money) -> Summary {
    let others: Vec<&Run> = done.iter().filter(|r| r.id != run.id && r.name == run.name && r.craft() == run.craft() && r.done.is_some() && r.stopped_at.is_some()).collect();
    let usual = compare(others.iter().copied(), time, true, also).into_iter().next();
    maps.sort_by_key(|m| m.entered_at);
    let times: Vec<f64> = maps.iter().map(|m| m.map_ms as f64).filter(|m| *m > 0.).collect();
    let (average, median) = (average(&times), median(&times));
    let (spent, spent_on) = spent(run, came.runs, also);
    let tips = [kit_compare(run, &others, time, also, fmt), slow(&maps, median), pace(&maps, came.per_hour, fmt), kit_price(run, &others, came, usual.as_ref(), fmt), hideout(came, average, fmt)];
    Summary {
        usual, drops: drops(run, also), average, median, deaths: maps.iter().map(|m| m.deaths).sum(), spent, returned: (spent > 0. && came.profit > 0.).then(|| (came.profit + spent) / spent), spent_on, maps,
        tips: tips.into_iter().flatten().take(3).collect(),
    }
}

/// The file `<league>-run-last`, for the search.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Last {
    pub league: String,
    #[serde(deserialize_with = "soft")]
    pub id: String,
    pub name: String,
    #[serde(deserialize_with = "whole")]
    pub start_at: i64,
    #[serde(deserialize_with = "whole")]
    pub stopped_at: i64,
    #[serde(serialize_with = "num")]
    pub profit_chaos: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num")]
    pub maps: f64,
    #[serde(deserialize_with = "soft", serialize_with = "num_or", skip_serializing_if = "Option::is_none")]
    pub fights: Option<f64>,
    #[serde(deserialize_with = "soft", serialize_with = "num_or")]
    pub per_map_chaos: Option<f64>,
    #[serde(deserialize_with = "soft", serialize_with = "num_or")]
    pub usual_per_map_chaos: Option<f64>,
    #[serde(deserialize_with = "soft", skip_serializing_if = "Option::is_none")]
    pub best: Option<crate::runs::Top>,
    #[serde(deserialize_with = "each")]
    pub tips: Vec<Tip>,
}
