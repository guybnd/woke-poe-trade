//! Prices as the rules ask for them (economy.ts, prices2.ts): what a base,
//! a card or a unique's base is worth, from a list of prices.

use crate::{GameTables, Str};
use serde::Deserialize;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// One price, in chaos.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default)]
pub struct Price {
    #[serde(rename = "type")]
    pub kind: Str,
    pub name: Str,
    pub variant: Str,
    pub chaos: f64,
    /// The price a day and a week ago.
    pub d1: Option<f64>,
    pub d7: Option<f64>,
    /// Days without a sale lately: 3 or more is a thin market.
    pub gaps: Option<f64>,
    /// From last league's first week, not live.
    pub day1: bool,
}
impl Price {
    pub fn thin(&self) -> bool {
        self.gaps.unwrap_or(0.0) >= 3.0
    }
}

/// Which prices a section reads.
#[derive(Debug, Clone, Copy)]
pub struct Group<'a> {
    pub kind: &'a str,
    pub ninja: &'a [&'a str],
    pub unique: bool,
    pub foulborn: bool,
    pub replica: bool,
    /// Only the row of this item level (Wombgifts: "40").
    pub level: Option<&'static str>,
}
impl<'a> Group<'a> {
    pub const fn of(kind: &'a str, ninja: &'a [&'a str]) -> Group<'a> {
        Group { kind, ninja, unique: false, foulborn: false, replica: false, level: None }
    }
}
pub const ANY: Group = Group::of("any", &["*"]);
pub const UNIQUES: Group = Group {
    unique: true,
    ..Group::of("uniques", &["UniqueArmour", "UniqueWeapon", "UniqueAccessory", "UniqueJewel", "UniqueFlask", "UniqueRelic", "UniqueTincture"])
};
pub const REPLICAS: Group = Group { replica: true, ..UNIQUES };
/// What poe.ninja shows for each rule group (ECONOMY_GROUPS).
pub const GROUPS: [Group; 12] = [
    Group::of("currency", &["Currency"]),
    Group::of("divination", &["DivinationCard"]),
    UNIQUES,
    Group::of("fragments", &["Fragment"]),
    Group::of("currency->essence", &["Essence"]),
    Group::of("currency->fossil", &["Fossil", "Resonator"]),
    Group::of("currency->oil", &["Oil"]),
    Group::of("currency->deliriumorbs", &["DeliriumOrb"]),
    Group::of("currency->trial->omen", &["Omen"]),
    Group::of("currency->trial->tattoo", &["Tattoo"]),
    Group::of("currency->ducats", &["Ducat"]),
    Group::of("mapenchantments", &["AllflameEmber", "Fragment", "Currency"]),
];
/// The same, wider: for finding a price at all (NET_GROUPS).
pub const NET_GROUPS: [Group; 16] = [
    Group::of("currency", &["Currency", "Astrolabe", "EnshroudingCrystal", "Artifact", "Fragment"]),
    GROUPS[1],
    GROUPS[2],
    Group::of("fragments", &["Fragment", "Invitation", "AllflameEmber"]),
    GROUPS[4],
    GROUPS[5],
    GROUPS[6],
    GROUPS[7],
    GROUPS[8],
    GROUPS[9],
    GROUPS[10],
    GROUPS[11],
    Group::of("corpses", &["Corpse"]),
    Group::of("wombgifts", &["Wombgift"]),
    Group::of("runesgrafts", &["Runegraft"]),
    Group::of("miscmapitemsextra", &["Fragment"]),
];
pub fn net_group(kind: &str) -> &'static Group<'static> {
    static G: [Group; 16] = NET_GROUPS;
    G.iter().find(|g| g.kind == kind).unwrap_or(&G[0])
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swing {
    pub was: f64,
    pub days: u8,
}
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct DropUnique {
    pub name: Str,
    pub chaos: f64,
    pub tier: Option<u8>,
    pub counted: bool,
    pub chase: bool,
    pub out: bool,
    #[serde(rename = "noDrop", skip_serializing_if = "std::ops::Not::not")]
    pub no_drop: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub boss: bool,
    #[serde(rename = "bossIn", skip_serializing_if = "std::ops::Not::not")]
    pub boss_in: bool,
}
/// The uniques behind a base's price.
#[derive(Debug, Clone, PartialEq)]
pub struct Pool {
    pub of: usize,
    pub chase: Vec<(Str, f64)>,
    pub uniques: Vec<DropUnique>,
    /// One that drops here too and has no price, so what it's worth isn't known.
    pub unpriced: Option<Str>,
}
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Point {
    pub chaos: f64,
    pub thin: bool,
    pub swing: Option<Swing>,
    /// The unique the price is of, and how many were priced on the base.
    pub top: Option<Str>,
    pub of: usize,
    pub day1: bool,
    pub no_world: bool,
    pub boss: bool,
    pub pool: Option<Arc<Pool>>,
}

/// Where prices come from.
pub trait Lookup {
    fn get(&self, group: &Group, base: &str) -> Option<Point>;
}
pub struct NoPrices;
impl Lookup for NoPrices {
    fn get(&self, _: &Group, _: &str) -> Option<Point> {
        None
    }
}

/// A move of 3 times in a week or twice in a day.
pub fn swing(p: &Price) -> Option<Swing> {
    let size = |from: Option<f64>, by: f64| {
        from.filter(|f| *f > 0.0 && p.chaos > 0.0).map(|f| libm::log(p.chaos / f).abs()).filter(|m| *m >= libm::log(by) - 1e-9).unwrap_or(0.0)
    };
    let (week, day) = (size(p.d7, 3.0), size(p.d1, 2.0));
    if week == 0.0 && day == 0.0 {
        None
    } else if week >= day {
        p.d7.map(|was| Swing { was, days: 7 })
    } else {
        p.d1.map(|was| Swing { was, days: 1 })
    }
}

/// Of a unique's variants: the dearest solid one, the dearest of all, or the cheapest solid one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Variants {
    Market,
    Safety,
    Drop,
}

/// Prices by name, shared by every lookup over them.
pub struct Index<'a> {
    items: &'a [Price],
    at: HashMap<&'a str, Vec<u32>>,
}

/// `5L`, `6 links` and foil variants aren't what drops.
fn special_variant(p: &Price) -> bool {
    let v = p.variant.to_ascii_lowercase();
    if v.is_empty() {
        return false;
    }
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let b = v.as_bytes();
    v.contains("link")
        || (0..b.len().saturating_sub(1)).any(|i| matches!(b[i], b'5' | b'6') && b[i + 1] == b'l' && (i == 0 || !word(b[i - 1])) && b.get(i + 2).is_none_or(|c| !word(*c)))
        || (v == "relic" && p.kind != "UniqueRelic")
}

/// The row of a drop in a tier 15 map (area level 82), where the price list has one per item level:
/// PoE 1's Wombgifts, listed from 40, 68, 75 and 84.
fn map_drop(p: &Price) -> bool {
    p.name.ends_with(" Wombgift") && p.variant.as_str() == MAP_DROP_LEVEL
}
pub const MAP_DROP_LEVEL: &str = "75";

impl<'a> Index<'a> {
    pub fn new(items: &'a [Price]) -> Index<'a> {
        let mut at: HashMap<&str, Vec<u32>> = HashMap::with_capacity(items.len());
        for (i, p) in items.iter().enumerate() {
            if !special_variant(p) {
                at.entry(p.name.as_str()).or_default().push(i as u32);
            }
        }
        Index { items, at }
    }
    /// The row of this item level, or a plain one.
    fn at_level(&self, types: &[&str], name: &str, level: &str) -> Option<&'a Price> {
        let all = self.at.get(name)?;
        let items: &'a [Price] = self.items;
        let lines = types.iter().map(|t| all.iter().map(|i| &items[*i as usize]).filter(|p| p.kind == *t).collect::<Vec<_>>()).find(|l| !l.is_empty())?;
        lines.iter().find(|p| p.variant == level).or_else(|| lines.iter().find(|p| p.variant.is_empty())).copied()
    }
    fn find(&self, rule: Variants, types: &[&str], name: &str, base: Option<&str>) -> Option<&'a Price> {
        let all = self.at.get(name)?;
        let items: &'a [Price] = self.items;
        for t in types {
            let lines: Vec<&'a Price> = all.iter().map(|i| &items[*i as usize]).filter(|p| *t == "*" || p.kind == *t).collect();
            if lines.is_empty() {
                continue;
            }
            if let Some(p) = lines.iter().find(|p| p.variant.is_empty()) {
                return Some(p);
            }
            if rule != Variants::Safety {
                if let Some(p) = lines.iter().find(|p| map_drop(p)) {
                    return Some(p);
                }
            }
            let on_base: Vec<&Price> = base.map_or(vec![], |b| lines.iter().copied().filter(|p| p.variant.split(", ").any(|v| v == b)).collect());
            let pool = if on_base.is_empty() { lines } else { on_base };
            let solid: Vec<&Price> = if rule == Variants::Safety { vec![] } else { pool.iter().copied().filter(|p| !p.thin()).collect() };
            let list = if solid.is_empty() { pool } else { solid };
            return list.into_iter().reduce(|a, b| if if rule == Variants::Drop { b.chaos < a.chaos } else { b.chaos > a.chaos } { b } else { a });
        }
        None
    }
}

fn point(p: &Price) -> Point {
    Point { chaos: p.chaos, thin: p.thin(), swing: swing(p), day1: p.day1, ..Point::default() }
}
fn is_replica(name: &str) -> bool {
    name.starts_with("Replica ")
}

/// A base's price is its dearest unique's (or its cheapest one's).
pub struct Market<'a> {
    index: &'a Index<'a>,
    t: &'a GameTables,
    /// Take the cheapest unique on a base.
    min: bool,
    variants: Variants,
    /// Uniques that don't drop at random count too.
    all: bool,
}
impl<'a> Market<'a> {
    pub fn new(index: &'a Index<'a>, t: &'a GameTables, min: bool) -> Market<'a> {
        Market { index, t, min, variants: Variants::Market, all: false }
    }
    /// For the safety net: the dearest variant, thin or not.
    pub fn safety(index: &'a Index<'a>, t: &'a GameTables) -> Market<'a> {
        Market { index, t, min: false, variants: Variants::Safety, all: false }
    }
}
impl Lookup for Market<'_> {
    fn get(&self, g: &Group, base: &str) -> Option<Point> {
        if let Some(level) = g.level {
            return self.index.at_level(g.ninja, base, level).map(point);
        }
        if !g.unique {
            return self.index.find(self.variants, g.ninja, base, None).map(point);
        }
        let priced: Vec<&Price> = self
            .t
            .uniques
            .on(base)
            .iter()
            .filter(|n| is_replica(n) == g.replica && (self.all || self.t.drops.random(n)))
            .filter_map(|n| if g.foulborn { self.index.find(self.variants, g.ninja, &format!("Foulborn {n}"), Some(base)) } else { self.index.find(self.variants, g.ninja, n, Some(base)) })
            .collect();
        let of = priced.len();
        let pick = priced.into_iter().reduce(|a, b| if if self.min { b.chaos < a.chaos } else { b.chaos > a.chaos } { b } else { a })?;
        Some(Point { top: Some(pick.name.clone()), of, ..point(pick) })
    }
}

const DROP_WEIGHT: [f64; 6] = [1.0, 3.0, 8.0, 20.0, 45.0, 100.0];
pub fn drop_weight(tier: Option<u8>) -> f64 {
    tier.and_then(|t| DROP_WEIGHT.get(t as usize).copied()).unwrap_or(45.0)
}

/// A base's price is the average of its uniques by how often they drop, the
/// rarest ones left out as a chase.
pub struct Drops<'a> {
    index: &'a Index<'a>,
    t: &'a GameTables,
    not_avg: &'a [Str],
    boss_in: &'a [Str],
    seen: RefCell<HashMap<Str, Option<Point>>>,
}
impl<'a> Drops<'a> {
    pub fn new(index: &'a Index<'a>, t: &'a GameTables, not_avg: &'a [Str], boss_in: &'a [Str]) -> Drops<'a> {
        Drops { index, t, not_avg, boss_in, seen: RefCell::default() }
    }
    fn make(&self, g: &Group, base: &str) -> Option<Point> {
        let d = &self.t.drops;
        let on: Vec<&Str> = self.t.uniques.on(base).iter().filter(|n| !is_replica(n)).collect();
        let world: Vec<&Str> = on.iter().copied().filter(|n| d.random(n)).collect();
        if world.is_empty() {
            let best = Market { index: self.index, t: self.t, min: false, variants: Variants::Drop, all: true }.get(g, base);
            return Some(Point { no_world: true, ..best.unwrap_or(Point { thin: true, ..Point::default() }) });
        }
        let ticked: Vec<&Str> = on.iter().copied().filter(|n| self.boss_in.contains(n) && d.boss(n) && !world.contains(n)).collect();
        let hit = |n: &Str| self.index.find(Variants::Drop, g.ninja, n, Some(base));
        let all: Vec<(&Str, &Price)> = world.iter().chain(&ticked).filter_map(|n| Some((*n, hit(n)?))).collect();
        if all.is_empty() {
            return None;
        }
        let kept: Vec<_> = all.iter().filter(|x| !self.not_avg.contains(x.0)).collect();
        let priced = if kept.is_empty() { all.iter().collect() } else { kept };
        let is_chase = |x: &(&Str, &Price)| !ticked.contains(&x.0) && d.tier(x.0) == Some(0);
        let chased = priced.iter().filter(|x| is_chase(x)).count();
        let counted: Vec<_> = if chased < priced.len() { priced.iter().copied().filter(|x| !is_chase(x)).collect() } else { priced.clone() };
        let w = |x: &(&Str, &Price)| drop_weight(d.tier(x.0));
        let total = counted.iter().fold(0.0, |n, x| n + w(x));
        let avg = counted.iter().fold(0.0, |n, x| n + w(x) * x.1.chaos) / total;
        let lead = counted.iter().copied().reduce(|a, b| if w(b) * b.1.chaos > w(a) * a.1.chaos { b } else { a })?;
        let mut chase: Vec<(Str, f64)> = priced.iter().filter(|x| is_chase(x)).map(|x| (x.0.clone(), x.1.chaos)).collect();
        chase.sort_by(|a, b| b.1.total_cmp(&a.1));
        let has = |list: &[&(&Str, &Price)], n: &Str| list.iter().any(|x| x.0 == n);
        let mut uniques: Vec<DropUnique> = all
            .iter()
            .map(|x| DropUnique {
                name: x.0.clone(),
                chaos: x.1.chaos,
                tier: d.tier(x.0),
                counted: has(&counted, x.0),
                chase: has(&priced, x.0) && is_chase(x),
                out: !has(&priced, x.0),
                no_drop: false,
                boss: ticked.contains(&x.0),
                boss_in: ticked.contains(&x.0),
            })
            .collect();
        for n in on.iter().filter(|n| !all.iter().any(|x| x.0 == **n)) {
            uniques.push(DropUnique {
                name: (*n).clone(),
                chaos: hit(n).map_or(0.0, |p| p.chaos),
                tier: d.tier(n),
                counted: false,
                chase: false,
                out: false,
                no_drop: true,
                boss: d.boss(n),
                boss_in: ticked.contains(n),
            });
        }
        uniques.sort_by(|a, b| b.chaos.total_cmp(&a.chaos));
        let unpriced = world.iter().find(|n| !all.iter().any(|x| x.0 == **n) && d.tier(n) != Some(0) && !self.not_avg.contains(n)).map(|n| (*n).clone());
        Some(Point {
            chaos: avg,
            thin: counted.iter().all(|x| x.1.thin()),
            swing: swing(lead.1),
            top: None,
            of: counted.len(),
            day1: lead.1.day1,
            no_world: false,
            boss: on.iter().any(|n| !world.contains(n) && d.boss(n)),
            pool: Some(Arc::new(Pool { of: counted.len(), chase, uniques, unpriced })),
        })
    }
}
impl Lookup for Drops<'_> {
    fn get(&self, g: &Group, base: &str) -> Option<Point> {
        if !g.unique || g.foulborn || g.replica {
            return Market { index: self.index, t: self.t, min: false, variants: Variants::Drop, all: false }.get(g, base);
        }
        if let Some(p) = self.seen.borrow().get(base) {
            return p.clone();
        }
        let p = self.make(g, base);
        self.seen.borrow_mut().insert(Str::from(base), p.clone());
        p
    }
}

// ---- PoE 2 -----------------------------------------------------------------------

/// PoE 2 prices in chaos by item name, and by unique name and base.
#[derive(Debug, Clone, Default)]
pub struct Prices2 {
    pub item: HashMap<Str, f64>,
    /// Name, then base (empty: any base).
    pub unique: HashMap<Str, Vec<(Str, f64)>>,
}
impl Prices2 {
    pub fn item(&self, name: &str) -> Option<f64> {
        self.item.get(name).copied().filter(|v| *v > 0.0)
    }
    pub fn unique(&self, name: &str, base: &str) -> Option<f64> {
        let list = self.unique.get(name)?;
        list.iter().find(|x| x.0 == base).or_else(|| list.iter().find(|x| x.0.is_empty())).map(|x| x.1).filter(|v| *v > 0.0)
    }
}

/// `loot`: the average of what drops, as the Loot sections want it; else the
/// dearest unique on the base.
pub struct Market2<'a> {
    pub prices: &'a Prices2,
    pub t: &'a GameTables,
    pub not_avg: &'a [Str],
    pub boss_in: &'a [Str],
    pub loot: bool,
}
impl Market2<'_> {
    fn uniques(&self, base: &str) -> Vec<(Str, f64)> {
        let mut v: Vec<(Str, f64)> = self.t.uniques.on(base).iter().filter_map(|n| Some((n.clone(), self.prices.unique(n, base)?))).collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v
    }
    fn loot(&self, base: &str) -> Option<Point> {
        let d = &self.t.drops;
        let names = self.t.uniques.on(base);
        if names.is_empty() {
            return None;
        }
        let world: Vec<&Str> = names.iter().filter(|n| !d.restricted(n) && !d.never(n)).collect();
        let all = self.uniques(base);
        let ticked: Vec<&Str> = names.iter().filter(|n| d.restricted(n) && self.boss_in.contains(n)).collect();
        let chase_names: Vec<&Str> = names.iter().filter(|n| crate::tables_gen::POE2_MYTHIC.contains(n) && !ticked.contains(n) && (world.is_empty() || world.contains(n))).collect();
        let chase: Vec<(Str, f64)> = chase_names.iter().map(|n| ((*n).clone(), all.iter().find(|x| x.0 == **n).map_or(0.0, |x| x.1))).collect();
        let listed: Vec<(Str, f64)> = all.iter().cloned().chain(chase_names.iter().filter(|n| !all.iter().any(|x| x.0 == ***n)).map(|n| ((*n).clone(), 0.0))).collect();
        let unique = |x: &(Str, f64)| DropUnique { name: x.0.clone(), chaos: x.1, tier: None, counted: false, chase: chase_names.contains(&&x.0), out: false, no_drop: false, boss: false, boss_in: false };
        if world.is_empty() {
            let p = Point { chaos: all.first().map_or(0.0, |x| x.1), thin: all.is_empty(), top: all.first().map(|x| x.0.clone()), of: 1, no_world: true, ..Point::default() };
            if chase.is_empty() {
                return Some(p);
            }
            let uniques = listed
                .iter()
                .map(|x| {
                    let gone = d.never(&x.0) && !d.restricted(&x.0);
                    DropUnique { no_drop: gone, boss: !gone, ..unique(x) }
                })
                .collect();
            return Some(Point { top: None, pool: Some(Arc::new(Pool { of: chase.len(), chase, uniques, unpriced: None })), ..p });
        }
        let pool: Vec<&(Str, f64)> = all.iter().filter(|x| world.contains(&&x.0) || ticked.contains(&&x.0)).collect();
        let kept: Vec<_> = pool.iter().copied().filter(|x| !self.not_avg.contains(&x.0)).collect();
        let priced = if kept.is_empty() { pool.clone() } else { kept };
        let rest: Vec<_> = priced.iter().copied().filter(|x| !chase_names.contains(&&x.0)).collect();
        let counted = if rest.is_empty() { priced.clone() } else { rest };
        let has = |l: &[&(Str, f64)], x: &(Str, f64)| l.iter().any(|y| y.0 == x.0);
        let uniques: Vec<DropUnique> = listed
            .iter()
            .map(|x| {
                let r = d.restricted(&x.0);
                DropUnique { counted: has(&counted, x), out: has(&pool, x) && !has(&priced, x), boss: r, boss_in: r && ticked.contains(&&x.0), no_drop: !r && d.never(&x.0), ..unique(x) }
            })
            .collect();
        let boss = names.iter().any(|n| d.restricted(n));
        if counted.is_empty() {
            return (!chase.is_empty()).then(|| Point { thin: true, boss, pool: Some(Arc::new(Pool { of: 0, chase, uniques, unpriced: None })), ..Point::default() });
        }
        let of = counted.len();
        let unpriced = world.iter().find(|n| d.known(n) && !all.iter().any(|x| x.0 == ***n) && !chase_names.contains(n) && !self.not_avg.contains(n)).map(|n| (*n).clone());
        Some(Point { chaos: counted.iter().fold(0.0, |n, x| n + x.1) / of as f64, of, boss, pool: Some(Arc::new(Pool { of, chase, uniques, unpriced })), ..Point::default() })
    }
}
impl Lookup for Market2<'_> {
    fn get(&self, g: &Group, base: &str) -> Option<Point> {
        if !g.unique {
            return self.prices.item(base).map(|chaos| Point { chaos, ..Point::default() });
        }
        if self.loot {
            return self.loot(base);
        }
        let u = self.uniques(base);
        let of = u.len();
        u.into_iter().next().map(|(n, chaos)| Point { chaos, top: Some(n), of, ..Point::default() })
    }
}

// ---- helpers ---------------------------------------------------------------------

/// A recipe item's price: the group's own price, Chaos Orbs at 1.
pub fn base_price(lookup: &dyn Lookup, kind: &str, base: &str) -> Option<f64> {
    if base == "Chaos Orb" && kind == "currency" {
        return Some(1.0);
    }
    lookup.get(GROUPS.iter().find(|g| g.kind == kind)?, base).map(|p| p.chaos)
}

/// Whether last league's first prices stand in: only in a new league's first week,
/// and never in the league they come from. In Standard, an older league or one
/// whose start isn't known a missing price stays missing.
pub fn day1_applies(league: &str, table: &str, started: Option<f64>, now: f64) -> bool {
    !table.is_empty() && table != league && started.is_some_and(|s| now >= s && now - s < 7. * 86_400_000.)
}
/// Last league's prices for what has no live one yet.
pub fn with_day1(live: &[Price], table: &[Price]) -> Vec<Price> {
    let have: HashSet<&Str> = live.iter().map(|p| &p.name).collect();
    live.iter().cloned().chain(table.iter().filter(|p| !have.contains(&p.name) && p.chaos > 0.0).map(|p| Price { day1: true, ..p.clone() })).collect()
}


#[cfg(test)]
mod day1_tests {
    use super::day1_applies;
    #[test]
    fn first_prices_are_for_a_new_leagues_first_week() {
        let (start, day) = (1_800_000_000_000., 86_400_000.);
        let at = |league, days: f64| day1_applies(league, "Covens", Some(start), start + days * day);
        assert!(at("New", 0.) && at("New", 6.9));
        assert!(!at("New", 7.) && !at("New", -0.1), "not after it, nor before");
        assert!(!at("Covens", 1.), "not in the league they were read in");
        assert!(!day1_applies("Standard", "Covens", None, start), "nor where no start is known");
    }
}
