//! A line's words with their colours, and its numbers put in.
use crate::filters::types::{FilterTag, Range, StatFilter};
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::modifiers::{ModifierMechanic as M, ModifierType as T};
use woke_core::parser::stats::searched_number;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Word { Fire, Cold, Lightning, Chaos, Physical, Life, Mana, EnergyShield, Poison, Bleed }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Plain,
    Word(Word),
    /// A number of the item's.
    Roll,
    /// A number's range, "(30-46)".
    Range,
}

/// (word, may end in, colour). As in the game's text: capitalised only.
const WORDS: &[(&str, &[&str], Word)] = &[
    ("Energy Shield", &[""], Word::EnergyShield),
    ("Fire", &[""], Word::Fire),
    ("Cold", &[""], Word::Cold),
    ("Lightning", &[""], Word::Lightning),
    ("Chaos", &[""], Word::Chaos),
    ("Physical", &[""], Word::Physical),
    ("Life", &[""], Word::Life),
    ("Mana", &[""], Word::Mana),
    ("Ignit", &["e", "es", "ed", "ing", "ion"], Word::Fire),
    ("Scorch", &["", "es", "ed", "ing"], Word::Fire),
    ("Shock", &["", "ed", "s", "ing"], Word::Lightning),
    ("Electrocut", &["e", "es", "ed", "ion"], Word::Lightning),
    ("Freez", &["e", "es", "ed", "ing"], Word::Cold),
    ("Frozen", &[""], Word::Cold),
    ("Chill", &["", "ed", "s", "ing"], Word::Cold),
    ("Poison", &["", "ed", "s", "ous"], Word::Poison),
    ("Bleed", &["", "ing", "s"], Word::Bleed),
];

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// "Skills Fire an additional Projectile", "Attacks that Fire Projectiles": what they do, not the damage.
/// `after`: what comes after the word. Only a space: a number is put in there.
pub fn fires(after: &str) -> bool {
    let mut words = after.split_ascii_whitespace().skip_while(|w| matches!(*w, "an" | "additional") || w.starts_with(['#', '+']) || w.starts_with(|c: char| c.is_ascii_digit()));
    words.next().map_or(after.ends_with(' '), |w| w.starts_with("Projectile"))
}

/// The coloured word at the start of `text`, and its length.
fn word_at(text: &str) -> Option<(usize, Word)> {
    WORDS.iter().find_map(|(stem, ends, word)| {
        let rest = text.strip_prefix(stem)?;
        let end = ends.iter().find(|e| rest.strip_prefix(**e).is_some_and(|r| !r.starts_with(is_word)))?;
        (*stem != "Fire" || !fires(rest)).then_some((stem.len() + end.len(), *word))
    })
}

/// "130(120-149)" at the start of `text`: where the number ends and where the range does.
fn rolled_at(text: &str) -> Option<(usize, usize)> {
    let number = text.find(|c: char| !(c.is_ascii_digit() || c == ',' || c == '.')).unwrap_or(text.len());
    if !text.starts_with(|c: char| c.is_ascii_digit()) || text[..number].ends_with('.') {
        return None;
    }
    let inner = text[number..].strip_prefix('(')?;
    let close = inner.find(')')?;
    let (low, high) = inner[..close].char_indices().skip(1).find(|(_, c)| *c == '-').map(|(i, _)| (&inner[..i], &inner[i + 1..close]))?;
    let plain = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit() || c == '.');
    (plain(low.strip_prefix('-').unwrap_or(low)) && plain(high)).then_some((number, number + close + 2))
}

/// Splits a text into plain and coloured pieces, added to `out`.
pub fn words(text: &str, out: &mut Vec<(String, Part)>) {
    let mut plain = 0;
    let mut at = 0;
    let mut before = None;
    while let Some(c) = text[at..].chars().next() {
        let rest = &text[at..];
        let edge = !before.is_some_and(is_word);
        if let Some((len, word)) = edge.then(|| word_at(rest)).flatten() {
            if at > plain { out.push((text[plain..at].into(), Part::Plain)) }
            out.push((rest[..len].into(), Part::Word(word)));
            before = rest[..len].chars().next_back();
            at += len;
            plain = at;
        } else if let Some((number, end)) = rolled_at(rest).filter(|_| !before.is_some_and(|c| c.is_ascii_digit())) {
            if at > plain { out.push((text[plain..at].into(), Part::Plain)) }
            out.push((rest[..number].into(), Part::Roll));
            out.push((rest[number..end].into(), Part::Range));
            before = Some(')');
            at += end;
            plain = at;
        } else {
            before = Some(c);
            at += c.len_utf8();
        }
    }
    if plain < text.len() { out.push((text[plain..].into(), Part::Plain)) }
}

/// A line's text cut at its "#"s: the pieces between, and each one's sign ("+", "-" or none).
fn slots(text: &str) -> (Vec<&str>, Vec<&str>) {
    let (mut pieces, mut signs, mut from) = (Vec::new(), Vec::new(), 0);
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let signed = matches!(bytes[i], b'+' | b'-') && bytes.get(i + 1) == Some(&b'#');
        if (signed || bytes[i] == b'#') && (i == 0 || bytes[i - 1] != b'#') {
            pieces.push(&text[from..i]);
            signs.push(if signed { &text[i..i + 1] } else { "" });
            i += 1 + signed as usize;
            from = i;
        } else {
            i += 1;
        }
    }
    pieces.push(&text[from..]);
    (pieces, signs)
}

#[derive(Debug, Clone, PartialEq)]
pub struct LineRanges {
    /// One for each number of the line; `None` where it doesn't roll.
    pub ranges: Vec<Option<Range>>,
    /// Rolled near the top.
    pub top: bool,
}

/// The line as the game writes it, in coloured pieces.
pub fn line(text: &str, roll: Option<f64>, pair: Option<[f64; 2]>, ranges: Option<&LineRanges>, poe2: bool) -> Vec<(String, Part)> {
    let mut out = Vec::new();
    let (pieces, signs) = slots(text);
    // PoE 2's stat wording drops the plus the game shows on the item.
    let plus_lead = poe2 && (text.starts_with("# to ") || text.starts_with("#% to "));
    let last = pieces.len() - 1;
    for (i, piece) in pieces.into_iter().enumerate() {
        words(piece, &mut out);
        if i == last { break }
        match pair.and_then(|p| p.get(i).copied()).or(roll) {
            Some(v) => {
                let plus = (signs[i] == "+" || (i == 0 && plus_lead)) && v >= 0.;
                out.push((format!("{}{v}", if plus { "+" } else { "" }), Part::Roll));
            }
            None => out.push(("#".into(), Part::Plain)),
        }
        if let Some(r) = ranges.and_then(|r| r.ranges.get(i).copied().flatten()) {
            out.push((format!("({}-{})", r.min, r.max), Part::Range));
        }
    }
    out
}

/// Both numbers of an "Adds # to #" line, summed over its mods, since the roll is their average.
pub fn roll_pair(f: &StatFilter) -> Option<[f64; 2]> {
    let one = f.sources.first()?;
    let first = searched_number(&one.stat.stat, &one.stat.translation.string).is_some();
    if first {
        if f.sources.len() != 1 || one.stat.translation.negate == Some(true) { return None }
    } else if !f.text.contains("# to #") {
        return None;
    }
    let mut sum = [0., 0.];
    for s in &f.sources {
        let roll = s.stat.roll.as_ref()?;
        let pair = roll.pair?;
        // Scaled by a catalyst: it shows its average.
        if s.contributes?.value != roll.value { return None }
        sum = [sum[0] + pair[0], sum[1] + pair[1]];
    }
    Some(sum)
}

const TOP_LINE_PCT: f64 = 90.;

fn is_unique_mod_line(f: &StatFilter) -> bool {
    !f.sources.is_empty() && match f.tag {
        FilterTag::Type(t) => matches!(t, T::Explicit | T::Implicit),
        FilterTag::Mechanic(m) => m == M::Foulborn || m.as_str().starts_with("explicit-"),
        _ => false,
    }
}

/// How far up its range a unique's line rolled, 0 to 100.
pub fn unique_roll_pct(f: &StatFilter, item: &ParsedItem) -> Option<f64> {
    if item.rarity != Some(ItemRarity::Unique) || item.rolls_from_data { return None }
    let roll = f.roll.as_ref()?;
    roll.bounds?;
    let goodness = roll.goodness?;
    is_unique_mod_line(f).then(|| (goodness.clamp(0., 1.) * 100.).round())
}

/// A unique line's ranges, as the game's Alt view shows them.
pub fn line_ranges(f: &StatFilter, item: &ParsedItem) -> Option<LineRanges> {
    let pct = unique_roll_pct(f, item)?;
    let [src] = &f.sources[..] else { return None };
    let raw = src.stat.roll.as_ref()?;
    if f.roll.as_ref()?.is_negated || src.stat.translation.negate == Some(true) { return None }
    let ranges = raw.ranges.as_ref()?;
    // The copy's ranges are the unscaled ones.
    if src.contributes.is_some_and(|c| c.value != raw.value) { return None }
    if slots(&f.text).1.len() != ranges.len() { return None }
    let ranges = ranges.iter().map(|r| (r.min != r.max).then_some(Range { min: r.min, max: r.max })).collect();
    Some(LineRanges { ranges, top: pct >= TOP_LINE_PCT })
}

/// What the app calls its own rows ("item.armour"); `None` for a row with its own text.
fn own_label(id: &str) -> Option<&'static str> {
    Some(match id {
        "item.base_percentile" => "Base Percentile: #%",
        "item.armour" => "Armour: #",
        "item.evasion_rating" => "Evasion Rating: #",
        "item.energy_shield" => "Energy Shield: #",
        "item.ward" => "Ward: #",
        "item.block" => "Block: #%",
        "item.total_dps" => "Total DPS: #",
        "item.physical_dps" => "Physical DPS: #",
        "item.elemental_dps" => "Elemental DPS: #",
        "item.crit" => "Critical Strike Chance: #%",
        "item.aps" => "Attacks per Second: #",
        "item.map_item_quantity" => "Item Quantity: #%",
        "item.map_atlas_drops" => "Atlas Drops: #%",
        "item.map_item_rarity" => "Item Rarity: #%",
        "item.map_pack_size" => "Monster Pack Size: #%",
        "item.mercenary_6link" => "6-Link with # Support Gems of Tier 3",
        "item.heist_job_lockpicking" => "Requires Lockpicking (Level #)",
        "item.heist_job_bruteforce" => "Requires Brute Force (Level #)",
        "item.heist_job_perception" => "Requires Perception (Level #)",
        "item.heist_job_demolition" => "Requires Demolition (Level #)",
        "item.heist_job_counterthaumaturgy" => "Requires Counter-Thaumaturgy (Level #)",
        "item.heist_job_trapdisarmament" => "Requires Trap Disarmament (Level #)",
        "item.heist_job_agility" => "Requires Agility (Level #)",
        "item.heist_job_deception" => "Requires Deception (Level #)",
        "item.heist_job_engineering" => "Requires Engineering (Level #)",
        "item.heist_target_priceless" => "Heist Target: Priceless",
        "item.heist_wings_revealed" => "Wings Revealed: #",
        "item.heist_wings_total" => "Total Wings: #",
        "item.memory_strands" => "Memory Strands: #",
        "item.stored_experience" => "Stored Experience: #M",
        "item.chart_sulphur" => "Dead Man's Sulphur: #%",
        _ => return None,
    })
}

/// The text a row shows, before its numbers go in.
pub fn row_text(f: &StatFilter) -> String {
    match f.trade_id.first().map(String::as_str) {
        Some("item.has_empty_modifier") => empty_label(f),
        Some(id) => own_label(id).unwrap_or(&f.text).into(),
        None => f.text.clone(),
    }
}

/// The open-affix row names how many slots it searches for.
fn empty_label(f: &StatFilter) -> String {
    let own = f.text.strip_prefix("1 Empty ").is_some_and(|r| {
        matches!(r, "Modifier" | "Prefix" | "Suffix" | "or Crafted Prefix" | "or Crafted Suffix")
    });
    let label = if own { f.text.as_str() } else { "1 Empty or Crafted Modifier" };
    let n = f.roll.as_ref().and_then(|r| r.min).filter(|n| *n >= 1.).map_or(1., f64::floor);
    if n == 1. { return label.into() }
    let label = label.replacen('1', &n.to_string(), 1);
    if label.ends_with("Modifier") { label + "s" } else { label + "es" }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(parts: &[(String, Part)]) -> String {
        parts.iter().map(|(t, p)| match p {
            Part::Plain => t.clone(),
            Part::Word(w) => format!("[{w:?}:{t}]"),
            Part::Roll => format!("<{t}>"),
            Part::Range => format!("{{{t}}}"),
        }).collect()
    }

    #[test]
    fn coloured_words() {
        let split = |t: &str| { let mut out = vec![]; words(t, &mut out); show(&out) };
        assert_eq!(split("Adds Fire Damage to Ignited enemies"), "Adds [Fire:Fire] Damage to [Fire:Ignited] enemies");
        assert_eq!(split("Monsters fire 2 additional Projectiles"), "Monsters fire 2 additional Projectiles");
        for t in ["Grenade Skills Fire an additional Projectile", "Skills Fire 2 additional Projectiles for 4 seconds", "Attacks that Fire Projectiles Consume up to 1 additional Steel Shard"] { assert_eq!(split(t), t) }
        assert_eq!(split("+30% to Fire and Cold Resistances"), "+30% to [Fire:Fire] and [Cold:Cold] Resistances");
        assert_eq!(split("maximum Energy Shield, Lifes"), "maximum [EnergyShield:Energy Shield], Lifes");
        assert_eq!(split("+130(120-149) to maximum Life"), "+<130>{(120-149)} to maximum [Life:Life]");
        assert_eq!(split("-5(-8-4)%"), "-<5>{(-8-4)}%");
    }

    #[test]
    fn numbers_go_in() {
        let l = |t, roll, pair, poe2| show(&line(t, roll, pair, None, poe2));
        assert_eq!(l("+# to maximum Life", Some(120.), None, false), "<+120> to maximum [Life:Life]");
        assert_eq!(l("+# to maximum Life", Some(-3.), None, false), "<-3> to maximum [Life:Life]");
        assert_eq!(l("Adds # to # Damage", Some(45.), Some([30., 60.]), false), "Adds <30> to <60> Damage");
        assert_eq!(l("# to Strength", Some(9.), None, true), "<+9> to Strength");
        assert_eq!(l("# to Strength", None, None, true), "# to Strength");
        assert_eq!(l("Grenade Skills Fire # additional Projectiles", Some(2.), None, true), "Grenade Skills Fire <2> additional Projectiles");
        assert_eq!(l("No numbers", Some(1.), None, false), "No numbers");
    }
}
