//! Resistances, attributes, and what of a build you can't use yet. PoE 1: summed from
//! the lines that give them, on worn gear, jewels, passives and auras you socket. A
//! careful sum, not PoB's: no pantheon, flasks, charges or lines with an "if". PoE 2:
//! as PoB worked them out for the import and for the build.
use crate::character::{Mine, Read, WornGems, counts, gem_key};
use crate::clusters::Clusters;
use crate::passives::Passives;
use indexmap::IndexMap;
use regex::Regex;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, LazyLock};
use woke_base::text::trim;
use woke_core::parser::meta::ItemCategory;
use woke_core::{GameData, parse};
use woke_pob::gems::class;
use woke_pob::in_use::Loadout;
use woke_pob::item::Item;
use woke_pob::model::ordered;
use woke_pob::parse::Stats;

pub const RESISTS: [&str; 4] = ["Fire", "Cold", "Lightning", "Chaos"];
pub const ATTRIBUTES: [&str; 3] = ["Strength", "Dexterity", "Intelligence"];
pub const CAP: f64 = 75.;
/// In the order of `RESISTS` and `ATTRIBUTES`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Defences { pub res: [f64; 4], /** The most each can be. */ pub max: [f64; 4], pub attr: [f64; 3] }

/// Each class's own attributes, in the order of `woke_pob::gems::CLASSES`.
const START: [[f64; 3]; 7] = [[23., 23., 14.], [32., 14., 14.], [14., 32., 14.], [20., 20., 20.], [14., 23., 23.], [23., 14., 23.], [14., 14., 32.]];

/// What Kitava takes in acts 5 and 10, off every resistance. From level 70 both, whatever act the log last named.
pub fn penalty(act: Option<i64>, level: Option<i64>) -> f64 {
    match act { _ if level.unwrap_or(0) >= 70 => -60., None => -60., Some(a) if a >= 10 => -60., Some(a) if a >= 5 => -30., _ => 0. }
}

macro_rules! re { ($name:ident, $($text:expr),*) => { static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new(concat!($($text),*)).unwrap()); } }
macro_rules! n { () => { r"([+-]?[0-9]+(?:\.[0-9]+)?)" } }
macro_rules! some { () => { "Fire|Cold|Lightning|Chaos|Fire and Cold|Fire and Lightning|Cold and Lightning|Fire and Chaos|Cold and Chaos|Lightning and Chaos" } }
re!(RES, "^(?:You and nearby allies gain )?", n!(), "% to (all Elemental|all|", some!(), ") Resistances?$");
// Purity of Fire, Ice and Lightning: "41% additional Fire Resistance".
re!(AURA, "^You and nearby allies gain ", n!(), "% additional (maximum )?(Fire|Cold|Lightning|Chaos) Resistance$");
re!(MAX, "^", n!(), "% to (?:all )?maximum (all Elemental|", some!(), ") Resistances?$");
re!(MAX_ALL, "^", n!(), "% to all maximum (Elemental )?Resistances$");
re!(ATTR, "^", n!(), " to (all Attributes|Strength|Dexterity|Intelligence|Strength and Dexterity|Strength and Intelligence|Dexterity and Intelligence)$");
re!(ATTR_MORE, "^", n!(), "% increased (Attributes|Strength|Dexterity|Intelligence)$");

/// `who`: the class or ascendancy. `lines`: every line that may give one, from wherever.
pub fn sum<'a>(who: &str, lines: impl Iterator<Item = &'a str>, penalty: f64) -> Defences {
    let mut out = Defences { res: [penalty; 4], max: [CAP; 4], attr: [0.; 3] };
    let (mut flat, mut more) = (class(who).map_or([0.; 3], |c| START[c]), [0.; 3]);
    // Which of them some words name.
    fn add<const N: usize>(to: &mut [f64; N], names: [&str; N], what: &str, n: f64) {
        for (i, name) in names.iter().enumerate() { if what.starts_with("all") && (N == 3 || i < 3 || what == "all") || what == "Attributes" || what.split(" and ").any(|w| w == *name) { to[i] += n } }
    }
    for line in lines.flat_map(|l| l.split('\n')).map(trim) {
        // Most lines are of neither.
        if !line.contains("Resistance") && !ATTRIBUTES.iter().any(|a| line.contains(a)) && !line.contains("Attributes") { continue }
        let n = |c: &regex::Captures| c[1].parse::<f64>().unwrap_or(0.);
        if let Some(c) = MAX_ALL.captures(line) { add(&mut out.max, RESISTS, if c.get(2).is_some() { "all Elemental" } else { "all" }, n(&c)) }
        else if let Some(c) = MAX.captures(line) { add(&mut out.max, RESISTS, &c[2], n(&c)) }
        else if let Some(c) = AURA.captures(line) { add(if c.get(2).is_some() { &mut out.max } else { &mut out.res }, RESISTS, &c[3], n(&c)) }
        else if let Some(c) = RES.captures(line) { add(&mut out.res, RESISTS, &c[2], n(&c)) }
        else if let Some(c) = ATTR.captures(line) { add(&mut flat, ATTRIBUTES, &c[2], n(&c)) }
        else if let Some(c) = ATTR_MORE.captures(line) { add(&mut more, ATTRIBUTES, &c[2], n(&c)) }
    }
    out.attr = std::array::from_fn(|i| (flat[i] * (1. + more[i] / 100.)).floor());
    out
}

// ---- what gems and bases ask for ----

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default)]
struct Asks { l: Option<f64>, s: f64, d: f64, i: f64 }
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Level { r: f64, a: Asks, x: Vec<String> }
/// `t`: its tags, `st`: what it does at any level, `lv`: more at each.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Gem { t: Vec<String>, st: Vec<String>, lv: BTreeMap<u32, Level> }
impl Gem {
    /// A level the data doesn't reach (22, 23) reads as its highest.
    fn at(&self, level: Option<f64>) -> Option<&Level> {
        let want = level.unwrap_or(1.);
        self.lv.iter().rfind(|(n, _)| f64::from(**n) <= want).map(|x| x.1).or_else(|| self.lv.get(&1))
    }
}
/// PoE 1's gems and bases, from the tooltips' files.
pub struct Needs { gems: HashMap<String, Gem>, bases: IndexMap<String, Asks> }
impl Needs {
    /// Two megabytes: not on a window's thread.
    pub fn load(data_root: &Path) -> Result<Needs, String> {
        fn read<T: serde::de::DeserializeOwned>(root: &Path, file: &str) -> Result<T, String> {
            let path = root.join("data/tips").join(file);
            std::fs::read(&path).map_err(|e| e.to_string()).and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string())).map_err(|e| format!("What items ask for didn't load ({}: {e})", path.display()))
        }
        Ok(Needs { gems: read(data_root, "gems.json")?, bases: read(data_root, "bases.json")? })
    }
    /// PoB leaves a support's " Support" out.
    fn gem(&self, name: &str) -> Option<&Gem> { self.gems.get(name).or_else(|| self.gems.get(&format!("{name} Support"))).or_else(|| self.gems.get(name.strip_suffix(" Support")?)) }
    /// A magic item carries its base inside its name: the longest that fits.
    fn base(&self, i: &Item) -> Asks {
        let within = || self.bases.iter().filter(|(k, _)| i.name.contains(k.as_str())).rev().max_by_key(|(k, _)| k.encode_utf16().count()).map(|x| x.1);
        self.bases.get(&i.plain_base()).or_else(within).copied().unwrap_or_default()
    }
    fn item(&self, i: &Item) -> (f64, [f64; 3]) {
        re!(FLAT, r"^\+?([0-9]+) (Strength|Dexterity|Intelligence) Requirement$");
        re!(MORE, r"^([0-9]+)% (increased|reduced) Attribute Requirements$");
        let b = self.base(i);
        let (mut flat, mut more, mut none) = ([b.s, b.d, b.i], 0., false);
        for line in lines(i) {
            none |= line == "Has no Attribute Requirements";
            if let Some(c) = FLAT.captures(line) { flat[ATTRIBUTES.iter().position(|a| *a == &c[2]).unwrap()] += c[1].parse().unwrap_or(0.) }
            if let Some(c) = MORE.captures(line) { more += c[1].parse().unwrap_or(0.) * if &c[2] == "reduced" { -1. } else { 1. } }
        }
        (i.numbers.0[8].or(b.l).unwrap_or(0.), if none { [0.; 3] } else { flat.map(|n| (n * (1. + more / 100.)).floor()) })
    }
    /// What an aura you socket gives: "You and nearby allies gain ...".
    fn auras<'a>(&'a self, gems: &'a [WornGems]) -> impl Iterator<Item = &'a str> {
        // One on the weapon you swap to isn't up.
        gems.iter().filter(|g| counts(&g.slot)).flat_map(|g| &g.gems).filter_map(|x| Some((self.gem(&x.name).filter(|g| g.t.iter().any(|t| t == "Aura"))?, x.level)))
            .flat_map(|(g, level)| g.st.iter().chain(g.at(level).into_iter().flat_map(|l| &l.x))).map(String::as_str)
    }
}
fn lines(i: &Item) -> impl Iterator<Item = &str> { i.implicits.iter().chain(&i.mods).map(String::as_str) }

/// Something of the build you can't use yet.
#[derive(Clone, Debug, PartialEq)]
pub struct Need { /** The item's slot, or None for a gem. */ pub slot: Option<String>, pub what: String, /** "level 62", "155 Str (you 98)". */ pub short: Vec<String> }
#[derive(Clone, Debug)]
pub struct Shown { pub now: Defences, /** With the build's gear on. None: it has none. */ pub with_build: Option<Defences>, pub needs: Vec<Need> }

/// Whether this main hand fills both, so that off-hand can't go beside it. A bow takes a quiver.
fn fills_both(main: Option<&ItemCategory>, off: Option<&ItemCategory>) -> bool { main.is_some_and(|m| m.is_two_handed_melee() || *m == ItemCategory::Bow && off != Some(&ItemCategory::Quiver)) }

/// PoE 1. `l`: what of the build is in use, if one is.
pub fn poe1(r: &Read, mine: &Mine, l: Option<&Loadout>, act: Option<i64>, p: &Passives, needs: &Needs, data: &GameData) -> Shown {
    let level = r.level.unwrap_or(0) as f64;
    let mut taken: Vec<_> = r.nodes.iter().filter_map(|id| p.nodes.get(id)).map(|n| p.with_mastery(n, &r.masteries)).collect();
    // The site gives only the ids of a cluster jewel's passives: the jewels grow them, as in PoB.
    if let Some(c) = p.clusters.as_ref().filter(|_| !r.cluster_nodes.is_empty()) { taken.extend(grown(c, p, mine, &r.cluster_nodes)) }
    let worn: Vec<_> = mine.gear.iter().filter(|s| counts(&s.slot)).collect();
    let less = penalty(act, r.level);
    let sum_of = |gear: &[&Arc<Item>]| {
        let shared = taken.iter().flat_map(|n| &n.stats).map(String::as_str).chain(r.jewels.iter().flat_map(|j| lines(&j.1))).chain(needs.auras(&r.gems));
        sum(&r.class, gear.iter().flat_map(|i| lines(i)).chain(shared), less)
    };
    let now = sum_of(&worn.iter().map(|s| &s.item).collect::<Vec<_>>());
    let build: Vec<_> = l.and_then(|l| l.gear.as_ref()).into_iter().flat_map(|g| &g.item.slots).filter(|s| counts(&s.slot)).collect();
    let with_build = (!build.is_empty()).then(|| {
        let mut on: IndexMap<&str, &Arc<Item>> = worn.iter().chain(&build).map(|s| (s.slot.as_str(), &s.item)).collect();
        // Your off-hand can't stay beside the build's two-handed weapon, nor yours beside the build's off-hand.
        let has = |slot: &str| build.iter().any(|b| b.slot == slot);
        let kind = |slot: &str| on.get(slot).and_then(|i| parse(data, &i.game_text()).ok()?.category);
        if has("Weapon 1") != has("Weapon 2") && fills_both(kind("Weapon 1").as_ref(), kind("Weapon 2").as_ref()) { on.shift_remove(if has("Weapon 1") { "Weapon 2" } else { "Weapon 1" }); }
        sum_of(&on.into_values().collect::<Vec<_>>())
    });
    let short = |at: f64, attr: [f64; 3]| {
        let of = attr.into_iter().zip(now.attr).zip(ATTRIBUTES).filter(|((want, have), _)| want > have).map(|((want, have), a)| format!("{want} {} (you {have})", &a[..3]));
        (at > level).then(|| format!("level {at}")).into_iter().chain(of).collect::<Vec<_>>()
    };
    let gear = build.iter().map(|b| {
        let (at, attr) = needs.item(&b.item);
        Need { slot: Some(b.slot.clone()), what: if b.item.name.is_empty() { b.item.plain_base() } else { b.item.name.clone() }, short: short(at, attr) }
    });
    let mut seen = HashSet::new();
    let gems = l.and_then(|l| l.skills.as_ref()).into_iter().flat_map(|s| s.item.groups.iter()).filter(|g| g.enabled).flat_map(ordered).filter(|x| seen.insert(gem_key(&x.name))).filter_map(|x| {
        let at = needs.gem(&x.name)?.at(x.level)?;
        let name = &x.name[..x.name.len() - if gem_key(&x.name).len() < x.name.len() { " Support".len() } else { 0 }];
        Some(Need { slot: None, what: format!("{name} {}", x.level.unwrap_or(1.)), short: short(at.r, [at.a.s, at.a.d, at.a.i]) })
    });
    let needs = gear.chain(gems).filter(|n| !n.short.is_empty()).collect();
    Shown { now, with_build, needs }
}
fn grown(c: &Clusters, p: &Passives, mine: &Mine, taken: &[u64]) -> Vec<Arc<crate::passives::Node>> {
    let jewel = |id: u64| mine.jewels.iter().rfind(|j| j.0 == id).map(|j| j.1.clone());
    c.grow(&p.nodes, &jewel, 0).nodes.into_iter().filter(|n| taken.contains(&n.id)).collect()
}

/// PoE 2, from what PoB saved for each. `over`: how far above the cap each resistance is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Side { pub res: [f64; 4], pub over: [f64; 4], pub attr: [f64; 3] }
#[derive(Clone, Debug)]
pub struct Shown2 { pub now: Side, pub with_build: Option<Side>, /** The attribute, what the build asks for, and what you have. */ pub needs: Vec<(&'static str, f64, f64)> }
const SHORT: [&str; 3] = ["Str", "Dex", "Int"];
fn side(s: &Stats) -> Option<Side> {
    s.get("FireResist")?;
    let of = |k: String| s.get(&k).unwrap_or(0.);
    Some(Side { res: RESISTS.map(|r| of(format!("{r}Resist"))), over: RESISTS.map(|r| of(format!("{r}ResistOverCap"))), attr: SHORT.map(|a| of(a.into())) })
}
/// None: the import has no numbers saved.
pub fn poe2(import: &Stats, build: &Stats) -> Option<Shown2> {
    let now = side(import)?;
    // One saved with no attributes has nothing to compare.
    let known = import.get("Str").is_some();
    let needs = (0..3).filter(|_| known).filter_map(|i| Some((ATTRIBUTES[i], build.get(&format!("Req{}", SHORT[i]))?, now.attr[i]))).filter(|n| n.1 > n.2).collect();
    Some(Shown2 { now, with_build: side(build), needs })
}
