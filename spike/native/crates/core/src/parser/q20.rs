//! Defences and damage at 20% quality, and a base's own numbers under them
//! (TypeScript's calc-q20.ts).

use super::ParseError;
use super::item::ParsedItem;
use super::modifiers::{StatRoll, StatSource, TotalMode, stat_sources_total};
use crate::data::GameData;
use crate::js;

/// The stats that raise a property, by reference text.
#[derive(Debug, Clone, Copy)]
pub struct PropStats {
    pub flat: &'static [&'static str],
    pub incr: &'static [&'static str],
}

pub const ARMOUR: PropStats = PropStats {
    flat: &["+# to Armour"],
    incr: &[
        "#% increased Armour",
        "#% increased Armour and Energy Shield",
        "#% increased Armour and Evasion",
        "#% increased Armour, Evasion and Energy Shield",
    ],
};
pub const EVASION: PropStats = PropStats {
    flat: &["+# to Evasion Rating"],
    incr: &[
        "#% increased Evasion Rating",
        "#% increased Armour and Evasion",
        "#% increased Evasion and Energy Shield",
        "#% increased Armour, Evasion and Energy Shield",
    ],
};
pub const ENERGY_SHIELD: PropStats = PropStats {
    flat: &["+# to maximum Energy Shield"],
    incr: &[
        "#% increased Energy Shield",
        "#% increased Armour and Energy Shield",
        "#% increased Evasion and Energy Shield",
        "#% increased Armour, Evasion and Energy Shield",
    ],
};
pub const WARD: PropStats = PropStats { flat: &["+# to Ward"], incr: &["#% increased Ward"] };
pub const PHYSICAL_DAMAGE: PropStats =
    PropStats { flat: &["Adds # to # Physical Damage"], incr: &["#% increased Physical Damage"] };

pub const QUALITY_CHANGING_ENCHANT: [&str; 2] =
    ["Quality does not increase Defences", "Quality does not increase Physical Damage"];

fn quality_changed(item: &ParsedItem) -> bool {
    item.stats_by_type.iter().any(|c| QUALITY_CHANGING_ENCHANT.contains(&c.stat.ref_.as_str()))
}

/// The quality the trade site counts: 20%, or the item's own when it's higher. PoE 2's counts a corrupted
/// item as it is, as nobody can raise its quality; PoE 1's doesn't (both read from listings, 1 Jan 2027).
pub fn trade_max_quality(data: &GameData, item: &ParsedItem) -> f64 {
    if data.is_poe2() && item.is_corrupted { return prop_quality(item) }
    if quality_changed(item) { 0.0 } else { js::max(20.0, item.quality.unwrap_or(0.0)) }
}

pub fn prop_quality(item: &ParsedItem) -> f64 {
    if quality_changed(item) { 0.0 } else { item.quality.unwrap_or(0.0) }
}

/// A property's roll, and the mods behind it.
#[derive(Debug, Clone, PartialEq)]
pub struct PropRoll {
    pub roll: StatRoll,
    pub sources: Vec<StatSource>,
}

pub fn prop_at_20_quality(
    data: &GameData,
    total: f64,
    stats: &PropStats,
    bounds: Option<[f64; 2]>,
    item: &ParsedItem,
) -> Result<PropRoll, ParseError> {
    let PropBase { incr, flat, sources } = prop_parts(data, stats, item)?;
    let base = calc_flat(total, incr.value, prop_quality(item)) - flat.value;
    let [min, max] = bounds.unwrap_or([base, base]);
    let quality = trade_max_quality(data, item);
    let roll = if base.is_nan() {
        StatRoll::default()
    } else {
        StatRoll {
            value: calc_increased(base + flat.value, incr.value, quality),
            min: calc_increased(min + flat.min, incr.min, quality),
            max: calc_increased(max + flat.max, incr.max, quality),
        }
    };
    Ok(PropRoll { roll, sources: without_parts(sources) })
}

/// The base value under a property's total: the total less quality and the item's own mods.
pub fn prop_base(data: &GameData, total: f64, stats: &PropStats, item: &ParsedItem) -> Result<f64, ParseError> {
    let PropBase { incr, flat, .. } = prop_parts(data, stats, item)?;
    Ok(calc_flat(total, incr.value, prop_quality(item)) - flat.value)
}

pub fn prop_bounds(
    data: &GameData,
    total: f64,
    stats: &PropStats,
    item: &ParsedItem,
) -> Result<PropRoll, ParseError> {
    let PropBase { incr, flat, sources } = prop_parts(data, stats, item)?;
    let base = calc_flat(total, incr.value, 0.0) - flat.value;
    let roll = StatRoll {
        value: calc_increased(base + flat.value, incr.value, 0.0),
        min: calc_increased(base + flat.min, incr.min, 0.0),
        max: calc_increased(base + flat.max, incr.max, 0.0),
    };
    let sources = if stats.incr.is_empty() {
        sources
    } else if !stats.flat.is_empty() {
        without_parts(sources)
    } else {
        sources
            .into_iter()
            .map(|source| {
                let part = source.contributes.ok_or(ParseError::Unreadable)?;
                let contributes = Some(part.with(part, |x, _| base * x / 100.0));
                Ok(StatSource { contributes, ..source })
            })
            .collect::<Result<_, ParseError>>()?
    };
    Ok(PropRoll { roll, sources })
}

/// Where in its base's range a defence rolled, 0 to 100.
pub fn prop_percentile(
    data: &GameData,
    total: f64,
    [min, max]: [f64; 2],
    stats: &PropStats,
    item: &ParsedItem,
) -> Result<f64, ParseError> {
    let roll = prop_base(data, total, stats, item)?;
    let result = js::round(((roll - min) / (max - min)) * 100.0);
    Ok(js::min(js::max(result, 0.0), 100.0))
}

/// Whether a stat is one of these. PoE 2's refs drop PoE 1's leading "+".
pub fn has_ref(data: &GameData, refs: &[&str], text: &str) -> bool {
    refs.contains(&text) || (data.is_poe2() && refs.iter().any(|r| r.strip_prefix('+') == Some(text)))
}

fn without_parts(sources: Vec<StatSource>) -> Vec<StatSource> {
    sources.into_iter().map(|s| StatSource { contributes: None, ..s }).collect()
}

/// A property's mods: what they come to, and each of them.
pub struct PropBase {
    pub incr: StatRoll,
    pub flat: StatRoll,
    pub sources: Vec<StatSource>,
}

pub fn prop_parts(data: &GameData, stats: &PropStats, item: &ParsedItem) -> Result<PropBase, ParseError> {
    let mut out = PropBase { incr: StatRoll::default(), flat: StatRoll::default(), sources: Vec::new() };
    for calc in &item.stats_by_type {
        let total = if has_ref(data, stats.flat, &calc.stat.ref_) {
            &mut out.flat
        } else if has_ref(data, stats.incr, &calc.stat.ref_) {
            &mut out.incr
        } else {
            continue;
        };
        total.add(stat_sources_total(&calc.sources, TotalMode::Sum).ok_or(ParseError::Unreadable)?);
        out.sources.extend_from_slice(&calc.sources);
    }

    // A PoE 2 rune or soul core's line is part of the property too; it doesn't roll.
    for line in item.rune_mods.iter().flatten() {
        let (text, numbers) = numbers_out(line);
        if numbers.is_empty() {
            continue;
        }
        let text = text.strip_prefix('+').unwrap_or(&text);
        let total = if has_ref(data, stats.flat, text) {
            &mut out.flat
        } else if has_ref(data, stats.incr, text) {
            &mut out.incr
        } else {
            continue;
        };
        total.add(StatRoll::same(numbers.iter().sum::<f64>() / numbers.len() as f64));
    }
    Ok(out)
}

/// `\d+(?:\.\d+)?` out of a line, with "#" in their place.
pub fn numbers_out(line: &str) -> (String, Vec<f64>) {
    let (mut text, mut numbers, mut rest) = (String::with_capacity(line.len()), Vec::new(), line);
    while let Some(at) = rest.find(|c: char| c.is_ascii_digit()) {
        text.push_str(&rest[..at]);
        text.push('#');
        rest = &rest[at..];
        let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
        let mut len = digits(rest);
        if let Some(fraction) = rest[len..].strip_prefix('.').map(digits).filter(|&n| n > 0) {
            len += 1 + fraction;
        }
        numbers.push(js::number(&rest[..len]));
        rest = &rest[len..];
    }
    text.push_str(rest);
    (text, numbers)
}

/// NaN when a percentage is -100: the original can't be known then.
fn calc_flat(total: f64, incr: f64, more: f64) -> f64 {
    total / (1.0 + more / 100.0) / (1.0 + incr / 100.0)
}

fn calc_increased(flat: f64, incr: f64, more: f64) -> f64 {
    flat * (1.0 + incr / 100.0) * (1.0 + more / 100.0)
}
