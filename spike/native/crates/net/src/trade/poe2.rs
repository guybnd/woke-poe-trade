//! PoE 2's trade site: the same JSON as PoE 1's, at /trade2 with the realm in
//! the path, and a few filter groups laid out differently. Also both games'
//! addresses.

use crate::js::{date_utc, encode_uri_component};
use serde_json::{Map, Value, json};

pub const INTL_SITE: &str = "www.pathofexile.com";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Search,
    Exchange,
}
impl Kind {
    fn as_str(self) -> &'static str {
        match self {
            Kind::Search => "search",
            Kind::Exchange => "exchange",
        }
    }
}

/// The address a search is sent to. The league goes in as it is: the transport
/// encodes what an address can't hold.
pub fn api_path(kind: Kind, league: &str, poe2: bool) -> String {
    let kind = kind.as_str();
    // A league can't leave its place in the path, or cut it short.
    let league = league.replace('%', "%25").replace('?', "%3F").replace('#', "%23").replace('/', "%2F");
    if poe2 { format!("/api/trade2/{kind}/poe2/{league}") } else { format!("/api/trade/{kind}/{league}") }
}

pub fn fetch_path(ids: &[String], query_id: &str, poe2: bool) -> String {
    format!("/api/{}/fetch/{}?query={query_id}", if poe2 { "trade2" } else { "trade" }, ids.join(","))
}

/// The trade site's page, opened in the browser.
pub fn site_path(kind: Kind, league: &str, poe2: bool) -> String {
    let kind = kind.as_str();
    if poe2 { format!("/trade2/{kind}/poe2/{league}") } else { format!("/trade/{kind}/{league}") }
}

/// A search page by its body, sent as given (a PoE 1-shaped one goes through
/// `for_game` first).
pub fn search_url(host: &str, league: &str, body: &Value, poe2: bool) -> String {
    format!("https://{host}{}?q={}", site_path(Kind::Search, &encode_uri_component(league), poe2), encode_uri_component(&body.to_string()))
}

/// A search the trade site already ran, by the id it gave.
pub fn result_url(host: &str, league: &str, id: &str, poe2: bool) -> String {
    format!("https://{host}{}/{id}", site_path(Kind::Search, &encode_uri_component(league), poe2))
}

/// A bulk exchange page: only the body's query, under "exchange".
pub fn exchange_url(host: &str, league: &str, body: &Value, poe2: bool) -> String {
    let q = json!({ "exchange": body.get("query").cloned().unwrap_or(Value::Null) });
    format!("https://{host}{}?q={}", site_path(Kind::Exchange, &encode_uri_component(league), poe2), encode_uri_component(&q.to_string()))
}

/// Where each PoE 1 filter goes in PoE 2's layout; None where it has no place.
fn moved(group: &str, key: &str) -> Option<(&'static str, &'static str)> {
    let to = |group: &'static str, keys: &[&'static str]| keys.iter().find(|k| **k == key).map(|k| (group, *k));
    match group {
        "armour_filters" => to("equipment_filters", &["ar", "ev", "es", "block", "ward"]),
        "weapon_filters" => to("equipment_filters", &["dps", "pdps", "edps", "crit", "aps"]),
        "misc_filters" => to("type_filters", &["ilvl", "quality"]).or_else(|| {
            to("misc_filters", &["corrupted", "fractured_item", "gem_level", "stack_size", "identified", "mirrored", "gem_sockets", "sanctified"])
        }),
        "req_filters" => to("req_filters", &["lvl"]),
        "equipment_filters" => to("equipment_filters", &["spirit", "rune_sockets"]),
        "map_filters" => to("map_filters", &["map_tier", "map_packsize", "map_iir", "map_bonus", "map_magic_monsters", "map_rare_monsters", "map_revives"])
            .or_else(|| to("misc_filters", &["area_level"])),
        "type_filters" => to("type_filters", &["category", "rarity"]),
        "trade_filters" => to("trade_filters", &["price", "collapse", "indexed"]),
        _ => None,
    }
}

/// Option stats whose filter must name one option by its own id, "<id>|<option>".
const OPTION_BY_ID: [&str; 4] = ["stat_448592698", "stat_3891355829", "stat_264262054", "stat_3831171903"];

fn option_ids(stats: &mut Value) {
    for group in stats.as_array_mut().into_iter().flatten() {
        for f in group.get_mut("filters").and_then(Value::as_array_mut).into_iter().flatten() {
            let Some(id) = f.get("id").and_then(Value::as_str) else { continue };
            if id.contains('|') || !OPTION_BY_ID.contains(&id.split_once('.').map_or(id, |(_, s)| s)) {
                continue;
            }
            let Some(option) = f.pointer("/value/option").filter(|o| !o.is_null()).map(crate::js::text) else { continue };
            let id = format!("{id}|{option}");
            if let Some(value) = f.get_mut("value").and_then(Value::as_object_mut) {
                value.shift_remove("option");
            }
            f["id"] = id.into();
        }
    }
}

/// A PoE 1 request laid out for PoE 2's site. Filters PoE 2 has no place for
/// are left out, so a search never fails on them.
pub fn to_poe2_request(req: &Value) -> Value {
    let mut groups: Map<String, Value> = Map::new();
    for (group, value) in req.pointer("/query/filters").and_then(Value::as_object).into_iter().flatten() {
        for (key, filter) in value.get("filters").and_then(Value::as_object).into_iter().flatten() {
            if let Some((group, key)) = moved(group, key) {
                let target = groups.entry(group).or_insert_with(|| json!({ "filters": {} }));
                target["filters"][key] = filter.clone();
            }
        }
    }
    if let Some(category) = groups.get_mut("type_filters").and_then(|g| g.pointer_mut("/filters/category/option")) {
        match category.as_str() {
            Some("map") => *category = "map.waystone".into(),
            Some("azmeri.charm") => *category = "flask.charm".into(),
            _ => {}
        }
    }
    // PoE 1's "Chaos or Divine" price has no PoE 2 match: any currency instead.
    // A floor (Pricier's min) stays: only the option goes.
    if let Some(filters) = groups.get_mut("trade_filters").and_then(|g| g.get_mut("filters")).and_then(Value::as_object_mut)
        && let Some(price) = filters.get_mut("price").and_then(Value::as_object_mut)
        && price.get("option").and_then(Value::as_str) == Some("chaos_divine")
    {
        price.shift_remove("option");
        let ranged = ["min", "max"].iter().any(|k| price.get(*k).is_some_and(|v| !v.is_null()));
        if !ranged {
            filters.shift_remove("price");
        }
    }
    let mut out = req.clone();
    if let Some(query) = out.get_mut("query").and_then(Value::as_object_mut) {
        let mut stats = query.get("stats").cloned().unwrap_or_else(|| json!([]));
        option_ids(&mut stats);
        query.insert("stats".into(), stats);
        query.insert("filters".into(), Value::Object(groups));
    }
    out
}

pub fn for_game(req: &Value, poe2: bool) -> Value {
    if poe2 { to_poe2_request(req) } else { req.clone() }
}

/// 1.0's challenge league, where a fresh PoE 2 profile starts.
pub const FIRST_LEAGUE: &str = "Conquerors of Wraeclast";

/// 11 December 2026, 11 am Pacific.
pub fn first_league_at() -> f64 {
    date_utc(2026, 12, 11, 19)
}

/// PoE 2's trade leagues: Standard, the challenge league, other leagues, then
/// hardcore challenge leagues. Permanent Hardcore and SSF are left out.
pub fn leagues(answer: &Value) -> Vec<String> {
    let is_hc = |id: &str| id.starts_with("HC ");
    let rank = |id: &str| match id {
        _ if is_hc(id) => 3,
        "Standard" => 0,
        FIRST_LEAGUE => 1,
        _ => 2,
    };
    let mut out: Vec<String> = answer
        .get("result")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|l| l.get("realm").and_then(Value::as_str) == Some("poe2"))
        .filter_map(|l| l.get("id")?.as_str())
        .filter(|id| {
            let low = id.to_lowercase();
            let hc_word = low.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|w| w == "hc");
            !low.contains("ssf") && !low.contains("solo self") && (is_hc(id) || (!low.contains("hardcore") && !hc_word))
        })
        .map(String::from)
        .collect();
    out.sort_by_key(|id| rank(id));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        assert_eq!(api_path(Kind::Search, "Hardcore Covens", false), "/api/trade/search/Hardcore Covens");
        assert_eq!(api_path(Kind::Exchange, FIRST_LEAGUE, true), "/api/trade2/exchange/poe2/Conquerors of Wraeclast");
        assert_eq!(fetch_path(&["a".into(), "b".into()], "q", true), "/api/trade2/fetch/a,b?query=q");
        assert_eq!(result_url(INTL_SITE, "HC Covens", "x1", false), "https://www.pathofexile.com/trade/search/HC%20Covens/x1");
    }

    #[test]
    fn league_list() {
        let list = |ids: &[&str]| json!({ "result": ids.iter().map(|id| json!({ "id": id, "realm": "poe2" })).collect::<Vec<_>>() });
        assert_eq!(leagues(&list(&["Conquerors of Wraeclast", "HC Conquerors of Wraeclast", "Standard", "Hardcore", "SSF Standard"])), [
            "Standard",
            "Conquerors of Wraeclast",
            "HC Conquerors of Wraeclast"
        ]);
        assert!(leagues(&Value::Null).is_empty());
    }
}
