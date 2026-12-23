//! An item's lines no trade filter was found for (TypeScript's unique-no-trade.ts).
use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;
use woke_core::ParsedItem;
use woke_core::parser::item::{ItemRarity, UnknownModifier};
use woke_core::parser::meta::ItemCategory;
use woke_core::parser::modifiers::{ModifierMechanic, ModifierType};

/// The lines to list under the mods.
pub fn listed(item: &ParsedItem) -> &[UnknownModifier] {
    use ItemCategory::*;
    if matches!(item.category, Some(CapturedBeast | Sentinel | Map)) { &[] } else { &item.unknown_modifiers }
}

/// A line with "#" for its numbers and no roll ranges, so any roll of it matches.
pub fn no_trade_key(text: &str) -> String {
    static RANGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\(-?[0-9.]+--?[0-9.]+\)").unwrap());
    static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[0-9]+(?:\.[0-9]+)?").unwrap());
    let text = text.strip_suffix(" \u{2014} Unscalable Value").unwrap_or(text);
    NUMBER.replace_all(&RANGE.replace_all(text, ""), "#").trim().to_string()
}

/// A unique's own line the trade site has no stat for: nothing is wrong. `known`: the keys of all of them.
pub fn is_no_trade(item: &ParsedItem, line: &UnknownModifier, known: &HashSet<String>) -> bool {
    item.rarity == Some(ItemRarity::Unique) && line.kind == ModifierType::Explicit && line.mechanic != Some(ModifierMechanic::Foulborn)
        && known.contains(&no_trade_key(&line.text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys() {
        assert_eq!(no_trade_key("22(15-30)% increased x"), "#% increased x");
        assert_eq!(no_trade_key("+1.5(-2--1) to x \u{2014} Unscalable Value"), "+# to x");
    }

    #[test]
    fn only_a_uniques_own_line() {
        let known = HashSet::from(["Has # Sockets".to_string()]);
        let mut item = ParsedItem { rarity: Some(ItemRarity::Unique), ..Default::default() };
        let mut line = UnknownModifier { text: "Has 6 Sockets".into(), kind: ModifierType::Explicit, mechanic: None };
        assert!(is_no_trade(&item, &line, &known));
        line.mechanic = Some(ModifierMechanic::Foulborn);
        assert!(!is_no_trade(&item, &line, &known));
        line.mechanic = None;
        item.rarity = Some(ItemRarity::Rare);
        assert!(!is_no_trade(&item, &line, &known));
    }
}
