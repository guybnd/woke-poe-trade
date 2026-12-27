//! The bulk exchange's request, and the entry a map trades under there
//! (TypeScript's pathofexile-bulk.ts, map-exchange.ts and bulk-sides.ts).

use super::request::number;
use crate::filters::item_filters::is;
use crate::filters::types::ItemFilters;
use serde_json::{Value, json};
use woke_core::js;
use woke_core::parser::item::{ItemRarity, ParsedItem};
use woke_core::parser::meta::ItemCategory;

/// The exchange's entry for a map: its tag, and its name on the button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapExchange {
    pub tag: String,
    pub label: String,
}

/// The implicit that puts a map in an entry of its own.
const BY_IMPLICIT: [(&str, &str, &str); 8] = [
    (
        "Map contains Al-Hezmin's Citadel\nItem Quantity increases amount of Rewards Al-Hezmin drops by 20% of its value",
        "al-hezmins-map",
        "Al-Hezmin's Citadel Map",
    ),
    (
        "Map contains Baran's Citadel\nItem Quantity increases amount of Rewards Baran drops by 20% of its value",
        "barans-map",
        "Baran's Citadel Map",
    ),
    (
        "Map contains Drox's Citadel\nItem Quantity increases amount of Rewards Drox drops by 20% of its value",
        "droxs-map",
        "Drox's Citadel Map",
    ),
    (
        "Map contains Veritania's Citadel\nItem Quantity increases amount of Rewards Veritania drops by 20% of its value",
        "veritanias-map",
        "Veritania's Citadel Map",
    ),
    ("Map is occupied by The Enslaver", "enslaver-map", "Enslaver-Occupied Map"),
    ("Map is occupied by The Eradicator", "eradicator-map", "Eradicator-Occupied Map"),
    ("Map is occupied by The Constrictor", "constrictor-map", "Constrictor-Occupied Map"),
    ("Map is occupied by The Purifier", "purifier-map", "Purifier-Occupied Map"),
];

pub fn map_exchange(item: &ParsedItem, poe2: bool) -> Option<MapExchange> {
    if !is(item, ItemCategory::Map)
        || item.rarity == Some(ItemRarity::Unique)
        || item.map_completion_reward.is_some()
        // Its mods are hidden: a guardian or the Originator's Memories could be there.
        || item.is_unidentified
    {
        return None;
    }
    let entry = |tag: &str, label: &str| Some(MapExchange { tag: tag.to_owned(), label: label.to_owned() });
    let name = item.info.ref_name.as_str();
    if poe2 {
        let tier = name.strip_prefix("Waystone (Tier ")?.strip_suffix(')')?;
        let digits = !tier.is_empty() && tier.bytes().all(|b| b.is_ascii_digit());
        return digits.then(|| MapExchange { tag: format!("waystone-{tier}"), label: name.to_owned() });
    }
    let own = match name {
        "Nightmare Map" => Some("nightmare-map"),
        "Vaal Temple Map" => Some("vaal-temple-map"),
        "Shaper Guardian Map" => Some("shaper-guardian-map"),
        _ => None,
    };
    if let Some(tag) = own {
        return entry(tag, &item.info.name);
    }
    let tier = js::truthy(item.map_tier)?;
    match name {
        "Blighted Map" => return entry(&format!("blighted-map-tier-{tier}"), &format!("Blighted Map (Tier {tier})")),
        "Blight-ravaged Map" if tier >= 14.0 => {
            return entry(&format!("blight-ravaged-map-tier-{tier}"), &format!("Blight-ravaged Map (Tier {tier})"));
        }
        "Map" => {}
        _ => return None,
    }
    let has = |ref_: &str| item.stats_by_type.iter().any(|c| c.stat.ref_ == ref_);
    if let Some((_, tag, label)) = BY_IMPLICIT.iter().find(|(ref_, ..)| has(ref_)) {
        return entry(tag, label);
    }
    // The Elder or Shaper without a guardian: no entry, and not a plain map.
    let influence = |id: &String| id.starts_with("implicit.stat_1792283443");
    if item.stats_by_type.iter().filter_map(|c| c.stat.trade.ids.get("implicit")).flatten().any(influence) {
        return None;
    }
    if has("Area is Influenced by the Originator's Memories") {
        return entry(&format!("zana-map-tier-{tier}"), &format!("Memory-Influenced Map (Tier {tier})"));
    }
    entry(&format!("map-tier-{tier}"), &format!("Map (Tier {tier})"))
}

/// The currencies the first search asks for: every one but the item itself.
pub fn have(item_name: &str, poe2: bool) -> Vec<&'static str> {
    let all: &[(&str, &'static str)] = if poe2 {
        &[("Exalted Orb", "exalted"), ("Divine Orb", "divine"), ("Chaos Orb", "chaos")]
    } else {
        &[("Divine Orb", "divine"), ("Chaos Orb", "chaos")]
    };
    all.iter().filter(|(name, _)| *name != item_name).map(|&(_, tag)| tag).collect()
}

/// `tag`: the item's trade tag, or its map entry's.
pub fn exchange_body(filters: &ItemFilters, tag: &str, have: &[&str]) -> Value {
    let status = match &filters.trade {
        t if t.offline => "any",
        t if t.online_in_league => "onlineleague",
        _ => "online",
    };
    let mut query = json!({ "have": have, "want": [tag], "status": { "option": status } });
    if let Some(stack) = filters.stack_size.filter(|s| !s.disabled) {
        query["minimum"] = number(stack.value);
    }
    json!({ "engine": "new", "query": query, "sort": { "have": "asc" } })
}
