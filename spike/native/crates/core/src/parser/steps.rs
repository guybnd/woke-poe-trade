//! The reader's steps, in PoE 1's order (TypeScript's Parser.ts). Where the
//! TypeScript throws, these give `ParseError::Unreadable`, as its caller does.

use super::item::*;
use super::meta::ItemCategory;
use super::modifiers::{ModifierMechanic, ModifierType, sum_stats_by_mod_type};
use super::mods::*;
use super::stats::{ParsedStat, Roll, RollGeneration, lines_to_stats, parse_stat, roll_or_minmax_avg};
use super::{ParseError, Step, Took, patterns, q20};
use crate::data::{BaseType, Decimals, GameData, MercenaryBuild, Namespace, StatBetter, StatMatcher};
use crate::js::{self, filled, number, parse_float, parse_int, truthy};
use std::sync::Arc;
use woke_base::text::utf16;

type Taken = Result<Took, ParseError>;
type Done = Result<(), ParseError>;

pub(super) const POE1: &[Step] = &[
    Step::Section(unidentified),
    Step::Item(superior),
    Step::Item(foulborn),
    Step::Item(fated),
    Step::Item(vestigial),
    Step::Section(synthesised),
    Step::Section(category_by_help_text),
    Step::Item(map_tier),
    Step::Item(normalize_name),
    Step::Item(find_in_database),
    // -----------
    Step::Section(item_level),
    Step::Section(talisman_tier),
    Step::Section(viscera),
    Step::Section(viscera_help),
    Step::Section(gem),
    Step::Section(vaal_gem),
    Step::Section(armour),
    Step::Section(weapon),
    Step::Section(accessory),
    Step::Section(flask),
    Step::Section(tincture),
    Step::Section(stack_size),
    Step::Section(stored_experience),
    Step::Section(corrupted),
    Step::Section(imbued_gem),
    Step::Section(foil),
    Step::Section(influence),
    Step::Section(map),
    Step::Section(sockets),
    Step::Section(heist_contract),
    Step::Section(heist_blueprint),
    Step::Section(chart),
    Step::Section(area_level),
    Step::Section(atzoatl_rooms),
    Step::Section(mirrored_tablet),
    Step::Section(filled_coffin),
    Step::Section(mirrored),
    Step::Section(split),
    Step::Section(sentinel_charge),
    Step::Section(scrying_orb),
    Step::Section(mercenary),
    Step::Section(logbook_area),
    Step::Section(logbook_area),
    Step::Section(logbook_area),
    Step::Section(mercenary_gems),
    Step::Section(mercenary_gems),
    Step::Section(mercenary_gems),
    Step::Section(mercenary_gems),
    Step::Section(mercenary_gems),
    Step::Section(mercenary_gems),
    Step::Section(requirements),
    Step::Section(modifiers), // enchant
    Step::Section(modifiers), // scourge
    Step::Section(modifiers), // implicit
    Step::Section(modifiers), // explicit
    Step::Item(mark_corrupted_by_implicit),
    Step::Item(augment_modifiers),
    Step::Item(sum_modifiers),
    Step::Item(fractured),
    Step::Item(pick_correct_variant),
    Step::Item(disenchant_dust),
    Step::Item(base_percentile),
];

const AUGMENTED: &str = " (augmented)";

/// `Parsed` when the section had something of the step's.
pub(super) fn took(any: bool) -> Took {
    if any { Took::Parsed } else { Took::Skipped }
}

/// PoE 2 writes thousands with a comma ("414-1,043").
fn parse_num(text: &str) -> f64 {
    if text.contains(',') { parse_int(&text.replace(',', "")) } else { parse_int(text) }
}

/// What the first line with this prefix has after it.
fn after<'a>(section: &'a [String], prefix: &str) -> Option<&'a str> {
    section.iter().find_map(|l| l.strip_prefix(prefix))
}

// ------------------------------------------------------------------ the name

pub(super) fn parse_name_plate(data: &GameData, section: &[String]) -> Result<ParsedItem, ParseError> {
    let s = data.strings;
    let mut lines = section.iter().map(String::as_str).peekable();
    // Copies from poe.ninja, trade sites and older tools start at the rarity line.
    if !lines.peek().is_some_and(|l| l.starts_with(s.rarity))
        && !lines.next().is_some_and(|l| l.starts_with(s.item_class))
    {
        return Err(ParseError::Unreadable);
    }
    let rarity = lines.next_if(|l| l.starts_with(s.rarity)).map(|l| &l[s.rarity.len()..]);
    let name = without_markup(lines.next().ok_or(ParseError::Unreadable)?);
    let base_type = lines.next().map(without_markup);

    let mut item = ParsedItem { name, base_type, ..ParsedItem::default() };
    if let Some(rarity) = rarity {
        if rarity == s.rarity_currency {
            item.category = Some(ItemCategory::Currency);
        } else if rarity == s.rarity_divcard {
            item.category = Some(ItemCategory::DivinationCard);
        } else if rarity == s.rarity_gem {
            item.category = Some(ItemCategory::Gem);
        } else if rarity == s.rarity_normal || rarity == s.rarity_quest {
            item.rarity = Some(ItemRarity::Normal);
        } else if rarity == s.rarity_magic {
            item.rarity = Some(ItemRarity::Magic);
        } else if rarity == s.rarity_rare {
            item.rarity = Some(ItemRarity::Rare);
        } else if rarity == s.rarity_unique {
            item.rarity = Some(ItemRarity::Unique);
        }
    }
    Ok(item)
}

/// Takes out the game's markup: `<<set:..>>` goes, `<if:..>{text}` leaves its
/// text, `<elif:..>{..}` and `<else>{..}` go.
/// https://gist.github.com/SnosMe/151549b532df8ea08025a76ae2920ca4
fn without_markup(text: &str) -> String {
    if !text.contains('<') {
        return text.to_owned();
    }
    let replace = |text: &str, read: &dyn Fn(&str) -> Option<(String, usize)>| {
        let (mut out, mut rest) = (String::new(), text);
        while let Some(at) = rest.find('<') {
            out.push_str(&rest[..at]);
            rest = &rest[at..];
            let (with, len) = read(rest).unwrap_or_else(|| ("<".into(), 1));
            out.push_str(&with);
            rest = &rest[len..];
        }
        out + rest
    };
    // The end of a mark that has at least one character before it.
    let end = |text: &str, from: usize, mark: &str| {
        let first = text[from..].chars().next()?.len_utf8();
        text[from + first..].find(mark).map(|at| from + first + at)
    };
    let text = replace(text, &|t| {
        t.starts_with("<<set:").then(|| end(t, 6, ">>")).flatten().map(|at| (String::new(), at + 2))
    });
    replace(&text, &|t| {
        let condition = if t.starts_with("<else>{") {
            5
        } else {
            let from = ["<if:", "<elif:"].into_iter().find(|m| t.starts_with(m))?.len();
            end(t, from, ">{")?
        };
        let body = condition + 2;
        let close = end(t, body, "}")?;
        let kept = if t.starts_with("<if:") { &t[body..close] } else { "" };
        Some((kept.to_owned(), close + 1))
    })
}

pub(super) fn unidentified(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    let Some(rest) = section[0].strip_prefix(data.strings.unidentified) else { return Ok(Took::Skipped) };
    if !rest.is_empty() {
        // 3.30 puts the drop tier on unidentified gear: "Unidentified (Tier 2)".
        let Some(inner) = rest.strip_prefix(" (").and_then(|r| r.strip_suffix(')')) else {
            return Ok(Took::Skipped);
        };
        let tier = inner.trim_start_matches(|c: char| !c.is_ascii_digit());
        if tier.is_empty() || !tier.bytes().all(|b| b.is_ascii_digit()) {
            return Ok(Took::Skipped);
        }
        item.unidentified_tier = Some(number(tier));
    }
    item.is_unidentified = true;
    Ok(Took::Parsed)
}

pub(super) fn superior(data: &GameData, item: &mut ParsedItem) -> Done {
    let named_by_base = match item.rarity {
        Some(ItemRarity::Normal) => true,
        Some(_) => item.is_unidentified,
        None => false,
    };
    if named_by_base && let Some(name) = data.strings.item_superior.capture(&item.name) {
        item.name = name.to_owned();
    }
    Ok(())
}

fn foulborn(data: &GameData, item: &mut ParsedItem) -> Done {
    if item.rarity == Some(ItemRarity::Unique)
        && !item.is_unidentified
        && let Some(name) = data.strings.foulborn_name.capture(&item.name)
    {
        item.name = name.to_owned();
        item.is_foulborn = true;
    }
    Ok(())
}

/// 3.30 marks some dropped gear Fated: an unidentified one's only name line is
/// "Fated Lathi", an identified one's base line is. No base starts with "Fated".
fn fated(_: &GameData, item: &mut ParsedItem) -> Done {
    if item.rarity == Some(ItemRarity::Unique) {
        return Ok(());
    }
    let line = match &mut item.base_type {
        Some(base) if !base.is_empty() => base,
        _ => &mut item.name,
    };
    if let Some(rest) = line.strip_prefix("Fated ").filter(|r| !r.is_empty()) {
        *line = rest.to_owned();
        item.is_fated = true;
    }
    Ok(())
}

fn vestigial(data: &GameData, item: &mut ParsedItem) -> Done {
    if item.rarity == Some(ItemRarity::Unique)
        && let Some(base) = filled(item.base_type.as_deref())
        && let Some(base) = data.strings.vestigial_name.capture(base)
    {
        item.base_type = Some(base.to_owned());
        item.is_vestigial = true;
    }
    Ok(())
}

pub(super) fn synthesised(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if section.len() != 1 || section[0] != data.strings.section_synthesised {
        return Ok(Took::Skipped);
    }
    item.is_synthesised = true;
    let line = match &mut item.base_type {
        Some(base) if !base.is_empty() => base,
        _ => &mut item.name,
    };
    *line = data.strings.item_synthesised.capture(line).ok_or(ParseError::Unreadable)?.to_owned();
    Ok(Took::Parsed)
}

pub(super) fn category_by_help_text(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    let s = data.strings;
    item.category = Some(if section[0] == s.beast_help {
        ItemCategory::CapturedBeast
    } else if section[0] == s.metamorph_help {
        ItemCategory::MetamorphSample
    } else if section[0] == s.voidstone_help {
        ItemCategory::Voidstone
    } else {
        return Ok(Took::Skipped);
    });
    Ok(Took::Parsed)
}

fn map_tier(_: &GameData, item: &mut ParsedItem) -> Done {
    let line = match &mut item.base_type {
        Some(base) if !base.is_empty() => base,
        _ => &mut item.name,
    };
    if let Some((mark, tier)) = patterns::map_tier(line) {
        item.map_tier = Some(number(tier));
        *line = line.replacen(mark, "", 1);
    }
    Ok(())
}

pub(super) fn normalize_name(data: &GameData, item: &mut ParsedItem) -> Done {
    // A Viscera's slot line, should a copy ever put it under the name.
    if let Some(slot) = item.base_type.as_deref().and_then(VisceraSlot::read) {
        item.viscera_slot = Some(slot);
        item.base_type = None;
    }
    if item.rarity == Some(ItemRarity::Magic)
        && let Some(base) = magic_base_type(data, &item.name)
    {
        item.name = base;
    }
    if item.is_category(&ItemCategory::MetamorphSample) {
        let s = data.strings;
        let organs = [
            (s.metamorph_brain, "Metamorph Brain"),
            (s.metamorph_eye, "Metamorph Eye"),
            (s.metamorph_lung, "Metamorph Lung"),
            (s.metamorph_heart, "Metamorph Heart"),
            (s.metamorph_liver, "Metamorph Liver"),
        ];
        if let Some((_, name)) = organs.iter().find(|(organ, _)| organ.test(&item.name)) {
            item.name = (*name).to_owned();
        }
    }
    Ok(())
}

/// The base in a magic item's name: the longest run of its words that is a
/// craftable base (TypeScript's magic-name.ts).
pub fn magic_base_type(data: &GameData, name: &str) -> Option<String> {
    // Where each word starts and ends. A name of one word is tried by letters.
    let words: Vec<(usize, usize)> = if name.contains(' ') {
        name.split(' ')
            .scan(0, |at, word| {
                let start = *at;
                *at += word.len() + 1;
                Some((start, start + word.len()))
            })
            .collect()
    } else {
        name.char_indices().map(|(at, c)| (at, at + c.len_utf8())).collect()
    };
    let mut best: Option<(&str, usize)> = None;
    for (i, &(start, _)) in words.iter().enumerate() {
        for &(_, end) in &words[i..] {
            let run = &name[start..end];
            let len = utf16(run);
            if best.is_none_or(|(_, longest)| len > longest)
                && data
                    .items_by_name(Namespace::Item, run)
                    .is_some_and(|found| found.first().is_some_and(|b| b.craftable.is_some()))
            {
                best = Some((run, len));
            }
        }
    }
    best.map(|(run, _)| run.to_owned())
}

pub(super) fn find_in_database(data: &GameData, item: &mut ParsedItem) -> Done {
    use Namespace as Ns;
    let found = match &item.category {
        Some(ItemCategory::DivinationCard) => data.items_by_name(Ns::DivinationCard, &item.name),
        Some(ItemCategory::CapturedBeast) => data.items_by_name(Ns::CapturedBeast, item.base_or_name()),
        Some(ItemCategory::Gem) => data.items_by_name(Ns::Gem, &item.name),
        Some(ItemCategory::MetamorphSample) => data.items_by_name(Ns::Item, &item.name),
        Some(ItemCategory::Voidstone) => data.items_by_ref(Ns::Item, "Charged Compass"),
        _ if item.rarity == Some(ItemRarity::Unique) && !item.is_unidentified => {
            data.items_by_name(Ns::Unique, &item.name)
        }
        _ => data.items_by_name(Ns::Item, item.base_or_name()).filter(|f| !f.is_empty()).or_else(|| {
            let no_base = filled(item.base_type.as_deref()).is_none();
            no_base.then(|| viscera_by_tier(data, &item.name)).flatten()
        }),
    };
    let mut found = found.filter(|f| !f.is_empty()).ok_or(ParseError::Unknown)?;
    if found[0].unique.is_some() {
        let base = item.base_type.as_deref().and_then(|base| data.items_by_name(Ns::Item, base));
        let base = base.as_ref().and_then(|b| b.first()).ok_or(ParseError::Unknown)?;
        found.retain(|f| f.unique.as_ref().is_some_and(|u| u.base == base.ref_name));
    }
    // The first for now; the right one is picked at the end. (A unique on a
    // base it doesn't have is unreadable, not unknown, in today's app too.)
    item.info = found.first().ok_or(ParseError::Unreadable)?.clone();
    item.info_variants = found;
    if item.category.is_none() {
        if let Some(craftable) = &item.info.craftable {
            item.category = Some(craftable.category.clone());
        } else if let Some(unique) = &item.info.unique {
            let bases = data.items_by_ref(Ns::Item, &unique.base).unwrap_or_default();
            let craftable = bases.first().and_then(|b| b.craftable.as_ref());
            item.category = Some(craftable.ok_or(ParseError::Unreadable)?.category.clone());
        }
    }
    // A Viscera's copy has no Rarity line; the game treats it as a Normal item.
    if item.is_category(&ItemCategory::Viscera) && item.rarity.is_none() {
        item.rarity = Some(ItemRarity::Normal);
    }
    Ok(())
}

/// 3.30 Viscera come in tiers the trade site doesn't list: "Greater Skeletal
/// Warrior's Leg" is the trade base "Skeletal Warrior's Leg".
fn viscera_by_tier(data: &GameData, name: &str) -> Option<Vec<Arc<BaseType>>> {
    name.match_indices(' ').find_map(|(at, _)| {
        let found = data.items_by_name(Namespace::Item, &name[at + 1..])?;
        let category = &found.first()?.craftable.as_ref()?.category;
        (*category == ItemCategory::Viscera).then_some(found)
    })
}

// ------------------------------------------------------------------ sections

pub(super) fn item_level(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    let coffin = item.info.ref_name == "Filled Coffin";
    let prefix = if coffin { data.strings.corpse_level } else { data.strings.item_level };
    let Some(level) = after(section, prefix) else { return Ok(Took::Skipped) };
    item.item_level = Some(number(level));
    Ok(Took::Parsed)
}

/// `^(?:Requires: )?Level:? (\d+)`
fn required_level(line: &str) -> Option<f64> {
    let line = line.strip_prefix("Requires: ").unwrap_or(line).strip_prefix("Level")?;
    let line = line.strip_prefix(':').unwrap_or(line).strip_prefix(' ')?;
    line.starts_with(|c: char| c.is_ascii_digit()).then(|| parse_int(line))
}

/// PoE 1: "Requirements:" then "Level: 68". PoE 2 and newer PoE 1 copies: one
/// line, "Requires: Level 65, 121 (unmet) Str".
pub(super) fn requirements(_: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    let lines = if section[0] == "Requirements:" {
        &section[1..]
    } else if section.len() == 1 && section[0].starts_with("Requires: ") {
        section
    } else {
        return Ok(Took::Skipped);
    };
    if let Some(level) = lines.iter().rev().find_map(|l| required_level(l)) {
        item.required_level = Some(level);
    }
    Ok(Took::Parsed)
}

pub(super) fn talisman_tier(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    let Some(tier) = section[0].strip_prefix(data.strings.talisman_tier) else { return Ok(Took::Skipped) };
    item.talisman_tier = Some(number(tier));
    Ok(Took::Parsed)
}

pub(super) fn viscera(_: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if !item.is_category(&ItemCategory::Viscera) {
        return Ok(Took::NotForItem);
    }
    if section.len() == 1
        && let Some(slot) = VisceraSlot::read(&section[0])
    {
        item.viscera_slot = Some(slot);
        return Ok(Took::Parsed);
    }
    Ok(Took::Skipped)
}

pub(super) fn viscera_help(_: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if !item.is_category(&ItemCategory::Viscera) {
        return Ok(Took::NotForItem);
    }
    Ok(took(section[0].starts_with("Take this to the Wickerman")))
}

pub(super) fn gem(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if !item.is_category(&ItemCategory::Gem) {
        return Ok(Took::NotForItem);
    }
    let Some(level) = section.get(1).and_then(|l| l.strip_prefix(data.strings.gem_level)) else {
        return Ok(Took::Skipped);
    };
    // "Level: 20 (Max)"
    item.gem_level = Some(parse_int(level));
    quality(data, section, item);
    Ok(Took::Parsed)
}

pub(super) fn vaal_gem(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if !item.is_category(&ItemCategory::Gem) {
        return Ok(Took::NotForItem);
    }
    if section.len() == 1
        && let Some(found) = data.items_by_name(Namespace::Gem, &section[0])
    {
        item.vaal_gem = found.first().cloned();
        return Ok(Took::Parsed);
    }
    Ok(Took::Skipped)
}

pub(super) fn imbued_gem(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if !item.is_category(&ItemCategory::Gem) {
        return Ok(Took::NotForItem);
    }
    if section.len() == 1
        && let Some((stat, translation)) = data.stat_by_match(&section[0])
    {
        push_mod(item, ModifierType::Imbued, ParsedStat { stat, translation, roll: None });
        item.imbued_gem = true;
        return Ok(Took::Parsed);
    }
    Ok(Took::Skipped)
}

fn push_mod(item: &mut ParsedItem, kind: ModifierType, stat: ParsedStat) {
    item.new_mods.push(Arc::new(ParsedModifier::new(kind, vec![stat])));
}

fn push_unknown(item: &mut ParsedItem, text: impl Into<String>, kind: ModifierType) {
    item.unknown_modifiers.push(UnknownModifier { text: text.into(), kind, mechanic: None });
}

/// "Quality: +20% (augmented)"
pub(super) fn quality(data: &GameData, section: &[String], item: &mut ParsedItem) -> bool {
    let found = after(section, data.strings.quality);
    if let Some(quality) = found {
        item.quality = Some(parse_int(quality));
    }
    found.is_some()
}

fn memory_strands(data: &GameData, section: &[String], item: &mut ParsedItem) -> bool {
    let found = after(section, data.strings.memory_strands);
    if let Some(strands) = found {
        item.memory_strands = Some(parse_int(strands));
    }
    found.is_some()
}

pub(super) fn armour(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    let s = data.strings;
    let mut any = false;
    for line in section {
        let value = |prefix: &str| line.strip_prefix(prefix).map(parse_num);
        if let Some(v) = value(s.armour) {
            item.armour_ar = Some(v);
        } else if let Some(v) = value(s.evasion) {
            item.armour_ev = Some(v);
        } else if let Some(v) = value(s.energy_shield) {
            item.armour_es = Some(v);
        } else if let Some(v) = value(s.tag_ward).or_else(|| s.runic_ward.and_then(value)) {
            item.armour_ward = Some(v);
        } else if let Some(v) = value(s.block_chance) {
            item.armour_block = Some(v);
        } else {
            continue;
        }
        any = true;
    }
    if any {
        quality(data, section, item);
        memory_strands(data, section, item);
    }
    Ok(took(any))
}

/// "47-92 (fire)": the average.
fn damage(text: &str) -> f64 {
    let ends: Vec<f64> = text.split('-').map(parse_num).collect();
    roll_or_minmax_avg(ends.into_iter())
}

pub(super) fn weapon(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    let s = data.strings;
    let mut any = false;
    for line in section {
        let line = line.as_str();
        if let Some(crit) = line.strip_prefix(s.crit_chance) {
            item.weapon_crit = Some(parse_float(crit));
        } else if let Some(speed) = line.strip_prefix(s.attack_speed) {
            item.weapon_as = Some(parse_float(speed));
        } else if let Some(physical) = line.strip_prefix(s.physical_damage) {
            item.weapon_physical = Some(damage(physical));
        } else if let Some(elements) = line.strip_prefix(s.elemental_damage) {
            item.weapon_elemental = Some(elements.split(", ").map(damage).fold(0.0, |a, b| a + b));
        // PoE 2 writes one line per element; they add up the same.
        } else if let Some(element) = [s.fire_damage, s.cold_damage, s.lightning_damage]
            .into_iter()
            .flatten()
            .find_map(|prefix| line.strip_prefix(prefix))
        {
            item.weapon_elemental = Some(item.weapon_elemental.unwrap_or(0.0) + damage(element));
        } else {
            continue;
        }
        any = true;
    }
    if any {
        quality(data, section, item);
        memory_strands(data, section, item);
    }
    Ok(took(any))
}

pub(super) fn accessory(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if !item.category.as_ref().is_some_and(|c| c.is_jewellery() || *c == ItemCategory::Quiver) {
        return Ok(Took::NotForItem);
    }
    let mut any = false;
    for line in section {
        let Some(line) = line.strip_suffix(AUGMENTED) else { continue };
        let found = parse_stat(data, line, true, ModifierType::Pseudo, None)?;
        if let Some(found) = found.filter(|f| f.stat.jewellery_quality.is_some()) {
            item.quality = Some(found.roll.as_ref().ok_or(ParseError::Unreadable)?.value);
            push_mod(item, ModifierType::Pseudo, found);
            any = true;
        }
    }
    any |= memory_strands(data, section, item);
    Ok(took(any))
}

pub(super) fn flask(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if !item.is_category(&ItemCategory::Flask) {
        return Ok(Took::NotForItem);
    }
    charges(data, section, item)
}

/// Takes the section of a flask's or charm's own effect, so none of it reads as a mod.
pub(super) fn charges(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    let any = section.iter().any(|l| patterns::flask_charges(l));
    if any {
        quality(data, section, item);
    }
    Ok(took(any))
}

pub(super) fn tincture(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if !item.is_category(&ItemCategory::Tincture) {
        return Ok(Took::NotForItem);
    }
    Ok(took(quality(data, section, item)))
}

pub(super) fn stack_size(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if item.rarity != Some(ItemRarity::Normal)
        && !item.is_category(&ItemCategory::Currency)
        && !item.is_category(&ItemCategory::DivinationCard)
    {
        return Ok(Took::NotForItem);
    }
    let Some(size) = section[0].strip_prefix(data.strings.stack_size) else { return Ok(Took::Skipped) };
    // Portal Scroll "Stack Size: 2[localized separator]448/40"
    let size: String = size.chars().filter(|c| c.is_ascii_digit() || *c == '/').collect();
    let mut numbers = size.split('/').map(number);
    item.stack_size = Some(StackSize { value: numbers.next().unwrap_or(0.0), max: numbers.next() });
    experience(data, section, item);
    Ok(Took::Parsed)
}

/// Facetor's Lens: "Stored Experience: 500000000". Digits only, in case the
/// game adds a thousands separator.
fn experience(data: &GameData, section: &[String], item: &mut ParsedItem) -> bool {
    let Some(text) = after(section, data.strings.stored_experience) else {
        return false;
    };
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    if digits.is_empty() {
        return false;
    }
    item.stored_experience = Some(number(&digits));
    true
}

pub(super) fn stored_experience(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if !item.is_category(&ItemCategory::Currency) {
        return Ok(Took::NotForItem);
    }
    Ok(took(experience(data, section, item)))
}

pub(super) fn corrupted(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    let s = data.strings;
    let line = section[0].as_str();
    // A double-corrupted item's line has one capitalised word before "Corrupted".
    // A mod such as "... while Corrupted" stays a mod.
    let word_before = || {
        let mut word = line.strip_suffix(s.corrupted)?.chars();
        let (first, last) = (word.next()?, word.next_back()?);
        let fits = first.is_uppercase() && (js::is_space(last) || last == '-') && !word.any(js::is_space);
        fits.then_some(())
    };
    if line == s.corrupted {
    } else if line == s.twice_corrupted || (section.len() == 1 && word_before().is_some()) {
        item.is_twice_corrupted = true;
    } else if line == s.unmodifiable {
        item.is_unmodifiable = true;
    } else {
        return Ok(Took::Skipped);
    }
    item.is_corrupted = true;
    Ok(Took::Parsed)
}

pub(super) fn foil(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if item.rarity != Some(ItemRarity::Unique) {
        return Ok(Took::NotForItem);
    }
    let foil = section[0] == data.strings.foil_unique;
    item.is_foil |= foil;
    Ok(took(foil))
}

pub(super) fn influence(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if section.len() > 2 {
        return Ok(Took::Skipped);
    }
    let s = data.strings;
    let names = [
        (s.influence_crusader, ItemInfluence::Crusader),
        (s.influence_elder, ItemInfluence::Elder),
        (s.influence_shaper, ItemInfluence::Shaper),
        (s.influence_hunter, ItemInfluence::Hunter),
        (s.influence_redeemer, ItemInfluence::Redeemer),
        (s.influence_warlord, ItemInfluence::Warlord),
    ];
    let before = item.influences.len();
    item.influences.extend(section.iter().filter_map(|l| names.iter().find(|n| n.0 == l).map(|n| n.1)));
    Ok(took(item.influences.len() > before))
}

/// The numbers a map and a chart share.
fn area_prop(data: &GameData, line: &str, item: &mut ParsedItem) -> bool {
    let s = data.strings;
    let value = |prefix: &str| line.strip_prefix(prefix).map(parse_int);
    if let Some(v) = value(s.map_item_quantity) {
        item.area_item_quantity = Some(v);
    } else if let Some(v) = value(s.map_atlas_drops) {
        item.area_atlas_drops = Some(v);
    } else if let Some(v) = value(s.map_item_rarity) {
        item.area_item_rarity = Some(v);
    } else if let Some(v) = value(s.map_monster_pack_size) {
        item.area_pack_size = Some(v);
    } else {
        return false;
    }
    true
}

/// An area or a unique the copy names; one the data lacks makes the copy unreadable.
fn named(data: &GameData, ns: Namespace, name: &str) -> Result<Option<Arc<BaseType>>, ParseError> {
    Ok(data.items_by_name(ns, name).ok_or(ParseError::Unreadable)?.first().cloned())
}

fn map(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if !item.is_category(&ItemCategory::Map) {
        return Ok(Took::NotForItem);
    }
    let s = data.strings;
    let mut any = false;
    for line in section {
        let value = |prefix: &str| line.strip_prefix(prefix).map(parse_int);
        if area_prop(data, line, item) {
        } else if let Some(v) = value(s.map_more_maps) {
            item.map_more_maps = Some(v);
        } else if let Some(v) = value(s.map_more_threads) {
            item.map_more_threads = Some(v);
        } else if let Some(v) = value(s.map_more_currency) {
            item.map_more_currency = Some(v);
        } else if let Some(v) = value(s.map_more_divination_cards) {
            item.map_more_div_cards = Some(v);
        } else if line.starts_with(s.map_area) {
            // The section's first line, whichever line this is, as today's app reads it.
            let name = section[0].get(s.map_area.len()..).unwrap_or_default();
            item.map_area = named(data, Namespace::Area, name)?;
        } else if let Some(reward) = s.map_completion_reward.capture(line) {
            item.map_completion_reward = named(data, Namespace::Unique, reward)?;
        } else {
            continue;
        }
        any = true;
    }
    Ok(took(any))
}

fn sockets(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    let Some(layout) = section[0].strip_prefix(data.strings.sockets) else { return Ok(Took::Skipped) };
    let layout = layout.trim_end_matches(js::is_space);
    let count = |c: &str| layout.split([' ', '-']).filter(|s| *s == c).count() as u32;
    let colours = SocketColours { r: count("R"), g: count("G"), b: count("B"), w: count("W") };
    let shape: String = layout.chars().map(|c| if matches!(c, ' ' | '-') { c } else { '#' }).collect();
    let linked = match shape.as_str() {
        "#-#-#-#-#-#" => Some(6),
        "# #-#-#-#-#" | "#-#-#-#-# #" | "#-#-#-#-#" => Some(5),
        _ => None,
    };
    item.sockets = Some(Sockets { linked, white: colours.w, colours, layout: layout.to_owned() });
    Ok(Took::Parsed)
}

fn area_level_line(data: &GameData, section: &[String], item: &mut ParsedItem) -> bool {
    let found = after(section, data.strings.area_level);
    if let Some(level) = found {
        item.area_level = Some(number(level));
    }
    found.is_some()
}

fn heist_contract(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if !item.is_category(&ItemCategory::HeistContract) {
        return Ok(Took::NotForItem);
    }
    if !area_level_line(data, section, item) {
        return Ok(Took::Skipped);
    }
    let s = data.strings;
    let jobs = [
        (s.heist_job_lockpicking, "Lockpicking"),
        (s.heist_job_bruteforce, "Brute Force"),
        (s.heist_job_perception, "Perception"),
        (s.heist_job_demolition, "Demolition"),
        (s.heist_job_counterthaumaturgy, "Counter-Thaumaturgy"),
        (s.heist_job_trapdisarmament, "Trap Disarmament"),
        (s.heist_job_agility, "Agility"),
        (s.heist_job_deception, "Deception"),
        (s.heist_job_engineering, "Engineering"),
    ];
    let mut contract = HeistContract::default();
    for line in section {
        if let Some((job, level)) = patterns::heist_job(line) {
            if let Some((_, job)) = jobs.iter().find(|j| j.0 == job) {
                contract.required_job = Some(job);
            }
            contract.job_level = Some(number(level));
        } else if patterns::heist_target(line) == Some(s.heist_target_priceless) {
            contract.target_value = Some("Priceless");
        }
    }
    item.heist_contract = Some(contract);
    Ok(Took::Parsed)
}

fn heist_blueprint(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if !item.is_category(&ItemCategory::HeistBlueprint) {
        return Ok(Took::NotForItem);
    }
    if !area_level_line(data, section, item) {
        return Ok(Took::Skipped);
    }
    let s = data.strings;
    let targets = [
        (s.heist_blueprint_enchants, "Enchants"),
        (s.heist_blueprint_gems, "Gems"),
        (s.heist_blueprint_replicas, "Replicas"),
        (s.heist_blueprint_trinkets, "Trinkets"),
    ];
    let mut blueprint = HeistBlueprint::default();
    for line in section {
        if let Some(target) = line.strip_prefix(s.heist_blueprint_target) {
            if let Some((_, target)) = targets.iter().find(|t| t.0 == target) {
                blueprint.target = Some(target);
            }
        } else if let Some(wings) = line.strip_prefix(s.heist_wings_revealed) {
            let mut wings = wings.split('/').map(parse_int);
            blueprint.wings_revealed = wings.next();
            blueprint.wings_total = Some(wings.next().unwrap_or(f64::NAN));
        }
    }
    item.heist_blueprint = Some(blueprint);
    Ok(Took::Parsed)
}

pub(super) fn chart(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if !item.is_category(&ItemCategory::Chart) {
        return Ok(Took::NotForItem);
    }
    if !area_level_line(data, section, item) {
        return Ok(Took::Skipped);
    }
    item.map_area = named(data, Namespace::Area, &section[0])?;
    for line in section {
        if !area_prop(data, line, item)
            && let Some(sulphur) = line.strip_prefix(data.strings.chart_sulphur)
        {
            item.chart_sulphur = Some(parse_int(sulphur));
        }
    }
    Ok(Took::Parsed)
}

pub(super) fn area_level(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    let with_level = ["Chronicle of Atzoatl", "Expedition Logbook", "Mirrored Tablet", "Forbidden Tome"];
    if !with_level.contains(&item.info.ref_name.as_str()) {
        return Ok(Took::NotForItem);
    }
    Ok(took(area_level_line(data, section, item)))
}

/// 3.30 renamed three Temple rooms; the trade site still has their old names.
fn old_room_name(line: &str) -> String {
    let renamed = [
        ("Cradle of Creation (", "Throne of Atziri ("),
        ("Royal Forge (", "Omnitect Forge ("),
        ("Grand Reactor (", "Omnitect Reactor Plant ("),
    ];
    let found = renamed.iter().find_map(|(now, before)| Some(format!("{before}{}", line.strip_prefix(now)?)));
    found.unwrap_or_else(|| line.to_owned())
}

pub(super) fn atzoatl_rooms(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if item.info.ref_name != "Chronicle of Atzoatl" {
        return Ok(Took::NotForItem);
    }
    let obstructed = data.strings.incursion_obstructed;
    if section[0] != data.strings.incursion_open {
        return Ok(Took::Skipped);
    }
    let mut state = INCURSION_ROOM_OPEN;
    for line in &section[1..] {
        if line == obstructed {
            state = INCURSION_ROOM_OBSTRUCTED;
            continue;
        }
        // A renamed room shows the name the copy has.
        let found = data.stat_by_match(line).map(|(stat, m)| (stat, m.string)).or_else(|| {
            data.stat_by_match(&old_room_name(line)).map(|(stat, _)| (stat, line.clone()))
        });
        let Some((stat, shown)) = found else {
            push_unknown(item, line, ModifierType::Pseudo);
            continue;
        };
        let string = if state == INCURSION_ROOM_OPEN { shown } else { format!("{obstructed} {shown}") };
        let translation = StatMatcher {
            string,
            advanced: None,
            negate: None,
            value: None,
            no_explicit: None,
            oils: None,
        };
        let roll = Some(Roll {
            unscalable: true,
            generation: None,
            dp: Decimals::Flag(false),
            value: state,
            min: state,
            max: state,
            pair: None,
            ranges: None,
        });
        push_mod(item, ModifierType::Pseudo, ParsedStat { stat, translation, roll });
    }
    Ok(Took::Parsed)
}

pub(super) fn mirrored_tablet(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if item.info.ref_name != "Mirrored Tablet" {
        return Ok(Took::NotForItem);
    }
    if section.len() < 8 {
        return Ok(Took::Skipped);
    }
    for line in section {
        match parse_stat(data, line, true, ModifierType::Pseudo, None)? {
            Some(found) => push_mod(item, ModifierType::Pseudo, found),
            None => push_unknown(item, line, ModifierType::Pseudo),
        }
    }
    Ok(Took::Parsed)
}

pub(super) fn filled_coffin(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if item.info.ref_name != "Filled Coffin" {
        return Ok(Took::NotForItem);
    }
    if !section.iter().any(|l| l.ends_with(IMPLICIT_LINE)) {
        return Ok(Took::Skipped);
    }
    let (_, lines) = parse_mod_type(section)?;
    stats_from_mod(data, &lines, item, ModifierInfo::new(ModifierType::Necropolis))?;
    Ok(Took::Parsed)
}

pub(super) fn mirrored(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    let mirrored = section[0] == data.strings.mirrored;
    item.is_mirrored |= mirrored;
    Ok(took(mirrored))
}

pub(super) fn split(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    let split = section.len() == 1 && section[0] == data.strings.split;
    item.is_split |= split;
    Ok(took(split))
}

pub(super) fn sentinel_charge(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if !item.is_category(&ItemCategory::Sentinel) {
        return Ok(Took::NotForItem);
    }
    if section.len() == 1
        && let Some(charge) = section[0].strip_prefix(data.strings.sentinel_charge)
    {
        item.sentinel_charge = Some(parse_int(charge));
        return Ok(Took::Parsed);
    }
    Ok(Took::Skipped)
}

pub(super) fn scrying_orb(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if item.info.ref_name != "Scrying Orb" {
        return Ok(Took::NotForItem);
    }
    if section.len() == 1
        && let Some(area) = section[0].strip_prefix(data.strings.map_area)
    {
        item.map_area = named(data, Namespace::Area, area)?;
        return Ok(Took::Parsed);
    }
    Ok(Took::Skipped)
}

pub(super) fn mercenary(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if item.info.ref_name != "Mercenary Warrant" {
        return Ok(Took::NotForItem);
    }
    for line in section {
        if let Some(level) = line.strip_prefix(data.strings.mercenary_level) {
            item.item_level = Some(number(level));
        } else if let Some(name) = line.strip_prefix(data.strings.mercenary_build) {
            let mut build = named(data, Namespace::MercenaryBuild, name)?.ok_or(ParseError::Unreadable)?;
            if let Some(MercenaryBuild::SameAs(other)) = &build.mercenary_build {
                let found = data.items_by_ref(Namespace::MercenaryBuild, other).unwrap_or_default();
                build = found.first().ok_or(ParseError::Unreadable)?.clone();
            }
            item.mercenary_build = Some(build);
        }
    }
    Ok(took(item.mercenary_build.is_some()))
}

pub(super) fn logbook_area(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if item.info.ref_name != "Expedition Logbook" {
        return Ok(Took::NotForItem);
    }
    if section.len() < 3 {
        return Ok(Took::Skipped);
    }
    // The area's name, its faction, then its implicits.
    let faction = data.stat_by_match(&section[1]);
    let Some((stat, translation)) = faction.filter(|(s, _)| s.ref_.starts_with("Has Logbook Faction:")) else {
        return Ok(Took::Skipped);
    };
    let one = |kind, stat, translation| {
        ParsedModifier::new(kind, vec![ParsedStat { stat, translation, roll: None }])
    };
    let mut mods = vec![one(ModifierType::Pseudo, stat, translation)];
    let (kind, lines) = parse_mod_type(&section[2..])?;
    for line in &lines {
        // Area contains an Expedition Boss (#)
        if let Some((stat, translation)) =
            data.stat_by_match(line).filter(|(s, _)| s.better == StatBetter::NotComparable)
        {
            mods.push(one(kind, stat, translation));
        }
    }
    item.logbook_area_mods.get_or_insert_default().push(mods);
    Ok(Took::Parsed)
}

pub(super) fn mercenary_gems(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if item.info.ref_name != "Mercenary Warrant" {
        return Ok(Took::NotForItem);
    }
    let read =
        |line: &str| parse_stat(data, line, true, ModifierType::Pseudo, Some(&ItemCategory::MercenaryWarrant));
    let Some(skill) = read(&section[0])? else { return Ok(Took::Skipped) };
    let mut group = vec![skill];
    for line in &section[1..] {
        let mut known = false;
        if let Some(support) = read(line)? {
            let gem = support.stat.mercenary.as_ref().ok_or(ParseError::Unreadable)?;
            known = gem.synthetic_family != Some(true) || gem.tier == Some(3);
            group.push(support);
        }
        if !known {
            push_unknown(item, format!("{line} [{}]", section[0]), ModifierType::Pseudo);
        }
    }
    item.mercenary_skills.get_or_insert_default().push(group);
    Ok(Took::Parsed)
}

pub(super) fn modifiers(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if item.rarity.is_none() {
        return Ok(Took::NotForItem);
    }
    let Some(line) = section
        .iter()
        .find(|l| l.ends_with(ENCHANT_LINE) || l.ends_with(SCOURGE_LINE) || is_mod_info_line(l))
    else {
        return Ok(Took::Skipped);
    };
    if is_mod_info_line(line) {
        for (header, lines) in group_lines_by_mod(section) {
            let mut info = parse_mod_info_line(data, header)?;
            if lines.first().is_some_and(|l| l == data.strings.veiled_prefix || l == data.strings.veiled_suffix) {
                info.kind = ModifierType::Veiled;
                item.is_veiled = true;
            }
            stats_from_mod(data, lines, item, info)?;
        }
    } else {
        let (kind, lines) = parse_mod_type(section)?;
        stats_from_mod(data, &lines, item, ModifierInfo::new(kind))?;
    }
    Ok(Took::Parsed)
}

/// `left`: the sections no step took. The game heads each mod with its kind; a
/// copy with none of those lines has its mods in there, between texts like the
/// flavour text, which are no stats.
pub(super) fn mods_lost(data: &GameData, left: &[Vec<String>], item: &ParsedItem) -> bool {
    if item.rarity.is_none() || item.is_unidentified || item.raw_text.lines().any(is_mod_info_line) {
        return false;
    }
    left.iter().any(|section| {
        let marked = parse_mod_type(section).ok();
        // A normal item has implicits only, and they're marked. A scarab is one
        // too, and what it does reads like a mod.
        if marked.is_none() && item.rarity == Some(ItemRarity::Normal) {
            return false;
        }
        let (kind, lines) = marked.unwrap_or_else(|| (ModifierType::Explicit, section.clone()));
        let mut found = false;
        // A line that makes no sense is no reason to turn the item down here.
        let _ = lines_to_stats(data, &lines, |text, unscalable| {
            let known = parse_stat(data, text, unscalable, kind, item.category.as_ref())?.is_some();
            found |= known;
            Ok(known)
        });
        found
    })
}

fn stats_from_mod(data: &GameData, lines: &[String], item: &mut ParsedItem, info: ModifierInfo) -> Done {
    let kind = info.kind;
    let mut stats = Vec::new();
    if kind == ModifierType::Veiled {
        // An unrevealed mod with no name has nothing to look up: it still takes
        // its side's slot, with no stats. PoE 2's names say nothing ("of the Veil").
        if let Some(name) = filled(info.name.as_deref()).filter(|_| !data.is_poe2()) {
            match data.stat_by_match(name) {
                Some((stat, translation)) => stats.push(ParsedStat { stat, translation, roll: None }),
                None => push_unknown(item, name, kind),
            }
        }
    } else {
        let category = item.category.as_ref();
        let unknown = lines_to_stats(data, lines, |text, unscalable| {
            let found = parse_stat(data, text, unscalable, kind, category)?;
            let known = found.is_some();
            stats.extend(found);
            Ok(known)
        })?;
        let mechanic = info.mechanic;
        item.unknown_modifiers.extend(unknown.into_iter().map(|text| UnknownModifier { text, kind, mechanic }));
    }
    item.new_mods.push(Arc::new(ParsedModifier { info, stats }));
    Ok(())
}

// ------------------------------------------------------------------ the item as a whole

/// Only corruption adds a corruption implicit, so an item with one is
/// corrupted even when its "Corrupted" line was not recognised.
pub(super) fn mark_corrupted_by_implicit(_: &GameData, item: &mut ParsedItem) -> Done {
    item.is_corrupted |= item.new_mods.iter().any(|m| m.info.mechanic == Some(ModifierMechanic::Corruption));
    Ok(())
}

pub(super) fn augment_modifiers(_: &GameData, item: &mut ParsedItem) -> Done {
    let jewellery = matches!(item.category, Some(ItemCategory::Ring | ItemCategory::Amulet));
    let generation = if item.rarity == Some(ItemRarity::Unique) && item.is_corrupted {
        RollGeneration::Volatile
    } else if item.rarity == Some(ItemRarity::Rare) && item.is_mirrored && jewellery {
        RollGeneration::Reflecting
    } else {
        RollGeneration::Legacy
    };
    for modifier in &mut item.new_mods {
        let modifier = Arc::make_mut(modifier);
        if item.is_synthesised && modifier.info.kind == ModifierType::Implicit {
            modifier.info.mechanic.get_or_insert(ModifierMechanic::Synthesised);
        }
        for roll in modifier.stats.iter_mut().filter_map(|s| s.roll.as_mut()) {
            if roll.generation == Some(RollGeneration::Legacy) && !roll.unscalable {
                roll.generation = Some(generation);
            }
        }
    }
    Ok(())
}

pub(super) fn sum_modifiers(_: &GameData, item: &mut ParsedItem) -> Done {
    item.stats_by_type = sum_stats_by_mod_type(&item.new_mods);
    Ok(())
}

pub(super) fn fractured(_: &GameData, item: &mut ParsedItem) -> Done {
    item.is_fractured |= item.new_mods.iter().any(|m| m.info.kind == ModifierType::Fractured);
    Ok(())
}

pub(super) fn pick_correct_variant(data: &GameData, item: &mut ParsedItem) -> Done {
    let first = |variants: &[Arc<BaseType>]| variants.first().cloned().ok_or(ParseError::Unreadable);
    item.info = match pick_variant(&item.info_variants, item) {
        Some(info) => info,
        None => first(&item.info_variants)?,
    };
    if let Some(unique) = &item.info.unique {
        let bases = data.items_by_ref(Namespace::Item, &unique.base).ok_or(ParseError::Unreadable)?;
        item.unique_base = pick_variant(&bases, item).or_else(|| bases.first().cloned());
    }
    Ok(())
}

/// The variant that fits the copy. Can be none: a corrupted implicit on a Two-Stone Ring.
fn pick_variant(variants: &[Arc<BaseType>], item: &ParsedItem) -> Option<Arc<BaseType>> {
    if variants.len() <= 1 {
        return variants.first().cloned();
    }
    let has = |kind, text: &str| item.stats_by_type.iter().any(|c| c.kind == kind && c.stat.ref_ == text);
    let fits = |variant: &&Arc<BaseType>| {
        let Some(disc) = &variant.disc else {
            // PoE 2's data repeats a unique once per base or roll with no tell
            // apart: take the one on the copy's base.
            return match (&variant.unique, filled(item.base_type.as_deref())) {
                (Some(unique), Some(base)) => unique.base == base,
                _ => true,
            };
        };
        let tier = truthy(item.map_tier);
        (disc.prop_ar != Some(true) || truthy(item.armour_ar).is_some())
            && (disc.prop_ev != Some(true) || truthy(item.armour_ev).is_some())
            && (disc.prop_es != Some(true) || truthy(item.armour_es).is_some())
            && match disc.map_tier.as_deref() {
                None => true,
                Some("W") => tier.is_some_and(|t| t <= 5.0),
                Some("Y") => tier.is_some_and(|t| (6.0..=10.0).contains(&t)),
                Some("R") => tier.is_some_and(|t| t >= 11.0),
                Some(_) => tier.is_some(),
            }
            && disc.has_implicit.as_ref().is_none_or(|s| has(ModifierType::Implicit, &s.ref_))
            && disc.has_explicit.as_ref().is_none_or(|s| has(ModifierType::Explicit, &s.ref_))
            && disc.section_text.as_ref().is_none_or(|t| item.raw_text.contains(t.as_str()))
    };
    variants.iter().find(fits).cloned()
}

fn base_percentile(data: &GameData, item: &mut ParsedItem) -> Done {
    let armour = item.unique_base.as_ref().and_then(|b| b.armour.as_ref()).or(item.info.armour.as_ref());
    let Some(armour) = armour else { return Ok(()) };
    // The same for all defences; the larger numbers go first, as they're more precise.
    let defences = [
        (item.armour_ar, armour.ar, q20::ARMOUR),
        (item.armour_ev, armour.ev, q20::EVASION),
        (item.armour_es, armour.es, q20::ENERGY_SHIELD),
        (item.armour_ward, armour.ward, q20::WARD),
    ];
    let found = defences.into_iter().find_map(|(total, bounds, stats)| Some((truthy(total)?, bounds?, stats)));
    if let Some((total, bounds, stats)) = found {
        item.base_percentile = Some(q20::prop_percentile(data, total, bounds, &stats, item)?);
    }
    Ok(())
}

pub(super) fn disenchant_dust(_: &GameData, item: &mut ParsedItem) -> Done {
    let Some(value) = truthy(item.info.unique.as_ref().and_then(|u| u.disenchant_value)) else {
        return Ok(());
    };
    // +50% per influence, +2% per 1% quality, +50% per corruption implicit.
    let mut increase = item.influences.len() as f64 * 50.0;
    increase += truthy(item.quality).unwrap_or(0.0) * 2.0;
    if item.is_corrupted {
        let implicits = item.new_mods.iter().filter(|m| m.info.mechanic == Some(ModifierMechanic::Corruption));
        increase += implicits.count() as f64 * 50.0;
    }
    let Some(level) = item.item_level else { return Ok(()) };
    let between = |low, high| js::min(js::max(level, low), high) - low;
    let term1 = 50.0; // item level 46 and below
    let term2 = 2.0 * between(46.0, 68.0); // 47 to 68
    let term3 = (3.0 * between(46.0, 68.0) / 11.0).floor(); // 47 to 68
    let term4 = 25.0 * between(68.0, 84.0); // 69 to 84
    let total = 5.0 * (term1 + term2 + term3 + term4) * ((increase + 100.0) / 100.0);
    item.dust_equivalent = Some((value * total).floor());
    Ok(())
}

/// An unidentified copy read as one of the uniques its base can be.
pub fn make_identified_unique(data: &GameData, unique: Arc<BaseType>, unidentified: &ParsedItem) -> ParsedItem {
    let base = Some(unidentified.info.clone());
    let mut item = ParsedItem { info: unique, unique_base: base, ..unidentified.clone() };
    // Can't fail: it only works out a number.
    let _ = disenchant_dust(data, &mut item);
    item
}

#[cfg(test)]
mod tests {
    use super::without_markup;

    #[test]
    fn markup_goes() {
        assert_eq!(without_markup("Plain < name"), "Plain < name");
        assert_eq!(without_markup("<<set:MS>><<set:M>><<set:S>>Hate Bite"), "Hate Bite");
        assert_eq!(without_markup("<if:MS>{Der}<elif:F>{Die}<else>{Das} Ring"), "Der Ring");
        assert_eq!(without_markup("<if:MS>{} x<else>{"), "<if:MS>{} x<else>{");
    }
}
