//! A search for the trade site is written in PoE 1's layout in both games. PoE 2's site has the same filters in other
//! places: this is the one table of where each goes, for the price check and every tool with a search of its own. Filters
//! it has no place for (links, heist, blight...) are left out, so a search never fails on them.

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
        ("trade_filters", "price" | "collapse" | "indexed" | "account") => "trade_filters",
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
    let option = filter.get_mut("value").and_then(|v| v.as_object_mut()?.shift_remove("option"));
    match option {
        Some(Value::String(option)) => filter["id"] = format!("{id}|{option}").into(),
        Some(option) if !option.is_null() => filter["id"] = format!("{id}|{option}").into(),
        _ => {}
    }
}

/// A search in PoE 1's layout, laid out for PoE 2's site.
pub fn lay_out(mut body: Value) -> Value {
    let Some(query) = body.get_mut("query").filter(|q| q.is_object()) else { return body };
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
        price.shift_remove("option");
        if ["min", "max"].iter().all(|k| price.get(*k).is_none_or(Value::is_null)) {
            filters.shift_remove("price");
        }
    }
    query["filters"] = out.into();
    if query.get("stats").is_none_or(Value::is_null) {
        query["stats"] = json!([]);
    }
    for group in query["stats"].as_array_mut().into_iter().flatten() {
        group.get_mut("filters").and_then(Value::as_array_mut).into_iter().flatten().for_each(option_in_id);
    }
    body
}
