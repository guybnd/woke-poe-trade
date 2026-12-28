//! What an offer's item is and what others ask for the like: your own listing of
//! it, saved or from the trade site, and one search on a click. It waits for
//! answers, so it runs away from the feature's thread. No drawing.
use crate::book::{Dir, Offer};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};
use woke_core::{GameData, data::Namespace};
use woke_net::client::{Client, Search};
use woke_net::js::date_parse;
use woke_net::prices::units::Rates;
use woke_net::prices::worth::Worth;
use woke_net::table::{pob::pob_text, tip::tip_item};
use woke_net::trade::{allowance::type_label, listing::Listing, ratelimit::wait_named};
use woke_price::{filters::{Options, create_presets}, tables::Tables, trade::search_body};

/// One of your listings.
#[derive(Clone, Debug, PartialEq)]
pub struct Own {
    pub id: String,
    /// A rare's or a unique's own.
    pub name: String,
    pub type_line: String,
    pub frame: i64,
    pub icon: String,
    /// What it asked when it was read, by the trade site's tag.
    pub price: Option<(f64, String)>,
    /// When it was read, in ms.
    pub read: Option<i64>,
    /// Its tab, and its place as a whisper counts it.
    pub place: Option<(String, i64, i64)>,
    /// As the trade site sent it, for its tooltip.
    pub item: Option<Arc<Value>>,
    /// As the game copies it; empty when only its name is known.
    pub text: String,
}
fn copied(item: &Value) -> String { tip_item(item).map(|t| pob_text(&t)).unwrap_or_default() }
impl Own {
    /// As Net worth's files and the PoE 2 stash have it.
    fn saved(v: &Value, read: Option<i64>) -> Option<Own> {
        let word = |k: &str| v[k].as_str().unwrap_or_default().to_string();
        let price = |p: &Value| Some((p["amount"].as_f64()?, p["currency"].as_str()?.to_string()));
        let at = |name: &Value, x: &Value, y: &Value| Some((name.as_str()?.to_string(), x.as_f64()? as i64 + 1, y.as_f64()? as i64 + 1));
        let item = v.get("tip").filter(|t| t.is_object()).map(|t| Arc::new(t.clone()));
        Some(Own {
            id: v["id"].as_str()?.into(), name: word("name"), type_line: word("typeLine"), frame: v["frameType"].as_i64().unwrap_or(0), icon: word("icon"), price: price(&v["price"]).or_else(|| price(&v["ask"])), read,
            place: if v["tab"].is_object() { at(&v["tab"]["name"], &v["tab"]["x"], &v["tab"]["y"]) } else { at(&v["tab"], &v["x"], &v["y"]) },
            text: item.as_deref().map(copied).unwrap_or_default(), item,
        })
    }
    fn listed(l: &Listing) -> Own {
        let it = &l.listed_item;
        let word = |k: &str| it[k].as_str().unwrap_or_default().to_string();
        Own {
            id: it["id"].as_str().unwrap_or(&l.id).into(), name: word("name"), type_line: word("typeLine"), frame: it["frameType"].as_i64().unwrap_or(0), icon: word("icon"),
            price: (l.price_amount > 0.).then(|| (l.price_amount, l.price_currency.clone())), read: Some(woke_base::time::now_ms()),
            place: l.stash.as_ref().and_then(|s| Some((s.name.clone(), s.x? as i64 + 1, s.y? as i64 + 1))), item: Some(it.clone()), text: copied(it),
        }
    }
    fn is_named(&self, item: &str) -> bool { plain(&format!("{} {}", self.name, self.type_line)) == plain(item) }
}
/// Whispers put a comma after some names.
fn plain(s: &str) -> String { s.replace(',', " ").split_whitespace().collect::<Vec<_>>().join(" ") }

/// The one a whisper asks for: by its name and its place. Two of a name can't be told apart without a place; a rare's name is its own.
pub fn find(o: &Offer, all: &[Own]) -> Option<Own> {
    let named: Vec<&Own> = all.iter().filter(|l| l.is_named(&o.item)).collect();
    let here = o.tab.as_ref().and_then(|t| named.iter().find(|l| l.place.as_ref().is_some_and(|p| p.0 == t.name && p.1 == i64::from(t.left) && p.2 == i64::from(t.top))));
    here.or_else(|| named.first().filter(|l| named.len() == 1 && l.frame == 2)).map(|l| (*l).clone())
}
/// Your listings as they were last read: nothing is asked of the trade site. `ask`: the app's files and its background.
pub fn saved(ask: &dyn Fn(&str, &Value) -> Option<Value>, poe2: bool, league: &str) -> Vec<Own> {
    let doc = ask("doc-get", &json!({ "collection": if poe2 { "net-worth-poe2" } else { "net-worth" }, "key": format!("{league}-pending") })).filter(|d| d["league"] == league).unwrap_or_default();
    let stash = if poe2 { ask("poe2-stash", &json!({ "league": league })).unwrap_or_default() } else { Value::Null };
    [(&stash, "items"), (&doc, "listings")].into_iter().flat_map(|(d, k)| d[k].as_array().into_iter().flatten().filter_map(|v| Own::saved(v, d["readAt"].as_f64().map(|t| t as i64)))).collect()
}

/// Another seller's ask, and when it was listed.
#[derive(Clone, Debug, PartialEq)]
pub struct Sold { pub chaos: f64, pub at: Option<i64> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen { /** How many there are; not all were read. */ pub total: usize, /** The cheapest first. */ pub asks: Vec<Sold>, pub own: Option<Own> }
/// What a price check needs of the app.
pub struct Ask<'a> { pub client: &'a Client, pub data: &'a GameData, /** The game's data folder. */ pub root: &'a Path, pub league: &'a str, /** The price check's own settings. */ pub options: Options, pub worth: &'a Worth }

const PAGE: usize = 10;
/// In seconds.
const SHORT: f64 = 15.;
const NO_ACCOUNT: &str = "Sign in to pathofexile.com, or set your account name in Settings, to find your listing";
const NOT_FOUND: &str = "Couldn't find your listing on the trade site";

/// The base in a whisper's words, the longest that is one.
fn base_of(data: &GameData, item: &str) -> Option<String> {
    let text = plain(item);
    let words: Vec<&str> = text.split(' ').collect();
    let n = words.len();
    (1..=n).rev().flat_map(|len| (0..=n - len).rev().map(move |from| (from, len))).map(|(from, len)| words[from..from + len].join(" ")).find(|b| data.items_by_ref(Namespace::Item, b).is_some_and(|l| !l.is_empty()))
}
/// A unique's name and base in them.
fn unique_of(data: &GameData, item: &str) -> Option<(String, String)> {
    let text = plain(item);
    text.match_indices(' ').rev().find_map(|(at, _)| {
        let (name, base) = (&text[..at], &text[at + 1..]);
        data.items_by_ref(Namespace::Unique, name).filter(|l| !l.is_empty()).map(|l| (l[0].ref_name.clone(), base.to_string()))
    })
}
/// The base your listing of it is searched by: two items of one base need one search.
pub fn kind_of(data: &GameData, item: &str) -> Option<String> { unique_of(data, item).map(|u| u.1).or_else(|| base_of(data, item)) }
impl Ask<'_> {
    fn ids(&self, body: Value) -> Result<(String, Vec<String>, usize), String> {
        let began = Instant::now();
        // Its second search can come before the site has room for one more: a short wait is waited out. Until then nothing is sent.
        let found = loop {
            match self.client.search(Search { body: body.clone(), league: self.league.into(), fresh: true, as_is: false }).wait() {
                Err(e) if wait_named(&e).is_some_and(|s| s <= SHORT) && began.elapsed().as_secs_f64() < SHORT => std::thread::sleep(Duration::from_millis(200)),
                said => break said?,
            }
        };
        Ok((found.id.clone(), found.result.clone(), found.total as usize))
    }
    fn read(&self, id: &str, ids: &[String]) -> Result<Vec<Listing>, String> {
        let mut all = vec![];
        for page in ids.chunks(PAGE) { all.extend(self.client.fetch(id.into(), page.to_vec(), true).wait()?) }
        Ok(all)
    }
    /// One search for the listing it's about: yours of that base, or theirs by its words when you buy.
    /// All that were read come back, as the next buyer can mean another of them.
    pub fn listings(&self, o: &Offer) -> Result<Vec<Own>, String> {
        let all = |body| -> Result<Vec<Own>, String> {
            let (id, ids, _) = self.ids(body)?;
            let mut all = vec![];
            // Its second page is read only when it isn't on the first.
            for page in ids.chunks(PAGE).take(2) { all.extend(self.read(&id, page)?.iter().map(Own::listed)); if find(o, &all).is_some() { break } }
            Ok(all)
        };
        if o.dir == Dir::Buy {
            let body = json!({ "query": { "status": { "option": "any" }, "term": plain(&o.item), "stats": [{ "type": "and", "filters": [] }] }, "sort": { "price": "asc" } });
            return all(body)
        }
        let account = self.client.options().account_name;
        if account.trim().is_empty() { return Err(NO_ACCOUNT.into()) }
        let base = kind_of(self.data, &o.item).ok_or(NOT_FOUND)?;
        let body = json!({ "query": { "status": { "option": "any" }, "type": base, "stats": [{ "type": "and", "filters": [] }], "filters": { "trade_filters": { "filters": { "account": { "input": account } } } } }, "sort": { "indexed": "desc" } });
        all(body)
    }
    /// The search a price check of it starts with: its own mods, or a unique's name.
    fn body(&self, text: &str) -> Result<Value, String> {
        let item = woke_core::parse(self.data, text).map_err(|e| e.as_str().to_string())?;
        let tables = Tables::load(&self.root.join("data"), if self.data.is_poe2() { woke_core::Game::Poe2 } else { woke_core::Game::Poe1 }).map_err(|e| format!("{e:?}"))?;
        let all = create_presets(self.data, &tables, &item, &self.options).map_err(|e| e.to_string())?;
        self.client.count_as(type_label(&item));
        let p = all.presets.iter().find(|p| p.id == all.active).or(all.presets.first()).ok_or("Nothing to search by")?;
        search_body(self.data, &p.filters, &p.stats).map_err(|e| e.to_string())
    }
    /// One search and two pages of it, after one for your listing when that isn't known with its mods.
    /// `read`: your listings that came with it, also when the rest fails.
    pub fn check(&self, o: &Offer, own: Option<Own>, read: &mut Vec<Own>) -> Result<Seen, String> {
        let unique = unique_of(self.data, &o.item);
        let own = match own.filter(|w| !w.text.is_empty()) { Some(w) => Some(w), None => {
            let found = self.listings(o).and_then(|all| { *read = all; find(o, read).ok_or_else(|| if o.dir == Dir::Buy { "Couldn't find their listing on the trade site" } else { NOT_FOUND }.into()) });
            match found { Ok(w) => Some(w), Err(_) if unique.is_some() => None, Err(e) => return Err(e) }
        } };
        let text = own.as_ref().map(|w| w.text.clone()).filter(|t| !t.is_empty())
            .or_else(|| unique.map(|(name, base)| format!("Item Class: Unknown\nRarity: Unique\n{name}\n{base}"))).ok_or(NOT_FOUND)?;
        let (id, ids, total) = self.ids(self.body(&text)?)?;
        let like = self.read(&id, &ids[..ids.len().min(PAGE * 2)])?;
        let is_yours = |l: &Listing| l.is_mine || own.as_ref().is_some_and(|w| l.listed_item["id"] == *w.id);
        let mine = like.iter().filter(|l| is_yours(l)).count();
        let mut asks: Vec<Sold> = like.iter().filter(|l| !is_yours(l)).filter_map(|l| Some(Sold { chaos: self.worth.listing(l)? / l.stack_size.unwrap_or(1.).max(1.), at: l.indexed_at.as_deref().and_then(date_parse).map(|t| t as i64) })).collect();
        asks.sort_by(|a, b| a.chaos.total_cmp(&b.chaos));
        Ok(Seen { total: total.saturating_sub(mine).max(asks.len()), asks, own })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict { /** Too few to say. */ Few, Low, Fair, High }
const ENOUGH: usize = 5;
impl Seen {
    /// The cheapest that can be believed: one alone at under half of the next is a mistake, or bait.
    pub fn floor(&self) -> Option<f64> {
        let of = |i: usize| self.asks.get(i).map(|a| a.chaos);
        match (of(0), of(1)) { (Some(a), Some(b)) if a < b / 2. => Some(b), (a, _) => a }
    }
    pub fn verdict(&self, price: Option<f64>) -> Verdict {
        let (Some(floor), Some(price)) = (self.floor().filter(|_| self.asks.len() >= ENOUGH), price) else { return Verdict::Few };
        if price < floor * 0.7 { Verdict::Low } else if price > floor * 1.3 { Verdict::High } else { Verdict::Fair }
    }
    /// Where the middle half of them is.
    pub fn middle(&self) -> Option<(f64, f64)> { let n = self.asks.len(); (n >= ENOUGH).then(|| (self.asks[n / 4].chaos, self.asks[n * 3 / 4].chaos)) }
}
/// One step under a price in chaos, as the trade site has it: divines from one up, else the small orb.
pub fn under(chaos: f64, rates: &Rates) -> (f64, &'static str) {
    let small = || match rates.small_exalt() { Some(e) => (chaos / e, "exalted"), None => (chaos, "chaos") };
    if let Some(div) = rates.divine.filter(|d| *d > 0. && chaos >= *d) {
        let n = chaos / div;
        if n > 10. { return (n.ceil() - 1., "divine") }
        let n = ((n * 10.).ceil() - 1.) / 10.;
        if n >= 1. { return (n, "divine") }
    }
    let (n, tag) = small();
    ((n.ceil() - 1.).max(1.), tag)
}

/// Net worth's file of prices to set (`<league>-cheapest`) with one more, or without it.
pub fn with_target(doc: &Value, league: &str, id: &str, to: Option<(f64, &str)>, at: i64) -> Value {
    const MOST: usize = 300;
    // Another league's starts anew.
    let own = if doc["league"] == league { doc } else { &Value::Null };
    let mut all: Vec<(String, Value)> = own["targets"].as_object().into_iter().flatten().filter(|(k, _)| *k != id).map(|(k, v)| (k.clone(), v.clone())).collect();
    if let Some((amount, currency)) = to { all.push((id.into(), json!({ "amount": amount, "currency": currency, "at": at }))) }
    all.sort_by(|a, b| b.1["at"].as_f64().unwrap_or(0.).total_cmp(&a.1["at"].as_f64().unwrap_or(0.)));
    all.truncate(MOST);
    let mut out = json!({ "league": league, "checks": own["checks"].as_object().cloned().unwrap_or_default() });
    if !all.is_empty() { out["targets"] = Value::Object(all.into_iter().collect()) }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use woke_net::prices::units::PriceUnit;
    fn seen(asks: &[f64]) -> Seen { Seen { total: asks.len(), asks: asks.iter().map(|c| Sold { chaos: *c, at: None }).collect(), own: None } }
    #[test]
    fn a_price_is_judged_by_the_cheapest_to_believe() {
        let s = seen(&[48., 52., 55., 60., 90.]);
        assert_eq!([15., 40., 60., 90.].map(|p| s.verdict(Some(p))), [Verdict::Low, Verdict::Fair, Verdict::Fair, Verdict::High]);
        assert_eq!((s.verdict(None), seen(&[48., 52.]).verdict(Some(1.))), (Verdict::Few, Verdict::Few));
        // One at 5 among those at 50 is bait.
        assert_eq!(seen(&[5., 50., 52., 55., 60.]).verdict(Some(15.)), Verdict::Low);
        assert_eq!(s.middle(), Some((52., 60.)));
    }
    #[test]
    fn one_step_under() {
        let one = Rates { divine: Some(200.), exalt: Some(10.), pick: PriceUnit::Chaos };
        let two = Rates { pick: PriceUnit::Exalt, ..one };
        assert_eq!([under(48., &one), under(1., &one), under(200., &one), under(240., &one), under(4000., &one)], [(47., "chaos"), (1., "chaos"), (199., "chaos"), (1.1, "divine"), (19., "divine")]);
        assert_eq!(under(480., &Rates { divine: Some(3000.), ..two }), (47., "exalted"));
    }
    #[test]
    fn a_price_to_set_is_added_and_taken_out() {
        let was = json!({ "league": "Mirage", "checks": { "x": { "at": 1 } }, "targets": { "a": { "amount": 5.0, "currency": "chaos", "at": 1 } } });
        let with = with_target(&was, "Mirage", "b", Some((47., "exalted")), 2);
        assert_eq!((&with["targets"]["b"]["amount"], &with["targets"]["a"], &with["checks"]), (&json!(47.0), &was["targets"]["a"], &was["checks"]));
        assert_eq!(with_target(&with, "Mirage", "b", None, 3), was);
        assert_eq!(with_target(&was, "Other", "b", None, 3), json!({ "league": "Other", "checks": {} }));
    }
    #[test]
    fn finds_the_listing_a_whisper_means() {
        let ring = |id: &str, x: i64| json!({ "id": id, "name": "Dream Fragments", "typeLine": "Sapphire Ring", "frameType": 3, "price": { "amount": 8, "currency": "exalted" }, "tab": { "name": "Sale", "x": x, "y": 4 } });
        let all = |_: &str, _: &Value| Some(json!({ "league": "Mirage", "listings": [ring("a", 1), ring("b", 2), { "id": "c", "name": "Storm Circle", "typeLine": "Iron Ring", "frameType": 2 }] }));
        let all = saved(&all, false, "Mirage");
        let wants = |what: &str| {
            let mut b = crate::book::Book::default();
            let line = format!("@From A: Hi, I would like to buy your {what} in Mirage (stash tab \"Sale\"; position: left 3, top 5)");
            b.hear(&crate::read::line(&format!("2026/11/04 21:40:00 1 a [INFO Client 1] {line}"), woke_core::Game::Poe2).unwrap(), 1);
            find(&b.offers[0], &all).map(|l| l.id)
        };
        assert_eq!([wants("Dream Fragments Sapphire Ring listed for 8 exalted"), wants("Storm Circle Iron Ring listed for 15 exalted"), wants("Tabula Rasa Garment listed for 1 exalted")], [Some("b".into()), Some("c".into()), None]);
    }
}
