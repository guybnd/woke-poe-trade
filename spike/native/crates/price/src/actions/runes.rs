//! PoE 2: the runes and soul cores that give a line on this item, for an
//! excluded rune line's hover text (TypeScript's augment-runes.ts).

use woke_core::GameData;
use woke_core::data::{BaseType, Namespace};
use woke_core::parser::item::ParsedItem;

/// Its class as the rune data names it ("One Hand Axe").
fn class_of(item: &ParsedItem) -> Option<String> {
    let name = item.category.as_ref()?.as_str();
    Some(match (name.strip_prefix("One-Handed "), name.strip_prefix("Two-Handed ")) {
        (Some(rest), _) => format!("One Hand {rest}"),
        (_, Some(rest)) => format!("Two Hand {rest}"),
        _ => name.to_owned(),
    })
}

/// The class names a rune line can name for this item; `None` is every one.
fn classes_of(data: &GameData, item: &ParsedItem) -> Option<Vec<String>> {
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

/// Some lines name a kind of shield.
fn shield_kinds(data: &GameData, item: &ParsedItem) -> &'static [&'static str] {
    let own = |b: &BaseType| b.tags.clone();
    let tags = item.unique_base.as_deref().and_then(own).or_else(|| {
        if item.info.namespace != Namespace::Unique { return own(&item.info) }
        let base = &item.info.unique.as_ref()?.base;
        data.items_by_ref(Namespace::Item, base)?.first().and_then(|b| own(b))
    });
    match tags {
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
