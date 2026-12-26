//! PoE 1's special items: the Viscera (wickerman/viscera.ts), of which every tool reads this one table, and an
//! Inscribed Ultimatum's deal (special-items/ultimatum.ts).

use super::book::{PriceBook, Query};
use crate::related::locale_cmp;
use regex::Regex;
use serde::Deserialize;
use std::path::Path;
use std::sync::LazyLock;
use woke_core::GameData;
use woke_core::parser::modifiers::ModifierType;
use woke_core::parser::stats::{ParsedStat, parse_stat};

// ---- Viscera ----

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Tier { pub label: String, /** The implicit's lines, ranges as "(10-15)". */ pub text: String }
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Act { pub n: u32, pub boss: String, #[serde(default)] pub zone: Option<String>, #[serde(default)] pub unsure: bool }
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Place { pub boss: String, pub map: String, pub kind: String, /** The game hasn't confirmed it. */ #[serde(default)] pub unsure: bool }
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Viscera { pub name: String, /** "Head", "Torso", "Upper Limb" or "Lower Limb". */ pub slot: String, pub tiers: Vec<Tier>, #[serde(default)] pub act: Option<Act>, #[serde(default)] pub maps: Vec<Place> }
/// public/data/league/viscera.json.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct VisceraTable { viscera: Vec<Viscera> }

/// A Viscera a boss of the place you're in drops.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Here<'a> { pub v: &'a Viscera, pub boss: &'a str, pub unsure: bool }
/// What a search found. `rank`: 0 by the start of its name, 1 by words of it, 2 by a
/// boss, zone or map, 3 by an effect. `why`: what matched, when it wasn't the name.
#[derive(Debug, Clone, PartialEq)]
pub struct Hit<'a> { pub v: &'a Viscera, pub rank: u8, pub why: Option<&'a str> }

impl VisceraTable {
    /// `data`: the folder with the data in use. None when the file can't be read.
    pub fn read(data: &Path) -> Option<VisceraTable> { serde_json::from_slice(&std::fs::read(data.join("data/league/viscera.json")).ok()?).ok() }
    pub fn all(&self) -> &[Viscera] { &self.viscera }
    pub fn get(&self, name: &str) -> Option<&Viscera> { self.viscera.iter().find(|v| v.name.eq_ignore_ascii_case(name)) }

    /// By name, by who or where drops it, or by what it does; from three letters on.
    pub fn search(&self, typed: &str) -> Vec<Hit<'_>> {
        let q = norm(typed);
        let parts = words(&q);
        if woke_base::text::utf16(&q) < 3 || parts.is_empty() { return vec![] }
        let has = |text: &str| { let w = words(text); parts.iter().all(|p| w.iter().any(|w| w.starts_with(p.as_str()))) };
        let mut hits: Vec<Hit> = self.viscera.iter().filter_map(|v| {
            if norm(&v.name).starts_with(&q) { return Some(Hit { v, rank: 0, why: None }) }
            if has(&v.name) { return Some(Hit { v, rank: 1, why: None }) }
            let act = v.act.iter().flat_map(|a| std::iter::once(&a.boss).chain(&a.zone));
            if let Some(place) = act.chain(v.maps.iter().flat_map(|m| [&m.boss, &m.map])).find(|p| has(p)) { return Some(Hit { v, rank: 2, why: Some(place) }) }
            v.tiers.iter().find(|t| has(&t.text)).map(|t| Hit { v, rank: 3, why: Some(&t.label) })
        }).collect();
        hits.sort_by(|a, b| a.rank.cmp(&b.rank).then_with(|| locale_cmp(&a.v.name, &b.v.name)));
        hits
    }
    /// What the bosses of a zone of the campaign drop. The act as well: zones of acts 6 to 10 have the names of the first ones.
    pub fn in_zone(&self, zone: &str, act: Option<u32>) -> Vec<Here<'_>> {
        let zone = lower(zone);
        if zone.is_empty() || act.is_none() { return vec![] }
        self.viscera.iter().filter_map(|v| {
            let a = v.act.as_ref().filter(|a| Some(a.n) == act && a.zone.as_ref().is_some_and(|z| z.to_lowercase() == zone))?;
            Some(Here { v, boss: &a.boss, unsure: a.unsure })
        }).collect()
    }
    /// And of a map or an arena, by the name the game's log gives it. `act`: none outside the campaign.
    pub fn here(&self, zone: &str, act: Option<u32>) -> Vec<Here<'_>> {
        if act.is_some() { return self.in_zone(zone, act) }
        let zone = lower(zone);
        if zone.is_empty() { return vec![] }
        // One Viscera once, by the first boss that has it here.
        self.viscera.iter().filter_map(|v| v.maps.iter().find(|m| lower(&UNIQUE_MAP.replace(&m.map, "")) == zone).map(|m| Here { v, boss: &m.boss, unsure: m.unsure })).collect()
    }
}
impl Viscera {
    /// Its version for an area's level. Which drops where isn't published: Lesser in the
    /// acts, plain up to 77, Greater from 78, or the nearest it has.
    pub fn tier_at(&self, level: Option<u32>) -> usize {
        let order = match level_label(level) { "Low" => ["Low", "Med", "High"], "Med" => ["Med", "High", "Low"], _ => ["High", "Med", "Low"] };
        order.iter().find_map(|l| self.tiers.iter().position(|t| t.label == *l)).unwrap_or(0)
    }
    /// The name poe.ninja lists a version under: "Lesser X", "X", "Greater X". Queen, Uber and the like go by the plain one.
    pub fn tier_name(&self, tier: usize) -> String {
        match self.tiers.get(tier).map(|t| t.label.as_str()) { Some("Low") => format!("Lesser {}", self.name), Some("High") => format!("Greater {}", self.name), _ => self.name.clone() }
    }
    /// A version's price in chaos. poe.ninja has a row for each effect of a name: the one that reads like it, or the only one.
    pub fn price(&self, tier: usize, book: &PriceBook) -> Option<f64> {
        let rows = book.variants("ITEM", &self.tier_name(tier));
        if let [one] = &rows[..] { return Some(one.chaos) }
        let want = effect_shape(&self.tiers.get(tier)?.text);
        rows.iter().find(|r| r.variant.as_deref().is_some_and(|v| effect_shape(v) == want)).map(|r| r.chaos)
    }
}
/// "Low", "Med" or "High": the version a zone of that level is taken to drop.
pub fn level_label(level: Option<u32>) -> &'static str { match level { Some(..68) => "Low", None | Some(68..78) => "Med", _ => "High" } }

static UNIQUE_MAP: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\s*\(unique [^)]*\)\s*$"));
static PLUS: LazyLock<Regex> = LazyLock::new(|| re(r"\+([\d(#])"));
static RANGE_OR_PLAIN: LazyLock<Regex> = LazyLock::new(|| re(r"\(-?\d+(?:\.\d+)?--?\d+(?:\.\d+)?\)|-?\d+(?:\.\d+)?"));
fn lower(s: &str) -> String { woke_base::text::trim(s).to_lowercase() }
fn words(s: &str) -> Vec<String> { norm(s).split(|c: char| !(c.is_alphabetic() || c.is_numeric() || c == '%' || c == '+')).filter(|w| !w.is_empty()).map(Into::into).collect() }
/// An effect's first line with "#" for its numbers, "+" signs dropped.
fn effect_shape(text: &str) -> String {
    let first = PLUS.replace_all(text.split('\n').next().unwrap_or(""), "$1");
    norm(&RANGE_OR_PLAIN.replace_all(&first, "#"))
}

fn re(text: &str) -> Regex { Regex::new(text).expect("a fixed pattern") }
static RANGE_OR_NUMBER: LazyLock<Regex> = LazyLock::new(|| re(r"(-?)\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)|-?\d+(?:\.\d+)?"));
static RANGE: LazyLock<Regex> = LazyLock::new(|| re(r"\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)"));
/// With a minus outside of it.
static SIGNED_RANGE: LazyLock<Regex> = LazyLock::new(|| re(r"(-?)\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)"));
/// An advanced copy's "9(8-12)".
static ROLLED: LazyLock<Regex> = LazyLock::new(|| re(r"(\d)\(-?\d+(?:\.\d+)?--?\d+(?:\.\d+)?\)"));
static NUMBER: LazyLock<Regex> = LazyLock::new(|| re(r"-?\d+(?:\.\d+)?"));
static PLAIN_NUMBER: LazyLock<Regex> = LazyLock::new(|| re(r"\d+(?:\.\d+)?"));

fn spaced(s: &str) -> String { s.split_whitespace().collect::<Vec<_>>().join(" ") }
fn norm(s: &str) -> String { spaced(s).to_lowercase() }
fn number(s: &str) -> f64 { s.parse().unwrap_or(f64::NAN) }

/// "(10-15)% chance" as "#% chance", with what each number may be.
fn tier_pattern(line: &str) -> (String, Vec<(f64, f64)>) {
    let (mut out, mut ranges, mut from, mut at) = (String::new(), vec![], 0, 0);
    while let Some(m) = RANGE_OR_NUMBER.captures_at(line, at) {
        let whole = m.get(0).expect("the match");
        if let Some(lo) = m.get(2) {
            // A range stands alone, not right after a word.
            if line[..whole.start()].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == ')') { at = whole.start() + 1; continue }
            let sign = if m[1].is_empty() { 1. } else { -1. };
            ranges.push((sign * number(lo.as_str()), sign * number(&m[3])));
        } else {
            ranges.push((number(whole.as_str()), number(whole.as_str())));
        }
        out.push_str(&line[from..whole.start()]);
        out.push('#');
        (from, at) = (whole.end(), whole.end());
    }
    out.push_str(&line[from..]);
    (norm(&out), ranges)
}
fn item_pattern(line: &str) -> (String, Vec<f64>) {
    let line = ROLLED.replace_all(line, "$1");
    let values = NUMBER.find_iter(&line).map(|m| number(m.as_str())).collect();
    (norm(&NUMBER.replace_all(&line, "#")), values)
}
/// The stat a line reads as. The table and the game word some lines apart
/// ("Enemies within 3 metres are Scorched"): the stat list knows both.
fn stat_ref(data: &GameData, line: &str) -> Option<String> {
    let plain = spaced(&ROLLED.replace_all(line, "$1"));
    let shape = RANGE.replace_all(&plain, "#");
    let shape = PLAIN_NUMBER.replace_all(&shape, "#");
    let (stat, _) = data.stat_by_match(&shape).or_else(|| data.stat_by_match(&plain))?;
    Some(stat.ref_.clone())
}
fn line_matches(data: &GameData, tier: &str, item: &str) -> bool {
    let ((t, ranges), (i, values)) = (tier_pattern(tier), item_pattern(item));
    if t != i {
        let stat = stat_ref(data, tier);
        if stat.is_none() || stat != stat_ref(data, item) { return false }
        if ranges.len() != values.len() { return true }
    } else if ranges.len() != values.len() {
        return false;
    }
    ranges.iter().zip(values).all(|((lo, hi), v)| v >= lo.min(*hi) && v <= lo.max(*hi))
}

/// The version an item holds: every line of it is in the text, then the name's
/// Lesser or Greater when more than one fits.
pub fn held_tier(data: &GameData, v: &Viscera, name: &str, lines: &[&str]) -> Option<usize> {
    let fits: Vec<usize> = (0..v.tiers.len()).filter(|i| v.tiers[*i].text.split('\n').all(|t| lines.iter().any(|l| line_matches(data, t, l)))).collect();
    if let [one] = fits[..] { return Some(one) }
    let lower = name.to_lowercase();
    let word = if lower.starts_with("lesser ") { Some("Low") } else if lower.starts_with("greater ") { Some("High") } else { None };
    if fits.is_empty() { return v.tiers.iter().position(|t| Some(t.label.as_str()) == word) }
    fits.iter().copied().find(|i| v.tiers[*i].label == word.unwrap_or("Med")).or(fits.first().copied())
}

/// A line with each range at its first or last number, "16(14-18)" as an advanced copy
/// writes it. "-(30-20)" has its sign outside: the game writes "-20(-30--20)".
fn rolled_at(line: &str, last: bool, advanced: bool) -> String {
    SIGNED_RANGE.replace_all(line, |m: &regex::Captures| {
        let (minus, a, b) = (&m[1], &m[2], &m[3]);
        let roll = format!("{minus}{}", if last { b } else { a });
        if advanced { format!("{roll}({minus}{a}-{minus}{b})") } else { roll }
    }).into_owned()
}
/// Each range at its weakest roll, so a search from it finds the whole range. Which end that is depends on
/// the stat: "(30-20)% reduced" is written best first, "(15-10)% slower" worst first.
pub fn at_weakest(data: &GameData, line: &str, advanced: bool) -> String {
    let read = |last| parse_stat(data, &rolled_at(line, last, true), false, ModifierType::Implicit, None).ok().flatten();
    let last_is_weaker = match (read(false), read(true)) {
        (Some(ParsedStat { stat, roll: Some(first), .. }), Some(ParsedStat { roll: Some(last), .. })) => f64::from(stat.better as i8) * (first.value - last.value) > 0.,
        _ => false,
    };
    rolled_at(line, last_is_weaker, advanced)
}

/// The item's text as if it held another version, each range at its weakest roll.
pub fn other_tier_text(data: &GameData, v: &Viscera, raw: &str, from: usize, to: usize) -> Option<String> {
    let (held, want) = (v.tiers.get(from)?, v.tiers.get(to)?);
    let raw = raw.replace("\r\n", "\n");
    let lines: Vec<&str> = raw.split('\n').collect();
    let advanced = lines.iter().any(|l| l.trim().starts_with("{ Implicit Modifier"));
    let mut at: Vec<usize> = vec![];
    for t in held.text.split('\n') {
        at.push(lines.iter().enumerate().position(|(k, l)| !at.contains(&k) && line_matches(data, t, l.trim()))?);
    }
    at.sort_unstable();
    let rolled = want.text.split('\n').map(|l| at_weakest(data, l, advanced)).collect::<Vec<_>>().join("\n");
    let mut out: Vec<String> = lines.iter().enumerate().filter(|(k, _)| !at[1..].contains(k)).map(|(k, l)| if k == at[0] { rolled.clone() } else { l.to_string() }).collect();
    let named = out.iter().position(|l| !l.starts_with("Item Class:") && !l.starts_with("Rarity:") && !l.trim().is_empty());
    if let Some(i) = named && out[i].trim().to_lowercase().ends_with(&v.name.to_lowercase()) { out[i] = v.tier_name(to) }
    Some(out.join("\n"))
}

/// The name as copied: "Greater Skeletal Warrior's Leg".
pub fn copied_name<'a>(lines: &[&'a str]) -> &'a str {
    lines.iter().find(|l| !l.starts_with("Item Class:") && !l.starts_with("Rarity:")).copied().unwrap_or("")
}

// ---- Inscribed Ultimatum ----

#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub name: String,
    pub count: f64,
    /// Where poe.ninja lists it; `None`: try each.
    ns: Option<&'static str>,
    /// Not an item to price ("Mirrorable, Rare Item").
    pub unpriced: bool,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Deal { pub sacrifice: Part, pub reward: Part }

/// What it asks for and gives back. PoE 2's has neither.
pub fn read_deal(raw: &str) -> Option<Deal> {
    let find = |start: &str| raw.lines().find_map(|l| l.trim().strip_prefix(start).filter(|v| !v.is_empty()));
    let counted = |text: &str| match text.rsplit_once(" x").and_then(|(n, c)| Some((n, c.bytes().all(|b| b.is_ascii_digit()).then(|| c.parse::<f64>().ok())??))) {
        Some((name, count)) => (name.to_string(), count),
        None => (text.to_string(), 1.),
    };
    let ((sacrifice, n), (reward, m)) = (counted(find("Requires Sacrifice: ")?), counted(find("Reward: ")?));
    let part = |name: &str, count, ns| Part { name: name.into(), count, ns, unpriced: false };
    let doubled = |ns| Deal { sacrifice: part(&sacrifice, n, Some(ns)), reward: part(&sacrifice, n * 2., Some(ns)) };
    Some(match reward.as_str() {
        "Doubles sacrificed Currency" => doubled("ITEM"),
        "Doubles sacrificed Divination Cards" => doubled("DIVINATION_CARD"),
        "Item and Mirrored Copy" => Deal { sacrifice: Part { unpriced: true, ..part(&sacrifice, 1., None) }, reward: Part { unpriced: true, ..part(&reward, 1., None) } },
        _ => Deal { sacrifice: part(&sacrifice, n, None), reward: part(&reward, m, None) },
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DealValue {
    /// Chaos for the whole stack.
    pub reward: Option<f64>,
    pub sacrifice: Option<f64>,
    pub profit: Option<f64>,
    /// The Ultimatum's own price.
    pub own: Option<f64>,
}
impl DealValue {
    /// It beats selling the Ultimatum.
    pub fn runs(&self) -> Option<bool> { self.profit.map(|p| p > self.own.unwrap_or(0.)) }
}

/// The cheapest of a name's rows: a unique has one for each base or link.
fn cheapest(book: &PriceBook, ns: &'static str, name: &str) -> Option<f64> {
    book.variants(ns, name).iter().map(|r| r.chaos).min_by(f64::total_cmp).or_else(|| book.find(&Query::new(ns, name, None)).map(|f| f.row.chaos))
}
pub fn value_deal(book: &PriceBook, deal: &Deal) -> DealValue {
    let total = |p: &Part| {
        if p.unpriced { return None }
        // 1c by definition, with no row of its own.
        let one = if p.name == "Chaos Orb" { Some(1.) } else {
            p.ns.map_or(vec!["UNIQUE", "DIVINATION_CARD", "ITEM"], |ns| vec![ns]).into_iter().find_map(|ns| cheapest(book, ns, &p.name))
        };
        one.map(|c| c * p.count)
    };
    let (reward, sacrifice) = (total(&deal.reward), total(&deal.sacrifice));
    DealValue { reward, sacrifice, profit: reward.zip(sacrifice).map(|(r, s)| r - s), own: cheapest(book, "ITEM", "Inscribed Ultimatum") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_and_what_its_numbers_may_be() {
        assert_eq!(tier_pattern("+(14-18)% to Fire Resistance"), ("+#% to fire resistance".into(), vec![(14., 18.)]));
        assert_eq!(tier_pattern("-(30-20)% to  Damage 3"), ("#% to damage #".into(), vec![(-30., -20.), (3., 3.)]));
        assert_eq!(item_pattern("+26(22-28)% to Fire Resistance"), ("+#% to fire resistance".into(), vec![26.]));
        assert_eq!(item_pattern("-25% to Damage"), ("#% to damage".into(), vec![-25.]));
    }

    #[test]
    fn an_ultimatums_deal() {
        let d = read_deal("Requires Sacrifice: The Mayor x3\r\nReward: Doubles sacrificed Divination Cards\r\n").unwrap();
        assert_eq!((d.sacrifice.name.as_str(), d.sacrifice.count, d.reward.count), ("The Mayor", 3., 6.));
        let d = read_deal("Requires Sacrifice: Eclipse Solaris\nReward: Jorrhast's Blacksteel").unwrap();
        assert_eq!((d.reward.name.as_str(), d.reward.count), ("Jorrhast's Blacksteel", 1.));
        assert!(read_deal("Requires Sacrifice: Mirrorable, Rare Item\nReward: Item and Mirrored Copy").unwrap().reward.unpriced);
        assert!(read_deal("Area Level: 83").is_none());
        let v = DealValue { reward: Some(10.), sacrifice: Some(5.), profit: Some(5.), own: Some(6.) };
        assert_eq!(v.runs(), Some(false));
    }
}
