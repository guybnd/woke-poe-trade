//! PoE 1's special items: the Viscera table (wickerman/viscera.ts) and an
//! Inscribed Ultimatum's deal (special-items/ultimatum.ts).

use super::book::{PriceBook, Query};
use regex::Regex;
use serde::Deserialize;
use std::sync::LazyLock;
use woke_core::GameData;

// ---- Viscera ----

#[derive(Debug, Clone, Deserialize)]
pub struct Tier { pub label: String, /** The implicit's lines, ranges as "(10-15)". */ pub text: String }
#[derive(Debug, Clone, Deserialize)]
pub struct Act { pub n: u32, pub boss: String, #[serde(default)] pub zone: Option<String>, #[serde(default)] pub unsure: bool }
#[derive(Debug, Clone, Deserialize)]
pub struct Place { pub boss: String, pub map: String, pub kind: String, /** The game hasn't confirmed it. */ #[serde(default)] pub unsure: bool }
#[derive(Debug, Clone, Deserialize)]
pub struct Viscera { pub name: String, pub tiers: Vec<Tier>, #[serde(default)] pub act: Option<Act>, #[serde(default)] pub maps: Vec<Place> }
/// public/data/league/viscera.json.
#[derive(Debug, Clone, Deserialize)]
pub struct VisceraTable { viscera: Vec<Viscera> }
impl VisceraTable {
    pub fn get(&self, name: &str) -> Option<&Viscera> { self.viscera.iter().find(|v| v.name.eq_ignore_ascii_case(name)) }
}

fn re(text: &str) -> Regex { Regex::new(text).expect("a fixed pattern") }
static RANGE_OR_NUMBER: LazyLock<Regex> = LazyLock::new(|| re(r"(-?)\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)|-?\d+(?:\.\d+)?"));
static RANGE: LazyLock<Regex> = LazyLock::new(|| re(r"\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)"));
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

fn tier_name(v: &Viscera, tier: usize) -> String {
    match v.tiers.get(tier).map(|t| t.label.as_str()) { Some("Low") => format!("Lesser {}", v.name), Some("High") => format!("Greater {}", v.name), _ => v.name.clone() }
}

/// The item's text as if it held another version, each range at its first number.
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
    let rolled = RANGE.replace_all(&want.text, if advanced { "$1($1-$2)" } else { "$1" }).into_owned();
    let mut out: Vec<String> = lines.iter().enumerate().filter(|(k, _)| !at[1..].contains(k)).map(|(k, l)| if k == at[0] { rolled.clone() } else { l.to_string() }).collect();
    let named = out.iter().position(|l| !l.starts_with("Item Class:") && !l.starts_with("Rarity:") && !l.trim().is_empty());
    if let Some(i) = named && out[i].trim().to_lowercase().ends_with(&v.name.to_lowercase()) { out[i] = tier_name(v, to) }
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
