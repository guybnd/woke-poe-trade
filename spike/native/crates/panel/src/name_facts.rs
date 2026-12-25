//! What the tooltip of an item known by its name says under its own text: a
//! base's numbers and its uniques, what an essence forces, what a card's set
//! makes and where it drops, a map's cards. The page's tip-content.ts,
//! base-tip-extras.ts, card-tip-extras.ts, essence-tip.ts and poe2/tip.ts.
//! It reads files: off the window's thread.
use super::files::{CARDS, DROPS, Lazy};
use super::item_tip::list::{List, Row as Listed};
use super::item_tip::stack::{Side, Slot};
use super::ties::{Stash, Ties};
use gpui::Rgba;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;
use woke_core::{BaseType, GameData, Namespace};
use woke_net::prices::cards;
use woke_net::prices::trust::CardChances;
use woke_net::prices::units::Rates;
use woke_net::prices::variable::is_variable;
use woke_net::prices::book::{PriceBook, Row};
use woke_base::text::finished;
use woke_net::related::made::make;
use woke_net::related::numbers::Base as Numbers;
use woke_net::related::recipe::cards_for;
use woke_net::related::tips::{GRANTS, GrantedSkills};
use woke_net::related::tables::{ABYSS, TIMELESS};
use woke_net::related::unique::{foulborn, vestigial_of};
use woke_net::related::{Tips, uniques_on};
use woke_ui::parts::item::OnBase;
use woke_ui::theme::*;

pub(crate) type Line = Vec<(String, Rgba)>;
const ON_BASE: &str = "Uniques that drop on this base";
pub(crate) type Group = Vec<Line>;

/// The app's prices as they are when the tooltip opens.
pub(crate) struct Asked { pub book: Arc<PriceBook>, pub rates: Rates, pub chances: Option<Arc<CardChances>>, pub kit: Option<Arc<super::edits::Kit>>, pub stash: Option<Arc<Stash>> }
impl Asked {
    pub fn now(t: &Ties) -> Option<Asked> {
        let book = t.market.as_ref()?.prices.book();
        let rates = book.rates(t.kit.as_ref().map(|k| k.unit()).unwrap_or_default());
        Some(Asked { rates, chances: t.sources.as_ref().and_then(|s| s.chances.clone()), kit: t.kit.clone(), stash: t.stash.clone(), book })
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Base { ar: Option<[f64; 2]>, ev: Option<[f64; 2]>, es: Option<[f64; 2]>, wd: Option<[f64; 2]>, ph: Option<[f64; 2]>, at: f64, cr: f64, l: f64, s: f64, d: f64, i: f64 }
/// A flask: life, mana, seconds, charges a use and most, its effect.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Flask { l: f64, m: f64, d: f64, u: f64, x: f64, b: Vec<String> }
#[derive(Default, Deserialize)]
#[serde(default)]
struct Tincture { mb: f64, cd: f64 }
/// `im` its implicits, `iv` each one's where several bases share the name, `en` its enchant.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Extra { im: Vec<String>, iv: Vec<Vec<String>>, en: Vec<String>, fl: Option<Flask>, tc: Option<Tincture> }
#[derive(Default, Deserialize)]
#[serde(default)]
struct Corpse { c: String, a: Vec<String>, m: u8 }
/// Item classes, the lines, and "P" or "S".
#[derive(Deserialize)]
#[serde(untagged)]
enum Forced { Sided(Vec<String>, Vec<String>, String), Plain(Vec<String>, Vec<String>) }
#[derive(Default, Deserialize)]
#[serde(default)]
struct Weapon2(f64, f64, f64, f64, HashMap<String, [f64; 2]>);
#[derive(Default, Deserialize)]
#[serde(default)]
struct Bases2 { drops: HashMap<String, f64>, reqs: HashMap<String, [f64; 4]>, implicits: HashMap<String, Vec<String>>, weapons: HashMap<String, Weapon2> }
#[derive(Default, Deserialize)]
#[serde(default)]
struct Flask2 { kind: String, level: f64, recovers: f64, seconds: f64, charges: Option<[f64; 2]>, lines: Vec<String>, buff: Vec<String> }
#[derive(Default, Deserialize)]
#[serde(default)]
struct Flasks2 { flasks: HashMap<String, Flask2> }

static BASES: Lazy<HashMap<String, Base>> = Lazy::of("tips/bases.json");
static EXTRAS: Lazy<HashMap<String, Extra>> = Lazy::of("tips/base-extras.json");
static CORPSES: Lazy<HashMap<String, Corpse>> = Lazy::of("tips/corpses.json");
static ESSENCES: Lazy<HashMap<String, Vec<Forced>>> = Lazy::of("tips/essences.json");
static BASES2: Lazy<Bases2> = Lazy::of("poe2/base-drops.json");
static SKILLS2: Lazy<GrantedSkills> = Lazy::of(GrantedSkills::FILE);
static FLASKS2: Lazy<Flasks2> = Lazy::of("poe2/item-text.json");

fn words(t: impl Into<String>, ink: Rgba) -> Line { vec![(t.into(), ink)] }
fn pair(label: &str, value: impl Into<String>) -> Line { vec![(format!("{label}: "), DIM), (value.into(), FG)] }
fn range([a, b]: [f64; 2]) -> String { if a.round() == b.round() { format!("{}", a.round()) } else { format!("{}-{}", a.round(), b.round()) } }
fn seconds(n: f64) -> String { format!("{n} Second{}", if n == 1. { "" } else { "s" }) }

fn needs(label: &str, level: f64, [s, d, i]: [f64; 3], names: [&str; 3]) -> Option<Line> {
    let list: Vec<String> = (level > 0.).then(|| format!("Level {level}")).into_iter().chain([s, d, i].into_iter().zip(names).filter(|n| n.0 > 0.).map(|(n, w)| format!("{n} {w}"))).collect();
    (!list.is_empty()).then(|| vec![(label.into(), DIM), (list.join(", "), FG)])
}

/// A PoE 1 base's own numbers, as the game's tooltip groups them.
fn base(name: &str) -> Vec<Group> {
    let bases = BASES.read();
    let Some(b) = bases.as_deref().and_then(|all| all.get(name)) else { return vec![] };
    let none = Extra::default();
    let extras = EXTRAS.read();
    let x = extras.as_deref().and_then(|all| all.get(name)).unwrap_or(&none);
    let mut own: Group = [("Armour", b.ar), ("Evasion Rating", b.ev), ("Energy Shield", b.es), ("Ward", b.wd)].into_iter().filter_map(|(l, r)| Some(pair(l, range(r?)))).collect();
    if let Some([lo, hi]) = b.ph { own.push(pair("Physical Damage", format!("{lo}-{hi}"))) }
    if b.cr > 0. { own.push(pair("Critical Strike Chance", format!("{:.2}%", b.cr / 100.))) }
    if b.at > 0. { own.push(pair("Attacks per Second", format!("{:.2}", 1000. / b.at))) }
    if let Some(f) = &x.fl {
        let over = if f.d > 0. { format!(" over {:.2} Seconds", f.d) } else { String::new() };
        for (n, what) in [(f.l, "Life"), (f.m, "Mana")] {
            if n > 0. { own.push(vec![("Recovers ".into(), DIM), (n.to_string(), FG), (format!(" {what}{over}"), DIM)]) }
        }
        if f.l == 0. && f.m == 0. && f.d > 0. { own.push(vec![("Lasts ".into(), DIM), (format!("{:.2}", f.d), FG), (" Seconds".into(), DIM)]) }
        if f.u > 0. && f.x > 0. { own.push(charges(f.u, f.x)) }
        own.extend(f.b.iter().map(|l| words(l, MAGIC)));
    }
    if let Some(t) = &x.tc {
        own.push(vec![("Inflicts Mana Burn every ".into(), DIM), (format!("{:.2}", t.mb), FG), (" Seconds".into(), DIM)]);
        own.push(vec![(t.cd.to_string(), FG), (" Second Cooldown When Deactivated".into(), DIM)]);
    }
    let mut out = vec![own, needs("Requires ", b.l, [b.s, b.d, b.i], ["Strength", "Dexterity", "Intelligence"]).into_iter().collect()];
    out.push(x.en.iter().map(|l| words(l, MAGIC)).collect());
    out.push(x.im.iter().map(|l| words(l, MAGIC)).collect());
    if !x.iv.is_empty() { out.push([words("One of these:", DIM)].into_iter().chain(x.iv.iter().map(|v| words(v.join(", "), MAGIC))).collect()) }
    out
}

/// The same as numbers a unique's own mods work on, one for each copy with other defences, and its class where the game says it.
pub(crate) fn numbers_of(data: &GameData, name: &str) -> (Vec<Numbers>, Option<String>) {
    let copies = data.items_by_ref(Namespace::Item, name).unwrap_or_default();
    let class = copies.iter().find_map(|i| i.craftable.as_ref()).map(|c| c.category.as_str().to_string());
    if !data.is_poe2() {
        let Some(all) = BASES.get() else { return Default::default() };
        let Some(b) = all.get(name) else { return Default::default() };
        let own = Numbers { armour: b.ar, evasion: b.ev, shield: b.es, ward: b.wd, physical: b.ph, elements: vec![], crit: b.cr / 100., attacks: if b.at > 0. { 1000. / b.at } else { 0. }, level: b.l, needs: [b.s, b.d, b.i] };
        return (vec![own], class.filter(|_| b.at > 0.));
    }
    let Some(b) = BASES2.get() else { return Default::default() };
    let mut own = Numbers::default();
    if let Some(Weapon2(lo, hi, attack, crit, ele)) = b.weapons.get(name) {
        own.physical = (*hi > 0.).then_some([*lo, *hi]);
        own.elements = ele.iter().map(|(kind, r)| (format!("{}{}", kind[..1].to_uppercase(), &kind[1..]), *r)).collect();
        own.elements.sort_by(|a, b| a.0.cmp(&b.0));
        (own.crit, own.attacks) = (crit / 100., if *attack > 0. { 1000. / attack } else { 0. });
    }
    let [level, s, d, i] = b.reqs.get(name).copied().unwrap_or_default();
    (own.level, own.needs) = (level, [s, d, i]);
    let mut all: Vec<Numbers> = vec![];
    for a in copies.iter().filter_map(|i| i.armour.as_ref()) {
        let one = Numbers { armour: a.ar, evasion: a.ev, shield: a.es, ward: a.ward, ..own.clone() };
        if !all.contains(&one) { all.push(one) }
    }
    if all.is_empty() { all.push(own) }
    (all, class)
}
/// The lines a PoE 2 base has by itself.
pub(crate) fn implicits2(name: &str) -> Vec<String> { 
    let skills = SKILLS2.get();
    skills.iter().flat_map(|s| s.of_base(name)).cloned().chain(BASES2.get().and_then(|b| b.implicits.get(name).cloned()).unwrap_or_default()).collect()
}
/// Reads the files a unique's numbers come from.
pub(crate) fn prepare(poe2: bool) { if poe2 { BASES2.read(); SKILLS2.read(); FLASKS2.read(); } else { BASES.read(); EXTRAS.read(); } }
/// A gear base's own numbers and lines. Nothing for what isn't gear.
pub(crate) fn base_of(data: &GameData, name: &str) -> Vec<Group> {
    let copies = data.items_by_ref(Namespace::Item, name).unwrap_or_default();
    let gear = copies.iter().filter_map(|i| i.craftable.as_ref()).any(|c| !data.is_poe2() || GEAR2.contains(&c.category.as_str()));
    let mut out = if !gear || name.ends_with(" Map") { vec![] } else if data.is_poe2() { base2(name, &copies) } else { base(name) };
    out.retain(|g| !g.is_empty());
    out
}
/// Some of the lines a unique with a pool of them may have, and how many there are. PoE 2's: what its random mods are,
/// "Allocates <2-3 random notable passive skills>".
pub(crate) fn pool(tips: &Tips, name: &str) -> Group {
    const SHOWN: usize = 6;
    if let Some(u) = tips.poe2.get(name) {
        let bare = |l: &str| l.strip_prefix('<').and_then(|l| l.strip_suffix('>')).unwrap_or(l).to_string();
        return u.implicit.iter().chain(&u.explicit).filter(|l| l.contains('<') && !l.contains("(Hidden)")).map(|l| words(bare(l), MAGIC)).collect();
    }
    let Some(r) = tips.uniques.get(name).and_then(|t| t.v.first()).filter(|r| r.e.len() > woke_net::related::unique::MOST_EXPLICITS) else { return vec![] };
    [words(format!("Rolls from {} possible mods, such as:", r.e.len()), DIM)].into_iter().chain(r.e.iter().take(SHOWN).map(|l| words(woke_net::related::unique::plain_line(l), MAGIC))).collect()
}
/// A unique's flavour text, line by line.
pub(crate) fn flavour(data: &GameData, tips: &Tips, name: &str) -> Vec<String> {
    let plain = name.strip_prefix("Foulborn ").unwrap_or(name);
    if data.is_poe2() { return tips.poe2.get(plain).into_iter().flat_map(|u| &u.flavour).filter_map(|l| finished(l)).map(String::from).collect() }
    let Some(text) = tips.uniques.get(name).or(tips.uniques.get(plain)).and_then(|t| t.f.as_deref()) else { return vec![] };
    // Its glyphs, "<<HBG01>>", are the game's own.
    let mut clean = String::new();
    let mut rest = text;
    while let Some((before, (_, after))) = rest.split_once("<<").and_then(|(b, r)| Some((b, r.split_once(">>")?))) { clean += before; rest = after }
    clean += rest;
    super::cards::markup(clean.trim()).into_iter().map(|l| l.into_iter().map(|p| p.0).collect()).collect()
}
/// Where it comes from, when that isn't a random drop.
pub(crate) fn dropped(data: &GameData, tips: &Tips, name: &str) -> Group {
    if data.is_poe2() {
        let Some(u) = tips.poe2.get(name) else { return vec![] };
        let from = u.drop.as_deref().and_then(finished);
        let (says, from) = if u.removed { ("Not in the game now", None) } else if u.no_drop { ("Doesn't drop", from) } else if u.restricted && from.is_some() { ("Not a random drop", from) } else { return vec![] };
        return [words(says, DOWN)].into_iter().chain(from.map(|t| words(t, DIM))).collect();
    }
    let Some(d) = tips.drop_of(name).filter(|d| d.d.is_some() || d.r.is_some()) else { return vec![] };
    let head = d.s.as_deref().filter(|s| d.u.is_none() && *s != "No drop").map_or("Restricted drop: not a random drop on its base".into(), |s| format!("Not a random drop: {s}"));
    [words(head, DOWN)].into_iter().chain(d.t.as_ref().map(|t| words(t.clone(), DIM))).collect()
}
/// What the game shows as its sockets.
pub(crate) fn sockets(tips: &Tips, name: &str) -> Group {
    tips.uniques.get(name).into_iter().flat_map(|t| &t.h).filter(|h| h.contains("Socket")).map(|h| words(h.clone(), DIM)).collect()
}
fn charges(each: f64, most: f64) -> Line {
    vec![("Consumes ".into(), DIM), (each.to_string(), FG), (" of ".into(), DIM), (most.to_string(), FG), (" Charges on use".into(), DIM)]
}

const GEAR2: [&str; 31] = ["Helmet", "Body Armour", "Gloves", "Boots", "Shield", "Buckler", "Focus", "Quiver", "Amulet", "Ring", "Belt", "Jewel", "Flask", "Charm",
    "One Hand Axe", "One Hand Mace", "One Hand Sword", "Two Hand Axe", "Two Hand Mace", "Two Hand Sword", "Bow", "Crossbow", "Dagger", "Flail", "Spear", "Staff", "Warstaff", "Sceptre", "Talisman", "Wand", "TrapTool"];

/// A PoE 2 base's own numbers. A base can have several copies with other defences.
fn base2(name: &str, copies: &[Arc<BaseType>]) -> Vec<Group> {
    let class = copies.iter().find_map(|i| i.craftable.as_ref()).map(|c| words(c.category.as_str(), DIM));
    let Some(b) = BASES2.read() else { return vec![] };
    let mut own: Group = class.into_iter().collect();
    for (label, get) in [("Armour", (|a| a.ar) as fn(&woke_core::data::ArmourInfo) -> Option<[f64; 2]>), ("Evasion Rating", |a| a.ev), ("Energy Shield", |a| a.es)] {
        let mut all: Vec<String> = vec![];
        for r in copies.iter().filter_map(|i| get(i.armour.as_ref()?)).map(range) { if !all.contains(&r) { all.push(r) } }
        if !all.is_empty() { own.push(pair(label, all.join(" or "))) }
    }
    if let Some(Weapon2(lo, hi, attack, crit, ele)) = b.weapons.get(name) {
        if *hi > 0. { own.push(pair("Physical Damage", format!("{lo}-{hi}"))) }
        let mut ele: Vec<_> = ele.iter().collect();
        ele.sort_by_key(|e| e.0);
        own.extend(ele.into_iter().map(|(kind, [lo, hi])| pair(&format!("{}{} Damage", kind[..1].to_uppercase(), &kind[1..]), format!("{lo}-{hi}"))));
        own.push(pair("Critical Hit Chance", format!("{:.2}%", crit / 100.)));
        if *attack > 0. { own.push(pair("Attacks per Second", format!("{:.2}", 1000. / attack))) }
    }
    let flasks = FLASKS2.read();
    let Some(f) = flasks.as_deref().and_then(|t| t.flasks.get(name)) else {
        let [level, s, d, i] = b.reqs.get(name).copied().unwrap_or_default();
        let drop = b.drops.get(name).filter(|d| **d != level).map(|d| vec![("Drops from item level ".into(), DIM), (d.to_string(), FG)]);
        let need = needs("Requires: ", if level > 1. { level } else { 0. }, [s, d, i], ["Str", "Dex", "Int"]);
        let mods = b.implicits.get(name).into_iter().flatten().map(|l| words(l, MAGIC)).collect();
        let skills = SKILLS2.read().iter().flat_map(|s| s.of_base(name)).filter_map(|l| Some(pair(GRANTS.trim_end_matches(": "), l.strip_prefix(GRANTS)?))).collect();
        return vec![own, need.into_iter().collect(), skills, mods, drop.into_iter().collect()];
    };
    if f.recovers > 0. && f.seconds > 0. {
        own.push(vec![("Recovers ".into(), DIM), (f.recovers.to_string(), FG), (format!(" {} over ", if f.kind == "mana" { "Mana" } else { "Life" }), DIM), (seconds(f.seconds), FG)]);
    } else if f.seconds > 0. { own.push(vec![("Lasts ".into(), DIM), (seconds(f.seconds), FG)]) }
    own.extend(f.charges.map(|[each, most]| charges(each, most)));
    own.extend(f.buff.iter().map(|l| words(l, FG)));
    let need = needs("Requires: ", if f.level > 1. { f.level } else { 0. }, [0.; 3], [""; 3]);
    vec![own, need.into_iter().collect(), f.lines.iter().map(|l| words(l, MAGIC)).collect()]
}

/// The mod families players look at, by a short name. Ones that share it count as one.
fn family(name: &str, poe2: bool) -> Option<&'static str> {
    Some(match name {
        "IncreasedLife" => "Life",
        "IncreasedEnergyShield" => "Energy Shield",
        "DefencesPercent" => "Defences %",
        "FireResistance" | "ColdResistance" | "LightningResistance" => "Resistances",
        "ChaosResistance" => "Chaos Res",
        "AllResistances" => "All Res",
        "MovementVelocity" => "Movement Speed",
        "IncreasedAttackSpeed" => "Attack Speed",
        "IncreasedCastSpeed" => "Cast Speed",
        "LocalPhysicalDamagePercent" => "Physical %",
        "CriticalStrikeMultiplier" => if poe2 { "Crit Damage" } else { "Crit Multi" },
        "CriticalStrikeChanceIncrease" => "Crit Chance",
        "IncreaseSocketedGemLevel" => if poe2 { "Skill Levels" } else { "Socketed Gems" },
        "IncreasedWeaponElementalDamagePercent" => "Elemental Damage",
        "WeaponCasterDamagePrefix" | "SpellDamage" => "Spell Damage",
        "AllAttributes" => "All Attributes",
        "EnergyShieldPercent" if !poe2 => "Energy Shield %",
        "ChanceToSuppressSpells" if !poe2 => "Suppression",
        "GlobalSkillGemLevel" if !poe2 => "+1 Gems",
        "GlobalDamageOverTimeMultiplier" if !poe2 => "DoT Multi",
        "BaseSpirit" if poe2 => "Spirit",
        "ItemFoundRarityIncrease" if poe2 => "Rarity",
        _ => return None,
    })
}
/// The item level the best tier of each of those needs: three levels, highest first.
fn top_tiers(mods: &[(&str, f64)], poe2: bool) -> Group {
    let mut top: Vec<(&str, f64)> = vec![];
    for (name, level) in mods.iter().filter_map(|m| Some((family(m.0, poe2)?, m.1))) {
        match top.iter_mut().find(|t| t.0 == name) { Some(t) => t.1 = t.1.max(level), None => top.push((name, level)) }
    }
    let mut levels: Vec<f64> = top.iter().map(|t| t.1).collect();
    levels.sort_by(|a, b| b.total_cmp(a));
    levels.dedup();
    if levels.is_empty() { return vec![] }
    [words("Top tier needs", DIM)].into_iter().chain(levels.into_iter().take(3).map(|l| {
        let names: Vec<&str> = top.iter().filter(|t| t.1 == l).map(|t| t.0).take(3).collect();
        pair(&names.join(", "), format!("item level {l}"))
    })).collect()
}

/// How many of a base's uniques are listed, and of a Viscera's effects.
const UNIQUES: usize = 12;
fn on_base(data: &GameData, tips: &Tips, name: &str, asked: Option<&Asked>) -> Option<List> {
    const RARITY: [&str; 6] = ["chase", "very rare", "very rare", "rare", "uncommon", "common"];
    let poe2 = data.is_poe2();
    list_on(data, tips, asked, uniques_on(data, name).into_iter().map(|u| {
        let word = tips.tiers.get(&u).and_then(|t| RARITY.get(*t as usize)).copied().unwrap_or("");
        OnBase { chaos: asked.filter(|_| !is_variable(&u, poe2)).and_then(|a| a.book.by_name("UNIQUE", &u)).map(|r| r.chaos), word, ink: if word == "chase" { GOLD_HI } else { FAINT }, name: u.into() }
    }).collect())
}
/// Those uniques, the dearest first, and last the ones that never drop at random.
pub(crate) fn list_on(data: &GameData, tips: &Tips, asked: Option<&Asked>, mut all: Vec<OnBase>) -> Option<List> {
    let off = |u: &str| if data.is_poe2() {
        tips.poe2.get(u).filter(|x| x.removed || x.no_drop || x.restricted).map(|x| if x.restricted && !x.removed && !x.no_drop { "Restricted" } else { "No drop" }.to_string())
    } else {
        tips.drop_of(u).filter(|d| d.d.is_some() || d.r.is_some()).map(|d| d.s.clone().unwrap_or_else(|| if d.d.is_some() { "No drop" } else { "Restricted" }.into()))
    };
    if all.is_empty() { return None }
    all.sort_by(|a, b| b.chaos.unwrap_or(-1.).total_cmp(&a.chaos.unwrap_or(-1.)));
    let mut rows: Vec<Listed> = all.into_iter().map(|u| Listed { mark: off(&u.name), price: asked.zip(u.chaos).map(|(a, c)| a.rates.unit_price(c)), name: u.name.to_string(), ink: UNIQUE, word: (u.word, u.ink) }).collect();
    rows.sort_by_key(|r| r.mark.is_some());
    let more = rows.len().saturating_sub(UNIQUES);
    rows.truncate(UNIQUES);
    let marked = rows.iter().any(|r| r.mark.is_some());
    let notes = [(more > 0).then(|| format!("and {more} more")), marked.then(|| "Marked ones never drop at random, so a Chance Orb can't make them.".into())].into_iter().flatten().collect();
    Some(List { head: ON_BASE, rows, notes })
}

/// "Weapons"; "Two-hand weapons" and "Quiver": an essence's item classes in few words.
fn slots(all: &[String]) -> Vec<String> {
    const ONE: [&str; 8] = ["Claw", "Dagger", "One Handed Axe", "One Handed Mace", "One Handed Sword", "Sceptre", "Thrusting One Handed Sword", "Wand"];
    const TWO: [&str; 5] = ["Bow", "Staff", "Two Handed Axe", "Two Handed Mace", "Two Handed Sword"];
    let both: Vec<&str> = ONE.into_iter().chain(TWO).collect();
    let mut left: Vec<&str> = all.iter().map(String::as_str).collect();
    let mut out: Vec<String> = vec![];
    for (group, word) in [(&both[..], "Weapons"), (&ONE, "One-hand weapons"), (&TWO, "Two-hand weapons"), (&["Body Armour", "Boots", "Gloves", "Helmet", "Shield"], "Armour"), (&["Amulet", "Ring", "Belt"], "Jewellery")] {
        if group.iter().all(|s| left.contains(s)) { left.retain(|s| !group.contains(s)); out.push(word.into()) }
    }
    out.extend(left.into_iter().map(|s| s.replace(" Handed", "-handed").replace("Thrusting One-handed Sword", "Rapier")));
    out
}
/// What a PoE 1 essence forces, a row for each set of slots.
pub(crate) fn essence(name: &str) -> Vec<Slot> {
    let essences = ESSENCES.read();
    essences.as_deref().and_then(|e| e.get(name)).into_iter().flatten().map(|f| {
        let (on, lines, side) = match f { Forced::Sided(on, lines, side) => (on, lines, Side::of(side)), Forced::Plain(on, lines) => (on, lines, None) };
        Slot { on: slots(on), text: lines.join(", "), side, lit: false, ink: None }
    }).collect()
}

/// A card's set against its reward, how rare it is and where it's likeliest.
fn card(name: &str, asked: Option<&Asked>) -> Vec<Group> {
    let mut out = vec![];
    let facts = DROPS.read().as_deref().and_then(|d| d.facts(name));
    if let Some(n) = facts.as_ref().and_then(|f| f.one_in) { out.push(vec![words(format!("Rarity: {} Stacked Decks, by drop weight", cards::one_in_text(n)), DIM)]) }
    let cards_text = CARDS.read();
    let text = cards_text.as_deref().and_then(|c| c.get(name));
    if let (Some(a), Some((d, n))) = (asked, text.and_then(|t| Some((t.d.as_deref()?, t.n.filter(|n| *n > 0.)?)))) {
        let chances = a.chances.as_deref();
        let reward = cards::reward(d).and_then(|r| cards::reward_price(&a.book, chances, &r).map(|(c, why)| (c * r.count, why)));
        if reward.is_some() && let Some(sum) = cards::set_sum(n, cards::card_price(&a.book, chances, name), reward, &a.rates) {
            let mut line = vec![(format!("Set of {n}: "), DIM), (sum.set, FG)];
            if let Some(r) = sum.reward { line.push((" · reward ".into(), DIM)); line.push((r, FG)) }
            if let Some((g, up)) = sum.gain { line.push((format!(" · {g}"), if up { UP } else { DIM })) }
            out.push([Some(line), sum.approx.map(|why| words(format!("~ {why}"), DIM))].into_iter().flatten().collect());
        }
    }
    let best: Vec<_> = facts.iter().flat_map(|f| &f.maps).filter_map(|m| Some((m.label(), m.one_in?))).take(3).collect();
    if !best.is_empty() {
        let mut line = words("Likeliest in ", DIM);
        for (i, (map, n)) in best.into_iter().enumerate() {
            if i > 0 { line.push((" · ".into(), DIM)) }
            line.push((map.into(), FG));
            line.push((format!(" {}", cards::one_in_text(n)), DIM));
        }
        out.push(vec![line]);
    }
    out
}

/// PoE 1's maps are no items of their own in the data: known by their name.
pub(crate) fn is_map(name: &str) -> bool { name.ends_with(" Map") }
fn map_tier(name: &str) -> Option<u32> { DROPS.read().and_then(|d| d.map_tip(name, |_| None, |_| String::new()).tier) }
/// The cards that drop in a map, priciest first, and what one is worth.
fn map(name: &str, asked: Option<&Asked>) -> Vec<Group> {
    let price = |c: &str| asked.and_then(|a| cards::card_price(&a.book, a.chances.as_deref(), c));
    let Some(tip) = DROPS.read().map(|d| d.map_tip(name, price, |c| asked.map_or_else(String::new, |a| a.rates.price(c)))).filter(|t| t.tier.is_some() || !t.cards.is_empty()) else { return vec![] };
    let cards: Group = tip.cards.iter().map(|c| {
        let mut line = words(&c.name, DIVINATION);
        line.extend(c.price.iter().map(|p| (format!("  {p}"), FG)));
        line.extend(c.one_in.iter().map(|n| (format!("  {n}"), DIM)));
        line
    }).collect();
    vec![
        vec![words("Divination cards here", FAINT)], if cards.is_empty() { vec![words("No cards listed", DIM)] } else { cards },
        tip.average.map(|a| words(format!("About {a} per card from this map's list (by drop weight)"), DIM)).into_iter().collect(),
    ]
}

fn corpse(name: &str) -> Vec<Group> {
    let corpses = CORPSES.read();
    let Some(c) = corpses.as_deref().and_then(|all| all.get(name)) else { return vec![] };
    vec![vec![pair("Monster", c.c.clone())], c.a.iter().map(|l| words(l, MAGIC)).collect(), (c.m > 0).then(|| words("Mirage areas only", DIM)).into_iter().collect()]
}

/// What each effect of a Viscera sells for, the dearest first: one price for the name would only be one effect's.
/// `mine`: the effect of the row it's on, which is lit.
fn effects(mut rows: Vec<Row>, mine: Option<&str>, rates: &Rates) -> Option<List> {
    rows.retain(|r| r.variant.is_some());
    rows.sort_by(|a, b| b.chaos.total_cmp(&a.chaos));
    if rows.is_empty() { return None }
    let more = rows.len().saturating_sub(UNIQUES);
    let rows = rows.into_iter().take(UNIQUES).map(|r| Listed { ink: if r.variant.as_deref() == mine { GOLD_HI } else { MAGIC }, price: Some(rates.unit_price(r.chaos)), name: r.variant.unwrap_or_default(), ..Listed::default() }).collect();
    Some(List { rows, notes: (more > 0).then(|| format!("and {more} more")).into_iter().collect(), ..List::default() })
}

/// "You have 34 · 1.2 div", from the last read of the stash. PoE 2's sees only public tabs.
fn held(name: &str, ns: &'static str, a: &Asked, poe2: bool) -> Option<Line> {
    let n = a.stash.as_ref()?.holds(&a.book.league, name)?;
    let mut line = vec![("You have ".into(), DIM), (thousands(n), FG)];
    if poe2 { line.push((" in public tabs".into(), DIM)) }
    // A Wombgift's price goes by its level.
    let known = !name.ends_with(" Wombgift") && !is_variable(name, poe2);
    if let Some(r) = known.then(|| a.book.by_name(ns, name)).flatten() { line.push((format!(" \u{b7} {}", a.rates.price(r.chaos * n)), DIM)) }
    Some(line)
}
fn thousands(n: f64) -> String {
    let t = format!("{}", n.round());
    t.chars().enumerate().flat_map(|(i, ch)| (i > 0 && (t.len() - i) % 3 == 0).then_some(',').into_iter().chain([ch])).collect()
}

/// What a unique's tooltip adds under its mods: what a Foulborn copy gives up, its
/// conquerors' keystones, its Vestigial implicits, and the cards that turn into it.
/// `kind`: poe.ninja's name for the Foulborn kind.
pub(crate) fn unique(data: &GameData, tips: &Tips, name: &str, kind: Option<&str>, asked: Option<&Asked>) -> Vec<Group> {
    if data.is_poe2() { return vec![] }
    let mut out = vec![];
    let (foul, plain) = (name.starts_with("Foulborn "), name.strip_prefix("Foulborn ").unwrap_or(name));
    if foul {
        let kinds = foulborn(tips, plain, false, "", &[], None);
        if let Some(k) = kinds.iter().find(|k| k.name.is_some() && k.name.as_deref() == kind).or(kinds.first().filter(|_| kinds.len() == 1)) {
            out.push(k.replaces.iter().enumerate().map(|(i, l)| vec![(if i > 0 { "and " } else { "Replaces: " }.into(), DIM), (l.clone(), MAGIC)]).collect());
        }
    }
    let who: Vec<_> = TIMELESS.iter().filter(|t| t.0 == plain).flat_map(|t| &t.1).chain(ABYSS.iter().filter(|a| a.0 == plain).map(|a| &a.1)).filter_map(|c| Some((c.name, c.keystone?.0))).collect();
    if !who.is_empty() {
        let head = if who.len() > 1 { "The conqueror decides the keystone:" } else { "Its keystone:" };
        out.push([words(head, DIM)].into_iter().chain(who.into_iter().map(|(name, key)| vec![(name.into(), FG), (format!(" \u{b7} {key}"), MAGIC)])).collect());
    }
    let left = vestigial_of(tips, plain);
    out.push(left.iter().enumerate().map(|(i, l)| vec![(if left.len() > 1 { format!("Vestigial {}: ", i + 1) } else { "Vestigial: ".into() }, DIM), (l.join(", "), MAGIC)]).collect());
    let info = data.items_by_ref(Namespace::Unique, plain).and_then(|l| l.first().cloned());
    if let Some(info) = info.filter(|_| !foul) {
        let one = asked.filter(|_| !is_variable(plain, false)).and_then(|a| a.book.by_name("UNIQUE", plain)).map(|r| r.chaos).filter(|c| *c > 0.);
        out.push(cards_for(&info, &tips.items).into_iter().take(3).map(|c| {
            let mut line = vec![("From card: ".into(), DIM), (c.card.into(), DIVINATION), (format!(" ({}){}", c.stack, if c.corrupted { ", corrupted" } else { "" }), DIM)];
            if let Some((a, each)) = asked.and_then(|a| Some((a, cards::card_price(&a.book, a.chances.as_deref(), c.card)?))) {
                let set = each * c.stack;
                line.extend([(" \u{b7} set ".into(), DIM), (a.rates.price(set), FG)]);
                // A corrupted reward isn't worth the plain unique's price.
                let off = one.filter(|_| !c.corrupted).map_or(0., |w| ((1. - set / w) * 100.).round());
                if off.abs() >= 3. { line.push((format!(" \u{b7} {}% {} than buying it", off.abs(), if off > 0. { "less" } else { "more" }), DIM)) }
            }
            line
        }).collect());
    }
    out.retain(|g: &Group| !g.is_empty());
    out
}

/// What the Blood Altar makes with a beast (beast-crafts.ts), so one in a list says why it's there.
fn beast(data: &GameData, name: &str) -> Vec<Group> {
    let Some(tips) = super::related::read_tips(data) else { return vec![] };
    // The game's own spelling put right, as today's.
    let lines: Group = tips.bestiary.with(name).flat_map(|r| [words(format!("{}: {}", r.g.replace("Modifer", "Modifier"), r.r), MAGIC)].into_iter().chain(r.n.iter().map(|n| words(n.clone(), DIM)))).collect();
    if lines.is_empty() { vec![] } else { vec![vec![words("Blood Altar recipes", FAINT)], lines] }
}

/// What stands under its name in the bar: which kind of thing it is, where the name doesn't say.
pub(crate) fn under(data: &GameData, name: &str, info: Option<&Arc<BaseType>>, asked: Option<&Asked>) -> String {
    if !data.is_poe2() && is_map(name) && let Some(t) = map_tier(name) { return format!("Map Tier {t}") }
    let Some(info) = info else { return String::new() };
    if info.namespace == Namespace::CapturedBeast { return "Captured beast".into() }
    if CORPSES.read().is_some_and(|c| c.contains_key(name)) { return "Raise Spectre corpse".into() }
    if !is_viscera(info) { return String::new() }
    match asked.map_or(0, |a| a.book.variants("ITEM", name).iter().filter(|r| r.variant.is_some()).count()) { 0 => "Viscera".into(), 1 => "Viscera \u{b7} 1 effect".into(), n => format!("Viscera \u{b7} {n} effects") }
}
pub(crate) fn is_viscera(info: &BaseType) -> bool { info.craftable.as_ref().is_some_and(|c| c.category.as_str() == "Viscera") }
/// Everything of it, group by group, and what is listed under those. `info`: none for a name the data doesn't have. `variant`: poe.ninja's word for which one.
pub(crate) fn of(data: &GameData, name: &str, info: Option<&Arc<BaseType>>, variant: Option<&str>, asked: Option<&Asked>) -> (Vec<Group>, Option<List>) {
    // PoE 1's maps by the name of their area are no items of the game's data.
    let Some(info) = info else { return (if data.is_poe2() || !is_map(name) { vec![] } else { map(name, asked).into_iter().filter(|g| !g.is_empty()).collect() }, None) };
    let mut list = None;
    let poe2 = data.is_poe2();
    let mut out = match info.namespace {
        Namespace::DivinationCard if !poe2 => card(name, asked),
        Namespace::CapturedBeast => beast(data, name),
        Namespace::Item => {
            let copies = data.items_by_ref(Namespace::Item, name).unwrap_or_default();
            // PoE 2's runes, currency and the like have a class too.
            let gear = info.craftable.as_ref().is_some_and(|c| !poe2 || GEAR2.contains(&c.category.as_str()));
            let mut out = if !poe2 { base(name) } else if gear { base2(name, &copies) } else { vec![] };
            if !poe2 {
                out.extend(corpse(name));
                if is_map(name) { out.extend(map(name, asked)) }
            }
            if gear && !name.ends_with(" Map") {
                if let Some(t) = asked.and_then(|a| a.kit.as_ref()?.tiers.get()) && let Some(item) = make(data, info, true, None) { out.push(top_tiers(&t.top_levels(&item), poe2)) }
                if let Some(tips) = super::related::read_tips(data) { list = on_base(data, &tips, name, asked) }
            }
            out
        }
        _ => vec![],
    };
    // Not a gear base, whose tooltip is long enough.
    let base = !matches!(info.namespace, Namespace::DivinationCard) && if poe2 { info.craftable.as_ref().is_some_and(|c| GEAR2.contains(&c.category.as_str())) } else {
        BASES.read().is_some_and(|b| b.contains_key(name)) && !CORPSES.read().is_some_and(|c| c.contains_key(name))
    };
    if let Some(a) = asked.filter(|_| !base) && matches!(info.namespace, Namespace::Item | Namespace::DivinationCard) {
        if is_viscera(info) { list = effects(a.book.variants("ITEM", name), variant, &a.rates) }
        out.push(held(name, info.namespace.as_str(), a, poe2).into_iter().collect());
    }
    out.retain(|g| !g.is_empty());
    (out, list)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::public;
    use woke_core::Game;

    fn read(game: Game, name: &str) -> Vec<String> {
        crate::item_tip::set_data_root(public());
        let data = GameData::load(&public(), game).unwrap();
        let info = [Namespace::DivinationCard, Namespace::CapturedBeast, Namespace::Item].into_iter().find_map(|ns| data.items_by_ref(ns, name)?.first().cloned());
        assert!(info.is_some(), "{name}");
        let (groups, list) = of(&data, name, info.as_ref(), None, None);
        groups.into_iter().flatten().map(|l| l.into_iter().map(|p| p.0).collect()).chain(list.into_iter().flat_map(|l| [vec![l.head.to_string()], l.rows.into_iter().map(|r| r.name).collect(), l.notes].concat())).collect()
    }

    #[test]
    fn a_base_says_its_numbers_and_uniques() {
        let axe = read(Game::Poe1, "Abyssal Axe");
        assert_eq!(axe[..4], ["Physical Damage: 81-121", "Critical Strike Chance: 5.00%", "Attacks per Second: 1.25", "Requires Level 55, 128 Strength, 60 Dexterity"], "{axe:?}");
        let ring = read(Game::Poe1, "Two-Stone Ring");
        assert!(ring.contains(&"One of these:".into()) && ring.contains(&"Uniques that drop on this base".into()), "{ring:?}");
        let sledge = read(Game::Poe2, "Aberrant Sledge");
        assert!(sledge.contains(&"Attacks per Second: 1.20".into()) && sledge.contains(&"Requires: Level 70, 163 Str".into()), "{sledge:?}");
        let charm = read(Game::Poe2, "Amethyst Charm");
        assert!(charm.contains(&"Lasts 4 Seconds".into()) && charm.contains(&"Consumes 30 of 40 Charges on use".into()), "{charm:?}");
    }

    #[test]
    fn essences_cards_and_maps() {
        crate::item_tip::set_data_root(public());
        let e = essence("Deafening Essence of Anger");
        assert_eq!(e[0], Slot { on: vec!["Amulet".into(), "Ring".into()], text: "(31-34)% increased Fire Damage".into(), side: Some(Side::Suffix), lit: false, ink: None });
        let c = read(Game::Poe1, "The Doctor");
        assert!(c.iter().any(|l| l.starts_with("Likeliest in ")), "{c:?}");
        // A map's name is all the data has of it.
        let data = GameData::load(&public(), Game::Poe1).unwrap();
        let a = asked(serde_json::json!([{ "type": "DivinationCard", "lines": [{ "name": "Boundless Realms", "chaos": 7 }] }]), false);
        assert!(data.items_by_ref(Namespace::Item, "Strand Map").is_none_or(|l| l.is_empty()));
        assert_eq!(under(&data, "Strand Map", None, Some(&a)), format!("Map Tier {}", map_tier("Strand Map").unwrap()));
        let map = said(of(&data, "Strand Map", None, None, Some(&a)).0);
        assert!(map[0] == "Divination cards here" && map[1].starts_with("Boundless Realms  7") && map[1].contains("  1 in "), "{map:?}");
        assert!(map.last().unwrap().starts_with("About ") && map.last().unwrap().ends_with(" per card from this map's list (by drop weight)"), "{map:?}");
        assert!(said(of(&data, "Strand Map", None, None, None).0).len() == map.len() - 1);
        assert!(of(&data, "Aspirants' Trial", None, None, Some(&a)).0.is_empty() && of(&data, "Nowhere Map", None, None, Some(&a)).0.is_empty());
        let two = GameData::load(&public(), Game::Poe2).unwrap();
        assert!(of(&two, "Strand Map", None, None, None).0.is_empty() && under(&two, "Strand Map", None, None).is_empty());
        let m = top_tiers(&[("MovementVelocity", 86.), ("FireResistance", 84.), ("ColdResistance", 80.), ("Else", 90.)], false);
        assert_eq!(m.iter().map(|l| l.iter().map(|p| p.0.as_str()).collect::<String>()).collect::<Vec<_>>(), ["Top tier needs", "Movement Speed: item level 86", "Resistances: item level 84"]);
    }

    #[test]
    fn a_unique_of_random_mods_says_so() {
        crate::item_tip::set_data_root(public());
        for (game, name, first, count) in [(Game::Poe1, "Watcher's Eye", "Rolls from ", 7), (Game::Poe2, "Megalomaniac", "Allocates <2-3 random notable", 1), (Game::Poe2, "Against the Darkness", "2 random radius jewel modifiers", 1), (Game::Poe2, "Headhunter", "", 0)] {
            let data = GameData::load(&public(), game).unwrap();
            let all = said(vec![pool(&crate::related::read_tips(&data).unwrap(), name)]);
            assert!(all.len() == count && all.first().is_none_or(|l| l.starts_with(first)), "{name}: {all:?}");
        }
    }

    #[test]
    fn a_beast_says_its_recipes() {
        let b = read(Game::Poe1, "Farric Lynx Alpha");
        assert!(b[0] == "Blood Altar recipes" && b.iter().any(|l| l.contains("Add a Suffix")) && b.iter().all(|l| !l.contains("Modifer")), "{b:?}");
    }

    fn said(g: Vec<Group>) -> Vec<String> { g.into_iter().flatten().map(|l| l.into_iter().map(|p| p.0).collect()).collect() }
    fn asked(prices: serde_json::Value, poe2: bool) -> Asked {
        let book = Arc::new(PriceBook::read(prices.to_string(), "L", poe2, 0.).unwrap());
        let stash = Stash::new(|_| Some(serde_json::json!({ "tabs": [{ "items": [{ "typeLine": "Orb of Annulment", "stack": 1234 }, { "typeLine": "Iron Rune", "stack": 3 }] }] })));
        Asked { rates: book.rates(Default::default()), book, chances: None, kit: None, stash: Some(Arc::new(stash)) }
    }

    /// What a unique's tooltip adds: its conquerors, the cards that give it, what a Foulborn copy gives up.
    #[test]
    fn a_uniques_other_facts() {
        crate::item_tip::set_data_root(public());
        let data = GameData::load(&public(), Game::Poe1).unwrap();
        let tips = crate::related::read_tips(&data).unwrap();
        let a = asked(serde_json::json!([{ "type": "UniqueAccessory", "lines": [{ "name": "Headhunter", "chaos": 1000 }] }, { "type": "DivinationCard", "lines": [{ "name": "The Doctor", "chaos": 100 }] }]), false);
        let hh = said(unique(&data, &tips, "Headhunter", None, Some(&a)));
        assert!(hh.iter().any(|l| l.starts_with("From card: The Doctor (8) \u{b7} set ") && l.ends_with(" \u{b7} 20% less than buying it")), "{hh:?}");
        let glory = said(unique(&data, &tips, "Glorious Vanity", None, None));
        assert!(glory[0] == "The conqueror decides the keystone:" && glory.len() > 3, "{glory:?}");
        let jack = said(unique(&data, &tips, "Foulborn Carcass Jack", Some("Intensify"), None));
        assert!(jack[0].starts_with("Replaces: "), "{jack:?}");
        // Which kind it is isn't known, so neither is what it gives up.
        assert!(said(unique(&data, &tips, "Foulborn Carcass Jack", None, None)).iter().all(|l| !l.starts_with("Replaces")));
    }

    /// "You have N" in either game, and a Viscera's price for each effect.
    #[test]
    fn the_stash_and_the_effects() {
        let one = asked(serde_json::json!([{ "type": "Currency", "lines": [{ "name": "Orb of Annulment", "chaos": 2 }] }]), false);
        let line = said(vec![held("Orb of Annulment", "ITEM", &one, false).into_iter().collect()]);
        assert!(line[0].starts_with("You have 1,234 \u{b7} "), "{line:?}");
        assert!(held("Mirror of Kalandra", "ITEM", &one, false).is_none());
        let two = asked(serde_json::json!([{ "type": "Runes", "lines": [{ "name": "Other Rune", "chaos": 2 }] }]), true);
        assert_eq!(said(vec![held("Iron Rune", "ITEM", &two, true).into_iter().collect()]), ["You have 3 in public tabs"]);
        let row = |v: &str, chaos| Row { variant: Some(v.into()), chaos, ..Default::default() };
        let all = effects(vec![row("Low", 1.), row("High", 9.)], Some("Low"), &one.rates).unwrap();
        assert_eq!(all.rows.iter().map(|r| (r.name.as_str(), r.ink, r.price.is_some())).collect::<Vec<_>>(), [("High", MAGIC, true), ("Low", GOLD_HI, true)]);
        // A base's uniques, with what each sells for; one that never drops at random is last, whatever it's worth.
        crate::item_tip::set_data_root(public());
        let data = GameData::load(&public(), Game::Poe1).unwrap();
        let tips = crate::related::read_tips(&data).unwrap();
        let on = |name: &str, chaos| OnBase { name: name.to_string().into(), chaos, word: "", ink: FG };
        let l = list_on(&data, &tips, Some(&one), vec![on("Goldrim", Some(1.)), on("Headhunter", Some(500.)), on("The Pandemonius", Some(9000.))]).unwrap();
        assert_eq!((l.rows[0].name.as_str(), l.rows[1].name.as_str(), l.rows[2].mark.is_some(), l.notes.len()), ("Headhunter", "Goldrim", true, 1), "{l:?}");
    }
    #[test]
    fn a_foulborn_ones_own_lines() {
        crate::item_tip::set_data_root(public());
        let data = GameData::load(&public(), Game::Poe1).unwrap();
        let tips = crate::related::read_tips(&data).unwrap();
        let (m, own) = woke_net::related::made::foul_mods(&tips.uniques["Foulborn Carcass Jack"], Some("Intensify")).unwrap();
        assert_eq!(own, ["Socketed Gems are Supported by Level 20 Intensify"]);
        let v = crate::related::foul_json("Foulborn Carcass Jack", &m, &own, Some("Intensify"));
        let (first, all) = (&v["explicitMods"][0], v["explicitMods"].as_array().unwrap().len());
        assert_eq!((first["description"].as_str(), all), (Some(&*own[0]), m.explicits.len() + 1));
        let blood = data.items_by_ref(Namespace::Unique, "Mageblood").unwrap()[0].clone();
        let m = woke_net::related::made::shown_mods(&data, &tips, &blood).unwrap();
        assert!(m.explicits.contains(&"+(30-60) to Dexterity".into()), "{m:?}");
    }
}
