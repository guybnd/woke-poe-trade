//! The request laid out for PoE 2's site (TypeScript's toPoe2Request). Filters
//! it has no place for (links, heist, blight...) are left out, so a search
//! never fails on them.

use serde_json::{Map, Value, json};

/// Where a PoE 1 filter goes; `None`: PoE 2's site hasn't got it.
fn place(group: &str, key: &str) -> Option<&'static str> {
    Some(match (group, key) {
        ("armour_filters", "ar" | "ev" | "es" | "block" | "ward")
        | ("weapon_filters", "dps" | "pdps" | "edps" | "crit" | "aps")
        | ("equipment_filters", "spirit" | "rune_sockets") => "equipment_filters",
        ("misc_filters", "ilvl" | "quality") | ("type_filters", "category" | "rarity") => "type_filters",
        (
            "misc_filters",
            "corrupted" | "fractured_item" | "gem_level" | "stack_size" | "identified" | "mirrored" | "gem_sockets"
            | "sanctified",
        )
        | ("map_filters", "area_level") => "misc_filters",
        ("req_filters", "lvl") => "req_filters",
        (
            "map_filters",
            "map_tier" | "map_packsize" | "map_iir" | "map_bonus" | "map_magic_monsters" | "map_rare_monsters"
            | "map_revives",
        ) => "map_filters",
        ("trade_filters", "price" | "collapse" | "indexed") => "trade_filters",
        _ => return None,
    })
}

/// Option stats PoE 2's site lists once per option: "<id>|<option>".
const OPTION_BY_ID: [&str; 4] = ["stat_448592698", "stat_3891355829", "stat_264262054", "stat_3831171903"];

fn option_in_id(filter: &mut Value) {
    let Some(id) = filter["id"].as_str().map(str::to_owned) else { return };
    let stat = id.split_once('.').map_or(id.as_str(), |(_, stat)| stat);
    if id.contains('|') || !OPTION_BY_ID.contains(&stat) {
        return;
    }
    let option = filter.get_mut("value").and_then(|v| v.as_object_mut()?.remove("option"));
    if let Some(option) = option {
        filter["id"] = format!("{id}|{option}").into();
    }
}

pub(super) fn lay_out(mut body: Value) -> Value {
    let query = &mut body["query"];
    let mut out = Map::new();
    if let Value::Object(groups) = query["filters"].take() {
        for (group, mut value) in groups {
            let Value::Object(filters) = value["filters"].take() else { continue };
            for (key, filter) in filters {
                if let Some(to) = place(&group, &key) {
                    out.entry(to).or_insert_with(|| json!({ "filters": {} }))["filters"][key] = filter;
                }
            }
        }
    }
    if let Some(types) = out.get_mut("type_filters") {
        let category = &mut types["filters"];
        let renamed = match category["category"]["option"].as_str() {
            Some("map") => Some("map.waystone"),
            Some("azmeri.charm") => Some("flask.charm"),
            _ => None,
        };
        if let Some(name) = renamed {
            category["category"]["option"] = name.into();
        }
    }
    // "Chaos or Divine" has no match there: any currency, a price range stays.
    if let Some(filters) = out.get_mut("trade_filters").and_then(|t| t["filters"].as_object_mut())
        && let Some(price) = filters.get_mut("price").and_then(Value::as_object_mut)
        && price.get("option").is_some_and(|o| o == "chaos_divine")
    {
        price.remove("option");
        if !price.contains_key("min") && !price.contains_key("max") {
            filters.remove("price");
        }
    }
    query["filters"] = out.into();
    for group in query["stats"].as_array_mut().into_iter().flatten() {
        group["filters"].as_array_mut().into_iter().flatten().for_each(option_in_id);
    }
    body
}
