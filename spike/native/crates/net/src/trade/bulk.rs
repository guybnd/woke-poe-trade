//! The bulk exchange: offers for one kind of item, split by the currency asked.

use super::listing::{AccountStatus, is_own_account};
use crate::js;
use serde::Serialize;
use serde_json::{Map, Value, json};

/// Said, without sending, when a search's turn comes after a newer one replaced it.
pub const STALE: &str = "Bulk search replaced by a newer one";

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Whisper {
    pub text: String,
    pub item: String,
    pub pay: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    pub id: String,
    pub relative_date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub indexed_at: Option<String>,
    pub exchange_amount: f64,
    pub item_amount: f64,
    pub stock: f64,
    pub is_mine: bool,
    pub ign: String,
    pub account_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whisper: Option<Whisper>,
    pub account_status: AccountStatus,
}

/// The whisper for `lots` lots of an offer.
pub fn whisper_text(o: &Offer, lots: f64) -> Option<String> {
    let w = o.whisper.as_ref()?;
    let fill = |tpl: &str, n: f64| tpl.replacen("{0}", &js::num(js::fixed(n, 4)), 1);
    Some(w.text.replacen("{0}", &fill(&w.item, o.item_amount * lots), 1).replacen("{1}", &fill(&w.pay, o.exchange_amount * lots), 1))
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkSearch {
    pub query_id: String,
    pub have_tag: String,
    /// Offers in this currency; a best guess when several were asked for.
    pub total: f64,
    /// The trade site's count for the whole search.
    pub query_total: f64,
    pub listed: Vec<Offer>,
}

#[derive(Clone, Debug, Default)]
pub struct BulkQuery {
    /// The item's trade tag.
    pub want: String,
    /// The currencies to pay with, the leading one first.
    pub have: Vec<String>,
    pub league: String,
    pub offline: bool,
    pub online_in_league: bool,
    /// The least stock a seller must hold, when that filter is on.
    pub minimum: Option<f64>,
}

impl BulkQuery {
    pub fn body(&self) -> Value {
        let status = if self.offline {
            "any"
        } else if self.online_in_league {
            "onlineleague"
        } else {
            "online"
        };
        let mut query = json!({ "have": self.have, "want": [self.want], "status": { "option": status } });
        if let Some(n) = self.minimum {
            // A whole number goes out as one, as JSON.stringify writes it.
            query["minimum"] = if n.fract() == 0.0 { json!(n as i64) } else { json!(n) };
        }
        json!({ "engine": "new", "query": query, "sort": { "have": "asc" } })
    }
}

const SHOW_RESULTS: usize = 20;
const API_FETCH_LIMIT: f64 = 100.0;

fn first_offer<'a>(r: &'a Value, path: &str) -> Option<&'a Value> {
    r.pointer(&format!("/listing/offers/0/{path}"))
}
fn amount(r: &Value, path: &str) -> f64 {
    first_offer(r, path).and_then(Value::as_f64).unwrap_or(0.0)
}

fn read_offer(r: &Value, account_name: &str, now: f64) -> Offer {
    let text = |path: &str| r.pointer(path).and_then(Value::as_str).unwrap_or("").to_string();
    let filled = |s: String| (!s.is_empty()).then_some(s);
    let name = text("/listing/account/name");
    let indexed = filled(text("/listing/indexed"));
    let offer = |path: &str| first_offer(r, path).and_then(Value::as_str).map(String::from).and_then(filled);
    let online = r.pointer("/listing/account/online").filter(|o| !o.is_null());
    Offer {
        id: text("/id"),
        relative_date: indexed.as_deref().and_then(js::date_parse).map(|at| js::relative_date(at, now)).unwrap_or_default(),
        indexed_at: indexed,
        exchange_amount: amount(r, "exchange/amount"),
        item_amount: amount(r, "item/amount"),
        stock: amount(r, "item/stock"),
        is_mine: is_own_account(&name, account_name),
        ign: text("/listing/account/lastCharacterName"),
        account_name: name,
        whisper: filled(text("/listing/whisper"))
            .zip(offer("item/whisper").zip(offer("exchange/whisper")))
            .map(|(text, (item, pay))| Whisper { text, item, pay }),
        account_status: match online {
            None => AccountStatus::Offline,
            Some(o) if o.get("status").and_then(Value::as_str) == Some("afk") => AccountStatus::Afk,
            Some(_) => AccountStatus::Online,
        },
    }
}

/// Splits an exchange answer by the currency asked. None: this currency has
/// offers beyond what came back, so it takes a search of its own.
pub fn split_answer(answer: &Value, have: &[String], account_name: &str, now: f64) -> Vec<Option<BulkSearch>> {
    let empty = Map::new();
    let total = answer.get("total").and_then(Value::as_f64).unwrap_or(0.0);
    let results: Vec<&Value> = answer
        .get("result")
        .and_then(Value::as_object)
        .unwrap_or(&empty)
        .values()
        .filter(|r| r.pointer("/listing/offers").and_then(Value::as_array).is_some_and(|o| o.len() == 1))
        .collect();
    have.iter()
        .map(|tag| {
            let mut mine: Vec<&Value> = results.iter().copied().filter(|r| first_offer(r, "exchange/currency").and_then(Value::as_str) == Some(tag)).collect();
            let first = have.first() == Some(tag);
            if !first && mine.len() < SHOW_RESULTS && total > API_FETCH_LIMIT {
                return None;
            }
            let count = mine.len();
            let others = results.len() - count;
            let unit = |r: &Value| amount(r, "exchange/amount") / amount(r, "item/amount");
            mine.sort_by(|a, b| unit(a).partial_cmp(&unit(b)).unwrap_or(std::cmp::Ordering::Equal));
            let others_loaded = first && others > 0 && (others >= SHOW_RESULTS || total <= API_FETCH_LIMIT);
            Some(BulkSearch {
                query_id: answer.get("id").and_then(Value::as_str).unwrap_or("").to_string(),
                have_tag: tag.clone(),
                total: if others_loaded { count as f64 } else { total - others as f64 },
                query_total: total,
                listed: mine.into_iter().take(SHOW_RESULTS).map(|r| read_offer(r, account_name, now)).collect(),
            })
        })
        .collect()
}

/// Fewer online sellers than this is too few to trust.
const THIN_SELLERS: usize = 3;

/// PoE 2's bulk exchange is nearly empty, and the list says so.
pub fn thin_note(offers: &[Offer], poe2: bool, offline: bool) -> Option<String> {
    if !poe2 || offline {
        return None;
    }
    let mut online: Vec<&str> = offers.iter().filter(|o| o.account_status != AccountStatus::Offline).map(|o| o.account_name.as_str()).collect();
    online.sort_unstable();
    online.dedup();
    let who = match online.len() {
        0 => "No sellers online".to_string(),
        1 => "Only 1 seller online".to_string(),
        n if n < THIN_SELLERS => format!("Only {n} sellers online"),
        _ => return None,
    };
    Some(format!("{who} on the trade site, too few to trust. Most currency now sells in the game's Currency Exchange."))
}
