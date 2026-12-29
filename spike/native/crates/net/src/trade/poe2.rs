//! PoE 2's trade site: the same JSON as PoE 1's, at /trade2 with the realm in
//! the path. Where its filters go: `woke_core::trade2`. Also both games'
//! addresses.

use crate::js::{date_utc, encode_uri_component};
use serde_json::{Value, json};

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

/// A search written in PoE 1's layout, as the game's own site takes it.
pub fn for_game(req: &Value, poe2: bool) -> Value {
    if poe2 { woke_core::trade2::lay_out(req.clone()) } else { req.clone() }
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
