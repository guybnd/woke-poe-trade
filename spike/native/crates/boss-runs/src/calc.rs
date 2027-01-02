//! What a run of a boss gives: each drop's chance times its price, less the entry.
use crate::luck::{Luck, luck};
use crate::prefs::{Got, Mode, Prefs, Sort};
use crate::prices::{Prices, Spread};
use crate::table::{Boss, Drop, Tier};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use woke_net::prices::variable::is_variable;

/// So many logged kills beat what others counted: rates change with each patch.
pub const OWN_KILLS: usize = 20;
/// A boss nobody has counted uses yours from here on: one kill would make each drop 100% or 0%.
pub const OWN_KILLS_ALONE: usize = 5;
pub const UNKNOWN_ENTRY: &str = "its entry (not known yet)";

/// Where a chance is from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RateFrom { Typed, Counted, Mine, Estimate, Nowhere }
/// Where a price is from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriceFrom {
    Trade, Ninja, Typed,
    /// Counts as nothing: a thin market, and those are skipped.
    Thin,
    /// It depends on a roll nobody has seen, and unidentified copies weren't
    /// looked up yet. poe.ninja's one price for it would be a guess.
    Varies,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Price { pub chaos: Option<f64>, pub spread: Option<Spread>, pub mode: Option<Mode>, pub from: Option<PriceFrom>, /** Behind a trade price. */ pub listings: Option<f64>, /** When the trade site said it. */ pub at: Option<f64>, /** poe.ninja's price is of a thin market: so many days of 7 without one. */ pub gaps: Option<u32> }

/// `variable`: its roll sets its price.
pub fn price(name: &str, variant: Option<&str>, variable: bool, px: &dyn Prices, prefs: &Prefs) -> Price {
    let custom = prefs.custom.get(name).copied();
    let mode = prefs.modes.get(name).copied().or(variable.then_some(Mode::Unid));
    let quote = px.quote(name);
    let gaps = || if mode.is_none() { px.thin(name, variant) } else if px.all_thin(name) { px.thin(name, None) } else { None };
    let of = |chaos, spread, from| Price { chaos, spread, mode, from, listings: quote.filter(|_| from == Some(PriceFrom::Trade)).map(|q| q.listings), at: quote.filter(|_| from == Some(PriceFrom::Trade)).map(|q| q.at), gaps: matches!(from, Some(PriceFrom::Ninja | PriceFrom::Thin)).then(gaps).flatten() };
    let Some(m) = mode else {
        if custom.is_some() { return of(custom, None, Some(PriceFrom::Typed)) }
        return match (px.price(name, variant), quote) {
            (Some(_), _) if prefs.skip_thin && px.thin(name, variant).is_some() => of(Some(0.), None, Some(PriceFrom::Thin)),
            (Some(n), _) => of(Some(n), None, Some(PriceFrom::Ninja)),
            (None, Some(q)) => of(Some(q.chaos), None, Some(PriceFrom::Trade)),
            (None, None) => of(None, None, None),
        }
    };
    let spread = px.variants(name, prefs.skip_thin);
    match (m, custom, quote) {
        (Mode::Custom, Some(_), _) => of(custom, spread, Some(PriceFrom::Typed)),
        (Mode::Unid, _, Some(q)) => of(Some(q.chaos), spread, Some(PriceFrom::Trade)),
        (Mode::Unid, _, None) => of(None, spread, Some(PriceFrom::Varies)),
        _ => match spread {
            Some(s) => of(Some(if m == Mode::Min { s.min } else { s.median }), spread, Some(PriceFrom::Ninja)),
            None if prefs.skip_thin && px.all_thin(name) => of(Some(0.), None, Some(PriceFrom::Thin)),
            None => of(None, None, None),
        }
    }
}
/// Priced by what its unidentified copies sell for.
fn by_roll(name: &str, poe2: bool) -> bool { is_variable(name, poe2) }
/// A logged drop, priced as its row in the list.
pub fn logged_price(d: &Got, poe2: bool, px: &dyn Prices, prefs: &Prefs) -> Option<f64> { price(&d.name, d.variant.as_deref(), by_roll(&d.name, poe2), px, prefs).chaos }

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub name: String,
    pub variant: Option<String>,
    pub chance: Option<f64>,
    pub rate_from: RateFrom,
    pub qty: f64,
    pub price: Price,
    /// What it adds to a run; nothing when it's left out, or something isn't known.
    pub value: f64,
    pub included: bool,
    /// The planned runs leave it out, not the player.
    pub too_rare: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Worth {
    pub boss: Arc<Boss>,
    pub entry: f64,
    /// What each part of it costs, in the boss's order.
    pub entry_prices: Vec<Option<f64>>,
    /// What of it has no price.
    pub entry_missing: Vec<String>,
    pub loot: f64,
    pub profit: f64,
    pub per_hour: f64,
    pub run_seconds: f64,
    /// The most valuable first.
    pub drops: Vec<Row>,
    /// Counted drops without a price, those without a chance, and those only estimated.
    pub unpriced: usize,
    pub unrated: usize,
    pub estimated: usize,
    /// Left out of the loot.
    pub excluded: usize,
    /// Left out until what they sell for unidentified is looked up.
    pub varies: Vec<String>,
    /// The profit means something.
    pub ready: bool,
    pub kills: usize,
    /// What the logged kills gave, on average.
    pub my_loot: Option<f64>,
}

/// Its own drops, then those the player added or logged.
fn drops_of(boss: &Boss, poe2: bool, prefs: &Prefs) -> Vec<Drop> {
    let mut out = boss.drops.clone();
    let mut known: HashSet<String> = out.iter().map(|d| d.name.clone()).collect();
    let more = prefs.extra.get(&boss.id).into_iter().flatten().chain(prefs.kills_of(&boss.id).iter().flat_map(|k| &k.drops));
    for d in more {
        if known.insert(d.name.clone()) { out.push(Drop { variant: d.variant.clone(), variable: by_roll(&d.name, poe2), ..Drop::new(&d.name) }) }
    }
    out
}
/// How often a kill gave each: of so many kills, or for Nightmare bosses, which
/// drop several of one fragment, the copies a kill.
fn mine<'a>(prefs: &'a Prefs, boss: &Boss) -> HashMap<&'a str, f64> {
    let kills = prefs.kills_of(&boss.id);
    let mut out: HashMap<&str, f64> = HashMap::new();
    for k in kills {
        let mut seen = HashSet::new();
        for d in &k.drops {
            if boss.tier == Tier::Nightmare { *out.entry(&d.name).or_default() += d.qty } else if seen.insert(&d.name) { *out.entry(&d.name).or_default() += 1. }
        }
    }
    for n in out.values_mut() { *n /= kills.len() as f64 }
    out
}

/// `poe2` says which of the drops the player added are priced by their roll.
pub fn weigh(boss: &Arc<Boss>, poe2: bool, prefs: &Prefs, px: &dyn Prices) -> Worth {
    let id = &boss.id;
    let kills = prefs.kills_of(id);
    let (mine, typed, toggles) = (mine(prefs, boss), prefs.rates.get(id), prefs.toggles.get(id));
    let least = if prefs.planned_runs > 0. { 1. / prefs.planned_runs } else { 0. };

    let entry_prices: Vec<Option<f64>> = boss.entry.iter().map(|e| px.price(&e.name, None).map(|p| p * e.qty)).collect();
    let (mut entry, mut entry_missing) = (0., vec![]);
    if !prefs.own_entry {
        for (e, p) in boss.entry.iter().zip(&entry_prices) {
            match p { Some(p) => entry += p, None => entry_missing.push(e.name.clone()) }
        }
        if boss.entry_unknown { entry_missing.push(UNKNOWN_ENTRY.into()) }
    }

    let (mut unpriced, mut unrated, mut varies) = (0, 0, vec![]);
    let mut drops: Vec<Row> = drops_of(boss, poe2, prefs).into_iter().map(|d| {
        let logged = || Some(mine.get(d.name.as_str()).copied().unwrap_or(0.));
        // Kills logged before the table had it don't say it never fell.
        let always = boss.fight.is_some_and(|f| f.always(&d.name));
        let (mut chance, rate_from) = if let Some(t) = typed.and_then(|t| t.get(&d.name)) { (Some(*t), RateFrom::Typed) }
            else if always { (d.chance, RateFrom::Counted) }
            else if kills.len() >= OWN_KILLS { (logged(), RateFrom::Mine) }
            else if d.chance.is_some() { (d.chance, RateFrom::Counted) }
            else if kills.len() >= OWN_KILLS_ALONE { (logged(), RateFrom::Mine) }
            else if let Some(e) = boss.estimates.get(&d.name) { (Some(e / 100.), RateFrom::Estimate) }
            else { (None, RateFrom::Nowhere) };
        let mut qty = if d.estimate_qty && rate_from != RateFrom::Estimate { 1. } else { d.qty.unwrap_or(1.) };
        // More than one a kill: the rest goes in the count.
        if boss.tier == Tier::Nightmare && rate_from == RateFrom::Mine && let Some(c) = chance.filter(|c| *c > 1.) { (qty, chance) = (c, Some(1.)) }
        let price = price(&d.name, d.variant.as_deref(), d.variable, px, prefs);
        let too_rare = chance.is_some_and(|c| c > 0. && c < least);
        let included = toggles.and_then(|t| t.get(&d.name)).copied().unwrap_or(!too_rare);
        let counts = included && chance.is_some_and(|c| c > 0.);
        if chance.is_none() { unrated += 1 } else if counts && price.from == Some(PriceFrom::Varies) { varies.push(d.name.clone()) } else if counts && price.chaos.is_none() { unpriced += 1 }
        let value = chance.zip(price.chaos).filter(|_| included).map_or(0., |(c, p)| c * qty * p);
        Row { name: d.name, variant: d.variant, chance, rate_from, qty, price, value, included, too_rare }
    }).collect();
    let down = |a: f64, b: f64| b.partial_cmp(&a).unwrap_or(Ordering::Equal);
    drops.sort_by(|a, b| down(a.value, b.value).then(down(a.price.chaos.unwrap_or(0.), b.price.chaos.unwrap_or(0.))));

    let loot = drops.iter().fold(0., |n, d| n + d.value);
    let run_seconds = prefs.run_seconds.get(id).copied().unwrap_or(boss.run_seconds);
    let profit = loot - entry;
    let got = kills.iter().flat_map(|k| &k.drops).fold(0., |n, d| n + logged_price(d, poe2, px, prefs).unwrap_or(0.) * d.qty);
    Worth {
        ready: drops.iter().any(|d| d.chance.is_some_and(|c| c > 0.)) && entry_missing.is_empty(),
        boss: boss.clone(), entry, entry_prices, entry_missing, loot, profit,
        per_hour: if run_seconds > 0. { profit * 3600. / run_seconds } else { 0. },
        run_seconds,
        unpriced, unrated, varies,
        estimated: drops.iter().filter(|d| d.rate_from == RateFrom::Estimate).count(),
        excluded: drops.iter().filter(|d| !d.included).count(),
        drops,
        kills: kills.len(),
        my_loot: (!kills.is_empty()).then(|| got / kills.len() as f64),
    }
}

/// The names to look up on the trade site for a boss.
pub fn to_look_up(boss: &Boss, poe2: bool, prefs: &Prefs, px: &dyn Prices) -> Vec<String> {
    drops_of(boss, poe2, prefs).into_iter().filter(|d| match prefs.modes.get(&d.name) {
        Some(m) => *m == Mode::Unid,
        // Much of what PoE 2's bosses drop has no price anywhere.
        None => by_roll(&d.name, poe2) || !poe2 && px.price(&d.name, d.variant.as_deref()).is_none(),
    }).map(|d| d.name).collect()
}
/// The logged kills, in their order, each with what it gave.
pub fn kill_values(boss: &str, poe2: bool, prefs: &Prefs, px: &dyn Prices) -> Vec<f64> { prefs.kills_of(boss).iter().map(|k| k.drops.iter().fold(0., |n, d| n + logged_price(d, poe2, px, prefs).unwrap_or(0.) * d.qty)).collect() }
/// The dearest, for the dock's card: one whose chance nobody knows isn't hidden behind cheap ones.
pub fn dearest(drops: &[Row], n: usize) -> Vec<&Row> {
    let mut out: Vec<&Row> = drops.iter().collect();
    out.sort_by(|a, b| b.price.chaos.unwrap_or(-1.).total_cmp(&a.price.chaos.unwrap_or(-1.)));
    out.truncate(n);
    out
}

/// A boss in the list, with how its runs fall out when its profit is known.
#[derive(Clone, Debug, PartialEq)]
pub struct Weighed { pub worth: Worth, pub luck: Option<Luck> }
impl Weighed {
    /// PoE 2: one with no price for any drop yet waits for data, it doesn't lose money.
    pub fn new(mut worth: Worth, poe2: bool) -> Weighed {
        if poe2 && !(worth.loot > 0.) { worth.ready = false }
        Weighed { luck: worth.ready.then(|| luck(&worth)), worth }
    }
}
/// Places in the list, best first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ranked { pub good: Vec<usize>, pub losing: Vec<usize>, pub no_data: Vec<usize> }
pub fn rank(all: &[Weighed], by: Sort) -> Ranked {
    let key = |i: &usize| match by { Sort::Run => all[*i].worth.profit, Sort::Hour => all[*i].worth.per_hour, Sort::Safe => all[*i].luck.as_ref().map_or(0., |l| l.beat_entry) };
    let (mut known, no_data): (Vec<usize>, Vec<usize>) = (0..all.len()).partition(|i| all[*i].worth.ready);
    known.sort_by(|a, b| key(b).partial_cmp(&key(a)).unwrap_or(Ordering::Equal));
    let (good, losing) = known.into_iter().partition(|i| all[*i].worth.profit >= 0.);
    Ranked { good, losing, no_data }
}
/// PoE 2's list: the bosses of each place, the best first and those without a profit last.
pub fn by_place(all: &[Weighed], by: Sort) -> Vec<(&'static str, Vec<usize>)> {
    let r = rank(all, by);
    let mut rest = r.no_data;
    rest.sort_by(|a, b| all[*b].worth.loot.total_cmp(&all[*a].worth.loot));
    let mut order: Vec<usize> = r.good.into_iter().chain(r.losing).collect();
    order.extend(rest);
    let mut out: Vec<(&'static str, Vec<usize>)> = vec![];
    for f in woke_net::boss2::fights() { if !out.iter().any(|(p, _)| *p == f.place) { out.push((&f.place, vec![])) } }
    for i in order { if let Some((_, l)) = all[i].worth.boss.fight.and_then(|f| out.iter_mut().find(|(p, _)| *p == f.place)) { l.push(i) } }
    out
}
