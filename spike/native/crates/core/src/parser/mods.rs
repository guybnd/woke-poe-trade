//! Mod headers of the advanced copy, "{ Prefix Modifier "Healthy" (Tier: 3) — Life }"
//! (TypeScript's advanced-mod-desc.ts).

use super::ParseError;
use super::modifiers::{ModifierMechanic, ModifierType};
use super::patterns;
use super::stats::{ParsedStat, Roll};
use crate::data::GameData;
use crate::js;
use serde::Serialize;

pub const SCOURGE_LINE: &str = " (scourge)";
pub const ENCHANT_LINE: &str = " (enchant)";
pub const IMPLICIT_LINE: &str = " (implicit)";

/// Headers the game never writes: a PoB or pasted item knows a mod is crafted
/// or fractured but not its side.
pub const SIDELESS_CRAFTED: &str = "{ Master Crafted Modifier }";
pub const SIDELESS_FRACTURED: &str = "{ Fractured Modifier }";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Generation {
    Prefix,
    Suffix,
}

/// Which altar an eldritch implicit came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Eldritch {
    Exarch,
    Eater,
}

/// A PoE 2 mod's making. It searches as the explicit it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ModOrigin {
    Desecrated,
    Crafted,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModifierInfo {
    #[serde(rename = "type")]
    pub kind: ModifierType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generation: Option<Generation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mechanic: Option<ModifierMechanic>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "js::ser_opt")]
    pub tier: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "js::ser_opt")]
    pub rank: Option<f64>,
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none", serialize_with = "js::ser_opt")]
    pub roll_incr: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eldritch: Option<Eldritch>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<ModOrigin>,
}

impl ModifierInfo {
    pub fn new(kind: ModifierType) -> ModifierInfo {
        ModifierInfo {
            kind,
            generation: None,
            mechanic: None,
            name: None,
            tier: None,
            rank: None,
            tags: Vec::new(),
            roll_incr: None,
            eldritch: None,
            origin: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ParsedModifier {
    pub info: ModifierInfo,
    pub stats: Vec<ParsedStat>,
}

impl ParsedModifier {
    pub fn new(kind: ModifierType, stats: Vec<ParsedStat>) -> ParsedModifier {
        ParsedModifier { info: ModifierInfo::new(kind), stats }
    }
}

pub fn is_mod_info_line(line: &str) -> bool {
    line.starts_with('{') && line.ends_with('}')
}

pub fn parse_mod_info_line(data: &GameData, line: &str) -> Result<ModifierInfo, ParseError> {
    let s = data.strings;
    // A lone "{" is a header too, with nothing in it.
    let inner = line.get(1..line.len().max(2) - 1).unwrap_or_default();
    let mut parts = inner.split('\u{2014}').map(js::trim);
    let mod_text = parts.next().unwrap_or_default();
    let (text2, text3) = (parts.next(), parts.next());

    let mut info = ModifierInfo::new(ModifierType::Explicit);
    let eater = s.eater_implicit.capture(mod_text);
    if let Some(rank) = eater.or_else(|| s.exarch_implicit.capture(mod_text)) {
        info.eldritch = Some(if eater.is_some() { Eldritch::Eater } else { Eldritch::Exarch });
        info.kind = ModifierType::Implicit;
        info.mechanic = Some(ModifierMechanic::Eldritch);
        let ranks = [
            s.eldritch_mod_r1,
            s.eldritch_mod_r2,
            s.eldritch_mod_r3,
            s.eldritch_mod_r4,
            s.eldritch_mod_r5,
            s.eldritch_mod_r6,
        ];
        info.rank = ranks.iter().position(|r| *r == rank).map(|i| (i + 1) as f64);
    } else {
        let found = data.modifier_line.captures(mod_text).ok_or(ParseError::Unreadable)?;
        let group = |name| found.name(name).map(|m| m.as_str());
        let kind = group("type").unwrap_or_default();

        if [s.implicit_modifier, s.corrupted_implicit, s.vestigial_implicit].contains(&kind) {
            info.kind = ModifierType::Implicit;
        } else if [s.fractured_prefix, s.fractured_suffix].contains(&kind) || is_header(SIDELESS_FRACTURED, kind) {
            info.kind = ModifierType::Fractured;
        } else if [s.crafted_prefix, s.crafted_suffix].contains(&kind) || is_header(SIDELESS_CRAFTED, kind) {
            info.kind = ModifierType::Crafted;
        } else if [s.rare_only_prefix, s.rare_only_suffix].contains(&kind) {
            info.mechanic = Some(ModifierMechanic::RareOnly);
        }
        // PoE 2 heads an anointment "{ Enhancement }" and a Vaal Orb outcome
        // "{ Corruption Enhancement }": both are enchantments to its trade site.
        if s.enchant_modifier.is_some_and(|enchant| kind == enchant || kind == s.corrupted_implicit) {
            info.kind = ModifierType::Enchant;
        }

        if [s.prefix_modifier, s.fractured_prefix, s.crafted_prefix, s.rare_only_prefix].contains(&kind) {
            info.generation = Some(Generation::Prefix);
        } else if [s.suffix_modifier, s.fractured_suffix, s.crafted_suffix, s.rare_only_suffix].contains(&kind) {
            info.generation = Some(Generation::Suffix);
        } else if kind == s.corrupted_implicit {
            info.mechanic = Some(ModifierMechanic::Corruption);
        } else if kind == s.foulborn_modifier {
            info.mechanic = Some(ModifierMechanic::Foulborn);
        } else if kind == s.vestigial_implicit {
            info.mechanic = Some(ModifierMechanic::Vestigial);
        } else if s.vaal_unique_modifier == Some(kind) {
            info.mechanic = Some(ModifierMechanic::Cultivated);
        }

        info.name = group("name").map(str::to_owned);
        info.tier = js::truthy(group("tier").map(js::number));
        info.rank = js::truthy(group("rank").map(js::number));
    }

    if info.mechanic.is_none()
        && let Some(name) = js::filled(info.name.as_deref())
    {
        info.mechanic = mechanic_from_mod_name(data, name);
    }

    let increased = |text| patterns::increased(text, data.is_poe2());
    let incr_text = text3.or(text2.filter(|t| increased(t).is_some()));
    let tags_text = text2.filter(|_| incr_text != text2);
    if let Some(tags) = js::filled(tags_text) {
        info.tags = tags.split(", ").map(str::to_owned).collect();
    }
    if let Some(text) = js::filled(incr_text) {
        info.roll_incr = Some(js::number(increased(text).ok_or(ParseError::Unreadable)?));
    }
    Ok(info)
}

/// Whether an enchantment on a corrupted PoE 2 item is the Vaal Orb's: an anointment
/// and a waystone's delirium are the others.
pub fn vaal_enchant(line: &str) -> bool { !line.starts_with("Allocates ") && !line.ends_with("% Delirious") }

/// Whether a header's inside is this kind.
fn is_header(header: &str, kind: &str) -> bool {
    header[2..header.len() - 2] == *kind
}

/// The mods of a section: each header with its lines. Nothing when the section
/// starts with something else.
pub fn group_lines_by_mod(lines: &[String]) -> Vec<(&str, &[String])> {
    if !lines.first().is_some_and(|l| is_mod_info_line(l)) {
        return Vec::new();
    }
    let heads: Vec<usize> = (0..lines.len()).filter(|&i| is_mod_info_line(&lines[i])).collect();
    heads
        .iter()
        .enumerate()
        .map(|(n, &at)| {
            let end = heads.get(n + 1).copied().unwrap_or(lines.len());
            (lines[at].as_str(), &lines[at + 1..end])
        })
        .collect()
}

/// The kind a section's lines are marked with, and the lines without the mark.
pub fn parse_mod_type(lines: &[String]) -> Result<(ModifierType, Vec<String>), ParseError> {
    let marks = [
        (SCOURGE_LINE, ModifierType::Scourge),
        (ENCHANT_LINE, ModifierType::Enchant),
        (IMPLICIT_LINE, ModifierType::Implicit),
    ];
    let (mark, kind) = marks
        .into_iter()
        .find(|(mark, _)| lines.iter().any(|l| l.ends_with(mark)))
        .ok_or(ParseError::Unreadable)?;
    Ok((kind, lines.iter().map(|l| l.strip_suffix(mark).unwrap_or(l).to_owned()).collect()))
}

/// A stat with the item's "20% Increased" on its roll; `None` when there's nothing to raise.
pub fn apply_incr(info: &ModifierInfo, parsed: &ParsedStat) -> Option<ParsedStat> {
    let incr = js::truthy(info.roll_incr)?;
    let roll = parsed.roll.as_ref().filter(|r| !r.unscalable)?;
    // Stat values are whole numbers inside the game; two decimals is the most common formatter.
    let decimals = if roll.dp.is_on() { 2 } else { 0 };
    let raise = |x| incr_roll(x, incr, decimals);
    Some(ParsedStat {
        stat: parsed.stat.clone(),
        translation: parsed.translation.clone(),
        roll: Some(Roll {
            unscalable: roll.unscalable,
            generation: None,
            dp: roll.dp,
            value: raise(roll.value),
            min: raise(roll.min),
            max: raise(roll.max),
            pair: None,
            ranges: None,
        }),
    })
}

pub fn incr_roll(value: f64, percent: f64, decimals: i32) -> f64 {
    let raised = value + (value * percent / 100.0);
    let rounding = 10f64.powi(decimals);
    ((raised + f64::EPSILON) * rounding).trunc() / rounding
}

fn mechanic_from_mod_name(data: &GameData, name: &str) -> Option<ModifierMechanic> {
    let s = data.strings;
    [
        (s.shaper_mods, ModifierMechanic::Shaper),
        (s.elder_mods, ModifierMechanic::Elder),
        (s.hunter_mods, ModifierMechanic::Hunter),
        (s.warlord_mods, ModifierMechanic::Warlord),
        (s.redeemer_mods, ModifierMechanic::Redeemer),
        (s.crusader_mods, ModifierMechanic::Crusader),
        (s.delve_mods, ModifierMechanic::Delve),
        (s.veiled_mods, ModifierMechanic::Unveiled),
        (s.incursion_mods, ModifierMechanic::Incursion),
        (s.essence_mods, ModifierMechanic::Essence),
        (s.infamous_mods, ModifierMechanic::Infamous),
    ]
    .into_iter()
    .find(|(names, _)| names.contains(&name))
    .map(|(_, mechanic)| mechanic)
}
