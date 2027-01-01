//! PoE 2's own rows and chips, added to the presets the shared code makes
//! (TypeScript's poe2/rows.ts and poe2/mageblood.ts).

use super::item_filters::{Options, create_filters, is, is_tablet};
use super::pseudo::properties::{Prop, prop_row};
use super::stat_filters::{Env, Mode, exact_rows, row_of};
use super::presets::VIRTUAL;
use super::types::*;
use crate::Error;
use crate::tables::Tables;
use crate::actions::runes::classes_of;
use crate::look::order::is_uses_box;
use std::sync::Arc;
use woke_core::data::{Augment, BaseType, Decimals, GameData, Stat, StatMatcher, StatOrGroup};
use woke_core::js;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::meta::ItemCategory::*;
use woke_core::parser::modifiers::{ModifierType, StatCalculated, StatRoll, StatSource};
use woke_core::parser::mods::{ModOrigin, ParsedModifier};
use woke_core::parser::q20::{PropStats, numbers_out, prop_base, prop_bounds};
use woke_core::parser::stats::{ParsedStat, Roll};

const SPIRIT: PropStats = PropStats { flat: &["# to Spirit"], incr: &["#% increased Spirit"] };
/// A granted skill this high is worth asking for on its own.
const HIGH_SKILL_LEVEL: f64 = 19.0;

/// A row searched from the item's own number up.
fn number_row(env: &Env, range: f64, ref_: &str, id: &str, value: f64, ticked: bool, tip: String) -> Result<StatFilter, Error> {
    let roll = StatRoll { value, min: value, max: value };
    let mut row = prop_row(env, Prop::new(ref_, id, Some(roll), ticked), range)?;
    if let Some(roll) = &mut row.roll {
        roll.min = Some(value);
        roll.default.min = value;
    }
    row.tip = Some(tip);
    Ok(row)
}

/// "Level 17 Eternal Screams (Max Level 18)": name, level and the skill's cap.
pub fn parse_skill_line(line: &str) -> Option<(&str, f64, Option<f64>)> {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let (level, name) = line.strip_prefix("Level ")?.split_once(' ')?;
    if !digits(level) || name.is_empty() {
        return None;
    }
    let level = js::number(level);
    let capped = name.strip_suffix(')').and_then(|n| n.rsplit_once(" (Max Level "));
    match capped.filter(|(name, max)| !name.is_empty() && digits(max)) {
        Some((name, max)) => Some((name, level, Some(js::number(max)))),
        None => Some((name, level, None)),
    }
}

fn skill_rows(env: &Env, range: f64) -> Result<Vec<StatFilter>, Error> {
    let mut out = Vec::new();
    for line in env.item.granted_skills.iter().flatten() {
        let Some((name, level, max)) = parse_skill_line(line) else { continue };
        let grants = env.data.strings.grants_skill.unwrap_or("Grants Skill: ");
        let Some((stat, _)) = env.data.stat_by_match(&format!("{grants}Level # {name}")) else { continue };
        let Some(ids @ [first, ..]) = stat.trade.ids.get("skill") else { continue };
        let ticked = is(env.item, Sceptre) || level >= HIGH_SKILL_LEVEL || max.is_some_and(|max| level >= max);
        let tip = format!("The skill this base grants: {name}, level {level}. Searched at this level or higher.");
        let mut row = number_row(env, range, &format!("Grants Skill: {name}"), first, level, ticked, tip)?;
        row.trade_id = ids.to_vec();
        row.item_tip = Some(name.to_owned());
        row.fold = Some(Fold::Skill);
        out.push(row);
    }
    Ok(out)
}

/// The stat behind a socketed rune's or soul core's line. Core's mod kinds have
/// no "rune", so its own reader can't be asked for one.
fn rune_stat(data: &GameData, line: &str) -> Option<ParsedStat> {
    // The line's numbers, and the text around them.
    let mut texts = vec![String::new()];
    let mut numbers: Vec<&str> = Vec::new();
    let mut rest = line;
    while let Some(c) = rest.chars().next() {
        let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
        let sign = usize::from(matches!(c, '+' | '-'));
        let whole = digits(&rest[sign..]);
        if whole == 0 {
            texts.last_mut()?.push(c);
            rest = &rest[c.len_utf8()..];
            continue;
        }
        let mut end = sign + whole;
        let decimals = rest[end..].strip_prefix('.').map_or(0, digits);
        if decimals > 0 {
            end += 1 + decimals;
        }
        numbers.push(&rest[..end]);
        texts.push(String::new());
        rest = &rest[end..];
    }
    // A number can be part of the wording: every way to keep some, most kept first.
    let mut masks: Vec<u32> = (0..1u32 << numbers.len().min(4)).collect();
    masks.sort_by_key(|m| std::cmp::Reverse(m.count_ones()));
    for mask in masks {
        let kept = |i: usize| i < 4 && mask & (1 << i) != 0;
        let mut text = texts[0].clone();
        for (i, number) in numbers.iter().enumerate() {
            text.push_str(if kept(i) { number } else { "#" });
            text.push_str(&texts[i + 1]);
        }
        let Some((stat, matcher)) = find_rune(data, &text) else { continue };
        let left: Vec<&str> = (0..numbers.len()).filter(|&i| !kept(i)).map(|i| numbers[i]).collect();
        let sign = if matcher.negates() { -1.0 } else { 1.0 };
        let values: Vec<f64> = left.iter().map(|n| js::number(n) * sign).collect();
        let value = match values[..] {
            [] => js::truthy(matcher.value),
            [a, b] => Some((a + b) / 2.0),
            [a, ..] => Some(a),
        };
        let decimals = Decimals::Flag(left.iter().any(|n| n.contains('.')));
        let roll = value.map(|value| Roll {
            unscalable: true,
            generation: None,
            dp: stat.dp.filter(|dp| dp.is_on()).unwrap_or(decimals),
            value,
            min: value,
            max: value,
            pair: if let [a, b] = values[..] { Some([a, b]) } else { None },
            ranges: None,
        });
        return Some(ParsedStat { stat: Arc::new(stat), translation: matcher, roll });
    }
    None
}

fn find_rune(data: &GameData, text: &str) -> Option<(Stat, StatMatcher)> {
    let stats = match data.stat_or_group_by_match(text)? {
        StatOrGroup::Stat(stat) => vec![*stat],
        StatOrGroup::Group(group) => group.stats,
    };
    let stat = stats.into_iter().find(|s| s.trade.ids.has("rune") && s.matcher(text).is_some())?;
    let matcher = stat.matcher(text)?.clone();
    Some((stat, matcher))
}

fn rune_rows(env: &Env, range: f64) -> Result<Vec<StatFilter>, Error> {
    let mut out = Vec::new();
    for line in env.item.rune_mods.iter().flatten() {
        let Some(parsed) = rune_stat(env.data, line) else { continue };
        let ids = parsed.stat.trade.ids.get("rune").unwrap_or_default().to_vec();
        if ids.is_empty() {
            continue;
        }
        let contributes = parsed.roll.as_ref().map(|r| StatRoll { value: r.value, min: r.min, max: r.max });
        let modifier = Arc::new(ParsedModifier::new(ModifierType::Enchant, vec![parsed.clone()]));
        let stat = parsed.stat.clone();
        let sources = vec![StatSource { modifier, stat: parsed, contributes }];
        let mut row = row_of(env, &StatCalculated { stat, kind: ModifierType::Enchant, sources }, range)?;
        row.trade_id = ids;
        row.tag = FilterTag::Type(ModifierType::Enchant);
        row.oils.clear();
        row.origin = Some(Origin::Rune);
        row.tip = Some("From a socketed rune or soul core. Searched as an augment.".into());
        row.disabled = true;
        row.fold = Some(Fold::Rune);
        if let Some(roll) = &mut row.roll {
            roll.min = Some(roll.value);
            roll.default.min = roll.value;
        }
        out.push(row);
    }
    Ok(out)
}

/// How many of the item's sockets hold a rune that never leaves them.
fn bound_sockets(env: &Env) -> u32 { bound_runes(env.data, env.tables, env.item).0 }
/// The same, and which of its lines are theirs. A line another rune can give too tells nothing.
pub(crate) fn bound_runes(data: &GameData, tables: &Tables, item: &ParsedItem) -> (u32, Vec<String>) {
    let Some(lines) = item.rune_mods.as_ref().filter(|l| !l.is_empty()) else { return (0, vec![]) };
    let classes = classes_of(data, item);
    let fits = |a: &&Augment| classes.as_ref().is_none_or(|mine| a.categories.iter().any(|c| mine.contains(c)));
    // A line goes by its stat, and by its words where the data has none for it.
    let keys = |text: &str| -> Vec<String> {
        let id = rune_stat(data, text).and_then(|s| s.stat.trade.ids.get("rune")?.first().cloned());
        std::iter::once(only_words(text)).chain(id).collect()
    };
    // One rune's line can be two of the item's.
    let pairs = lines.windows(2).map(|w| w.join("\n"));
    let mut left: Vec<Vec<String>> = lines.iter().cloned().chain(pairs).map(|l| keys(&l)).collect();
    let says = |a: &Augment, keys: &[String]| keys.contains(&only_words(&a.string)) || a.trade_id.iter().flatten().any(|id| keys.contains(id));
    let gives = |i: &BaseType| -> Vec<Augment> { i.augment.iter().flatten().filter(fits).cloned().collect() };
    let (bound, free): (Vec<BaseType>, Vec<BaseType>) =
        data.items("\"category\":\"SoulCore\"", &[]).partition(|i| tables.bound_augments.contains(&i.name));
    let free: Vec<Augment> = free.iter().flat_map(gives).collect();
    left.retain(|keys| !free.iter().any(|a| says(a, keys)));
    let is_free = |a: &Augment| free.iter().any(|f| f.string == a.string || f.trade_id.iter().flatten().any(|id| a.trade_id.iter().flatten().any(|own| own == id)));
    let (mut found, mut theirs) = (0, vec![]);
    for rune in &bound {
        // An item names these four instead of saying what they do.
        let by_name = lines.iter().any(|l| l.strip_prefix("Forged by the ") == Some(&rune.name));
        let own: Vec<Augment> = gives(rune).into_iter().filter(|a| !is_free(a)).collect();
        let by_lines = !own.is_empty() && own.iter().all(|a| left.iter().any(|keys| says(a, keys)));
        if by_name || by_lines {
            left.retain(|keys| !own.iter().any(|a| says(a, keys)));
            let pair = |i: usize| lines.get(i..i + 2).map(|w| w.join("\n"));
            let is_own = |l: &str| own.iter().any(|a| says(a, &keys(l)));
            for (i, l) in lines.iter().enumerate() {
                let named = by_name && l.strip_prefix("Forged by the ") == Some(&rune.name);
                let in_pair = pair(i).is_some_and(|p| is_own(&p)) || i > 0 && pair(i - 1).is_some_and(|p| is_own(&p));
                // Where another gives the same line: with its own numbers.
                let alike = || gives(rune).iter().any(|a| says(a, &keys(l)) && numbers_out(l).1 == a.values.iter().map(|v| v.abs()).collect::<Vec<_>>());
                if named || is_own(l) || in_pair || alike() { theirs.push(l.clone()) }
            }
            found += 1;
        }
    }
    (found, theirs)
}
/// The ids the trade site has for a rune's line.
pub(crate) fn rune_ids(data: &GameData, line: &str) -> Vec<String> { rune_stat(data, line).and_then(|s| Some(s.stat.trade.ids.get("rune")?.to_vec())).unwrap_or_default() }

/// Without its numbers and their signs.
fn only_words(text: &str) -> String {
    let words = text.split(|c: char| c.is_ascii_digit() || matches!(c, '#' | '+' | '-' | '.')).filter(|w| !w.is_empty());
    words.collect::<Vec<_>>().join("#").trim_matches('#').to_lowercase()
}

/// Quality doesn't raise Spirit in PoE 2, and every sceptre base has the same:
/// ticked only when mods raised it.
fn spirit_row(env: &Env, spirit: f64, range: f64) -> Result<StatFilter, Error> {
    let prop = prop_bounds(env.data, spirit, &SPIRIT, env.item)?;
    let raised = !prop.sources.is_empty() || prop_base(env.data, spirit, &SPIRIT, env.item)? < spirit - 0.5;
    let ticked = is(env.item, Sceptre) && raised;
    let prop = Prop { sources: prop.sources, ..Prop::new("Spirit: #", "item.spirit", Some(prop.roll), ticked) };
    let mut row = prop_row(env, prop, range)?;
    let tip = "Spirit: the base and its Spirit mods. Quality doesn't raise Spirit. Ticked only when mods raised it.";
    row.tip = Some(tip.into());
    Ok(row)
}

/// The gear runes and soul cores go in.
pub fn takes_rune_sockets(item: &ParsedItem) -> bool {
    matches!(
        item.category,
        Some(
            BodyArmour | Helmet | Gloves | Boots | Shield | Buckler | Focus | Bow | Crossbow | Claw | Dagger
                | Flail | Spear | Sceptre | Wand | Staff | Warstaff | Talisman | OneHandedAxe | OneHandedMace
                | OneHandedSword | TwoHandedAxe | TwoHandedMace | TwoHandedSword | Trap
        )
    )
}
/// What a base can have without corruption.
pub fn usual_rune_sockets(item: &ParsedItem) -> u32 {
    let two = matches!(
        item.category,
        Some(
            TwoHandedAxe | TwoHandedMace | TwoHandedSword | Staff | Warstaff | Talisman | Bow | Crossbow | BodyArmour
        )
    );
    if two { 2 } else { 1 }
}
/// The most one like it can have: an exceptional base has one more than usual, and corruption can add another.
pub fn most_rune_sockets(item: &ParsedItem) -> u32 { item.rune_sockets.unwrap_or(0).max(usual_rune_sockets(item) + 2) }

/// `base`: the base item preset, where nothing its mods or runes give is a row.
fn top_rows(env: &Env, range: f64, base: bool) -> Result<Vec<StatFilter>, Error> {
    let item = env.item;
    let mut rows = Vec::new();
    if let Some(spirit) = js::truthy(item.spirit).filter(|_| !base) {
        rows.push(spirit_row(env, spirit, range)?);
    }
    let sockets = item.rune_sockets.unwrap_or(0);
    // The trade site doesn't count a socket whose rune is there for good. With all of them so, there is nothing to ask for.
    let bound = if sockets > 0 { bound_sockets(env).min(sockets) } else { 0 };
    let open = sockets - bound;
    if open > 0 || sockets == 0 && takes_rune_sockets(item) {
        let usual = usual_rune_sockets(item);
        let extra = sockets > usual;
        let tip = if bound > 0 {
            format!("Augmentable sockets: {open} of its {sockets}. The trade site doesn't count one whose rune can't be replaced.")
        } else if extra {
            format!("More augmentable sockets than this base usually has ({usual}). Ticked for you.")
        } else {
            "Augmentable sockets, for runes and soul cores.".into()
        };
        let ref_ = "Augmentable Sockets: #";
        // By its name only, or without any: what the base usually has.
        let own = if item.raw_text == VIRTUAL || open == 0 { usual } else { open };
        rows.push(number_row(env, range, ref_, "item.rune_sockets", f64::from(own), extra, tip)?);
    }
    if let Some(n) = item.gem_sockets.filter(|&n| n > 0) {
        let tip = "Support gem sockets on this skill gem.".into();
        rows.push(number_row(env, range, "Gem Sockets: #", "item.gem_sockets", f64::from(n), false, tip)?);
    }
    rows.iter_mut().for_each(|r| r.fold = Some(Fold::Item));
    rows.extend(skill_rows(env, range)?);
    if !base {
        rows.extend(rune_rows(env, range)?);
    }
    Ok(rows)
}

/// A ticked Spirit row already counts the Spirit mods.
fn untick_spirit_mods(stats: &mut [FilterOrGroup]) {
    let is_spirit = |r: &StatFilter| r.trade_id.first().is_some_and(|id| id == "item.spirit");
    let spirit = stats.iter().find_map(|s| match s {
        FilterOrGroup::Row(r) if is_spirit(r) => Some(!r.disabled),
        _ => None,
    });
    if spirit != Some(true) {
        return;
    }
    // Asked for as the fractured mod, it's not the total that counts.
    let is_mod = |r: &StatFilter| SPIRIT.flat.contains(&r.stat_ref.as_str()) || SPIRIT.incr.contains(&r.stat_ref.as_str());
    if stats.iter().any(|s| matches!(s, FilterOrGroup::Row(r) if r.frac_lead && !r.disabled && is_mod(r))) {
        for stat in stats { if let FilterOrGroup::Row(row) = stat && is_spirit(row) { row.disabled = true } }
        return;
    }
    for stat in stats {
        if let FilterOrGroup::Row(row) = stat
            && (SPIRIT.flat.contains(&row.stat_ref.as_str()) || SPIRIT.incr.contains(&row.stat_ref.as_str()))
        {
            row.disabled = true;
        }
    }
}

/// A row whose every mod is desecrated (or crafted) wears that look.
pub(super) fn mark_origin(row: &mut StatFilter) {
    if row.origin.is_some() || row.is_kind(ModifierType::Pseudo) || row.tag == FilterTag::Property {
        return;
    }
    let Some(origin) = row.sources.first().and_then(|s| s.modifier.info.origin) else { return };
    if row.sources.iter().all(|s| s.modifier.info.origin == Some(origin)) {
        row.origin = Some(match origin {
            ModOrigin::Desecrated => Origin::Desecrated,
            ModOrigin::Crafted => Origin::Crafted,
        });
    }
}
fn mark_origins(stats: &mut [FilterOrGroup]) {
    for stat in stats {
        match stat {
            FilterOrGroup::Row(row) => mark_origin(row),
            FilterOrGroup::Group(group) => group.stats.iter_mut().for_each(mark_origin),
        }
    }
}

fn tweak_filters(item: &ParsedItem, filters: &mut ItemFilters, base: bool, like_mine: bool) {
    let own = |value, disabled| FilterNumeric { value, max: None, disabled, suggested: false };
    // A unique's granted skill gets its level from the item level.
    let levelled = item.granted_skills.iter().flatten().any(|line| parse_skill_line(line).is_some());
    if item.rarity == Some(ItemRarity::Unique) && filters.item_level.is_none() && levelled {
        filters.item_level = js::truthy(item.item_level).map(|level| own(level, true));
    }
    // A waystone's quality isn't something to ask for.
    if is(item, Map) && filters.quality.is_some_and(|q| q.suggested) {
        filters.quality = None;
    }
    // Trials: the area level is the item, not its item level.
    if ["Djinn Barya", "Inscribed Ultimatum"].contains(&item.info.ref_name.as_str())
        && let Some(level) = js::truthy(item.area_level)
    {
        if let Some(item_level) = &mut filters.item_level {
            item_level.disabled = true;
        }
        filters.area_level = Some(own(level, false));
    }
    if item.is_sanctified {
        filters.sanctified = Some(Switch { disabled: base || !like_mine, hidden: false });
    }
}

pub(super) fn add_rows(env: &Env, out: &mut Presets, opts: &Options) -> Result<(), Error> {
    let item = env.item;
    let range = opts.search_stat_range;
    // A magic waystone's numbers, as a rare one's: its own preset, first.
    if is(item, Map)
        && item.rarity == Some(ItemRarity::Magic)
        && item.waystone.is_some()
        && !out.presets.iter().any(|p| p.id == "filters.preset_pseudo")
    {
        let rows = exact_rows(env, &item.stats_by_type, range, Mode::Props)?;
        let own = FilterPreset {
            id: "filters.preset_pseudo",
            filters: create_filters(env.data, item, opts, true)?,
            stats: rows.into_iter().map(FilterOrGroup::Row).collect(),
        };
        out.active = own.id;
        out.presets.insert(0, own);
    }
    for preset in &mut out.presets {
        let base = preset.id == "filters.preset_base_item";
        tweak_filters(item, &mut preset.filters, base, opts.like_mine);
        use_mageblood(item, preset);
        mark_origins(&mut preset.stats);
        // A 1-use tablet never prices a 10-use one: on from the start, at its own uses.
        if let Some(uses) = preset.stats.iter_mut().find_map(|s| match s { FilterOrGroup::Row(r) if is_uses_box(r) => Some(r), _ => None }) {
            uses.disabled = false;
            if let Some(r) = &mut uses.roll { r.min = Some(r.value) }
        }
        // A tablet's rolls are asked for as they are, whatever the range in Settings.
        if is_tablet(item) {
            for f in preset.stats.iter_mut().flat_map(|s| match s { FilterOrGroup::Row(r) => std::slice::from_mut(r), FilterOrGroup::Group(g) => &mut g.stats[..] }) {
                let Some(r) = &mut f.roll else { continue };
                if r.min.is_some() { r.min = Some(r.value) }
                if r.max.is_some() { r.max = Some(r.value) }
            }
        }
        let rows = top_rows(env, range, base)?;
        if rows.is_empty() {
            continue;
        }
        // Under the item's own properties.
        let is_property = |s: &FilterOrGroup| matches!(s, FilterOrGroup::Row(r) if r.tag == FilterTag::Property);
        let at = preset.stats.iter().position(|s| !is_property(s)).unwrap_or(preset.stats.len());
        preset.stats.splice(at..at, rows.into_iter().map(FilterOrGroup::Row));
        untick_spirit_mods(&mut preset.stats);
    }
    Ok(())
}

// ------------------------------------------------------------ Mageblood

const LEGACY_REF: &str = "Legacy of #";
/// A belt rolls this many legacies.
pub const LEGACY_SLOTS: u32 = 4;

/// The belt's legacies ticked and its copies counted, in place of their rows.
fn use_mageblood(item: &ParsedItem, preset: &mut FilterPreset) {
    if item.info.ref_name != "Mageblood" {
        return;
    }
    let lines = item.stats_by_type.iter().filter(|c| c.stat.ref_ == LEGACY_REF).flat_map(|c| &c.sources);
    let own = lines.filter_map(|s| s.stat.roll.as_ref()).map(|r| r.value as u32).collect();
    let mut filter = MagebloodFilter { own, picks: vec![], extra: 0, copies_of_picks: true, disabled: false };
    filter.pick_own();
    preset.filters.mageblood = Some(filter);
    preset.stats.retain(|s| !matches!(s, FilterOrGroup::Row(r) if r.stat_ref == LEGACY_REF));
}

/// By the trade site's option number: each legacy and what it grants (the
/// game's own keyword text, shortened).
pub static LEGACIES: [(u32, &str, &str); 14] = [
    (1, "Amethyst", "+45% to Chaos Resistance"),
    (2, "Basalt", "150% increased Armour"),
    (3, "Bismuth", "+45% to all Elemental Resistances"),
    (4, "Diamond", "75% increased Critical Hit Chance"),
    (5, "Gold", "45% increased Rarity of Items found"),
    (6, "Granite", "+2000 to Armour"),
    (7, "Jade", "+2000 to Evasion Rating"),
    (8, "Quicksilver", "30% increased Movement Speed"),
    (9, "Ruby", "+60% to Fire Resistance, +5% to Maximum"),
    (10, "Sapphire", "+60% to Cold Resistance, +5% to Maximum"),
    (11, "Silver", "30% increased Skill Speed"),
    (12, "Stibnite", "150% increased Evasion Rating"),
    (13, "Sulphur", "60% increased Damage, Consecrated Ground while stationary"),
    (14, "Topaz", "+60% to Lightning Resistance, +5% to Maximum"),
];

impl MagebloodFilter {
    /// The legacies asked for. Off, it still knows the last ones.
    pub fn lit(&self) -> &[u32] { if self.disabled { &[] } else { &self.picks } }
    /// Each legacy with a line: the belt's own in its order, then the added ones.
    pub fn shown(&self) -> Vec<u32> {
        let mut out: Vec<u32> = vec![];
        for &id in self.own.iter().chain(&self.picks) { if !out.contains(&id) { out.push(id) } }
        out
    }
    /// How many of the belt's own lines repeat one of these.
    fn repeats(&self, of: &[u32]) -> u32 { of.iter().map(|id| self.own.iter().filter(|o| *o == id).count().saturating_sub(1) as u32).sum() }
    /// As many duplicates as the belt has of the ones asked for.
    pub fn own_duplicates(&self) -> u32 { self.repeats(self.lit()) }
    /// The most duplicates that fit beside them: only a legacy asked for can be a duplicate.
    pub fn room(&self) -> u32 { if self.lit().is_empty() { 0 } else { max_extra(self) } }
    pub fn duplicates(&self) -> u32 { self.extra.min(self.room()) }
    /// All 4 lines of a belt are asked for.
    pub fn is_full(&self) -> bool { self.lit().len() as u32 + self.duplicates() >= LEGACY_SLOTS }
    /// All it has, as it has them.
    pub fn pick_own(&mut self) {
        let mut picks = self.own.clone();
        picks.sort_unstable();
        picks.dedup();
        (self.extra, self.disabled) = (self.repeats(&picks), false);
        self.picks = picks;
    }
    /// Just this one.
    pub fn pick_only(&mut self, id: u32) { (self.picks, self.extra, self.copies_of_picks, self.disabled) = (vec![id], 0, true, false) }
    pub fn toggle(&mut self, id: u32) {
        self.copies_of_picks = true;
        if self.disabled {
            // The last one turned off comes back with its duplicates.
            if self.picks != [id] { (self.picks, self.extra) = (vec![id], self.repeats(&[id])) }
            self.disabled = false;
            return;
        }
        let had = self.own_duplicates();
        let off = self.picks.contains(&id);
        if off && self.picks.len() == 1 { self.disabled = true; return }
        if off { self.picks.retain(|p| *p != id) } else if self.picks.len() as u32 >= LEGACY_SLOTS { return } else { self.picks.push(id); self.picks.sort_unstable() }
        // The belt itself is still found: one that is off takes its duplicates along, and brings them back.
        if self.extra == had || off && self.extra < had { self.extra = if off { self.extra.min(self.own_duplicates()) } else { self.own_duplicates() } }
    }
    pub fn set_duplicates(&mut self, n: u32) {
        if n <= self.room() { (self.extra, self.copies_of_picks) = (n, true) }
    }
}

/// The most extra copies the ticks leave room for.
pub fn max_extra(filter: &MagebloodFilter) -> u32 {
    LEGACY_SLOTS.saturating_sub((filter.picks.len() as u32).max(1))
}
