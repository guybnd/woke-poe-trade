//! What the tooltip of an item known by its name says under its own text: a
//! base's numbers and its uniques, what an essence forces, what a card's set
//! makes and where it drops, a map's cards. The page's tip-content.ts,
//! base-tip-extras.ts, card-tip-extras.ts, essence-tip.ts and poe2/tip.ts.
//! It reads files: off the window's thread.
use super::files::{CARDS, DROPS, Lazy};
use super::ties::Ties;
use gpui::Rgba;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;
use woke_core::{BaseType, GameData, Namespace};
use woke_net::prices::cards;
use woke_net::prices::trust::CardChances;
use woke_net::prices::units::Rates;
use woke_net::prices::variable::is_variable;
use woke_net::prices::book::PriceBook;
use woke_net::related::made::make;
use woke_net::related::{Tips, uniques_on};
use woke_ui::theme::*;

pub(crate) type Line = Vec<(String, Rgba)>;
type Group = Vec<Line>;

/// The app's prices as they are when the tooltip opens.
pub(crate) struct Asked { pub book: Arc<PriceBook>, pub rates: Rates, pub chances: Option<Arc<CardChances>>, pub kit: Option<Arc<super::edits::Kit>> }
impl Asked {
    pub fn now(t: &Ties) -> Option<Asked> {
        let book = t.market.as_ref()?.prices.book();
        let rates = book.rates(t.kit.as_ref().map(|k| k.unit()).unwrap_or_default());
        Some(Asked { rates, chances: t.sources.as_ref().and_then(|s| s.chances.clone()), kit: t.kit.clone(), book })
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
    let Some(b) = BASES.read().and_then(|all| all.get(name)) else { return vec![] };
    let none = Extra::default();
    let x = EXTRAS.read().and_then(|all| all.get(name)).unwrap_or(&none);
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
    let Some(f) = FLASKS2.read().and_then(|t| t.flasks.get(name)) else {
        let [level, s, d, i] = b.reqs.get(name).copied().unwrap_or_default();
        let drop = b.drops.get(name).filter(|d| **d != level).map(|d| vec![("Drops from item level ".into(), DIM), (d.to_string(), FG)]);
        let need = needs("Requires: ", if level > 1. { level } else { 0. }, [s, d, i], ["Str", "Dex", "Int"]);
        let mods = b.implicits.get(name).into_iter().flatten().map(|l| words(l, MAGIC)).collect();
        return vec![own, need.into_iter().collect(), mods, drop.into_iter().collect()];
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

/// How many of a base's uniques are listed.
const MOST: usize = 8;
fn on_base(data: &GameData, tips: &Tips, name: &str, asked: Option<&Asked>) -> Group {
    const RARITY: [&str; 6] = ["chase", "very rare", "very rare", "rare", "uncommon", "common"];
    struct One { name: String, chaos: Option<f64>, word: &'static str, off: Option<String> }
    let poe2 = data.is_poe2();
    let mut all: Vec<One> = uniques_on(data, name).into_iter().map(|u| {
        let off = if poe2 {
            tips.poe2.get(&u).filter(|x| x.removed || x.no_drop || x.restricted).map(|x| if x.restricted && !x.removed && !x.no_drop { "Restricted" } else { "No drop" }.to_string())
        } else {
            tips.drop_of(&u).filter(|d| d.d.is_some() || d.r.is_some()).map(|d| d.s.clone().unwrap_or_else(|| if d.d.is_some() { "No drop" } else { "Restricted" }.into()))
        };
        let chaos = asked.filter(|_| !is_variable(&u, poe2)).and_then(|a| a.book.by_name("UNIQUE", &u)).map(|r| r.chaos);
        One { chaos, off, word: tips.tiers.get(&u).and_then(|t| RARITY.get(*t as usize)).copied().unwrap_or(""), name: u }
    }).collect();
    if all.is_empty() { return vec![] }
    all.sort_by(|a, b| a.off.is_some().cmp(&b.off.is_some()).then(b.chaos.unwrap_or(-1.).total_cmp(&a.chaos.unwrap_or(-1.))));
    let mut out = vec![words("Uniques that drop on this base", FAINT)];
    let marked = all.iter().take(MOST).any(|u| u.off.is_some());
    for u in all.iter().take(MOST) {
        let mut line = words(&u.name, UNIQUE);
        if let Some(off) = &u.off { line.push((format!("  {off}"), WARN)) }
        if let (Some(a), Some(c)) = (asked, u.chaos) { line.push((format!("  {}", a.rates.price(c)), FG)) }
        if !u.word.is_empty() { line.push((format!("  {}", u.word), if u.word == "chase" { GOLD_HI } else { DIM })) }
        out.push(line);
    }
    if all.len() > MOST { out.push(words(format!("and {} more", all.len() - MOST), FAINT)) }
    if marked { out.push(words("Marked ones never drop at random, so a Chance Orb can't make them.", FAINT)) }
    out
}

/// "Weapons", "Two-hand weapons, Quiver": an essence's item classes in few words.
fn slots(all: &[String]) -> String {
    const ONE: [&str; 8] = ["Claw", "Dagger", "One Handed Axe", "One Handed Mace", "One Handed Sword", "Sceptre", "Thrusting One Handed Sword", "Wand"];
    const TWO: [&str; 5] = ["Bow", "Staff", "Two Handed Axe", "Two Handed Mace", "Two Handed Sword"];
    let both: Vec<&str> = ONE.into_iter().chain(TWO).collect();
    let mut left: Vec<&str> = all.iter().map(String::as_str).collect();
    let mut out: Vec<String> = vec![];
    for (group, word) in [(&both[..], "Weapons"), (&ONE, "One-hand weapons"), (&TWO, "Two-hand weapons"), (&["Body Armour", "Boots", "Gloves", "Helmet", "Shield"], "Armour"), (&["Amulet", "Ring", "Belt"], "Jewellery")] {
        if group.iter().all(|s| left.contains(s)) { left.retain(|s| !group.contains(s)); out.push(word.into()) }
    }
    out.extend(left.into_iter().map(|s| s.replace(" Handed", "-handed").replace("Thrusting One-handed Sword", "Rapier")));
    out.join(", ")
}
fn essence(name: &str) -> Group {
    let Some(all) = ESSENCES.read().and_then(|e| e.get(name)).filter(|e| !e.is_empty()) else { return vec![] };
    [words("Forces one of these, by slot:", DIM)].into_iter().chain(all.iter().map(|f| {
        let (on, lines, side) = match f { Forced::Sided(on, lines, side) => (on, lines, side.as_str()), Forced::Plain(on, lines) => (on, lines, "") };
        let side = match side { "P" => "prefix ", "S" => "suffix ", _ => "" };
        vec![(format!("{}: ", slots(on)), DIM), (side.into(), FAINT), (lines.join(", "), MAGIC)]
    })).collect()
}

/// A card's set against its reward, how rare it is and where it's likeliest.
fn card(name: &str, asked: Option<&Asked>) -> Vec<Group> {
    let mut out = vec![];
    let facts = DROPS.read().and_then(|d| d.facts(name));
    if let Some(n) = facts.as_ref().and_then(|f| f.one_in) { out.push(vec![words(format!("Rarity: {} Stacked Decks, by drop weight", cards::one_in_text(n)), DIM)]) }
    let text = CARDS.read().and_then(|c| c.get(name));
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

/// A map's tier and the cards that drop there, priciest first.
fn map(name: &str, asked: Option<&Asked>) -> Vec<Group> {
    const CARDS: usize = 6;
    let Some(a) = asked else { return vec![] };
    let Some(tip) = DROPS.read().map(|d| d.map_tip(name, |c| cards::card_price(&a.book, a.chances.as_deref(), c), |c| a.rates.price(c))).filter(|t| t.tier.is_some() || !t.cards.is_empty()) else { return vec![] };
    let mut lines: Group = tip.cards.iter().take(CARDS).map(|c| {
        let mut line = words(&c.name, DIVINATION);
        line.extend(c.price.iter().map(|p| (format!("  {p}"), FG)));
        line.extend(c.one_in.iter().map(|n| (format!("  {n}"), DIM)));
        line
    }).collect();
    if tip.cards.len() > CARDS { lines.push(words(format!("and {} more", tip.cards.len() - CARDS), FAINT)) }
    if !lines.is_empty() { lines.insert(0, words("Cards that drop here", FAINT)) }
    vec![tip.tier.map(|t| pair("Tier", t.to_string())).into_iter().collect(), lines]
}

fn corpse(name: &str) -> Vec<Group> {
    let Some(c) = CORPSES.read().and_then(|all| all.get(name)) else { return vec![] };
    vec![vec![words("Raise Spectre corpse", DIM), pair("Monster", c.c.clone())], c.a.iter().map(|l| words(l, MAGIC)).collect(), (c.m > 0).then(|| words("Mirage areas only", DIM)).into_iter().collect()]
}

/// Everything of it, group by group. `info`: none for a name the data doesn't have.
pub(crate) fn of(data: &GameData, name: &str, info: Option<&Arc<BaseType>>, asked: Option<&Asked>) -> Vec<Group> {
    let Some(info) = info else { return vec![] };
    let poe2 = data.is_poe2();
    let mut out = match info.namespace {
        Namespace::DivinationCard if !poe2 => card(name, asked),
        Namespace::Item => {
            let copies = data.items_by_ref(Namespace::Item, name).unwrap_or_default();
            // PoE 2's runes, currency and the like have a class too.
            let gear = info.craftable.as_ref().is_some_and(|c| !poe2 || GEAR2.contains(&c.category.as_str()));
            let mut out = if !poe2 { base(name) } else if gear { base2(name, &copies) } else { vec![] };
            if !poe2 {
                out.extend(corpse(name));
                if name.contains("Essence of ") { out.push(essence(name)) }
                if name.ends_with(" Map") { out.extend(map(name, asked)) }
            }
            if gear && !name.ends_with(" Map") {
                if let Some(t) = asked.and_then(|a| a.kit.as_ref()?.tiers.get()) && let Some(item) = make(data, info, true, None) { out.push(top_tiers(&t.top_levels(&item), poe2)) }
                if let Some(tips) = super::related::read_tips(data) { out.push(on_base(data, tips, name, asked)) }
            }
            out
        }
        _ => vec![],
    };
    out.retain(|g| !g.is_empty());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::public;
    use woke_core::Game;

    fn read(game: Game, name: &str) -> Vec<String> {
        crate::item_tip::set_data_root(public());
        let data = GameData::load(&public(), game).unwrap();
        let info = [Namespace::DivinationCard, Namespace::Item].into_iter().find_map(|ns| data.items_by_ref(ns, name)?.first().cloned());
        assert!(info.is_some(), "{name}");
        of(&data, name, info.as_ref(), None).into_iter().flatten().map(|l| l.into_iter().map(|p| p.0).collect()).collect()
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
        let e = read(Game::Poe1, "Deafening Essence of Anger");
        assert_eq!(e[..2], ["Forces one of these, by slot:", "Amulet, Ring: suffix (31-34)% increased Fire Damage"], "{e:?}");
        let c = read(Game::Poe1, "The Doctor");
        assert!(c.iter().any(|l| l.starts_with("Likeliest in ")), "{c:?}");
        let m = top_tiers(&[("MovementVelocity", 86.), ("FireResistance", 84.), ("ColdResistance", 80.), ("Else", 90.)], false);
        assert_eq!(m.iter().map(|l| l.iter().map(|p| p.0.as_str()).collect::<String>()).collect::<Vec<_>>(), ["Top tier needs", "Movement Speed: item level 86", "Resistances: item level 84"]);
    }
}
