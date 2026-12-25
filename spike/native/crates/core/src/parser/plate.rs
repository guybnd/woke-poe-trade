//! The name on an item's copy, for one the data doesn't know yet (item-lookup/lookup.ts `namePlateItem`).
use super::steps::without_markup;

/// What its page on the wiki is called. None: not an item's copy, or the name
/// has a magic item's affixes in it.
pub fn plate_name(copy: &str) -> Option<String> {
    let lines = || copy.lines().map(str::trim);
    let mut blocks = vec![vec![]];
    for l in lines() {
        if l.starts_with("--------") { blocks.push(vec![]) } else if let l = without_markup(l) && !l.is_empty() { blocks.last_mut()?.push(l) }
    }
    let mut plate = std::mem::take(&mut blocks[0]);
    if plate.first().is_some_and(|l| l.starts_with("Item Class: ")) { plate.remove(0); }
    // PoE 2: the name is in the next block when the character can't use the item.
    if plate.len() == 2 && plate[1].starts_with("You cannot use this item") {
        plate.pop();
        plate.extend(blocks.into_iter().nth(1).unwrap_or_default());
    }
    let rarity = plate.first()?.strip_prefix("Rarity: ")?;
    let name = plate.get(1)?.as_str();
    let after = |s: &'static str, from| str::strip_prefix(from, s).unwrap_or(from);
    Some(match (rarity, plate.get(2)) {
        ("Magic", _) if !lines().any(unidentified) => return None,
        ("Rare", Some(base)) => after("Exceptional ", base),
        ("Normal", _) => after("Exceptional ", after("Superior ", name)),
        _ => name,
    }.to_owned())
}
fn unidentified(line: &str) -> bool {
    line.strip_prefix("Unidentified").is_some_and(|r| r.is_empty() || r.strip_prefix(" (Tier ").and_then(|r| r.strip_suffix(')')).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())))
}

#[cfg(test)]
mod tests {
    use super::plate_name;
    fn is(copy: &str, name: Option<&str>) { assert_eq!(plate_name(copy).as_deref(), name, "{copy}") }

    /// The same copies as renderer/test/woke/item-lookup.test.ts.
    #[test]
    fn names_the_page_as_today() {
        is("Item Class: Belts\r\nRarity: Unique\r\nMade Up Cord\r\nLeather Belt\r\n--------\r\nItem Level: 84\r\n", Some("Made Up Cord"));
        is("Rarity: Rare\nDoom Loop\nLeather Belt\n--------\nItem Level: 84", Some("Leather Belt"));
        is("Rarity: Rare\nDoom Loop\nExceptional Vaal Tower Shield", Some("Vaal Tower Shield"));
        is("Rarity: Normal\nSuperior Made Up Belt\n--------\nQuality: +20%", Some("Made Up Belt"));
        is("Rarity: Unique\n<<set:MS>><<set:M>><<set:S>>Made Up Cord", Some("Made Up Cord"));
        is("Item Class: Helmets\nRarity: Unique\nYou cannot use this item. Its stats will be ignored\n--------\nThe Made Up Crown\nFur Hood", Some("The Made Up Crown"));
    }
    #[test]
    fn has_none_for_a_magic_name_or_another_text() {
        is("Rarity: Magic\nSmouldering Made Up Belt of the Whale\n--------\nItem Level: 84", None);
        for u in ["Unidentified", "Unidentified (Tier 2)"] { is(&format!("Rarity: Magic\r\nMade Up Belt\r\n--------\r\n{u}\r\n"), Some("Made Up Belt")) }
        for t in ["", "hello", "Rarity: Rare\n--------", "--------\nRarity: Rare\nDoom Loop"] { is(t, None) }
    }
}
