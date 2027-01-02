//! The trade site's answers, read into what the listing table shows.

use crate::js;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchResult {
    pub id: String,
    /// Listing ids, 100 at most.
    pub result: Vec<String>,
    /// How many the search found.
    pub total: f64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inexact: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccountStatus {
    #[default]
    Offline,
    Afk,
    Online,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StashSpot {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<f64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Listing {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_level: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stack_size: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corrupted: Option<bool>,
    pub twice_corrupted: bool,
    /// PoE 2, by an Omen of Sanctification.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sanctified: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fractured: bool,
    /// PoE 2, at the Well of Souls.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub desecrated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    /// PoE 2: levels the gem got from corruption, already counted in `level`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corrupt_level: Option<f64>,
    pub relative_date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub indexed_at: Option<String>,
    /// The item as sent, for the tooltip and the columns of ticked stats.
    pub listed_item: Arc<Value>,
    pub price_amount: f64,
    pub price_currency: String,
    pub is_mine: bool,
    pub has_note: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stash: Option<StashSpot>,
    /// An instant buyout listing.
    pub has_fee: bool,
    /// Its travel pass, in signed-in fetches only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hideout_token: Option<String>,
    pub account_name: String,
    pub account_status: AccountStatus,
    pub ign: String,
    /// The trade site's ready-made whisper.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whisper: Option<String>,
}

impl Listing {
    /// Clean, corrupted and twice-corrupted copies sell differently: they never share a row.
    pub fn corrupt_kind(&self) -> u8 {
        match (self.corrupted == Some(true), self.twice_corrupted) {
            // Neither is what a sanctified one asks.
            (false, _) => if self.sanctified { 3 } else { 0 },
            (true, false) => 1,
            (true, true) => 2,
        }
    }
}

/// Listings name accounts as `Name#1234`; the setting may hold it with or without the number.
pub fn is_own_account(listed: &str, configured: &str) -> bool {
    let mine = js::trim(configured);
    !mine.is_empty() && (listed == mine || listed.split('#').next() == Some(mine))
}

fn str_at<'a>(v: &'a Value, path: &str) -> Option<&'a str> {
    v.pointer(path)?.as_str()
}
fn present<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.get(key).filter(|v| !v.is_null())
}

/// The first value of the item's property of this type (6 quality, 5 level, 78 corpse level).
fn property(item: &Value, kind: u64) -> Option<String> {
    let prop = item.get("properties")?.as_array()?.iter().find(|p| p.get("type").and_then(Value::as_u64) == Some(kind))?;
    prop.pointer("/values/0/0").map(js::text)
}

/// PoE 2 gems list the corruption part of their level as a nameless property:
/// "+1 Level from Corruption". Below 0 where it took one.
pub fn corrupt_level_of(item: &Value) -> Option<f64> {
    item.get("properties")?.as_array()?.iter().find_map(|p| woke_core::parser::gem_level::from_corruption(p.pointer("/values/0/0")?.as_str()?))
}

/// A gem's level as the list has it: the levels of the gem itself, then what corruption did. The total 20 of 19 and 1 is "19" and "+1".
pub fn level_parts(level: &str, corrupt: Option<f64>) -> (String, Option<String>) {
    let total = level.split(|c: char| !c.is_ascii_digit()).next().and_then(|n| n.parse::<i64>().ok());
    match (total, corrupt.map(|n| n as i64).filter(|n| *n != 0)) {
        (Some(total), Some(n)) => ((total - n).to_string(), Some(format!("{}{}", if n > 0 { '+' } else { '\u{2212}' }, n.abs()))),
        // Without the game's "(Max)", which has no room.
        (Some(total), None) => (total.to_string(), None),
        _ => (level.into(), None),
    }
}

fn status(account: Option<&Value>) -> AccountStatus {
    match account.and_then(|a| present(a, "online")) {
        None => AccountStatus::Offline,
        Some(o) if o.get("status").and_then(Value::as_str) == Some("afk") => AccountStatus::Afk,
        Some(_) => AccountStatus::Online,
    }
}

/// One listing of a fetch answer as the site sent it, kept in the cache.
#[derive(Clone, Debug)]
pub struct RawListing {
    pub id: String,
    pub item: Arc<Value>,
    pub listing: Value,
}

/// The listings in a fetch answer's `result`; the site sends null for one that's gone.
pub fn raw_listings(result: Value) -> Vec<RawListing> {
    let Value::Array(list) = result else { return vec![] };
    list.into_iter()
        .filter_map(|mut r| {
            let id = r.get("id")?.as_str()?.to_string();
            Some(RawListing { id, item: Arc::new(r.get_mut("item")?.take()), listing: r.get_mut("listing")?.take() })
        })
        .collect()
}

/// `now`: the PC's time, for "5 min. ago".
pub fn read_listing(raw: &RawListing, account_name: &str, now: f64) -> Listing {
    let (item, listing) = (&*raw.item, &raw.listing);
    let account = listing.get("account");
    let text = |v: Option<&Value>, key: &str| v.and_then(|v| v.get(key)).and_then(Value::as_str).unwrap_or("").to_string();
    let indexed = listing.get("indexed").and_then(Value::as_str);
    let price = present(listing, "price");
    let has_fee = present(listing, "fee").is_some();
    let name = text(account, "name");
    Listing {
        id: raw.id.clone(),
        item_level: property(item, 78).or_else(|| present(item, "ilvl").map(js::text)),
        stack_size: item.get("stackSize").and_then(Value::as_f64),
        corrupted: item.get("corrupted").and_then(Value::as_bool),
        twice_corrupted: item.get("doubleCorrupted") == Some(&Value::Bool(true)),
        sanctified: item.get("sanctified") == Some(&Value::Bool(true)),
        fractured: item.get("fractured") == Some(&Value::Bool(true)),
        desecrated: item.get("desecrated") == Some(&Value::Bool(true)),
        quality: property(item, 6),
        level: property(item, 5),
        corrupt_level: corrupt_level_of(item),
        relative_date: indexed.and_then(js::date_parse).map(|at| js::relative_date(at, now)).unwrap_or_default(),
        indexed_at: indexed.map(String::from),
        listed_item: raw.item.clone(),
        price_amount: price.and_then(|p| p.get("amount")?.as_f64()).unwrap_or(0.0),
        price_currency: price.and_then(|p| p.get("currency")?.as_str()).unwrap_or("no price").to_string(),
        is_mine: is_own_account(&name, account_name),
        has_note: present(item, "note").is_some(),
        stash: str_at(listing, "/stash/name").filter(|n| !n.is_empty()).map(|n| StashSpot {
            name: n.to_string(),
            x: listing.pointer("/stash/x").and_then(Value::as_f64),
            y: listing.pointer("/stash/y").and_then(Value::as_f64),
        }),
        has_fee,
        hideout_token: if has_fee { str_at(listing, "/hideout_token").map(String::from) } else { None },
        account_status: if has_fee { AccountStatus::Online } else { status(account) },
        ign: text(account, "lastCharacterName"),
        account_name: name,
        whisper: str_at(listing, "/whisper").map(String::from),
    }
}

/// Several listings of one seller shown as one, before the table sorts them.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Grouped {
    #[serde(flatten)]
    pub listing: Listing,
    pub listed_times: u32,
    /// Every listing folded into this one, its own first.
    pub member_ids: Vec<String>,
}

/// Folds a seller's copies together: at the same price and corruption, and with
/// the same stats by `same`. Copies at other prices keep rows of their own.
/// `fold_fee`: instant buyout listings fold too.
pub fn fold_seller_listings(listings: &[Listing], fold_fee: bool, same: &dyn Fn(&Listing, &Listing) -> bool) -> Vec<Grouped> {
    let mut out: Vec<Grouped> = vec![];
    for l in listings {
        let found = out.iter_mut().filter(|_| !l.has_fee || fold_fee).find(|a| {
            let a = &a.listing;
            a.account_name == l.account_name
                && a.price_currency == l.price_currency
                && a.price_amount == l.price_amount
                && a.corrupt_kind() == l.corrupt_kind()
                && same(a, l)
        });
        let Some(a) = found else {
            out.push(Grouped { member_ids: vec![l.id.clone()], listing: l.clone(), listed_times: 1 });
            continue;
        };
        a.member_ids.push(l.id.clone());
        let size = |n: Option<f64>| n.filter(|n| *n != 0.0);
        match (size(a.listing.stack_size), size(l.stack_size)) {
            (None, None) => a.listed_times += 1,
            // The site leaves the size off a single item: it counts as 1.
            (had, more) => {
                a.listing.stack_size = Some(had.unwrap_or(f64::from(a.listed_times)) + more.unwrap_or(1.0));
                a.listed_times = 1;
            }
        }
    }
    out
}

/// How many copies each seller's run of rows has, whatever they ask: one
/// seller's many prices count once, so they don't end the opening fetch. A run
/// may have one other seller's row inside.
pub fn seller_runs(rows: &[Grouped]) -> Vec<u32> {
    let mut runs: Vec<(&str, u32)> = vec![];
    for r in rows {
        let who = r.listing.account_name.as_str();
        let at = runs.len().saturating_sub(2);
        match runs[at..].iter_mut().find(|x| x.0 == who) {
            Some(run) => run.1 += r.listed_times,
            None => runs.push((who, r.listed_times)),
        }
    }
    runs.into_iter().map(|r| r.1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn own_account() {
        assert!(is_own_account("Me#1234", "Me#1234"));
        assert!(is_own_account("Me#1234", " Me "));
        assert!(!is_own_account("Me#1234", "Me#9999"));
        assert!(!is_own_account("Me#1234", ""));
    }

    #[test]
    fn corruption_levels() {
        let gem = |t: &str| json!({ "properties": [{ "name": "Level", "values": [["20", 0]] }, { "name": "", "values": [[t, 1]] }] });
        assert_eq!(corrupt_level_of(&gem("+1 Level from Corruption")), Some(1.0));
        assert_eq!(corrupt_level_of(&gem("+2 Levels from Corruption")), Some(2.0));
        assert_eq!(corrupt_level_of(&gem("-1 Level from Corruption")), Some(-1.0));
        assert_eq!(corrupt_level_of(&gem("+2 Levels from Gear")), None);
        let parts = |level, corrupt| { let (own, by) = level_parts(level, corrupt); format!("{own}{}", by.unwrap_or_default()) };
        assert_eq!([parts("20", Some(1.)), parts("19", Some(-1.)), parts("20 (Max)", None), parts("20", None)], ["19+1", "20\u{2212}1", "20", "20"]);
    }

    fn l(id: &str, who: &str, amount: f64) -> Listing {
        Listing { id: id.into(), account_name: who.into(), price_amount: amount, price_currency: "chaos".into(), ..Default::default() }
    }

    #[test]
    fn a_sellers_cheapest_stands_for_them() {
        let list = [l("1", "a", 3.0), l("2", "b", 1.0), l("3", "a", 2.0), l("4", "", 5.0), l("5", "", 5.0), l("6", "a", 2.0), l("7", "c", 0.0)];
        let got = crate::table::rows::cheapest_of_each(&list, |l| Some(l.price_amount).filter(|p| *p > 0.0));
        // Sellers without a name are never one, and one whose price can't be valued still counts.
        assert_eq!(got.into_iter().map(|i| list[i].id.as_str()).collect::<Vec<_>>(), ["2", "3", "4", "5", "7"]);
    }

    #[test]
    fn groups_a_sellers_copies() {
        let same = |_: &Listing, _: &Listing| true;
        let list = [l("1", "a", 1.0), l("2", "b", 1.0), l("3", "c", 1.0), l("4", "a", 1.0), l("5", "a", 2.0), l("6", "c", 9.0)];
        let got: Vec<_> = fold_seller_listings(&list, false, &same).into_iter().map(|g| (g.member_ids.join(""), g.listed_times)).collect();
        // "5" and "6" are other prices of sellers already in, so they stand alone.
        assert_eq!(got, [("14".into(), 2), ("2".into(), 1), ("3".into(), 1), ("5".into(), 1), ("6".into(), 1)]);
        // One seller's prices count once; "a" is back within two rows of its own.
        assert_eq!(seller_runs(&fold_seller_listings(&[l("1", "a", 1.0), l("2", "b", 1.0), l("3", "a", 2.0), l("4", "c", 1.0), l("5", "d", 1.0), l("6", "a", 3.0)], false, &same)), [2, 1, 1, 1, 1]);

        let fee = |id: &str| Listing { has_fee: true, ..l(id, "a", 1.0) };
        assert_eq!(fold_seller_listings(&[fee("1"), fee("2")], false, &same).len(), 2);
        assert_eq!(fold_seller_listings(&[fee("1"), fee("2")], true, &same).len(), 1);
        assert_eq!(fold_seller_listings(&[l("1", "a", 1.0), l("2", "a", 1.0)], false, &|_, _| false).len(), 2);
    }
}
