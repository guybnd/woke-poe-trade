//! What it asks the trade site: your own listings, and where one of them ranks.
//! It waits for answers, so it runs away from the feature's thread.
use crate::listed::{Asked, Check, Read, listing, own_query, rank};
use crate::sale::{Price, Rates, Sale};
use serde_json::Value;
use woke_net::client::{Client, Search};
use woke_net::js::date_parse;
use woke_net::trade::listing::is_own_account;

const PAGE: usize = 10;
/// A search names a hundred.
const PAGES: usize = 10;
fn search(body: Value, league: &str) -> Search { Search { body, league: league.into(), fresh: true, as_is: false } }

/// Those up since `since`, the newest first. `quiet`: read by itself, so it
/// stops for a search of your own.
pub fn own(c: &Client, account: &str, league: &str, since: i64, now: i64, quiet: bool) -> Result<Read, String> {
    let found = c.search(search(own_query(account), league)).wait()?;
    let ours = c.last_search();
    let (mut listings, mut older) = (vec![], false);
    for ids in found.result.chunks(PAGE).take(PAGES) {
        if older { break }
        if quiet && c.last_search() != ours { return Err("Stopped for your own trade search".into()) }
        for r in c.fetch(found.id.clone(), ids.to_vec(), true).wait()? {
            if r.indexed_at.as_deref().and_then(date_parse).is_some_and(|at| at as i64 <= since) { older = true } else { listings.extend(listing(&r)) }
        }
    }
    Ok(Read { at: now, listings, more: !older && found.result.len() >= PAGE * PAGES })
}

/// Where a listing's price ranks among the cheapest ten: one search, one page.
pub fn cheapest(c: &Client, account: &str, league: &str, l: &Sale, body: Value, mine: f64, rates: &Rates, now: i64) -> Result<Check, String> {
    let found = c.search(search(body, league)).wait()?;
    let ids = &found.result[..found.result.len().min(PAGE)];
    let got = if ids.is_empty() { vec![] } else { c.fetch(found.id.clone(), ids.to_vec(), true).wait()? };
    // A stack's price is for all of it.
    let asked: Vec<Asked> = got.iter().map(|r| (rates.chaos(&Price::new(r.price_amount, &r.price_currency)).map(|c| c / r.stack_size.unwrap_or(1.).max(1.)), is_own_account(&r.account_name, account))).collect();
    Ok(rank(l, mine / l.stack.max(1.), &asked, found.total as f64, found.result.len() <= PAGE, now))
}
