//! PoE 2: the runes and soul cores that give a line on this item, for an
//! excluded rune line's hover text (TypeScript's augment-runes.ts).

use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use woke_core::GameData;
use woke_core::data::{Augment, BaseType, Namespace};
use woke_core::parser::item::ParsedItem;

/// Its class as the rune data names it ("One Hand Axe").
pub(crate) fn class_of(item: &ParsedItem) -> Option<String> {
    let name = item.category.as_ref()?.as_str();
    Some(match (name.strip_prefix("One-Handed "), name.strip_prefix("Two-Handed ")) {
        (Some(rest), _) => format!("One Hand {rest}"),
        (_, Some(rest)) => format!("Two Hand {rest}"),
        _ => name.to_owned(),
    })
}

/// The class names a rune line can name for this item; `None` is every one.
pub(crate) fn classes_of(data: &GameData, item: &ParsedItem) -> Option<Vec<String>> {
    let class = class_of(item)?;
    if let Some(other) = counts_as(&item.raw_text) {
        const NAMED: [&str; 7] = ["Body Armour", "Helmet", "Gloves", "Boots", "Shield", "Focus", "Buckler"];
        // A random kind of gear: any line fits.
        return NAMED.contains(&other).then(|| vec![class, other.to_owned()]);
    }
    let mut out = vec![class];
    if out[0] == "Shield" { out.extend(shield_kinds(data, item).iter().map(|s| s.to_string())) }
    Some(out)
}

/// Uniques whose sockets count as other gear: "bonuses from Socketed Runes as
/// though it was a Body Armour".
fn counts_as(text: &str) -> Option<&str> {
    let line = text.lines().find_map(|l| l.split_once("bonuses from Socketed ")?.1.split_once("as though it was "))?.1;
    let line = line.strip_prefix("also ").unwrap_or(line);
    let line = line.strip_prefix("an ").or(line.strip_prefix("a ")).unwrap_or(line).trim();
    Some(line.strip_suffix('.').unwrap_or(line))
}

/// The tags of its base; `None` when the base isn't known.
pub(crate) fn base_tags(data: &GameData, item: &ParsedItem) -> Option<Vec<String>> {
    let own = |b: &BaseType| b.tags.clone();
    item.unique_base.as_deref().and_then(own).or_else(|| {
        if item.info.namespace != Namespace::Unique { return own(&item.info) }
        let base = &item.info.unique.as_ref()?.base;
        data.items_by_ref(Namespace::Item, base)?.first().and_then(|b| own(b))
    })
}

/// Some lines name a kind of shield.
fn shield_kinds(data: &GameData, item: &ParsedItem) -> &'static [&'static str] {
    match base_tags(data, item) {
        None => &["Targe", "Tower Shield", "Crest Shield"],
        Some(t) if t.iter().any(|t| t == "targe") => &["Targe"],
        Some(t) if t.iter().any(|t| t == "crest") => &["Crest Shield"],
        Some(_) => &["Tower Shield"],
    }
}

/// The names of what gives this line (a row's `stat_ref`), each once. Reads the
/// item list: for a hover, not for every frame.
pub fn giving(data: &GameData, item: &ParsedItem, line: &str) -> Vec<String> {
    let classes = classes_of(data, item);
    let fits = |c: &[String]| classes.as_ref().is_none_or(|mine| c.iter().any(|c| mine.contains(c)));
    let mut out: Vec<String> = Vec::new();
    for rune in data.items("\"augment\"", &[]) {
        let gives = rune.augment.iter().flatten().any(|a| a.string == line && fits(&a.categories));
        if gives && !out.contains(&rune.name) { out.push(rune.name) }
    }
    out
}

/// What a rune, soul core or idol gives on a kind of gear.
#[derive(Debug, Clone, PartialEq)]
pub struct RuneLine {
    pub rune: String,
    pub icon: String,
    /// The line as the trade site lists it, "#" for each number.
    pub stat_ref: String,
    /// With its numbers.
    pub line: String,
    /// Its number, or the middle of its two, as a row has it.
    pub value: Option<f64>,
}

pub(crate) fn fill(a: &Augment) -> String {
    let mut values = a.values.iter();
    let mut line = String::new();
    for c in a.string.chars() {
        match values.as_slice() { [] => line.push(c), _ if c == '#' => line += &values.next().unwrap().to_string(), _ => line.push(c) }
    }
    // The game writes a flat "to" bonus with its sign.
    let flat = a.string.strip_prefix('#').is_some_and(|r| r.strip_prefix('%').unwrap_or(r).starts_with(" to "));
    if flat && !line.starts_with('-') { format!("+{line}") } else { line }
}

/// Every line a rune gives on this gear, and the rune ids none gives here while
/// one gives them on other gear (only for gear whose rune data is whole).
pub fn lines_on(data: &GameData, item: &ParsedItem) -> (Vec<RuneLine>, HashSet<String>) {
    const WHOLE: [&str; 24] = ["Bow", "Claw", "Crossbow", "Dagger", "Flail", "One Hand Axe", "One Hand Mace", "One Hand Sword", "Spear", "Talisman",
        "Two Hand Axe", "Two Hand Mace", "Two Hand Sword", "Warstaff", "Staff", "Wand", "Helmet", "Body Armour", "Boots", "Gloves", "Buckler", "Focus", "Shield", "Sceptre"];
    let classes = classes_of(data, item);
    let whole = classes.as_ref().is_some_and(|c| WHOLE.contains(&c[0].as_str()));
    let (mut lines, mut on, mut off) = (Vec::new(), HashSet::new(), HashSet::new());
    for rune in data.items("\"augment\"", &[]) {
        for a in rune.augment.iter().flatten() {
            let fits = classes.as_ref().is_none_or(|mine| a.categories.iter().any(|c| mine.contains(c)));
            if whole { (if fits { &mut on } else { &mut off }).extend(a.trade_id.iter().flatten().cloned()) }
            if !fits { continue }
            let value = match a.values[..] { [one] => Some(one), [low, high] => Some((low + high) / 2.), _ => None };
            lines.push(RuneLine { rune: rune.name.clone(), icon: rune.icon.clone(), stat_ref: a.string.clone(), line: fill(a), value });
        }
    }
    off.retain(|id| !on.contains(id));
    (lines, off)
}

/// What gives each of an item's socketed lines, by their `stat_ref` and number: a rune that gives this much, or this
/// much from a few of it (54% from three 18% runes), else any that gives the line. One that gives several lines goes
/// before others where all of its are on the item, and after them where one is missing.
pub fn runes_for<'a>(lines: &'a [RuneLine], on: &[(String, Option<f64>)]) -> Vec<Option<&'a RuneLine>> {
    // A row can have lost the half: 5 for the middle of "1 to 10".
    let times = |l: &RuneLine, value: Option<f64>| match (value, l.value) {
        (Some(v), Some(one)) if one != 0. => (1..=6).map(f64::from).find(|n| (v / one - n).abs() < 0.01 || v == (one * n).trunc()),
        (None, None) => Some(1.),
        _ => None,
    };
    let whole = |l: &RuneLine| {
        let own: Vec<&RuneLine> = lines.iter().filter(|o| o.rune == l.rune).collect();
        if own.iter().all(|o| on.iter().any(|(line, v)| o.stat_ref == *line && times(o, *v).is_some())) { own.len() } else { 0 }
    };
    on.iter().map(|(line, value)| {
        let gives = || lines.iter().filter(|l| l.stat_ref == *line && !l.icon.is_empty());
        gives().filter_map(|l| Some((l, std::cmp::Reverse(whole(l)), times(l, *value)?))).min_by(|a, b| a.1.cmp(&b.1).then(a.2.total_cmp(&b.2))).map(|f| f.0).or_else(|| gives().next())
    }).collect()
}

/// The explicit stats each kind of gear can carry (poe2/explicit-pools.json).
#[derive(Debug, Deserialize)]
pub struct Pools { pub(crate) kinds: HashMap<String, Pool> }
#[derive(Debug, Deserialize)]
pub(crate) struct Pool { pub(crate) cls: String, pub(crate) tag: String, pub(crate) ids: Vec<u32> }
