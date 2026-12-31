//! A listed item as the game's advanced item text, to paste into Path of
//! Building or read as a price check (TypeScript's pob-builds/item-text.ts).
use super::tip::TipItem;

pub fn pob_text(t: &TipItem) -> String {
    let rarity = match t.rarity { "MAGIC" => "Magic", "RARE" => "Rare", "UNIQUE" | "RELIC" => "Unique", _ => "Normal" };
    let mut parts: Vec<Vec<String>> = vec![];
    let mut head = vec!["Item Class: Build item".into(), format!("Rarity: {rarity}"), t.name.clone()];
    if !t.base.is_empty() {
        // Some bases are told apart in brackets: "Two-Stone Ring (Fire/Cold)".
        let plain = t.base.strip_suffix(')').and_then(|b| b.rsplit_once('(')).map_or(t.base.as_str(), |(b, _)| b.trim_end());
        head.push(plain.into());
    }
    parts.push(head);
    let mut props = vec![];
    if let Some(q) = t.quality { props.push(format!("Quality: +{q}% (augmented)")) }
    for (word, v) in [("Armour", t.armour), ("Evasion Rating", t.evasion), ("Energy Shield", t.energy_shield), ("Ward", t.ward)] {
        props.extend(v.map(|v| format!("{word}: {v}")));
    }
    parts.push(props);
    parts.push(if t.sockets.is_empty() { vec![] } else { vec![format!("Sockets: {} ", t.sockets)] });
    parts.push(t.item_level.filter(|l| *l > 0.).map(|l| format!("Item Level: {l}")).into_iter().collect());
    let (enchants, rest): (Vec<&String>, Vec<&String>) = t.implicits.iter().enumerate().fold((vec![], vec![]), |(mut e, mut r), (i, l)| { if i < t.enchant_lines || l.starts_with("Allocates ") { e.push(l) } else { r.push(l) } (e, r) });
    let (skills, implicits): (Vec<&String>, Vec<&String>) = rest.into_iter().partition(|l| l.starts_with("Grants Skill: "));
    parts.push(enchants.into_iter().map(|l| format!("{l} (enchant)")).collect());
    parts.push(skills.into_iter().cloned().collect());
    if !implicits.is_empty() { parts.push(std::iter::once("{ Implicit Modifier }".to_string()).chain(implicits.into_iter().cloned()).collect()) }
    // A heading on every line: lines under one heading read as one mod.
    parts.push(t.mods.iter().enumerate().flat_map(|(i, line)| {
        let heading = match t.mod_kinds.get(i) { Some(&"crafted") => "{ Master Crafted Modifier }", Some(&"fractured") => "{ Fractured Modifier }", Some(&"cultivated") => "{ Vaal Unique Modifier }", _ => "{ Unique Modifier }" };
        [heading.to_string(), line.clone()]
    }).collect());
    parts.push(t.influences.iter().map(|n| format!("{n} Item")).collect());
    if t.corrupted { parts.push(vec![if t.twice_corrupted { "Twice Corrupted" } else { "Corrupted" }.into()]) }
    if t.mirrored { parts.push(vec!["Mirrored".into()]) }
    parts.iter().filter(|p| !p.is_empty()).map(|p| p.join("\n")).collect::<Vec<_>>().join("\n--------\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ring_as_game_text() {
        let t = TipItem {
            rarity: "RARE", name: "Woe Loop".into(), base: "Two-Stone Ring (Fire/Cold)".into(), implicits: vec!["+12% to Fire Resistance".into(), "Allocates Wicked Pall".into()],
            mods: vec!["+40 to maximum Life".into(), "+10 to Strength".into()], mod_kinds: vec!["", "crafted"], item_level: Some(84.), corrupted: true, ..TipItem::default()
        };
        assert_eq!(pob_text(&t), "Item Class: Build item\nRarity: Rare\nWoe Loop\nTwo-Stone Ring\n--------\nItem Level: 84\n--------\nAllocates Wicked Pall (enchant)\n--------\n{ Implicit Modifier }\n+12% to Fire Resistance\n--------\n{ Unique Modifier }\n+40 to maximum Life\n{ Master Crafted Modifier }\n+10 to Strength\n--------\nCorrupted\n");
    }

    /// A listed item is checked as the item itself is: its corruption enchantment as one, its cultivated mod as one.
    #[test]
    fn what_vaal_orbs_did() {
        let item = serde_json::json!({ "rarity": "Unique", "name": "Glimpse of Chaos", "typeLine": "Tribal Mask", "ilvl": 81, "corrupted": true, "enchantMods": ["10% increased Block chance"],
            "implicitMods": ["+5 to Strength"], "explicitMods": [{ "description": "+112 to maximum Energy Shield", "flags": { "mutated": true } }, "33% increased Fire Damage"] });
        let text = pob_text(&crate::table::tip::tip_item(&item).unwrap());
        assert!(text.contains("10% increased Block chance (enchant)\n--------\n{ Implicit Modifier }\n+5 to Strength\n--------\n{ Vaal Unique Modifier }\n+112 to maximum Energy Shield\n{ Unique Modifier }\n33% increased Fire Damage\n"), "{text}");
    }
}
