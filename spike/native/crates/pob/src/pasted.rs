//! Item text pasted into the overlay, made into the game's advanced copy
//! (Ctrl + Alt + C) so that the price check reads it: the game's own copies,
//! those of poe.ninja and trade sites (no "Item Class:" line, bare mod lines),
//! and Path of Building's (no separators, "Implicits: N"). Ported from
//! search/pasted-item.ts.
use crate::item;
use woke_core::GameData;
use woke_core::js::is_space;
use woke_core::parser::{modifiers::ModifierType, stats::parse_stat};

const SEPARATOR: &str = "--------";
const POB_RARITIES: [&str; 5] = ["NORMAL", "MAGIC", "RARE", "UNIQUE", "RELIC"];
/// Those whose sections the parser reads as mods.
const MOD_RARITIES: [&str; 4] = ["Normal", "Magic", "Rare", "Unique"];
const KINDS: [(&str, &str); 2] = [(" (crafted)", "{ Master Crafted Modifier }"), (" (fractured)", "{ Fractured Modifier }")];
/// They stand in for an unrevealed mod and have no stat.
const VEILED: [&str; 2] = ["Veiled Prefix", "Veiled Suffix"];
/// The longest stat text, in lines, tried when plain mod lines are put together.
const MAX_STAT_LINES: usize = 4;
/// Sections of one line that aren't mods.
const FLAGS: [&str; 16] = [
    "Corrupted", "Mirrored", "Split", "Unidentified", "Unmodifiable", "Foulborn", "Synthesised Item", "Shaper Item", "Elder Item", "Crusader Item", "Hunter Item", "Redeemer Item",
    "Warlord Item", "Searing Exarch Item", "Eater of Worlds Item", "Fractured Item",
];

fn end(s: &str) -> &str { s.trim_end_matches(is_space) }
fn rarity(line: &str) -> Option<&str> {
    let head = line.get(..7).filter(|h| h.eq_ignore_ascii_case("rarity:"))?;
    Some(line[head.len()..].trim_matches(is_space)).filter(|r| !r.is_empty())
}
fn counts_implicits(line: &str) -> bool {
    end(line).strip_prefix("Implicits:").map(|n| n.trim_start_matches(is_space)).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}
fn is_heading(line: &str) -> bool { line.len() >= 4 && line.starts_with("{ ") && line.ends_with(" }") }
fn title_case(s: &str) -> String {
    let mut inside = false;
    s.to_lowercase().chars().map(|c| {
        let word = c.is_ascii_alphanumeric() || c == '_';
        let first = !std::mem::replace(&mut inside, word) && word;
        if first { c.to_ascii_uppercase() } else { c }
    }).collect()
}

/// The game's copy text, or none when what was pasted isn't an item.
pub fn item_text(data: &GameData, text: &str) -> Option<String> {
    // Out of chat or a code block lines can come indented, and web pages copy fixed spaces.
    let text = text.replace('\u{a0}', " ");
    let mut lines: Vec<&str> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).trim_start_matches(is_space)).collect();
    let blank = lines.iter().take_while(|l| l.is_empty()).count();
    lines.drain(..blank);
    while lines.last().is_some_and(|l| l.is_empty()) { lines.pop(); }
    if lines.len() < 2 { return None }

    if lines.iter().any(|l| end(l) == SEPARATOR) {
        let normal = lines.iter().map(|l| {
            if end(l) == SEPARATOR { return SEPARATOR.to_string() }
            // "Rarity: RARE", as PoB and some sites write it.
            rarity(l).filter(|r| *r == r.to_uppercase()).map_or(l.to_string(), |r| format!("Rarity: {}", title_case(r)))
        }).collect();
        return Some(with_headings(data, normal).join("\n"));
    }
    // PoB's starts at the rarity and always counts its implicits.
    if rarity(lines[0]).is_none() || !lines.iter().any(|l| counts_implicits(l)) { return None }
    let item = item::read(&lines.join("\n"), &[]);
    (!item.name.is_empty() && POB_RARITIES.contains(&item.rarity.as_str())).then(|| item.game_text())
}

/// A plain copy marks implicits "(implicit)" and leaves explicits bare, but the
/// parser only reads mods under headings. Each stat gets its own: lines under
/// one are one mod, which keeps one value per stat.
fn with_headings(data: &GameData, lines: Vec<String>) -> Vec<String> {
    if lines.iter().any(|l| is_heading(end(l))) { return lines }
    if !lines.iter().find_map(|l| rarity(l)).is_some_and(|r| MOD_RARITIES.contains(&r)) { return lines }
    let mut sections: Vec<Vec<String>> = lines.split(|l| l == SEPARATOR).map(<[String]>::to_vec).collect();
    // Mods come after the item level.
    let Some(start) = sections.iter().position(|s| s.iter().any(|l| l.starts_with("Item Level:"))) else { return lines };

    let mut explicits_done = false;
    for own in &mut sections[start + 1..] {
        let section: Vec<String> = own.iter().map(|l| end(l).to_string()).collect();
        if section.is_empty() { continue }
        let is_flag = |l: &String| FLAGS.contains(&l.as_str());
        if let Some(bare) = section.iter().map(|l| l.strip_suffix(" (implicit)").map(str::to_string)).collect::<Option<Vec<_>>>() {
            *own = stats(data, &bare, ModifierType::Implicit).0.into_iter().flat_map(|g| std::iter::once("{ Implicit Modifier }".to_string()).chain(g)).collect();
        } else if section.iter().all(|l| l.ends_with(" (enchant)") || l.ends_with(" (scourge)") || is_flag(l)) {
            continue
        } else if !explicits_done {
            // The explicits are the first section with a stat in it. Before them may be
            // "Monster Level" on a map; without them, a flask's or jewel's description;
            // after them, a unique's flavour text and notes.
            let mut kinds: Vec<(String, &str)> = vec![];
            let mods: Vec<String> = section.iter().filter(|l| !is_flag(l) && !VEILED.contains(&l.as_str())).map(|l| {
                let Some((bare, heading)) = KINDS.iter().find_map(|(mark, heading)| Some((l.strip_suffix(mark)?, *heading))) else { return l.clone() };
                kinds.push((bare.into(), heading));
                bare.into()
            }).collect();
            let (groups, matched) = stats(data, &mods, ModifierType::Explicit);
            if !matched { continue }
            explicits_done = true;
            *own = groups.into_iter().flat_map(|g| {
                let heading = kinds.iter().rev().find(|k| k.0 == g[0]).map_or("{ Unique Modifier }", |k| k.1);
                std::iter::once(heading.to_string()).chain(g)
            }).chain(section.iter().filter(|l| is_flag(l)).cloned()).collect();
        }
    }
    let mut out = vec![];
    for (i, s) in sections.into_iter().enumerate() {
        if i > 0 { out.push(SEPARATOR.to_string()) }
        out.extend(s);
    }
    out
}

/// Lines put together into stats as the parser will match them, and whether any did.
fn stats(data: &GameData, lines: &[String], kind: ModifierType) -> (Vec<Vec<String>>, bool) {
    let (mut groups, mut matched, mut start) = (vec![], false, 0);
    while start < lines.len() {
        let long = (1..=MAX_STAT_LINES.min(lines.len() - start)).find(|n| {
            let text = lines[start..start + n].join("\n");
            let bare = text.strip_suffix(data.strings.unscalable_value);
            matches!(parse_stat(data, bare.unwrap_or(&text), bare.is_some(), kind, None), Ok(Some(_)))
        });
        matched |= long.is_some();
        let n = long.unwrap_or(1);
        groups.push(lines[start..start + n].to_vec());
        start += n;
    }
    (groups, matched)
}
