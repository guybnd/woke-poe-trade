//! PoE 2's reader (TypeScript's poe2/steps.ts): PoE 1's steps with those its
//! copy breaks swapped out, PoE 1-only ones dropped and its own added, plus a
//! pass over the text first.

use super::item::{ParsedItem, Waystone};
use super::meta::ItemCategory;
use super::modifiers::{ModifierMechanic, ModifierType};
use super::mods::{Generation, ModOrigin};
use super::steps::*;
use super::{ParseError, Section, Step, Took, q20};
use crate::data::{ArmourInfo, BaseType, GameData, Namespace};
use crate::js::{self, filled, number, parse_int, truthy};
use std::sync::Arc;

type Taken = Result<Took, ParseError>;
type Done = Result<(), ParseError>;

pub(super) const POE2: &[Step] = &[
    Step::Section(unidentified),
    Step::Item(superior),
    Step::Section(synthesised),
    Step::Section(category_by_help_text),
    Step::Item(waystone_tier),
    Step::Item(normalize_name),
    Step::Item(drop_exceptional),
    Step::Item(find_in_database),
    Step::Item(normalize_category),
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
    Step::Section(charm),
    Step::Section(tincture),
    Step::Section(stack_size),
    Step::Section(stored_experience),
    Step::Section(corrupted),
    Step::Section(imbued_gem),
    Step::Section(foil),
    Step::Section(influence),
    Step::Section(waystone),
    Step::Section(rune_sockets),
    Step::Section(catalyst_quality),
    Step::Section(rune_mods),
    Step::Section(granted_skill),
    Step::Section(fractured_line),
    Step::Section(sanctified),
    Step::Section(trial_item),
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
    Step::Item(pick_base),
    Step::Item(disenchant_dust),
    Step::Item(spirit),
    Step::Item(mark_fractured_and_desecrated),
    Step::Item(mark_mod_origins),
    Step::Item(mark_corruption_enchants),
];

// ------------------------------------------------------------------ the text pass

const DESECRATED_MARK: &str = " (desecrated)";
const FRACTURED_MARK: &str = " (fractured)";

/// A mod header that says how the mod was made:
/// `^\{ (?:Fractured )?(?:Unrevealed )?(Desecrated|Crafted) (Prefix|Suffix) Modifier`
struct OriginHeader<'a> {
    fractured: bool,
    unrevealed: bool,
    origin: ModOrigin,
    side: Generation,
    rest: &'a str,
}

fn origin_header(line: &str) -> Option<OriginHeader<'_>> {
    fn eat<'a>(text: &mut &'a str, word: &str) -> bool {
        let rest: Option<&'a str> = text.strip_prefix(word);
        *text = rest.unwrap_or(text);
        rest.is_some()
    }
    let mut rest = line.strip_prefix("{ ")?;
    let fractured = eat(&mut rest, "Fractured ");
    let unrevealed = eat(&mut rest, "Unrevealed ");
    let origin = if eat(&mut rest, "Desecrated ") {
        ModOrigin::Desecrated
    } else if eat(&mut rest, "Crafted ") {
        ModOrigin::Crafted
    } else {
        return None;
    };
    let (side, rest) = side_header(rest)?;
    Some(OriginHeader { fractured, unrevealed, origin, side, rest })
}

/// `^(Prefix|Suffix) Modifier`, and what follows.
fn side_header(text: &str) -> Option<(Generation, &str)> {
    let prefix = text.strip_prefix("Prefix Modifier").map(|rest| (Generation::Prefix, rest));
    prefix.or_else(|| Some((Generation::Suffix, text.strip_prefix("Suffix Modifier")?)))
}

fn header(fractured: bool, side: Generation, rest: &str) -> String {
    let fractured = if fractured { "Fractured " } else { "" };
    let side = if side == Generation::Prefix { "Prefix" } else { "Suffix" };
    format!("{{ {fractured}{side} Modifier{rest}")
}

/// Takes off the marks of a desecrated, crafted or fractured mod, so it reads
/// as the prefix or suffix it is (the trade site's explicit ids find it). The
/// flags are read from the copy itself afterwards.
pub(super) fn prepare(sections: &mut [Section]) {
    for section in sections {
        let mut last_header = None;
        for i in 0..section.len() {
            if section[i].starts_with("{ ") {
                last_header = Some(i);
            }
            if let Some(line) = section[i].strip_suffix(DESECRATED_MARK) {
                section[i] = line.to_owned();
            } else if let Some(line) = section[i].strip_suffix(FRACTURED_MARK) {
                section[i] = line.to_owned();
                // The mark makes the mod's header a fractured one.
                if let Some(at) = last_header
                    && let Some((side, rest)) = section[at].strip_prefix("{ ").and_then(side_header)
                {
                    section[at] = header(true, side, rest);
                }
            } else if let Some(found) = origin_header(&section[i]) {
                section[i] = header(found.fractured, found.side, found.rest);
            }
        }
    }
}

/// The copy's lines, as `^` and `$` see them.
fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.split(['\n', '\r', '\u{2028}', '\u{2029}'])
}

/// Each desecrated or crafted mod, found among the item's mods by its side and name.
fn mark_mod_origins(data: &GameData, item: &mut ParsedItem) -> Done {
    let mut any = false;
    for found in lines(&item.raw_text).filter_map(origin_header) {
        let name = found.rest.strip_prefix(" \"").and_then(|r| r.split_once('"')).map_or("", |r| r.0);
        let of = item.new_mods.iter_mut().find(|m| {
            m.info.origin.is_none()
                && m.info.generation == Some(found.side)
                && m.info.name.as_deref().unwrap_or("") == name
        });
        if let Some(modifier) = of {
            Arc::make_mut(modifier).info.origin = Some(found.origin);
            any = true;
        }
    }
    // The summed lines hold the mods too.
    if any { sum_modifiers(data, item) } else { Ok(()) }
}

/// A corrupted item's enchantment comes from the Vaal Orb: marked as PoE 1's
/// corruption implicit is.
fn mark_corruption_enchants(data: &GameData, item: &mut ParsedItem) -> Done {
    if !item.is_corrupted {
        return Ok(());
    }
    // Those the trade site has no stat for too.
    for line in &mut item.unknown_modifiers {
        if line.kind == ModifierType::Enchant && line.mechanic.is_none() && super::mods::vaal_enchant(&line.text) {
            line.mechanic = Some(ModifierMechanic::Corruption);
        }
    }
    let mut any = false;
    for modifier in &mut item.new_mods {
        if modifier.info.kind == ModifierType::Enchant
            && modifier.info.mechanic.is_none()
            && modifier.stats.iter().all(|s| super::mods::vaal_enchant(&s.stat.ref_))
        {
            Arc::make_mut(modifier).info.mechanic = Some(ModifierMechanic::Corruption);
            any = true;
        }
    }
    if any { sum_modifiers(data, item) } else { Ok(()) }
}

fn mark_fractured_and_desecrated(_: &GameData, item: &mut ParsedItem) -> Done {
    let marked = |line: &str, mark: &str| line.len() > mark.len() && line.ends_with(mark);
    for line in lines(&item.raw_text) {
        let origin = origin_header(line);
        item.is_fractured |= line == "Fractured Item"
            || marked(line, FRACTURED_MARK)
            || line.strip_prefix("{ Fractured ").and_then(side_header).is_some()
            || origin.as_ref().is_some_and(|o| o.fractured && !o.unrevealed);
        item.is_desecrated |= marked(line, DESECRATED_MARK)
            || origin.is_some_and(|o| o.origin == ModOrigin::Desecrated);
    }
    Ok(())
}

/// The "Fractured Item" line, so no step reads it as a mod.
fn fractured_line(data: &GameData, section: &[String], _: &mut ParsedItem) -> Taken {
    let line = data.strings.fractured_item.unwrap_or("Fractured Item");
    Ok(took(section.len() == 1 && section[0] == line))
}

// ------------------------------------------------------------------ steps

/// "Waystone (Tier 14)" is the base's own name here, so the tier stays on it.
fn waystone_tier(_: &GameData, item: &mut ParsedItem) -> Done {
    // `\(Tier (\d+)\)$`
    let line = item.base_or_name().strip_suffix(')');
    if let Some((_, tier)) = line.and_then(|l| l.rsplit_once("(Tier "))
        && !tier.is_empty()
        && tier.bytes().all(|b| b.is_ascii_digit())
    {
        item.map_tier = Some(number(tier));
    }
    Ok(())
}

/// PoE 2's data names some classes its own way; ours where they mean the same.
pub fn category_name(category: &ItemCategory) -> Option<ItemCategory> {
    Some(match category.as_str() {
        "One Hand Mace" => ItemCategory::OneHandedMace,
        "Two Hand Mace" => ItemCategory::TwoHandedMace,
        "One Hand Sword" => ItemCategory::OneHandedSword,
        "Two Hand Sword" => ItemCategory::TwoHandedSword,
        "One Hand Axe" => ItemCategory::OneHandedAxe,
        "Two Hand Axe" => ItemCategory::TwoHandedAxe,
        "Active Skill Gem" | "Support Skill Gem" | "MetaSkillGem" => ItemCategory::Gem,
        "Relic" => ItemCategory::SanctumRelic,
        "ExpeditionLogbook" => ItemCategory::ExpeditionLogbook,
        _ => return None,
    })
}

fn normalize_category(_: &GameData, item: &mut ParsedItem) -> Done {
    if let Some(ours) = item.category.as_ref().and_then(category_name) {
        item.category = Some(ours);
    }
    Ok(())
}

/// PoE 2's data repeats some bases: two Ornate Bucklers, an Expedition Logbook
/// that is also a Map Fragment, Runemastered bases once per defence mix. The
/// one of the copy's item class with the same kinds of defences, and of those
/// the base nearest what the copy's numbers less its quality and mods leave.
fn fit_base(data: &GameData, variants: &[Arc<BaseType>], item: &ParsedItem) -> Result<Arc<BaseType>, ParseError> {
    let first = variants.first().ok_or(ParseError::Unreadable)?;
    if variants.len() == 1 || variants.iter().any(|v| v.unique.is_some() || v.disc.is_some()) {
        return Ok(first.clone());
    }
    let mut pool: Vec<&Arc<BaseType>> = variants.iter().collect();
    // Keeps those that pass, unless none does.
    let narrow = |pool: &mut Vec<&Arc<BaseType>>, passes: &dyn Fn(&BaseType) -> bool| {
        if pool.iter().any(|v| passes(v)) {
            pool.retain(|v| passes(v));
        }
    };
    let key = |text: &str| -> String {
        text.chars().flat_map(char::to_lowercase).filter(char::is_ascii_lowercase).collect()
    };
    let class = lines(&item.raw_text).find_map(|l| filled(l.strip_prefix("Item Class: ")));
    if let Some(class) = class.map(key) {
        let class = class.strip_suffix('s').unwrap_or(&class);
        narrow(&mut pool, &|v| v.craftable.as_ref().is_some_and(|c| key(c.category.as_str()) == class));
    }

    type Defence = fn(&ArmourInfo) -> Option<[f64; 2]>;
    let defences: [(Option<f64>, Defence, &q20::PropStats); 3] = [
        (item.armour_ar, |a| a.ar, &q20::ARMOUR),
        (item.armour_ev, |a| a.ev, &q20::EVASION),
        (item.armour_es, |a| a.es, &q20::ENERGY_SHIELD),
    ];
    let mut kinds: Vec<(f64, Defence)> = Vec::new();
    if pool.iter().any(|v| v.armour.is_some()) {
        for (total, defence, stats) in defences {
            if let Some(total) = truthy(total) {
                kinds.push((q20::prop_base(data, total, stats, item)?, defence));
            }
        }
    }
    if !kinds.is_empty() {
        narrow(&mut pool, &|v| {
            v.armour.as_ref().is_some_and(|a| {
                let count = [a.ar, a.ev, a.es, a.ward].iter().flatten().count();
                count == kinds.len() && kinds.iter().all(|(_, defence)| defence(a).is_some())
            })
        });
        let miss = |v: &BaseType| {
            let parts = kinds.iter().map(|(from_copy, defence)| {
                let base = v.armour.as_ref().and_then(defence).map_or(0.0, |d| d[0]);
                (base - from_copy).abs() / js::max(base, 1.0)
            });
            parts.fold(0.0, |a, b| a + b)
        };
        // Stable: of equals, the first stays first. All are NaN or none is.
        pool.sort_by(|a, b| miss(a).total_cmp(&miss(b)));
    }
    Ok(pool.first().copied().unwrap_or(first).clone())
}

fn pick_base(data: &GameData, item: &mut ParsedItem) -> Done {
    if let Some(unique) = &item.info.unique {
        let bases = data.items_by_ref(Namespace::Item, &unique.base).unwrap_or_default();
        if bases.len() > 1 {
            item.unique_base = Some(fit_base(data, &bases, item)?);
        }
        return Ok(());
    }
    let picked = fit_base(data, &item.info_variants, item)?;
    if !Arc::ptr_eq(&picked, &item.info) {
        if let Some(craftable) = &picked.craftable {
            let category = &craftable.category;
            item.category = Some(category_name(category).unwrap_or_else(|| category.clone()));
        }
        item.info = picked;
    }
    Ok(())
}

/// A charm's section reads like a flask's.
fn charm(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if !item.is_category(&ItemCategory::Charm) {
        return Ok(Took::NotForItem);
    }
    charges(data, section, item)
}

/// "Sockets: S S": rune and soul core sockets, no colours or links. A skill
/// gem's are support sockets: "Sockets: G G G".
fn rune_sockets(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    let Some(sockets) = section[0].strip_prefix(data.strings.sockets) else { return Ok(Took::Skipped) };
    let count = |c| Some(sockets.matches(c).count() as u32);
    if item.is_category(&ItemCategory::Gem) {
        item.gem_sockets = count('G');
    } else {
        item.rune_sockets = count('S');
    }
    Ok(Took::Parsed)
}

/// `^Quality \((.+) Modifiers\): \+(\d+)%`: "Quality (Mana Modifiers): +18% (augmented)"
fn catalyst(line: &str) -> Option<(&str, f64)> {
    const MIDDLE: &str = " Modifiers): +";
    let line = line.strip_prefix("Quality (")?;
    line.rmatch_indices(MIDDLE).find_map(|(at, _)| {
        let (number_text, _) = line[at + MIDDLE.len()..].split_once('%')?;
        let fits = at > 0 && !number_text.is_empty() && number_text.bytes().all(|b| b.is_ascii_digit());
        fits.then(|| (&line[..at], number(number_text)))
    })
}

fn catalyst_quality(_: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if !item.category.as_ref().is_some_and(ItemCategory::is_jewellery) {
        return Ok(Took::NotForItem);
    }
    let Some((kind, quality)) = section.iter().find_map(|l| catalyst(l)) else { return Ok(Took::Skipped) };
    item.quality = Some(quality);
    item.catalyst_kind = Some(kind.to_owned());
    Ok(Took::Parsed)
}

/// "Sanctified" on a line of its own, like "Corrupted".
fn sanctified(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    let found = section.len() == 1 && section[0] == data.strings.sanctified.unwrap_or("Sanctified");
    item.is_sanctified |= found;
    Ok(took(found))
}

/// A Djinn Barya's and an Inscribed Ultimatum's "Area Level: 79" and "Number of Trials: 10".
fn trial_item(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if !["Djinn Barya", "Inscribed Ultimatum"].contains(&item.info.ref_name.as_str()) {
        return Ok(Took::NotForItem);
    }
    let trials = data.strings.trial_count.unwrap_or("Number of Trials: ");
    let mut found = false;
    for line in section {
        if let Some(level) = line.strip_prefix(data.strings.area_level) {
            item.area_level = Some(number(level));
            found = true;
        }
        if let Some(count) = line.strip_prefix(trials) {
            item.trial_count = Some(number(count));
            found = true;
        }
    }
    Ok(took(found))
}

/// The section of what socketed runes and soul cores give: "... (rune)".
fn rune_mods(_: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    let lines: Option<Vec<String>> =
        section.iter().map(|l| l.strip_suffix(" (rune)").map(str::to_owned)).collect();
    let found = lines.is_some();
    if found {
        item.rune_mods = lines;
    }
    Ok(took(found))
}

/// "Grants Skill: Level 17 Purity of Lightning", one line per skill.
fn granted_skill(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    let Some(prefix) = data.strings.grants_skill.filter(|p| section[0].starts_with(p)) else {
        return Ok(Took::Skipped);
    };
    let skills = section.iter().filter_map(|l| l.strip_prefix(prefix)).map(|s| js::trim(s).to_owned());
    item.granted_skills = Some(skills.collect());
    Ok(Took::Parsed)
}

/// Spirit sits with the base's other numbers, which the armour and weapon steps
/// take as a whole section, so it's read from the copy.
fn spirit(_: &GameData, item: &mut ParsedItem) -> Done {
    let found = lines(&item.raw_text)
        .filter_map(|l| l.strip_prefix("Spirit: "))
        .find(|s| s.starts_with(|c: char| c.is_ascii_digit()))
        .map(parse_int);
    item.spirit = found.or(item.spirit);
    Ok(())
}

/// A waystone's numbers: "Pack Size: +34% (augmented)".
fn waystone(data: &GameData, section: &[String], item: &mut ParsedItem) -> Taken {
    if !item.is_category(&ItemCategory::Map) {
        return Ok(Took::NotForItem);
    }
    let s = data.strings;
    let mut stone = Waystone::default();
    let mut found = false;
    for line in section {
        if let Some(tier) = s.waystone_tier.and_then(|p| line.strip_prefix(p)) {
            item.map_tier = Some(parse_int(tier));
            found = true;
            continue;
        }
        let fields = [
            (s.waystone_revives, &mut stone.revives),
            (s.waystone_pack_size, &mut stone.pack_size),
            (s.waystone_magic_monsters, &mut stone.magic_monsters),
            (s.waystone_rare_monsters, &mut stone.rare_monsters),
            (s.waystone_drop_chance, &mut stone.drop_chance),
            (s.waystone_rarity, &mut stone.item_rarity),
            (s.waystone_monster_rarity, &mut stone.monster_rarity),
            (s.waystone_effectiveness, &mut stone.effectiveness),
        ];
        for (prefix, field) in fields {
            if let Some(value) = prefix.and_then(|p| line.strip_prefix(p)) {
                *field = Some(parse_int(&value.replacen('+', "", 1)));
                found = true;
                break;
            }
        }
    }
    if found {
        item.waystone = Some(stone);
    }
    Ok(took(found))
}

/// Verisium-made gear reads "Exceptional Vaal Tower Shield": the base is the
/// rest. Only when the full name isn't an item itself ("Exceptional Verisium"
/// is a currency) and the rest is.
fn drop_exceptional(data: &GameData, item: &mut ParsedItem) -> Done {
    let Some(pattern) = data.strings.item_exceptional else { return Ok(()) };
    let is_item = |name: &str| data.items_by_name(Namespace::Item, name).is_some_and(|f| !f.is_empty());
    let line = match &mut item.base_type {
        Some(base) if !base.is_empty() => base,
        _ => &mut item.name,
    };
    if let Some(rest) = pattern.capture(line)
        && !is_item(line)
        && is_item(rest)
    {
        *line = rest.to_owned();
    }
    Ok(())
}
