//! What a listing's tooltip adds to the plain item: weapon lines, each mod's
//! tier and roll, and the numbers the trade filters search on.

use super::tip::{digits, mod_domain, mod_hash, mod_text, mods, on, prop_text, quality_prop, strip_links};
use crate::js;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::ops::Range;
use woke_core::GameData;
use woke_core::parser::modifiers::ModifierType;
use woke_core::parser::mods::incr_roll;
use woke_core::parser::stats::parse_stat;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    Label,
    Value,
    Aug,
    Fire,
    Cold,
    Lightning,
    Chaos,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PropPart {
    pub text: String,
    pub tone: Tone,
}

fn is_false(b: &bool) -> bool {
    !*b
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct ModPart {
    pub text: String,
    /// Drawn brighter than the words.
    #[serde(skip_serializing_if = "is_false")]
    pub number: bool,
    /// The possible range of the number before it.
    #[serde(skip_serializing_if = "is_false")]
    pub range: bool,
    /// The roll before a catalyst raised the number before it, drawn small.
    #[serde(skip_serializing_if = "is_false")]
    pub raw: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LineKind {
    #[default]
    #[serde(rename = "")]
    Plain,
    Crafted,
    Fractured,
    Enchant,
    Scourge,
    Vestigial,
    /// One a Foulborn copy has and the plain unique doesn't: only in a tooltip by name.
    Foulborn,
    /// By a Vaal Cultivation Orb (PoE 2).
    Cultivated,
    /// From the Well of Souls (PoE 2), and one not revealed there yet.
    Desecrated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Altar {
    Exarch,
    Eater,
}

/// An implicit's trade stat and roll range, to look its source up.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ImplicitKey {
    pub stat: String,
    pub low: f64,
    pub high: f64,
    pub altars: Vec<Altar>,
}

/// A league mechanic's or influence's mark.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ModSource {
    /// Under the app's public folder.
    pub icon: String,
    pub label: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct ModLine {
    pub parts: Vec<ModPart>,
    /// "P1", "S3", "R2" for a crafted mod.
    pub tags: Vec<String>,
    pub kind: LineKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eldritch: Option<ImplicitKey>,
    /// A corrupted item's implicit, to check against those corruption gives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corruption: Option<ImplicitKey>,
    /// A Vaal Orb gave it (PoE 2, where those are enchantments).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub vaal: bool,
    /// Shown on hover.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<ModSource>,
    /// Where the roll sits in its range, 0 to 100. None when it can't roll.
    pub quality: Option<f64>,
    /// The cluster jewel notable the line names, to look its place up.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notable: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ModGroup {
    pub heading: String,
    pub lines: Vec<ModLine>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FootStat {
    pub label: &'static str,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Detail {
    pub props: Vec<Vec<PropPart>>,
    pub requires: Vec<PropPart>,
    pub implicits: Vec<ModLine>,
    pub groups: Vec<ModGroup>,
    pub fractured: bool,
    pub synthesised: bool,
    pub foot: Vec<FootStat>,
    /// The foot's numbers are at 20% quality, what the filters search on. A corrupted PoE 2 item counts as it is.
    pub foot_note: &'static str,
}

fn tone(id: Option<&Value>) -> Tone {
    match id.and_then(Value::as_u64) {
        Some(1) => Tone::Aug,
        Some(4) => Tone::Fire,
        Some(5) => Tone::Cold,
        Some(6) => Tone::Lightning,
        Some(7) => Tone::Chaos,
        _ => Tone::Value,
    }
}
fn label(text: impl Into<String>) -> PropPart {
    PropPart { text: text.into(), tone: Tone::Label }
}
fn value(v: &Value) -> PropPart {
    PropPart { text: v.get(0).map(js::text).unwrap_or_default(), tone: tone(v.get(1)) }
}
fn prop_name(p: &Value) -> String {
    strip_links(p.get("name").and_then(Value::as_str).unwrap_or(""))
}
fn display_mode(p: &Value) -> Option<u64> {
    p.get("displayMode").and_then(Value::as_u64)
}

/// "{0}" or "%0" at the start: which value, and how long the mark is.
fn placeholder(text: &str) -> Option<(usize, usize)> {
    let braced = text.starts_with('{');
    let rest = text.strip_prefix(['{', '%'])?;
    let n = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    if n == 0 || (braced && !rest[n..].starts_with('}')) {
        return None;
    }
    Some((rest[..n].parse().ok()?, n + 1 + usize::from(braced)))
}

fn prop_line(p: &Value) -> Vec<PropPart> {
    let name = prop_name(p);
    let values = mods(p, "values");
    if values.is_empty() {
        return vec![label(name)];
    }
    let mut parts = vec![];
    if display_mode(p) == Some(3) {
        let (mut from, mut at) = (0, 0);
        while at < name.len() {
            let Some((n, len)) = placeholder(&name[at..]) else {
                at += name[at..].chars().next().map_or(1, char::len_utf8);
                continue;
            };
            if at > from {
                parts.push(label(&name[from..at]));
            }
            parts.push(values.get(n).map_or_else(|| label(&name[at..at + len]), value));
            at += len;
            from = at;
        }
        if from < name.len() {
            parts.push(label(&name[from..]));
        }
        return parts;
    }
    parts.push(label(format!("{name}: ")));
    for (i, v) in values.iter().enumerate() {
        if i > 0 {
            parts.push(label(", "));
        }
        parts.push(value(v));
    }
    parts
}

fn requires_line(item: &Value) -> Vec<PropPart> {
    let mut parts = vec![];
    for req in mods(item, "requirements") {
        let Some(v) = mods(req, "values").first() else { continue };
        parts.push(label(if parts.is_empty() { "Requires " } else { ", " }));
        let name = prop_name(req);
        if display_mode(req) == Some(1) {
            parts.extend([value(v), label(format!(" {name}"))]);
        } else {
            parts.extend([label(format!("{name} ")), value(v)]);
        }
    }
    parts
}

/// A number's range on the line. `signed`: from below zero to above it, so the
/// range keeps its signs and the number is read with its own.
#[derive(Clone, Copy, PartialEq)]
struct Span {
    low: f64,
    high: f64,
    signed: bool,
}

/// A catalyst's quality raises the mods it matches, so "+51(30-50)" at 20% is a
/// 42.5 roll, not a perfect one. The site sends no mod tags, so each catalyst's
/// is matched on the line's words.
struct Catalyst {
    kind: String,
    percent: f64,
}

fn catalyst_of(item: &Value) -> Option<Catalyst> {
    let prop = quality_prop(item)?;
    let kind = prop.get("name")?.as_str()?.strip_prefix("Quality (")?.strip_suffix(" Modifiers)")?.to_string();
    let percent = digits(&prop_text(prop)?);
    (percent > 0.0 && !kind.is_empty()).then_some(Catalyst { kind, percent })
}

/// The words stand in the text on their own; a trailing "?" is an optional "s".
fn has_word(text: &str, words: &[&str]) -> bool {
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    words.iter().any(|w| {
        let (stem, plural) = w.strip_suffix('?').map_or((*w, false), |s| (s, true));
        text.match_indices(stem).any(|(i, _)| {
            let rest = &text[i + stem.len()..];
            !text[..i].ends_with(is_word)
                && (!rest.starts_with(is_word) || (plural && rest.strip_prefix('s').is_some_and(|r| !r.starts_with(is_word))))
        })
    })
}

impl Catalyst {
    fn matches(&self, t: &str) -> bool {
        match self.kind.as_str() {
            "Attribute" => has_word(t, &["Strength", "Dexterity", "Intelligence", "Attributes"]) && !["Requirement ", "Requirements "].iter().any(|w| format!("{t} ").contains(w)),
            "Resistance" => has_word(t, &["Resistance?"]) && !t.contains("Penetrat") && !(t.starts_with("Minions") && has_word(t, &["Minions"])),
            "Life and Mana" => has_word(t, &["Life", "Mana"]) && !has_word(t, &["while Leeching"]),
            "Defence" => has_word(t, &["Armour", "Evasion", "Energy Shield"]),
            "Elemental Damage" => has_word(t, &["Fire Damage", "Cold Damage", "Lightning Damage", "Elemental Damage"]),
            "Physical and Chaos Damage" => has_word(t, &["Physical Damage", "Chaos Damage"]) && !has_word(t, &["taken"]),
            "Attack" => has_word(t, &["Attack?", "Accuracy"]) && !has_word(t, &["Block"]),
            "Caster" => has_word(t, &["Spell?", "Cast Speed"]) && !has_word(t, &["Block", "Suppress"]),
            "Speed" => has_word(t, &["Attack Speed", "Cast Speed", "Movement Speed"]),
            "Critical" => has_word(t, &["Critical Strike"]),
            _ => false,
        }
    }

    /// How much it raises this mod on the line, in percent. Prefix and suffix quality go by the mod's tier.
    fn boost(&self, text: &str, implicit: bool, m: &Value) -> f64 {
        let raised = match self.kind.as_str() {
            "Prefix" | "Suffix" => !implicit && tier(m).starts_with(&self.kind[..1]),
            _ => self.matches(text),
        };
        if raised { self.percent } else { 0.0 }
    }
}

fn tier(m: &Value) -> &str {
    m.get("tier").and_then(Value::as_str).unwrap_or("")
}

/// A magnitude as the game raises it: cut to whole numbers unless it has decimals.
fn raise(n: f64, percent: f64) -> f64 {
    if percent == 0.0 { n } else { js::sign(n) * incr_roll(n.abs(), percent, if n.fract() == 0.0 { 0 } else { 2 }) }
}

/// The lowest roll a catalyst raised to this number, if one in the range does.
fn unraise(value: f64, percent: f64, range: Span) -> Option<f64> {
    let factor = (100.0 + percent) / 100.0;
    let whole = range.low.fract() == 0.0 && range.high.fract() == 0.0;
    let raw = if whole { (value / factor - 1e-9).ceil() } else { js::fixed(value / factor, 2) };
    if whole && raise(raw, percent) != value {
        return None;
    }
    (raw >= range.low && raw <= range.high).then_some(raw)
}

fn number_of(v: Option<&Value>) -> Option<f64> {
    match v? {
        Value::Null => None,
        Value::String(s) => Some(js::number(s)),
        v => Some(v.as_f64().unwrap_or(f64::NAN)),
    }
}
fn ends(m: &Value, i: usize) -> [Option<f64>; 2] {
    let at = mods(m, "magnitudes").get(i);
    ["min", "max"].map(|k| number_of(at.and_then(|a| a.get(k))))
}

/// One span per number the line rolls. Two mods on one line add together. None if it can't be read.
fn line_spans(m: &Value, boost: impl Fn(&Value) -> f64) -> Option<Vec<Span>> {
    let parts = mods(m, "mods");
    let count = parts.iter().map(|m| mods(m, "magnitudes").len()).max().unwrap_or(0);
    let mut spans = vec![];
    for i in 0..count {
        // A roll on either side of zero, like "(-10-10) to maximum number of
        // Eaten Souls". Only ever on a single mod.
        if let [only] = parts
            && let [Some(lo), Some(hi)] = ends(only, i).map(|n| n.map(|n| raise(n, boost(only))))
            && lo < 0.0
            && hi > 0.0
        {
            spans.push(Span { low: js::fixed(lo, 2), high: js::fixed(hi, 2), signed: true });
            continue;
        }
        let (mut low, mut high) = (0.0, 0.0);
        for part in parts {
            // Each mod is raised on its own before they add up, as the game does.
            let [a, b] = ends(part, i).map(|n| raise(n.unwrap_or(0.0), boost(part)));
            if !a.is_finite() || !b.is_finite() || a * b < 0.0 {
                return None;
            }
            // A "reduced" stat is sent negative but shown as a positive number.
            low += a.abs().min(b.abs());
            high += a.abs().max(b.abs());
        }
        spans.push(Span { low: js::fixed(low, 2), high: js::fixed(high, 2), signed: false });
    }
    Some(spans)
}

/// A roll can pass its range, as with "increased Explicit Modifier magnitudes";
/// far from it, the site's values are in other units.
fn fits(value: f64, s: Span) -> bool {
    let low = if s.signed { s.low } else { s.low * 0.99 };
    value >= low - 0.05 && value <= s.high * 2.0 + 0.05
}

/// A number on the line: where it is, as written, and as the stat has it ("5% reduced" is below zero).
struct Found {
    at: Range<usize>,
    value: f64,
    signed: f64,
}

fn numbers(text: &str) -> Vec<Range<usize>> {
    let b = text.as_bytes();
    let run = |mut i: usize| {
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        i
    };
    let mut out = vec![];
    let mut i = 0;
    while i < b.len() {
        let mut end = run(i);
        if end == i {
            i += 1;
            continue;
        }
        if b.get(end) == Some(&b'.') && run(end + 1) > end + 1 {
            end = run(end + 1);
        }
        out.push(i..end);
        i = end;
    }
    out
}

fn found_in(text: &str) -> Vec<Found> {
    let lowered = has_word(text, &["reduced", "less"]);
    let read = |at: Range<usize>| {
        let value = js::number(&text[at.clone()]);
        Found { signed: if lowered || text[..at.start].ends_with('-') { -value } else { value }, value, at }
    };
    numbers(text).into_iter().map(read).collect()
}

/// For each span, the index of its number in the text, or None if they don't line up.
fn align(found: &[Found], spans: &[Span]) -> Option<Vec<usize>> {
    if found.len() == spans.len() {
        let all = spans.iter().zip(found).all(|(s, f)| fits(if s.signed { f.signed } else { f.value }, *s));
        return all.then(|| (0..spans.len()).collect());
    }
    // A roll past zero has no safe match among other numbers on the line.
    if spans.iter().any(|s| s.signed) {
        return None;
    }
    let mut out = vec![];
    let mut from = 0;
    for s in spans {
        let in_range = |f: &Found| f.value >= s.low * 0.99 - 0.05 && f.value <= s.high + 0.05;
        let at = from + found.get(from..)?.iter().position(in_range)?;
        // Two candidates: a fixed number could look like the roll, so show no roll.
        if spans.len() == 1 && found[at + 1..].iter().any(in_range) {
            return None;
        }
        out.push(at);
        from = at + 1;
    }
    Some(out)
}

fn text_parts(text: &str) -> Vec<ModPart> {
    let mut parts = vec![];
    let mut last = 0;
    let mut push = |t: &str, number| {
        if !t.is_empty() {
            parts.push(ModPart { text: t.into(), number, ..Default::default() });
        }
    };
    for at in numbers(text) {
        push(&text[last..at.start], false);
        push(&text[at.clone()], true);
        last = at.end;
    }
    push(&text[last..], false);
    parts
}

/// Whether a bigger number is the worse roll, as with "-20% to all Resistances".
fn bigger_is_worse(data: &GameData, m: &Value, text: &str, spans: &[Span]) -> bool {
    let better = parse_stat(data, text, false, ModifierType::Explicit, None).ok().flatten().map(|f| f.stat.better as i8);
    // Numbers past zero are placed by their real sign, so only the stat's direction counts.
    if spans.iter().any(|s| s.signed) {
        return better == Some(-1);
    }
    let negative = mods(m, "mods").iter().any(|m| ends(m, 0).into_iter().flatten().any(|n| n < 0.0));
    match better {
        Some(1) => negative,
        Some(-1) => !negative,
        // Neither way is better, or not in the data: only a written minus says.
        _ => negative && text.starts_with('-'),
    }
}

fn build_line(data: &GameData, m: &Value, kind: LineKind, catalyst: Option<&Catalyst>, implicit: bool) -> ModLine {
    let text = mod_text(m);
    let parts = mods(m, "mods");
    let mut line = ModLine {
        parts: text_parts(&text),
        kind,
        tags: parts.iter().map(tier).filter(|t| !t.is_empty()).map(String::from).collect(),
        ..Default::default()
    };
    let Some(shown) = line_spans(m, |_| 0.0).filter(|s| !s.is_empty()) else { return line };
    let found = found_in(&text);
    // The roll is read against the range a matching catalyst raised. When the
    // numbers don't fit that, the guess from the words was wrong: read it unraised.
    let raised = catalyst.and_then(|c| line_spans(m, |part| c.boost(&text, implicit, part)));
    let aligned = raised.and_then(|r| Some((align(&found, &r)?, r))).or_else(|| Some((align(&found, &shown)?, shown.clone())));
    let Some((aligned, spans)) = aligned else { return line };

    let worse = bigger_is_worse(data, m, &text, &spans);
    let mut out = vec![];
    let mut rolls = vec![];
    let mut last = 0;
    for ((at, span), range) in aligned.into_iter().zip(&spans).zip(&shown) {
        if range.low == range.high {
            continue;
        }
        let f = &found[at];
        out.extend(text_parts(&text[last..f.at.end]));
        last = f.at.end;
        let is_raised = span.low != range.low || span.high != range.high;
        if let Some(raw) = catalyst
            .filter(|_| is_raised && parts.len() == 1 && !span.signed)
            .and_then(|c| unraise(f.value, c.percent, *range))
        {
            out.push(ModPart { text: js::num(raw), raw: true, ..Default::default() });
        }
        let (low, high) = (js::num(range.low), js::num(range.high));
        let text = if range.signed { format!("({low} to {high})") } else { format!("({low}-{high})") };
        out.push(ModPart { text, range: true, ..Default::default() });
        let value = if span.signed { f.signed } else { f.value };
        let place = if span.high == span.low { 1.0 } else { ((value - span.low) / (span.high - span.low)).clamp(0.0, 1.0) };
        rolls.push(if worse { 1.0 - place } else { place });
    }
    if rolls.is_empty() {
        return line;
    }
    out.extend(text_parts(&text[last..]));
    line.parts = out;
    // Rounded down: 100 means a perfect roll and nothing less.
    line.quality = Some((rolls.iter().sum::<f64>() / rolls.len() as f64 * 100.0 + 1e-9).floor());
    line
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Affix {
    Prefix,
    Suffix,
    Crafted,
    None,
}

fn affix_of(tier: &str, kind: LineKind) -> Affix {
    match tier.as_bytes().first() {
        _ if kind == LineKind::Crafted => Affix::Crafted,
        Some(b'P') => Affix::Prefix,
        Some(b'S') => Affix::Suffix,
        _ => Affix::None,
    }
}

/// `Prefix "Hale" + "Fecund"`.
fn heading_of(m: &Value, kind: LineKind) -> String {
    let mut last = Affix::None;
    let mut pieces = vec![];
    for part in mods(m, "mods") {
        let Some(name) = part.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()) else { continue };
        let affix = affix_of(tier(part), kind);
        let word = match affix {
            _ if affix == last => "",
            Affix::Prefix => "Prefix ",
            Affix::Suffix => "Suffix ",
            Affix::Crafted => "Crafted ",
            Affix::None => "",
        };
        pieces.push(format!("{word}\"{name}\""));
        last = affix;
    }
    pieces.join(" + ")
}

/// An unrevealed veiled mod as the game shows it: "Veiled Prefix".
fn veiled(m: &Value) -> Value {
    if !m.is_object() {
        return m.clone();
    }
    let named = mods(m, "mods").first().map_or("", tier);
    // No tier came: the description says ("Suffix01").
    let suffix = if named.is_empty() { mod_text(m).starts_with("Suffix") } else { named.starts_with('S') };
    let mut out = m.clone();
    out["description"] = format!("Veiled {}", if suffix { "Suffix" } else { "Prefix" }).into();
    out["mods"] = serde_json::json!([{ "name": "Veiled" }]);
    out
}

/// PoE 2's: the trade site still calls it veiled, the game "Desecrated Suffix".
fn unrevealed(m: &Value) -> Value {
    let side = if mod_text(m).starts_with("Suffix") { "Suffix" } else { "Prefix" };
    serde_json::json!({ "description": format!("Desecrated {side}") })
}

/// The notable a cluster jewel's mod line names.
fn notable_of(text: &str) -> Option<&str> {
    js::trim(text).strip_prefix("1 Added Passive Skill is ").filter(|n| !n.is_empty() && *n != "a Jewel Socket")
}

fn build_groups(data: &GameData, item: &Value, catalyst: Option<&Catalyst>) -> Vec<ModGroup> {
    let of = |list: &str, kind| mods(item, list).iter().map(move |m| (m.clone(), kind)).collect::<Vec<_>>();
    let listed = mods(item, "explicitMods").iter().filter_map(|m| {
        let kind = match mod_domain(m) {
            "enchant" | "implicit" => return None,
            "fractured" => LineKind::Fractured,
            "crafted" => LineKind::Crafted,
            "foulborn" => LineKind::Foulborn,
            "desecrated" => LineKind::Desecrated,
            _ if data.is_poe2() && m.get("flags").is_some_and(|f| on(f, "mutated")) => LineKind::Cultivated,
            _ => LineKind::Plain,
        };
        Some((m.clone(), kind))
    });
    let entries = of("fracturedMods", LineKind::Fractured)
        .into_iter()
        .chain(of("utilityMods", LineKind::Plain))
        .chain(listed)
        .chain(of("craftedMods", LineKind::Crafted))
        .chain(of("scourgeMods", LineKind::Scourge))
        .chain(mods(item, "veiledMods").iter().map(|m| if data.is_poe2() { (unrevealed(m), LineKind::Desecrated) } else { (veiled(m), LineKind::Plain) }));
    let base = item.get("baseType").and_then(Value::as_str).unwrap_or("");
    let unique = item.get("rarity").and_then(Value::as_str) == Some("Unique") || item.get("frameType").and_then(Value::as_u64) == Some(3);
    let cluster = base.ends_with(" Cluster Jewel") && !unique;

    let mut groups: Vec<(Affix, ModGroup)> = vec![];
    for (m, kind) in entries {
        let text = mod_text(&m);
        if text.is_empty() {
            continue;
        }
        let mut line = build_line(data, &m, kind, catalyst, false);
        line.source = if data.is_poe2() { None } else { mod_source(&m) };
        line.label = line.source.as_ref().map(|s| s.label.clone());
        line.notable = notable_of(&text).filter(|_| cluster).map(String::from);
        let heading = heading_of(&m, kind);
        match groups.iter_mut().find(|g| g.1.heading == heading) {
            Some(g) => g.1.lines.push(line),
            None => {
                let affix = if heading.is_empty() { Affix::None } else { affix_of(mods(&m, "mods").first().map_or("", tier), kind) };
                groups.push((affix, ModGroup { heading, lines: vec![line] }));
            }
        }
    }
    // Stable, so a unique's mods stay in the game's order.
    groups.sort_by_key(|g| g.0 as u8);
    groups.into_iter().map(|g| g.1).collect()
}

/// A weapon's that no site gave numbers for: `"ownDps": [all, physical, elemental, chaos]`, at its own quality.
fn own_dps(item: &Value) -> Option<Vec<FootStat>> {
    let all = item.get("ownDps")?.as_array()?;
    let parts = ["DPS", "Phys", "Ele", "Chaos"].into_iter().zip(all).enumerate();
    Some(parts.filter_map(|(i, (label, v))| { let v = v.as_f64()?; (i == 0 || v != 0.).then(|| FootStat { label, value: js::to_fixed(v, 1) }) }).collect())
}

fn foot_stats(item: &Value) -> Vec<FootStat> {
    const STATS: [(&str, &str); 7] = [
        ("pDPS", "pdps"),
        ("eDPS", "edps"),
        ("DPS", "dps"),
        ("Armour", "ar"),
        ("Evasion", "ev"),
        ("Energy Shield", "es"),
        ("Ward", "ward"),
    ];
    let Some(x) = item.get("extended") else { return vec![] };
    let number = |key: &str| x.get(key).and_then(Value::as_f64);
    let mut out: Vec<FootStat> = STATS
        .iter()
        .filter_map(|(label, key)| Some(FootStat { label, value: js::num(js::round(js::truthy(number(key))?)) }))
        .collect();
    if let Some(p) = number("base_defence_percentile").filter(|_| !out.is_empty()) {
        out.push(FootStat { label: "Base", value: format!("{}%", js::num(p)) });
    }
    out
}

fn implicit_key(m: &Value) -> Option<ImplicitKey> {
    let hash = mod_hash(m)?;
    let stat = &hash[hash.rfind("stat_")? + "stat_".len()..];
    if stat.is_empty() || !stat.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let first = mods(m, "mods").first()?;
    mods(first, "magnitudes").first()?;
    let [a, b] = ends(first, 0).map(|n| n.unwrap_or(f64::NAN).abs());
    Some(ImplicitKey { stat: stat.into(), low: a.min(b), high: a.max(b), altars: vec![] })
}

fn implicit_line(data: &GameData, item: &Value, m: &Value, catalyst: Option<&Catalyst>) -> ModLine {
    let mut line = build_line(data, m, LineKind::Plain, catalyst, true);
    let altars: Vec<Altar> =
        [("searing", Altar::Exarch), ("tangled", Altar::Eater)].into_iter().filter(|(k, _)| on(item, k)).map(|(_, a)| a).collect();
    let key = implicit_key(m);
    if m.get("flags").is_some_and(|f| on(f, "vestigial")) {
        line.kind = LineKind::Vestigial;
        line.label = Some("Vestigial implicit".into());
    } else if let Some(key) = key.clone().filter(|_| !altars.is_empty()) {
        line.eldritch = Some(ImplicitKey { altars, ..key });
    } else if let Some(key) = key.filter(|_| on(item, "corrupted") && altars.is_empty()) {
        line.corruption = Some(key);
    } else if on(item, "synthesised") {
        line.label = Some("Synthesised implicit".into());
    }
    line
}

pub fn detail(data: &GameData, item: &Value) -> Detail {
    let catalyst = catalyst_of(item);
    let catalyst = catalyst.as_ref();
    let of = |domain: &'static str| mods(item, "explicitMods").iter().filter(move |m| mod_domain(m) == domain);
    // Rune and soul core lines first, then enchants: both pale blue, above the implicits.
    let runes = mods(item, "runeMods").iter().map(|m| (m, false));
    let vaaled = data.is_poe2() && on(item, "corrupted");
    let enchants = runes.chain(mods(item, "enchantMods").iter().chain(of("enchant")).map(|m| (m, vaaled && woke_core::parser::mods::vaal_enchant(&mod_text(m)))));
    let implicits = mods(item, "implicitMods").iter().chain(of("implicit"));
    let shown = |m: &&Value| !mod_text(m).is_empty();
    let own = own_dps(item);
    let as_is = own.is_some();
    let foot = own.unwrap_or_else(|| foot_stats(item));
    let quality = quality_prop(item).and_then(prop_text).map_or(0.0, |t| digits(&t));
    Detail {
        props: mods(item, "properties").iter().map(prop_line).collect(),
        requires: requires_line(item),
        implicits: enchants
            .filter(|(m, _)| shown(m))
            .map(|(m, vaal)| ModLine { vaal, ..build_line(data, m, LineKind::Enchant, catalyst, true) })
            .chain(implicits.filter(shown).map(|m| implicit_line(data, item, m, catalyst)))
            .collect(),
        groups: build_groups(data, item, catalyst),
        fractured: on(item, "fractured"),
        synthesised: on(item, "synthesised"),
        foot_note: if !as_is && !foot.is_empty() && !(quality >= 20.0) && !vaaled { "at 20% quality" } else { "" },
        foot,
    }
}

/// A mod from a league mechanic or an influence, by its name. PoE 1 only.
fn mod_source(m: &Value) -> Option<ModSource> {
    let name = mods(m, "mods").first()?.get("name")?.as_str().filter(|n| !n.is_empty())?;
    let source = |icon: &str, label: &str| Some(ModSource { icon: format!("/images/{icon}.png"), label: format!("{label} modifier") });
    // Only the start has to be a word's: "Matatl's".
    let starts_word = |w: &&str| name.match_indices(*w).any(|(i, _)| !name[..i].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_'));
    match name {
        "Subterranean" | "of the Underground" => return source("delve", "Delve"),
        "of the Essence" | "Essences" => return source("essence", "Essence"),
        "Veiled" | "Chosen" | "of the Order" => return source("veiled", "Veiled"),
        _ => {}
    }
    if ["Citaqualotl", "Guatelitzi", "Matatl", "Puhuarte", "Tacati", "Topotante", "Xopec"].iter().any(|w| starts_word(w)) {
        return source("incursion", "Incursion");
    }
    const BETRAYAL: [&str; 17] = [
        "Aisling", "Cameria", "Elreon", "Gravicius", "Guff", "Haku", "Hillock", "It That Fled", "Janus", "Jorgin", "Korell", "Leo", "Riker",
        "Rin", "Tora", "Vagan", "Vorici",
    ];
    if has_word(name, &BETRAYAL) {
        return source("veiled", "Veiled");
    }
    const INFLUENCE: [(&str, &str); 9] = [
        ("Shaper", "Shaper"),
        ("Shaping", "Shaper"),
        ("Elder", "Elder"),
        ("Crusade", "Crusader"),
        ("Redeem", "Redeemer"),
        ("Redemption", "Redeemer"),
        ("Hunt", "Hunter"),
        ("Warlord", "Warlord"),
        ("Conquest", "Warlord"),
    ];
    let (_, who) = INFLUENCE.iter().find(|(word, _)| name.contains(word))?;
    source(&format!("influence-{who}"), who)
}

/// The game data's implicit-sources.json: which rolls each altar's tiers give,
/// and those corruption gives, by trade stat.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct ImplicitTable {
    /// Lowest, highest, altar (1 the Eater), lowest and highest rank.
    eldritch: HashMap<String, Vec<(f64, f64, u8, usize, usize)>>,
    corrupted: HashMap<String, Vec<(f64, f64)>>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EldritchMark {
    pub source: Altar,
    /// 1 Lesser to 6 Perfect; 0 when it can't be told.
    pub rank: usize,
    pub label: String,
}

impl ImplicitTable {
    pub fn read(json: &str) -> Result<ImplicitTable, String> {
        serde_json::from_str(json).map_err(|e| e.to_string())
    }

    /// Whether corruption gives this implicit.
    pub fn is_corruption(&self, key: &ImplicitKey) -> bool {
        self.corrupted.get(&key.stat).is_some_and(|rows| rows.contains(&(key.low, key.high)))
    }

    pub fn eldritch_mark(&self, key: &ImplicitKey) -> Option<EldritchMark> {
        const TIERS: [&str; 6] = ["Lesser", "Greater", "Grand", "Exceptional", "Exquisite", "Perfect"];
        let altar = |n: u8| if n == 0 { Altar::Exarch } else { Altar::Eater };
        let name = |a| if a == Altar::Exarch { "Searing Exarch" } else { "Eater of Worlds" };
        let all = self.eldritch.get(&key.stat).map_or(&[][..], Vec::as_slice);
        let mut rows = all.iter().filter(|r| r.0 == key.low && r.1 == key.high && key.altars.contains(&altar(r.2)));
        if let (Some(r), None) = (rows.next(), rows.next()) {
            let tier = |n: usize| n.checked_sub(1).and_then(|i| TIERS.get(i)).copied().unwrap_or("");
            // Ranks that share a range can't be told apart.
            let tiers = if r.3 == r.4 { tier(r.3).into() } else { format!("{} or {}", tier(r.3), tier(r.4)) };
            let source = altar(r.2);
            return Some(EldritchMark { source, rank: r.3, label: format!("{tiers} {} implicit", name(source)) });
        }
        // A roll the data doesn't have: the altar still shows when the item has
        // one, or when the stat only ever comes from one.
        let source = match key.altars.as_slice() {
            [only] => *only,
            _ => {
                let first = all.first()?.2;
                all.iter().all(|r| r.2 == first).then(|| altar(first))?
            }
        };
        key.altars.contains(&source).then(|| EldritchMark { source, rank: 0, label: format!("{} implicit", name(source)) })
    }
}
