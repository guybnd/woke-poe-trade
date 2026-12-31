//! Pick a type, a base and an item level, change the rarity, or start with no item.
//! A base becomes an item the usual way: a made-up advanced copy of it, white, read
//! like any other (its defences pick PoE 1's mod list).
use crate::catalysts::Types;
use crate::data::InOrder;
use crate::engine::limits;
use crate::item::{CraftItem, ItemMod, Mark, Rarity, jewel_kind};
use crate::metamods::{Blocked, blocked_by};
use crate::pool::{CraftMod, ModFile, ModPool, Sides};
use crate::text::RANGE;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use woke_base::names::by_name;
use woke_base::num::round;
use woke_base::text::capital;
use woke_core::parser::item::ItemInfluence;
use woke_core::{BaseType, Game, Namespace};
use woke_net::js::{num, to_fixed};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Defence { Armour, Evasion, Shield, Ward }
impl Defence {
    pub const ALL: [Defence; 4] = [Defence::Armour, Defence::Evasion, Defence::Shield, Defence::Ward];
    pub fn name(self) -> &'static str { ["Armour", "Evasion", "Energy Shield", "Ward"][self as usize] }
    pub(crate) fn line(self) -> &'static str { ["Armour", "Evasion Rating", "Energy Shield", "Ward"][self as usize] }
    fn short(self) -> &'static str { ["AR", "EV", "ES", "Ward"][self as usize] }
    /// A base's at its best.
    fn of(self, b: &BaseType) -> Option<f64> { let a = b.armour.as_ref()?; Some([a.ar, a.ev, a.es, a.ward][self as usize]?[1]) }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Weapon {
    /** Physical damage. */ pub hit: (f64, f64),
    pub aps: f64,
    pub crit: f64,
    pub dps: f64,
    /// The rest of its base damage (Molten Hammer's fire).
    pub ele: Vec<(String, f64, f64)>,
    pub edps: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct CraftBase {
    pub name: String,
    /// The data's ("Body Armour"), and the copy's "Item Class:" ("Body Armours").
    pub category: String,
    pub class: String,
    pub icon: String,
    /// Its defences at their best and its damage, for the made-up copy ("Armour: 782").
    pub props: Vec<String>,
    pub defences: Vec<Defence>,
    /// The same, short: "AR 188 · EV 171".
    pub stats: String,
    /// The level it drops at; 0: not known.
    pub level: i32,
    pub weapon: Option<Weapon>,
    /// "+(20-30)% to Fire Resistance".
    pub implicits: Vec<String>,
    /// Among its type: physical DPS, or its defences added up.
    pub rank: f64,
}

/// What the data says of a base beyond the item list: level, weapon, implicits.
#[derive(Default)]
pub enum Stats { #[default] None, Poe1(HashMap<String, Tip>, HashMap<String, Extra>), Poe2(Drops) }
#[derive(Deserialize)]
pub struct Tip { ph: Option<(f64, f64)>, at: Option<f64>, cr: Option<f64>, l: Option<i32> }
#[derive(Deserialize)]
pub struct Extra { im: Option<Vec<String>> }
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Drops { drops: HashMap<String, i32>, implicits: HashMap<String, Vec<String>>, weapons: HashMap<String, Numbers> }
/// Lowest, highest, milliseconds an attack, crit in hundredths of a percent, other damage.
#[derive(Deserialize)]
#[serde(untagged)]
enum Numbers { More(f64, f64, f64, f64, InOrder<(f64, f64)>), Plain(f64, f64, f64, f64) }

type Known<'a> = (i32, Option<(f64, f64, f64, f64, &'a [(String, (f64, f64))])>, &'a [String]);
impl Stats {
    fn of(&self, name: &str) -> Known<'_> {
        match self {
            Stats::None => (0, None, &[]),
            Stats::Poe1(bases, extras) => {
                let b = bases.get(name);
                let weapon = b.and_then(|b| { let at = b.at.filter(|a| *a != 0.)?; let ph = b.ph.unwrap_or_default(); Some((ph.0, ph.1, at, b.cr.unwrap_or(0.), &[][..])) });
                (b.and_then(|b| b.l).unwrap_or(0), weapon, extras.get(name).and_then(|e| e.im.as_deref()).unwrap_or(&[]))
            }
            Stats::Poe2(f) => {
                let weapon = f.weapons.get(name).map(|w| match w { Numbers::More(a, b, c, d, e) => (*a, *b, *c, *d, &e.0[..]), Numbers::Plain(a, b, c, d) => (*a, *b, *c, *d, &[][..]) });
                (f.drops.get(name).copied().unwrap_or(0), weapon, f.implicits.get(name).map_or(&[], |l| l))
            }
        }
    }
}

/// The copy's item class for a category.
pub fn item_class(game: Game, category: &str) -> String {
    match (game, category) {
        (Game::Poe1, c) if c.starts_with("One-Handed ") || c.starts_with("Two-Handed ") => format!("{}s", c.replace("-Handed", " Hand")),
        (_, "Staff") => "Staves".into(),
        (Game::Poe1, "Warstaff") => "Warstaves".into(),
        (Game::Poe2, "Warstaff") => "Quarterstaves".into(),
        (Game::Poe2, "Focus") => "Foci".into(),
        (Game::Poe2, "TrapTool") => "Traps".into(),
        (_, "Boots" | "Gloves") => category.into(),
        _ => format!("{category}s"),
    }
}

/// Every base there is a mod list for.
pub fn craft_bases<'a>(items: impl IntoIterator<Item = &'a BaseType>, file: &ModFile, stats: &Stats) -> Vec<CraftBase> {
    let game = file.game;
    let has = |class: &str| { let k = class.replace(' ', "_"); file.kinds().any(|x| x.strip_prefix(&*k).is_some_and(|r| r.is_empty() || r.starts_with('_'))) };
    let mut listed: HashMap<String, bool> = HashMap::new();
    let mut seen = HashSet::new();
    let mut out = vec![];
    for b in items {
        let Some(c) = b.craftable.as_ref().filter(|c| b.namespace == Namespace::Item && c.unique_only != Some(true)) else { continue };
        let category = c.category.as_str();
        // PoE 2's Runeforged and Runemastered bases only come as uniques.
        if category.is_empty() || seen.contains(b.ref_name.as_str()) || (game == Game::Poe2 && (b.ref_name.starts_with("Runeforged ") || b.ref_name.starts_with("Runemastered "))) { continue }
        let class = item_class(game, category);
        // Jewels have a list per base (PoE 2's is named after it, "Time-Lost_Ruby"): Timeless and the like have none.
        let fits = if category.ends_with("Jewel") {
            if game == Game::Poe1 { jewel_kind(&b.ref_name).is_some_and(|k| file.has(k)) } else { file.has(&b.ref_name.replace(' ', "_")) }
        } else { *listed.entry(class.clone()).or_insert_with(|| has(&class)) };
        if !fits { continue }
        seen.insert(b.ref_name.as_str());
        let defs: Vec<(Defence, f64)> = Defence::ALL.into_iter().filter_map(|d| Some((d, d.of(b)?))).collect();
        let (level, w, implicits) = stats.of(&b.ref_name);
        let weapon = w.and_then(|(lo, hi, at, crit, ele)| {
            let aps = if at > 0. { round(100000. / at) / 100. } else { 0. };
            let dps = |lo: f64, hi: f64| round((lo + hi) / 2. * aps * 10.) / 10.;
            let ele: Vec<_> = ele.iter().map(|(t, (lo, hi))| (t.clone(), *lo, *hi)).collect();
            let edps = round(ele.iter().fold(0., |n, e| n + dps(e.1, e.2)) * 10.) / 10.;
            (aps != 0.).then(|| Weapon { hit: (lo, hi), aps, crit: crit / 100., dps: dps(lo, hi), ele, edps })
        });
        let mut props: Vec<String> = defs.iter().map(|(d, v)| format!("{}: {}", d.line(), num(*v))).collect();
        if let Some(w) = &weapon {
            props.push(format!("Physical Damage: {}-{}", num(w.hit.0), num(w.hit.1)));
            props.extend(w.ele.iter().map(|(t, lo, hi)| format!("{} Damage: {}-{} ({t})", capital(t), num(*lo), num(*hi))));
            props.push(format!("Critical {} Chance: {}%", if game == Game::Poe2 { "Hit" } else { "Strike" }, to_fixed(w.crit, 2)));
            props.push(format!("Attacks per Second: {}", to_fixed(w.aps, 2)));
        }
        out.push(CraftBase {
            name: b.ref_name.clone(), category: category.into(), class, icon: b.icon.clone(), props, level,
            stats: defs.iter().map(|(d, v)| format!("{} {}", d.short(), num(*v))).collect::<Vec<_>>().join(" · "),
            rank: weapon.as_ref().map_or_else(|| defs.iter().fold(0., |n, d| n + d.1), |w| w.dps),
            defences: defs.into_iter().map(|d| d.0).collect(),
            weapon, implicits: implicits.to_vec(),
        });
    }
    out.sort_by(|a, b| by_name(&a.category, &b.category).then_with(|| by_name(&a.name, &b.name)));
    out
}

/// The types as the menus group them, by the data's category in either game.
const GROUPS: [(&str, &[&str]); 5] = [
    ("Armour", &["Body Armour", "Helmet", "Gloves", "Boots", "Shield", "Buckler", "Focus", "Quiver"]),
    ("One hand", &["Claw", "Dagger", "Rune Dagger", "One-Handed Axe", "One Hand Axe", "One-Handed Mace", "One Hand Mace", "One-Handed Sword", "One Hand Sword", "Flail", "Spear", "Sceptre", "Wand"]),
    ("Two hand", &["Bow", "Crossbow", "Staff", "Warstaff", "Two-Handed Axe", "Two Hand Axe", "Two-Handed Mace", "Two Hand Mace", "Two-Handed Sword", "Two Hand Sword", "Talisman", "TrapTool"]),
    ("Jewellery", &["Amulet", "Ring", "Belt"]),
    ("Jewels", &["Jewel", "Abyss Jewel"]),
];
/// A category as the game calls it.
pub fn type_label(game: Game, category: &str) -> &str { match (game, category) { (Game::Poe2, "TrapTool") => "Trap", (Game::Poe2, "Warstaff") => "Quarterstaff", (_, c) => c } }

#[derive(Clone, Debug, PartialEq)]
pub struct CraftType { pub category: String, pub label: String, pub count: usize, /** A base to show for it. */ pub icon: String }
/// The types in their groups; those not listed go under Other.
pub fn craft_types(game: Game, bases: &[CraftBase]) -> Vec<(&'static str, Vec<CraftType>)> {
    let made = |c: &str| {
        let of: Vec<&CraftBase> = bases.iter().filter(|b| b.category == c).collect();
        let icon = of.iter().find(|b| !b.icon.is_empty() && !b.icon.contains("NOT_FOUND")).or(of.first())?.name.clone();
        Some(CraftType { category: c.into(), label: type_label(game, c).into(), count: of.len(), icon })
    };
    let mut other: Vec<&str> = bases.iter().map(|b| b.category.as_str()).filter(|c| !GROUPS.iter().any(|g| g.1.contains(c))).collect();
    other.sort();
    other.dedup();
    GROUPS.iter().map(|(g, cs)| (*g, cs.iter().filter_map(|c| made(c)).collect::<Vec<_>>())).chain([("Other", other.into_iter().filter_map(made).collect())]).filter(|g| !g.1.is_empty()).collect()
}

impl CraftBase {
    /// Under the defence toggles: none on shows all, else exactly those defences.
    pub fn fits(&self, on: &[Defence]) -> bool { on.is_empty() || (self.defences.len() == on.len() && self.defences.iter().all(|d| on.contains(d))) }
    /// A white item of it as the game's advanced copy would show it.
    /// Its white copy, with these influences.
    pub fn copy_of(&self, level: i32, influences: &[ItemInfluence]) -> String {
        let of: Vec<String> = influences.iter().map(|i| format!("{i:?} Item")).collect();
        if of.is_empty() { self.copy(level) } else { format!("{}{}\n", self.copy(level), of.join("\n")) }
    }
    pub fn copy(&self, level: i32) -> String {
        let mut out = vec![format!("Item Class: {}", self.class), "Rarity: Normal".into(), self.name.clone(), "--------".into()];
        if !self.props.is_empty() { out.extend(self.props.iter().cloned()); out.push("--------".into()) }
        out.extend([format!("Item Level: {level}"), "--------".into()]);
        // Its implicits at their top roll: "+(20-30)%" is "+30(20-30)%".
        if !self.implicits.is_empty() { out.push("{ Implicit Modifier }".into()); out.extend(self.implicits.iter().map(|l| RANGE.replace_all(l, "$2($1-$2)").into_owned())); out.push("--------".into()) }
        out.push(String::new());
        out.join("\n")
    }
}

/// The item's mods that a new base's list has too, and those it can't roll. A mod the data
/// doesn't know (an essence's, a desecrated one) stays.
pub fn carry_mods(mods: &[ItemMod], pool: &ModPool, cannot_roll: &[Blocked], types: &Types) -> (Vec<ItemMod>, Vec<ItemMod>) {
    let (mut keep, mut gone) = (vec![], vec![]);
    for m in mods {
        let Some(own) = m.data.as_ref().filter(|_| !m.unique) else { keep.push(m.clone()); continue };
        if blocked_by(own, cannot_roll).is_some() { gone.push(m.clone()); continue }
        let same = |x: &&Arc<CraftMod>| x.side == m.side && x.words == own.words && blocked_by(x, cannot_roll).is_none();
        // The bench's own: where the bench has it for this base too. An essence's: where an essence gives it.
        let all = || { let (rolled, crafted) = if m.crafted && !pool.bench.is_empty() { (None, Some(pool.bench.iter())) } else { (Some(pool.all()), None) }; rolled.into_iter().flatten().chain(crafted.into_iter().flatten()) };
        let next = all().filter(same).min_by_key(|x| (x.pool != own.pool, x.tier != own.tier)).cloned()
            .or_else(|| pool.essences.iter().any(|e| e.sides.contains(&m.side) && e.words == own.words).then(|| own.clone()))
            // One an Aldur's rune made: where the one it was made from rolls.
            .or_else(|| types.turned(own, |x| blocked_by(x, cannot_roll).is_none() && pool.all().any(|p| p.side == x.side && p.text == x.text)));
        match next {
            Some(d) => keep.push(ItemMod { tier: if Arc::ptr_eq(&d, own) { m.tier } else { Some(d.tier) }, data: Some(d), ..m.clone() }),
            None => gone.push(m.clone()),
        }
    }
    (keep, gone)
}

/// The item at another rarity, by hand: what it has no room for comes off, last first. A white
/// one has no mods at all. A fractured one is the first to stay on a Magic one (what Scouring
/// leaves in PoE 1); a bone's mods and the marks are a Rare's only.
pub fn with_rarity(item: &CraftItem, rarity: Rarity) -> (CraftItem, Vec<ItemMod>) {
    // An Upgrading Forgemark lies on a mod that can stay without it.
    let unmarked = |m: &ItemMod| ItemMod { mark: m.mark.clone().filter(|k| rarity == Rarity::Rare || k.kind != Mark::Upgrade), ..m.clone() };
    let item = &item.with(item.mods.iter().map(unmarked).collect());
    let room = limits(item, rarity);
    let mut used = Sides::<i32>::default();
    let mut stay = vec![false; item.mods.len()];
    let can = |m: &ItemMod| rarity == Rarity::Rare || !(m.desecrated || m.unrevealed || m.mark.is_some());
    for fractured in [true, false] {
        for (i, m) in item.mods.iter().enumerate().filter(|m| m.1.fractured == fractured) {
            if rarity != Rarity::Normal && (m.unique || (can(m) && used[m.side] < room[m.side])) { used[m.side] += 1; stay[i] = true }
        }
    }
    let gone = item.pick(|i| !stay[i]);
    // A rare made here has no name of its own yet: it shows its base.
    let name = if rarity == Rarity::Rare && item.rarity == Rarity::Rare { &item.name } else { &item.base }.clone();
    let next = CraftItem { rarity, name, ..item.changed(item.pick(|i| stay[i])) };
    // The room one of them gave went with it.
    if next.extra() == item.extra() { return (next, gone) }
    let (next, more) = with_rarity(&next, rarity);
    (next, gone.into_iter().chain(more).collect())
}
