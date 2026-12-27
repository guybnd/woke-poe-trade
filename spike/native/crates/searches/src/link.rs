//! What a link to the trade site says, and the same search in another league.
use regex::Regex;
use serde_json::Value;
use std::borrow::Cow;
use std::sync::LazyLock;
use url::Url;
use woke_net::js::encode_uri_component;

/// Only these may be opened.
pub fn valid(url: &str) -> bool { Url::parse(url).is_ok_and(|u| matches!(u.scheme(), "http" | "https")) }

pub fn is_live(url: &str) -> bool {
    static LIVE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/live/?(\?|#|$)").unwrap());
    LIVE.is_match(url)
}

/// Where the league is in it: /trade/search/<League>/<id>, /trade2/search/poe2/<League>/<id>, and the same with exchange.
fn league_at(url: &str, poe2: bool) -> Option<std::ops::Range<usize>> {
    static ONE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/trade/(?:search|exchange)/([^/?#]+)").unwrap());
    static TWO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/trade2/(?:search|exchange)/poe2/([^/?#]+)").unwrap());
    Some((if poe2 { &TWO } else { &ONE }).captures(url)?.get(1)?.range())
}
pub fn league(url: &str, poe2: bool) -> Option<String> {
    let said = &url[league_at(url, poe2)?];
    Some(decode(said).unwrap_or_else(|| said.into()))
}
/// A search keeps its number in every league, so last league's are found in this one.
pub fn in_league<'a>(url: &'a str, league: &str, poe2: bool) -> Cow<'a, str> {
    match league_at(url, poe2).filter(|_| !league.is_empty()) {
        Some(at) => format!("{}{}{}", &url[..at.start], encode_uri_component(league), &url[at.end..]).into(),
        None => url.into(),
    }
}

/// None when it isn't well formed.
fn decode(s: &str) -> Option<String> {
    let (mut out, mut rest) = (vec![], s.as_bytes());
    while let Some((&b, more)) = rest.split_first() {
        if b != b'%' { out.push(b); rest = more; continue }
        let hex = std::str::from_utf8(more.get(..2)?).ok().filter(|h| h.bytes().all(|b| b.is_ascii_hexdigit()))?;
        out.push(u8::from_str_radix(hex, 16).ok()?);
        rest = &more[2..];
    }
    String::from_utf8(out).ok()
}

/// What it asks for, when the link carries that: a unique's name, and a base or gem.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wanted { pub name: String, pub base: String, /** The name as plain words, no pick with a discriminator. */ pub plain: bool }
pub fn wanted(url: &str) -> Option<Wanted> {
    let url = Url::parse(url).ok()?;
    let q = url.query_pairs().find(|(k, _)| k == "q")?.1;
    let query = serde_json::from_str::<Value>(&q).ok()?["query"].take();
    let pick = |v: &Value| v.as_str().or(v["option"].as_str()).unwrap_or("").to_string();
    Some(Wanted { name: pick(&query["name"]), base: pick(&query["type"]), plain: query["name"].is_string() })
}
