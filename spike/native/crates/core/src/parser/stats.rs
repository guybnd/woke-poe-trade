//! A mod line to the stat it is: numbers out, the wording looked up, the
//! numbers back in as a roll (TypeScript's stat-translations.ts).

use super::ParseError;
use super::meta::ItemCategory;
use super::modifiers::ModifierType;
use crate::data::{Decimals, GameData, Stat, StatGroup, StatGroupResolver, StatMatcher, StatOrGroup};
use crate::js;
use serde::Serialize;
use std::sync::Arc;
use woke_base::text::utf16;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ParsedStat {
    pub stat: Arc<Stat>,
    pub translation: StatMatcher,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roll: Option<Roll>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RollGeneration {
    Legacy,
    Volatile,
    Reflecting,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Range {
    #[serde(serialize_with = "js::ser_num")]
    pub min: f64,
    #[serde(serialize_with = "js::ser_num")]
    pub max: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Roll {
    pub unscalable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generation: Option<RollGeneration>,
    /// Shows decimals.
    pub dp: Decimals,
    #[serde(serialize_with = "js::ser_num")]
    pub value: f64,
    #[serde(serialize_with = "js::ser_num")]
    pub min: f64,
    #[serde(serialize_with = "js::ser_num")]
    pub max: f64,
    /// Both numbers of a two-number line, in text order ("Adds # to #": `value`
    /// is their average; a `searched_number` line: `value` is its percentage).
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "js::ser_opt_pair")]
    pub pair: Option<[f64; 2]>,
    /// Each number's own range, in text order, when the copy shows ranges.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ranges: Option<Vec<Range>>,
}

/// Tries runs of lines as stats, the longest run first so a stat worded over
/// two lines wins over its first line's own stat. `parse` says whether a text
/// is a stat. Gives the lines that were none.
pub fn lines_to_stats(
    data: &GameData,
    lines: &[String],
    mut parse: impl FnMut(&str, bool) -> Result<bool, ParseError>,
) -> Result<Vec<String>, ParseError> {
    let mut not_parsed = Vec::new();
    let mut reminder = false;
    let mut start = 0;
    'lines: while start < lines.len() {
        let line = &lines[start];
        if line.trim_start_matches(js::is_space).starts_with(['(', '（']) {
            reminder = true;
        }
        if reminder {
            if line.trim_end_matches(js::is_space).ends_with([')', '）']) {
                reminder = false;
            }
            start += 1;
            continue;
        }
        for end in (start..lines.len()).rev() {
            let run = &lines[start..=end];
            let raw = run.join("\n");
            // The game breaks some long lines after a space, which the data
            // doesn't have; other data keeps one. The copy as it is goes first.
            let trimmed: Vec<&str> = run
                .iter()
                .enumerate()
                .map(|(i, l)| if i > 0 { js::trim(l) } else { l.trim_end_matches(js::is_space) })
                .collect();
            let trimmed = trimmed.join("\n");
            let again = (trimmed != raw).then_some(trimmed);
            for text in [Some(raw), again].into_iter().flatten() {
                let bare = text.strip_suffix(data.strings.unscalable_value);
                if parse(bare.unwrap_or(&text), bare.is_some())? {
                    start = end + 1;
                    continue 'lines;
                }
            }
        }
        if !line.is_empty() {
            not_parsed.push(line.clone());
        }
        start += 1;
    }
    Ok(not_parsed)
}

/// For each count of numbers in a line, which of them to keep as written, in
/// the order to try: none first (all are "#").
const KEEP: [&[&[usize]]; 5] = [
    &[&[]],
    &[&[0], &[]],
    &[&[0, 1], &[0], &[1], &[]],
    &[&[0, 1, 2], &[1, 2], &[0, 2], &[0, 1], &[2], &[1], &[0], &[]],
    &[
        &[0, 1, 2, 3],
        &[1, 2, 3],
        &[0, 2, 3],
        &[0, 1, 3],
        &[0, 1, 2],
        &[2, 3],
        &[1, 3],
        &[1, 2],
        &[0, 3],
        &[0, 2],
        &[0, 1],
        &[],
    ],
];

/// A number of the line, with the range the advanced copy puts after it.
#[derive(Debug, Clone, PartialEq)]
struct Number {
    text: String,
    roll: f64,
    decimal: bool,
    bounds: Option<Range>,
}

/// Takes the numbers out of a line. Replaces
/// `(?<!\d|\))[+-]?\d+(?:\.\d+)?(?:\((.[^)-]*)(?:-([^)]+))?\))?` with "#".
fn take_numbers(line: &str) -> (String, Vec<Number>) {
    let bytes = line.as_bytes();
    let digits = |mut at: usize| {
        while bytes.get(at).is_some_and(u8::is_ascii_digit) {
            at += 1;
        }
        at
    };
    let mut out = String::with_capacity(line.len());
    let mut numbers = Vec::new();
    let (mut at, mut copied) = (0, 0);
    while at < bytes.len() {
        let first = at + usize::from(matches!(bytes[at], b'+' | b'-'));
        let whole = digits(first);
        let after_number = at > 0 && (bytes[at - 1].is_ascii_digit() || bytes[at - 1] == b')');
        if whole == first || after_number {
            at += 1;
            continue;
        }
        let mut end = whole;
        if bytes.get(end) == Some(&b'.') && digits(end + 1) > end + 1 {
            end = digits(end + 1);
        }
        let text = &line[at..end];
        let range = read_range(&line[end..]);
        let (min, max) = range.map_or((None, None), |(min, max, _)| (Some(min), Some(max.unwrap_or(min))));
        let bound = |x: Option<&str>| x.map_or(f64::NAN, js::number);
        let bounds = Range { min: bound(min), max: bound(max) };
        let bounds = (!bounds.min.is_nan() && !bounds.max.is_nan()).then_some(bounds);
        numbers.push(Number {
            text: text.to_owned(),
            roll: js::number(text),
            decimal: [Some(text), min, max].into_iter().flatten().any(|t| t.contains('.')),
            bounds,
        });
        out.push_str(&line[copied..at]);
        out.push('#');
        // A range of words is part of the wording: "Asenath(Asenath-Nasima)".
        if let (Some(min), Some(max), None) = (min, max, bounds) {
            out.push('(');
            out.push_str(min);
            out.push('-');
            out.push_str(max);
            out.push(')');
        }
        at = end + range.map_or(0, |(_, _, len)| len);
        copied = at;
    }
    out.push_str(&line[copied..]);
    (out, numbers)
}

/// "(10-20)" or "(10)" at the start of a text: both ends, and its length.
fn read_range(text: &str) -> Option<(&str, Option<&str>, usize)> {
    let inner = text.strip_prefix('(')?;
    // The first character is anything: a minus sign, mostly.
    let first = inner.chars().next().filter(|c| !matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}'))?;
    let stop = first.len_utf8() + inner[first.len_utf8()..].find([')', '-'])?;
    let (min, rest) = inner.split_at(stop);
    match rest.strip_prefix('-') {
        None => Some((min, None, 1 + stop + 1)),
        Some(rest) => {
            let max = &rest[..rest.find(')')?];
            (!max.is_empty()).then_some((min, Some(max), 1 + stop + 1 + max.len() + 1))
        }
    }
}

/// Without " (...)", as 3.30 folds a long option list.
fn without_folds(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find(FOLDED) {
        out.push_str(&rest[..at]);
        // Only a space of the text itself, not one left by the fold before.
        if at > 0 && rest[..at].ends_with(' ') {
            out.pop();
        }
        rest = &rest[at + FOLDED.len()..];
    }
    out.push_str(rest);
    out
}

/// The line with some numbers kept as written and the rest "#".
fn wording(with_marks: &str, numbers: &[Number], keep: &[usize]) -> String {
    let mut out = String::with_capacity(with_marks.len() + 8);
    for (i, part) in with_marks.split('#').enumerate() {
        if i > 0 {
            match keep.contains(&(i - 1)).then(|| &numbers[i - 1]) {
                Some(number) => out.push_str(&number.text),
                None => out.push('#'),
            }
        }
        out.push_str(part);
    }
    out
}

/// A few wordings keep the minus outside the number: "-# seconds to Minion Revival timer".
fn minus_outside(with_marks: &str, numbers: &[Number]) -> Option<(String, Vec<Number>)> {
    let [n] = numbers else { return None };
    let text = n.text.strip_prefix('-')?.to_owned();
    let bounds = n.bounds.map(|b| Range { min: -b.max, max: -b.min });
    Some((with_marks.replacen('#', "-#", 1), vec![Number { text, roll: -n.roll, bounds, ..n.clone() }]))
}

/// The line without the list range the advanced copy adds after a choice:
/// "Medium Ring(Very Small-Massive)". ` ?\([^()\d]+-[^()\d]+\)$`
fn without_option_range(line: &str) -> Option<&str> {
    let open = line.rfind('(')?;
    let inner = line[open + 1..].strip_suffix(')')?;
    let fits = !inner.contains(|c: char| c == ')' || c.is_ascii_digit())
        // A dash with something on both sides of it.
        && inner.char_indices().any(|(i, c)| c == '-' && i > 0 && i + 1 < inner.len());
    let before = &line[..open];
    fits.then(|| before.strip_suffix(' ').unwrap_or(before))
}

/// The stat a line is, for a mod of this kind. An advanced copy's choice stat
/// can carry a list range the data has no wording for: without a match, the
/// line is read without it, and kept only when it is a choice.
pub fn parse_stat(
    data: &GameData,
    line: &str,
    unscalable: bool,
    kind: ModifierType,
    category: Option<&ItemCategory>,
) -> Result<Option<ParsedStat>, ParseError> {
    if let Some(found) = parse_wording(data, line, unscalable, kind, category)? {
        return Ok(Some(found));
    }
    let Some(bare) = without_option_range(line) else { return Ok(None) };
    let found = parse_wording(data, bare, unscalable, kind, category)?;
    Ok(found.filter(|f| f.stat.trade.option == Some(true)))
}

fn parse_wording(
    data: &GameData,
    line: &str,
    unscalable: bool,
    kind: ModifierType,
    category: Option<&ItemCategory>,
) -> Result<Option<ParsedStat>, ParseError> {
    let folded = line.contains(FOLDED);
    // "()" is where the game gave no advanced wording: "Wicked Ward()".
    let (with_marks, numbers) = take_numbers(&without_folds(&line.replace("()", "")));

    let tries = KEEP.get(numbers.len()).copied().unwrap_or_default();
    let texts = tries
        .iter()
        .map(|keep| {
            let values = numbers.iter().enumerate().filter(|(i, _)| !keep.contains(i));
            (wording(&with_marks, &numbers, keep), values.map(|(_, n)| n.clone()).collect())
        })
        .chain(minus_outside(&with_marks, &numbers))
        // Last, the line as it is.
        .chain(std::iter::once_with(|| (line.to_owned(), Vec::new())));
    for (text, values) in texts {
        let roll = if let [only] = values.as_slice() { Some(only.roll) } else { None };
        let found = folded
            .then(|| find_folded(data, &text, kind))
            .flatten()
            .or_else(|| find_and_resolve(data, &text, kind, category, roll));
        let Some((stat, matcher)) = found else { continue };
        let ids = &stat.trade.ids;
        // PoE 2 lists a relic's mods under their own "sanctum" ids only.
        let relic = category == Some(&ItemCategory::SanctumRelic) && ids.has("sanctum");
        if ids.has(kind.as_str()) || relic {
            return with_roll(stat, matcher, values, unscalable).map(Some);
        }
    }
    Ok(None)
}

fn with_roll(
    stat: Stat,
    matcher: StatMatcher,
    mut values: Vec<Number>,
    unscalable: bool,
) -> Result<ParsedStat, ParseError> {
    if matcher.negates() {
        for value in &mut values {
            value.roll *= -1.0;
            if let Some(bounds) = &mut value.bounds {
                bounds.min *= -1.0;
                bounds.max *= -1.0;
            }
        }
    }
    if stat.ref_ == "# uses remaining" {
        let uses = values.first_mut().ok_or(ParseError::Unreadable)?;
        uses.bounds = Some(Range { min: 1.0, max: uses.bounds.map_or(uses.roll, |b| b.max) });
    }

    // Outside its range: a Divine Orb would bring the mod up to today's values.
    let mut legacy = false;
    for value in &mut values {
        let Some(bounds) = &mut value.bounds else { continue };
        if bounds.min > bounds.max {
            // Legacy mods can have today's wording with the signs swapped.
            // That alone doesn't make the roll a legacy one.
            std::mem::swap(&mut bounds.min, &mut bounds.max);
        }
        if value.roll > bounds.max {
            bounds.max = value.roll;
            legacy = true;
        }
        if value.roll < bounds.min {
            bounds.min = value.roll;
            legacy = true;
        }
    }

    if values.is_empty()
        && let Some(fixed) = js::truthy(matcher.value)
    {
        let bounds = Some(Range { min: fixed, max: fixed });
        values = vec![Number { text: String::new(), roll: fixed, decimal: false, bounds }];
    }
    if values.is_empty() {
        return Ok(ParsedStat { stat: Arc::new(stat), translation: matcher, roll: None });
    }

    // The number the trade site searches the line by.
    let searched = match searched_number(&stat, &matcher.string) {
        Some(at) if values.len() >= 2 => {
            std::slice::from_ref(values.get(at).ok_or(ParseError::Unreadable)?)
        }
        _ => &values[..],
    };
    let average = |f: &dyn Fn(&Number) -> f64| roll_or_minmax_avg(searched.iter().map(f));
    let roll = Roll {
        unscalable,
        generation: legacy.then_some(RollGeneration::Legacy),
        dp: stat
            .dp
            .filter(|dp| dp.is_on())
            .unwrap_or(Decimals::Flag(searched.iter().any(|v| v.decimal))),
        value: average(&|v| v.roll),
        min: average(&|v| v.bounds.map_or(v.roll, |b| b.min)),
        max: average(&|v| v.bounds.map_or(v.roll, |b| b.max)),
        pair: if let [a, b] = values.as_slice() { Some([a.roll, b.roll]) } else { None },
        ranges: values.iter().map(|v| v.bounds).collect(),
    };
    Ok(ParsedStat { stat: Arc::new(stat), translation: matcher, roll: Some(roll) })
}

/// Two-number lines the trade site searches by their percentage, not their
/// average (Kitava's Thirst, Tinkerskin, Deerstalker): the percentage's place
/// among the line's numbers. Checked one by one, as it isn't a rule.
pub fn searched_number(stat: &Stat, text: &str) -> Option<usize> {
    if !stat.ref_.contains("Upfront") && !stat.ref_.contains("Trap") {
        return None;
    }
    text.split('#').skip(1).position(|s| s.starts_with('%'))
}

/// The average of two numbers, else the first.
pub fn roll_or_minmax_avg(values: impl ExactSizeIterator<Item = f64>) -> f64 {
    let two = values.len() == 2;
    let mut values = values;
    match (values.next(), values.next()) {
        (Some(a), Some(b)) if two => (a + b) / 2.0,
        (Some(a), _) => a,
        _ => f64::NAN,
    }
}

const FOLDED: &str = "(...)";

/// A line whose option list was folded to "(...)" is a stat with an advanced
/// form, found by that form's plain text. Another stat can own the same plain
/// text, and the index gives that one, so the advanced owner is looked for first.
fn find_folded(data: &GameData, text: &str, kind: ModifierType) -> Option<(Stat, StatMatcher)> {
    // The longest piece the file has as it is: no line break or quote, which it escapes.
    let key = text.split(['\n', '"']).fold("", |a, b| if utf16(b) > utf16(a) { b } else { a });
    if key.is_empty() {
        return None;
    }
    data.stats(key, &["\"advanced\""]).filter(|s| s.trade.ids.has(kind.as_str())).find_map(|stat| {
        let matcher = stat.matchers.iter().find(|m| {
            m.string == text && js::filled(m.advanced.as_deref()).is_some_and(|a| a != m.string)
        })?;
        let matcher = matcher.clone();
        Some((stat, matcher))
    })
}

fn find_and_resolve(
    data: &GameData,
    text: &str,
    kind: ModifierType,
    category: Option<&ItemCategory>,
    roll: Option<f64>,
) -> Option<(Stat, StatMatcher)> {
    let stat = match data.stat_or_group_by_match(text)? {
        StatOrGroup::Stat(stat) => *stat,
        StatOrGroup::Group(group) => resolve_group(group, text, kind, category, roll)?,
    };
    let matcher = stat.matcher(text)?.clone();
    Some((stat, matcher))
}

/// The one stat of a group that share a wording, with the others' trade ids
/// merged in where the group says so.
pub fn resolve_group(
    group: StatGroup,
    text: &str,
    kind: ModifierType,
    category: Option<&ItemCategory>,
    roll: Option<f64>,
) -> Option<Stat> {
    let StatGroup { resolve, mut stats } = group;
    if let StatGroupResolver::Select { test } = &resolve {
        let at = test
            .iter()
            .position(|t| t.as_deref().is_some_and(|t| category.is_some_and(|c| c.passes(t))))
            .or_else(|| test.iter().position(Option::is_none))?;
        return (at < stats.len()).then(|| stats.swap_remove(at));
    }

    let on_trade: Vec<usize> =
        (0..stats.len()).filter(|&i| stats[i].trade.ids.has(kind.as_str())).collect();
    if let [only] = on_trade[..] {
        return Some(stats.swap_remove(only));
    }

    let place = |kinds: &[String], kind: &str| {
        kinds.iter().position(|k| k == kind).filter(|&at| at < stats.len())
    };
    match resolve {
        StatGroupResolver::Select { .. } => None,
        StatGroupResolver::TrivialMerge => {
            let mut same =
                on_trade.into_iter().filter(|&i| text.is_empty() || stats[i].matcher(text).is_some());
            let mut merged = stats[same.next()?].clone();
            for i in same {
                merge_trade_ids(&mut merged, &stats[i], "");
            }
            Some(merged)
        }
        StatGroupResolver::PercentMerge { kind } => {
            let percent = place(&kind, "percent")?;
            if stats[percent].matcher(text).is_some_and(|m| m.value == Some(100.0)) {
                let value = stats[place(&kind, "value")?].clone();
                let flag = matches!(&value.matchers[..], [only] if !only.string.contains('#'));
                let mut stat = stats.swap_remove(percent);
                merge_trade_ids(&mut stat, &value, if flag { "{empty_if_100}" } else { "{div_by_100}" });
                return Some(stat);
            }
            stats.into_iter().find(|s| s.matcher(text).is_some())
        }
        StatGroupResolver::FlagMerge { kind } => {
            let roll = roll?;
            let flag = stats[place(&kind, "flag")?].clone();
            let mut value = stats[place(&kind, "value")?].clone();
            if flag.matchers.first()?.value == Some(roll) {
                merge_trade_ids(&mut value, &flag, "{empty}");
            }
            Some(value)
        }
    }
}

fn merge_trade_ids(into: &mut Stat, from: &Stat, prefix: &str) {
    for (kind, ids) in &from.trade.ids.0 {
        if let Some(id) = ids.first() {
            into.trade.ids.add(kind, format!("{prefix}{id}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marks(line: &str) -> (String, Vec<String>) {
        let (text, numbers) = take_numbers(line);
        (text, numbers.into_iter().map(|n| n.text).collect())
    }

    #[test]
    fn numbers_come_out_with_their_ranges() {
        let (text, numbers) = take_numbers("Adds 5(3-6) to +10.5(-12--9) Damage");
        assert_eq!(text, "Adds # to # Damage");
        assert_eq!(numbers[0].bounds, Some(Range { min: 3.0, max: 6.0 }));
        assert_eq!(numbers[1].bounds, Some(Range { min: -12.0, max: -9.0 }));
        assert!(numbers[1].decimal && !numbers[0].decimal);
        assert_eq!(marks("5-10 (x) 7)8 9)+3"), ("#-# (x) #)8 #)+#".into(), ["5", "10", "7", "9", "3"].map(String::from).into()));
        assert_eq!(marks("Level 3(One-Two) x"), ("Level #(One-Two) x".into(), vec!["3".into()]));
        assert_eq!(marks("3(4) 3(4 3(-)").0, "# #(# #(---)");
    }

    #[test]
    fn options_lose_their_list_range() {
        assert_eq!(without_option_range("in Medium Ring(Very Small-Massive)"), Some("in Medium Ring"));
        assert_eq!(without_option_range("Ring (A-B-C)"), Some("Ring"));
        for no in ["Ring (AB)", "Ring (-B)", "Ring (B-)", "Ring (1-2)", "Ring (A-B) x", "(A-B))"] {
            assert_eq!(without_option_range(no), None, "{no}");
        }
        assert_eq!(without_folds("Golems (...) is (...)(...)x"), "Golems isx");
    }
}
