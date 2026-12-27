//! Magic gear starts its search on its category, or on its base where the
//! player chose that for its item group (TypeScript's magic-base.ts).

use super::types::FilterPreset;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::meta::ItemCategory::*;

/// The price check widget's `wokeMagicBase`.
#[derive(Debug, Clone, PartialEq)]
pub enum MagicBase {
    Never,
    /// Only these groups start on their base.
    Groups(Vec<String>),
    Always,
}

pub fn magic_base_group(item: &ParsedItem) -> Option<&'static str> {
    if item.rarity != Some(ItemRarity::Magic) {
        return None;
    }
    Some(match item.category.as_ref()? {
        c if c.is_weapon() => "weapons",
        BodyArmour => "body",
        Helmet => "helmets",
        Gloves => "gloves",
        Boots => "boots",
        Shield | Focus | Buckler | Quiver => "offhand",
        Ring => "rings",
        Amulet => "amulets",
        Belt => "belts",
        Jewel | AbyssJewel => "jewels",
        _ => return None,
    })
}

/// Only searches that would open on the category; the others keep their start.
pub fn apply_magic_base(item: &ParsedItem, presets: &mut [FilterPreset], choice: &MagicBase) {
    let Some(group) = magic_base_group(item) else { return };
    let base = match choice {
        MagicBase::Never => false,
        MagicBase::Always => true,
        MagicBase::Groups(groups) => groups.iter().any(|g| g == group),
    };
    for relaxed in presets.iter_mut().filter_map(|p| p.filters.search_relaxed.as_mut()) {
        if !relaxed.disabled {
            relaxed.magic_group = Some(group.to_owned());
            relaxed.disabled = base;
        }
    }
}
